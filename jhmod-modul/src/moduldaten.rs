//! Moduldaten vom Server (Merkmal `moduldaten`): Daten-Dateien, die sich oft aendern (etwa Selektoren fuer eine
//! fremde Seite), signiert von einem Dienst holen, pruefen und die letzte gueltige Fassung behalten.
//!
//! Das Modul bringt eine **eingebaute Fassung** mit (der Rueckfall) und den **oeffentlichen Schluessel** des
//! Herausgebers (nie einen privaten). [`Moduldaten::abrufen`] holt ueber [`crate::http`] den signierten Umschlag von
//! `<dienst>/v1/moduldaten/<modul>/<name>`; die Origin des Dienstes muss im Manifest unter `origins` stehen und von
//! einem Menschen freigegeben sein. Angenommen wird nur, was richtig unterschrieben ist, zu diesem Modul und Namen
//! gehoert, nicht abgelaufen und neuer als das Bisherige ist; die angenommene Fassung liegt im [`crate::speicher`] des
//! Moduls und gilt nach einem Neustart weiter ([`Moduldaten::laden`]). Jede Abweisung traegt einen Code.
//!
//! Umschlag: `{format: "jhmod-moduldaten-umschlag", version: 1, modul, name, inhalt: base64(roh), signaturen:
//! [{schluessel, signatur}]}`. `roh` ist JSON `{format: "jhmod-moduldaten", version: 1, modul, name, folge, erstellt,
//! gueltigBis, daten}`. Unterschrieben (Ed25519) wird `"jhmod-moduldaten\n" + modul + "\n" + name + "\n" + roh`.
//! Schluesseldatei: `{"schluessel": [{"id", "spki"}]}`, `id` = die ersten 16 Hexzeichen von SHA-256 ueber den SPKI
//! (Base64). Eine leere Liste ist erlaubt: dann gilt nur die eingebaute Fassung.
//!
//! Hat der Inhalt eine strenge Form (etwa nur Daten aus festen Arten, nie Text, der als Code liefe), gibt das Modul
//! mit [`Moduldaten::pruefer`] eine eigene Pruefung mit: sie laeuft ueber die eingebaute Fassung und ueber jede
//! Fassung vor der Annahme. Was sie abweist, wird nie `aktuell()` und nie abgelegt; ihr Code wird die Meldung.
//!
//! ```
//! use jhmod_modul::moduldaten::Moduldaten;
//!
//! let eingebaut = r##"{"captcha": "#captcha-form"}"##;
//! let schluessel = r#"{"schluessel": []}"#;
//! let mut regeln = Moduldaten::neu("ranking", "serp-regeln", eingebaut, schluessel).unwrap();
//! // Im Ereignis Start: was zuletzt angenommen wurde, wieder laden (hier liegt nichts).
//! assert_eq!(regeln.laden(), Ok(false));
//! assert_eq!(regeln.aktuell()["captcha"], "#captcha-form");
//! assert_eq!(regeln.folge(), 0);
//! assert_eq!(regeln.url("https://dienst.beispiel.de/"), "https://dienst.beispiel.de/v1/moduldaten/ranking/serp-regeln");
//! ```

use ed25519_dalek::{Signature, VerifyingKey};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::{http, speicher, uhr};

/// Vorsatz der unterschriebenen Bytes (danach Modul, Name, je mit Zeilenende, und der rohe Inhalt).
pub const VORSATZ: &str = "jhmod-moduldaten\n";
/// `format` des Umschlags.
pub const HUELLE: &str = "jhmod-moduldaten-umschlag";
/// `format` des Inhalts.
pub const INHALT: &str = "jhmod-moduldaten";
/// Groesster Inhalt (rohe Bytes), solange das Modul mit [`Moduldaten::hoechstens`] nichts anderes sagt.
pub const GROESSE_VORGABE: usize = 262_144;
/// So weit darf `erstellt` vor der Uhr des Hosts liegen.
pub const UHR_ABWEICHUNG_MS: i64 = 600_000;

const SPKI_KOPF: [u8; 12] = [0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00];

/// Abweisung mit Code (wie im Dienst) und Satz fuer Menschen.
///
/// Codes: `name_ungueltig`, `eingebaut_ungueltig`, die Codes eines [`Pruefer`]s, `schluessel_fehlerhaft`, `kein_schluessel`, `umschlag_ungueltig`,
/// `falsches_ziel`, `zu_gross`, `signatur_ungueltig`, `moduldaten_ungueltig`, `abgelaufen`, `veraltet`,
/// `abruf_abgewiesen`, `abruf_fehlgeschlagen`, `abruf_status`, `ablage_fehlgeschlagen`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fehler {
    /// Maschinenlesbarer Grund.
    pub code: &'static str,
    /// Satz fuer Menschen (nie Inhalt der Daten).
    pub text: String,
}

impl std::fmt::Display for Fehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.text)
    }
}

impl std::error::Error for Fehler {}

fn bad(code: &'static str, text: impl Into<String>) -> Fehler {
    Fehler { code, text: text.into() }
}

/// Eine angenommene, gepruefte Fassung.
#[derive(Debug, Clone, PartialEq)]
pub struct Fassung {
    /// Folgenummer (ab 1, steigt mit jeder Fassung).
    pub folge: u64,
    /// Ablauf in Millisekunden seit 1970.
    pub gueltig_bis_ms: i64,
    /// Die Daten selbst (`daten` im Inhalt).
    pub daten: Value,
}

/// Ein oeffentlicher Schluessel aus der Schluesseldatei.
#[derive(Debug, Clone)]
pub struct Schluessel {
    /// Kennung (16 Hexzeichen).
    pub id: String,
    key: VerifyingKey,
}

impl Schluessel {
    /// Aus Eintrag `{id, spki}`: die Kennung muss zum SPKI passen, der SPKI ein Ed25519-Schluessel sein.
    pub fn aus_eintrag(e: &Value) -> Result<Schluessel, Fehler> {
        let id = e.get("id").and_then(Value::as_str).unwrap_or("");
        let spki = e.get("spki").and_then(Value::as_str).and_then(base64).unwrap_or_default();
        if spki.len() != 44 || spki[..12] != SPKI_KOPF || hex16(&spki) != id {
            return Err(bad("schluessel_fehlerhaft", "Kennung und Schluessel passen nicht."));
        }
        let roh: [u8; 32] = spki[12..].try_into().map_err(|_| bad("schluessel_fehlerhaft", "Falsche Laenge."))?;
        let key = VerifyingKey::from_bytes(&roh)
            .map_err(|_| bad("schluessel_fehlerhaft", "Kein gueltiger Ed25519-Schluessel."))?;
        Ok(Schluessel { id: id.to_string(), key })
    }
}

/// Die Schluessel einer Schluesseldatei `{"schluessel": [...]}`. Leer ist erlaubt.
pub fn schluessel_laden(text: &str) -> Result<Vec<Schluessel>, Fehler> {
    let v: Value = serde_json::from_str(text).map_err(|_| bad("schluessel_fehlerhaft", "Schluesseldatei unlesbar."))?;
    v.get("schluessel")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("schluessel_fehlerhaft", "Schluesseldatei hat kein Feld schluessel."))?
        .iter()
        .map(Schluessel::aus_eintrag)
        .collect()
}

fn name_ok(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 40
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// Den Umschlag pruefen: Ziel, Groesse, Unterschrift, dann den Inhalt. Ohne Uhr (`jetzt_ms` `None`) gilt die Fassung
/// als nicht abgelaufen. Die Folge prueft erst [`Moduldaten::annehmen`].
pub fn pruefe_umschlag(
    umschlag: &str,
    modul: &str,
    name: &str,
    schluessel: &[Schluessel],
    hoechstens: usize,
    jetzt_ms: Option<i64>,
) -> Result<Fassung, Fehler> {
    if umschlag.len() > hoechstens * 4 / 3 + 4096 {
        return Err(bad("zu_gross", "Der Umschlag ist zu gross."));
    }
    let aussen: Value = serde_json::from_str(umschlag).unwrap_or(Value::Null);
    let sigs = aussen.get("signaturen").and_then(Value::as_array);
    let roh_b64 = aussen.get("inhalt").and_then(Value::as_str);
    if aussen["format"] != HUELLE || aussen["version"] != 1 || sigs.is_none_or(|s| s.is_empty() || s.len() > 4) {
        return Err(bad("umschlag_ungueltig", "Das ist kein signierter Moduldaten-Umschlag."));
    }
    if aussen["modul"] != modul || aussen["name"] != name {
        return Err(bad("falsches_ziel", format!("Der Umschlag gehoert nicht zu {modul}/{name}.")));
    }
    if schluessel.is_empty() {
        return Err(bad("kein_schluessel", "Im Modul ist kein oeffentlicher Schluessel eingetragen."));
    }
    let roh = roh_b64.and_then(base64).ok_or_else(|| bad("umschlag_ungueltig", "Der Inhalt ist kein Base64."))?;
    if roh.len() > hoechstens {
        return Err(bad("zu_gross", format!("Der Inhalt hat {} Bytes, erlaubt sind {hoechstens}.", roh.len())));
    }
    let mut alles = format!("{VORSATZ}{modul}\n{name}\n").into_bytes();
    alles.extend_from_slice(&roh);
    let signiert = sigs.into_iter().flatten().any(|s| {
        let key = s.get("schluessel").and_then(Value::as_str).and_then(|id| schluessel.iter().find(|k| k.id == id));
        let sig =
            s.get("signatur").and_then(Value::as_str).and_then(base64).and_then(|b| Signature::from_slice(&b).ok());
        matches!((key, sig), (Some(k), Some(sig)) if k.key.verify_strict(&alles, &sig).is_ok())
    });
    if !signiert {
        return Err(bad("signatur_ungueltig", "Keine gueltige Unterschrift eines eingetragenen Schluessels."));
    }
    let inhalt: Value = std::str::from_utf8(&roh)
        .ok()
        .and_then(|t| serde_json::from_str(t).ok())
        .ok_or_else(|| bad("moduldaten_ungueltig", "Der Inhalt ist kein JSON."))?;
    pruefe_inhalt(&inhalt, modul, name, jetzt_ms)
}

fn pruefe_inhalt(inhalt: &Value, modul: &str, name: &str, jetzt_ms: Option<i64>) -> Result<Fassung, Fehler> {
    let felder = ["format", "version", "modul", "name", "folge", "erstellt", "gueltigBis", "daten"];
    let form = inhalt.as_object().is_some_and(|o| o.keys().all(|k| felder.contains(&k.as_str())));
    let folge = inhalt.get("folge").and_then(Value::as_u64).unwrap_or(0);
    let daten = inhalt.get("daten").filter(|d| !d.is_null());
    if !form || inhalt["format"] != INHALT || inhalt["version"] != 1 || folge < 1 || daten.is_none() {
        return Err(bad("moduldaten_ungueltig", "Die Moduldaten haben nicht die erwartete Form."));
    }
    if inhalt["modul"] != modul || inhalt["name"] != name {
        return Err(bad("falsches_ziel", format!("Der Inhalt gehoert nicht zu {modul}/{name}.")));
    }
    let zeit = |k: &str| inhalt.get(k).and_then(Value::as_str).and_then(zeit_ms);
    let (von, bis) = match (zeit("erstellt"), zeit("gueltigBis")) {
        (Some(v), Some(b)) if b > v => (v, b),
        _ => return Err(bad("moduldaten_ungueltig", "Die Gueltigkeit fehlt oder ist unbrauchbar.")),
    };
    if let Some(jetzt) = jetzt_ms {
        if von > jetzt + UHR_ABWEICHUNG_MS {
            return Err(bad("moduldaten_ungueltig", "Die Fassung stammt aus der Zukunft."));
        }
        if bis <= jetzt {
            return Err(bad("abgelaufen", "Die Fassung ist abgelaufen."));
        }
    }
    Ok(Fassung { folge, gueltig_bis_ms: bis, daten: daten.cloned().unwrap_or(Value::Null) })
}

/// Eigene Pruefung des Inhalts (`daten`) durch das Modul, siehe [`Moduldaten::pruefer`]. Der Code des Fehlers wird
/// die Meldung.
pub type Pruefer = fn(&Value) -> Result<(), Fehler>;

/// Eine Daten-Datei eines Moduls: eingebaute Fassung, oeffentliche Schluessel, die zuletzt angenommene Fassung und
/// die letzte Abweisung.
#[derive(Debug, Clone)]
pub struct Moduldaten {
    modul: String,
    name: String,
    eingebaut: Value,
    schluessel: Vec<Schluessel>,
    hoechstens: usize,
    pruefer: Option<Pruefer>,
    letzte: Option<Fassung>,
    meldung: Option<Fehler>,
}

impl Moduldaten {
    /// `modul` und `name` wie im Dienst (Kleinbuchstaben, Ziffern, `-`, hoechstens 40 Zeichen). `eingebaut_json` ist
    /// die eingebaute Fassung (nur die Daten, etwa per `include_str!`), `schluessel_json` die Schluesseldatei. Ruft
    /// den Host nicht; [`Moduldaten::laden`] im Ereignis `Start` holt die abgelegte Fassung.
    pub fn neu(modul: &str, name: &str, eingebaut_json: &str, schluessel_json: &str) -> Result<Moduldaten, Fehler> {
        if !name_ok(modul) || !name_ok(name) {
            return Err(bad(
                "name_ungueltig",
                "Modul und Name: Kleinbuchstaben, Ziffern und -, hoechstens 40 Zeichen.",
            ));
        }
        let eingebaut: Value = serde_json::from_str(eingebaut_json)
            .map_err(|_| bad("eingebaut_ungueltig", "Die eingebaute Fassung ist kein JSON."))?;
        Ok(Moduldaten {
            modul: modul.to_string(),
            name: name.to_string(),
            eingebaut,
            schluessel: schluessel_laden(schluessel_json)?,
            hoechstens: GROESSE_VORGABE,
            pruefer: None,
            letzte: None,
            meldung: None,
        })
    }

    /// Groesster Inhalt in Bytes (Vorgabe [`GROESSE_VORGABE`]); sinnvoll ist die Grenze, die der Dienst nennt.
    pub fn hoechstens(mut self, bytes: usize) -> Moduldaten {
        self.hoechstens = bytes;
        self
    }

    /// Eine eigene Pruefung des Inhalts. Sie laeuft sofort ueber die eingebaute Fassung (sonst `eingebaut_ungueltig`)
    /// und danach ueber jede Fassung, bevor sie angenommen oder abgelegt wird, auch beim [`Moduldaten::laden`]: eine
    /// abgelegte Fassung, die eine strengere Pruefung einer neuen Modulfassung nicht mehr besteht, gilt nicht mehr.
    ///
    /// ```
    /// use jhmod_modul::moduldaten::{Fehler, Moduldaten};
    /// use serde_json::Value;
    ///
    /// fn nur_text(daten: &Value) -> Result<(), Fehler> {
    ///     match daten["captcha"].as_str() {
    ///         Some(t) if !t.contains('<') => Ok(()),
    ///         _ => Err(Fehler { code: "captcha_ungueltig", text: "captcha ist kein schlichter Selektor.".into() }),
    ///     }
    /// }
    /// let schluessel = r#"{"schluessel": []}"#;
    /// let regeln = Moduldaten::neu("ranking", "serp-regeln", r##"{"captcha": "#c"}"##, schluessel).unwrap();
    /// assert!(regeln.pruefer(nur_text).is_ok());
    /// let kaputt = Moduldaten::neu("ranking", "serp-regeln", r#"{"captcha": "<b>"}"#, schluessel).unwrap();
    /// assert_eq!(kaputt.pruefer(nur_text).unwrap_err().code, "eingebaut_ungueltig");
    /// ```
    pub fn pruefer(mut self, p: Pruefer) -> Result<Moduldaten, Fehler> {
        p(&self.eingebaut).map_err(|f| {
            bad(
                "eingebaut_ungueltig",
                format!("Die eingebaute Fassung besteht die Pruefung nicht ({}: {}).", f.code, f.text),
            )
        })?;
        self.pruefer = Some(p);
        Ok(self)
    }

    /// Adresse beim Dienst: `<dienst>/v1/moduldaten/<modul>/<name>`.
    pub fn url(&self, dienst: &str) -> String {
        format!("{}/v1/moduldaten/{}/{}", dienst.trim_end_matches('/'), self.modul, self.name)
    }

    /// Schluessel im Speicher des Moduls, unter dem die angenommene Fassung liegt.
    pub fn ablage_schluessel(&self) -> String {
        format!("moduldaten.{}.{}", self.modul, self.name)
    }

    /// Die gueltige Daten: die zuletzt angenommene Fassung, solange sie nicht abgelaufen ist, sonst die eingebaute.
    pub fn aktuell(&self) -> &Value {
        self.gueltige().map_or(&self.eingebaut, |f| &f.daten)
    }

    /// Folge der gueltigen Fassung; 0 heisst: die eingebaute gilt.
    pub fn folge(&self) -> u64 {
        self.gueltige().map_or(0, |f| f.folge)
    }

    /// Die gueltige angenommene Fassung, falls es eine gibt.
    pub fn fassung(&self) -> Option<&Fassung> {
        self.gueltige()
    }

    /// Die letzte Abweisung (Code und Satz), `None` nach einer Annahme oder wenn nichts schiefging.
    pub fn meldung(&self) -> Option<&Fehler> {
        self.meldung.as_ref()
    }

    fn gueltige(&self) -> Option<&Fassung> {
        let jetzt = uhr::jetzt_ms();
        self.letzte.as_ref().filter(|f| jetzt.is_none_or(|j| f.gueltig_bis_ms > j))
    }

    fn merken<T>(&mut self, e: Result<T, Fehler>) -> Result<T, Fehler> {
        if let Err(f) = &e {
            self.meldung = Some(f.clone());
        }
        e
    }

    /// Einen Umschlag annehmen. `Ok(true)`: neu angenommen und abgelegt; `Ok(false)`: dieselbe Folge gilt schon.
    /// Bei jedem Fehler bleibt die bisherige Fassung, und [`Moduldaten::meldung`] nennt den Grund. Ein
    /// [`Moduldaten::pruefer`] laeuft nach der Unterschrift und vor allem anderen. Eine aeltere
    /// Folge ist `veraltet` (kein Zurueckspielen alter Fassungen). Scheitert nur das Ablegen, gilt die Fassung bis
    /// zum Neustart, und die Meldung heisst `ablage_fehlgeschlagen`.
    pub fn annehmen(&mut self, umschlag: &str) -> Result<bool, Fehler> {
        let geprueft =
            pruefe_umschlag(umschlag, &self.modul, &self.name, &self.schluessel, self.hoechstens, uhr::jetzt_ms());
        let f = self.merken(geprueft)?;
        if let Some(p) = self.pruefer {
            self.merken(p(&f.daten))?;
        }
        let bisher = self.letzte.as_ref().map_or(0, |l| l.folge);
        if f.folge == bisher {
            self.meldung = None;
            return Ok(false);
        }
        if f.folge < bisher {
            return self
                .merken(Err(bad("veraltet", format!("Folge {} ist nicht neuer als die gueltige {bisher}.", f.folge))));
        }
        self.letzte = Some(f);
        self.meldung = speicher::schreiben(&self.ablage_schluessel(), umschlag)
            .err()
            .map(|e| bad("ablage_fehlgeschlagen", format!("Angenommen, aber nicht abgelegt: {e}.")));
        Ok(true)
    }

    /// Die abgelegte Fassung aus dem Speicher laden (im Ereignis `Start`). `Ok(false)`: es liegt keine.
    /// Ist sie inzwischen abgelaufen oder passt nicht mehr zu den Schluesseln, gilt die eingebaute Fassung.
    pub fn laden(&mut self) -> Result<bool, Fehler> {
        let gelesen = speicher::lesen(&self.ablage_schluessel())
            .map_err(|e| bad("ablage_fehlgeschlagen", format!("Speicher nicht lesbar: {e}.")));
        match self.merken(gelesen)? {
            Some(u) => self.annehmen(&u).map(|_| true),
            None => Ok(false),
        }
    }

    /// Beim Dienst nachsehen und eine neuere Fassung annehmen. `Ok(true)`: eine neue Fassung gilt; `Ok(false)`:
    /// nichts Neues (oder dort noch nichts veroeffentlicht). Abweisungen des Hosts (`abruf_abgewiesen`, etwa
    /// eine nicht freigegebene Origin), Netzfehler (`abruf_fehlgeschlagen`) und andere Antworten des Dienstes
    /// (`abruf_status`) kommen als Fehler zurueck; die bisherige Fassung bleibt.
    pub fn abrufen(&mut self, dienst: &str) -> Result<bool, Fehler> {
        let anfrage = http::Anfrage::get(&self.url(dienst)).kopfzeile("Accept", "application/json");
        let antwort = match http::senden(&anfrage) {
            Ok(a) => a,
            Err(http::Fehler::Abgewiesen { code, message, .. }) => {
                return self.merken(Err(bad("abruf_abgewiesen", format!("{code}: {message}"))));
            }
            Err(http::Fehler::Host(t)) => return self.merken(Err(bad("abruf_fehlgeschlagen", t))),
        };
        if antwort.status == 200 {
            return self.annehmen(&antwort.koerper);
        }
        let code = serde_json::from_str::<Value>(&antwort.koerper)
            .ok()
            .and_then(|v| v["fehler"]["code"].as_str().map(str::to_string))
            .unwrap_or_default();
        if antwort.status == 404 && code == "noch_nichts" {
            return Ok(false);
        }
        self.merken(Err(bad("abruf_status", format!("HTTP {} {code}", antwort.status).trim_end().to_string())))
    }
}

// ---- Hilfen: Base64, Kennung, Zeit ----

fn base64(s: &str) -> Option<Vec<u8>> {
    let s = s.strip_suffix("==").or_else(|| s.strip_suffix('=')).unwrap_or(s);
    if s.is_empty() || s.len() % 4 == 1 {
        return None;
    }
    let (mut aus, mut puffer, mut bits) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0u32);
    for c in s.bytes() {
        let w = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32;
        puffer = (puffer << 6) | w;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            aus.push((puffer >> bits) as u8);
            puffer &= (1 << bits) - 1;
        }
    }
    Some(aus)
}

fn hex16(daten: &[u8]) -> String {
    Sha256::digest(daten).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn tage(j: i64, m: i64, t: i64) -> i64 {
    let j = if m <= 2 { j - 1 } else { j };
    let era = j.div_euclid(400);
    let jahr_der_era = j - era * 400;
    let tag_im_jahr = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + t - 1;
    let tag_der_era = jahr_der_era * 365 + jahr_der_era / 4 - jahr_der_era / 100 + tag_im_jahr;
    era * 146_097 + tag_der_era - 719_468
}

/// `YYYY-MM-DDTHH:MM:SS[.mmm]Z` in Millisekunden seit 1970; sonst `None`.
pub fn zeit_ms(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 20
        || b[b.len() - 1] != b'Z'
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let z = |a: usize, e: usize| -> Option<i64> {
        let t = s.get(a..e)?;
        if t.bytes().all(|c| c.is_ascii_digit()) {
            t.parse().ok()
        } else {
            None
        }
    };
    let (j, mo, t, h, mi, se) = (z(0, 4)?, z(5, 7)?, z(8, 10)?, z(11, 13)?, z(14, 16)?, z(17, 19)?);
    let ms = match s.get(19..s.len() - 1)? {
        "" => 0,
        r if r.len() >= 2 && r.len() <= 4 && r.starts_with('.') && r[1..].bytes().all(|c| c.is_ascii_digit()) => {
            format!("{:0<3}", &r[1..]).parse::<i64>().ok()?
        }
        _ => return None,
    };
    if !(1..=12).contains(&mo) || !(1..=31).contains(&t) || h > 23 || mi > 59 || se > 59 {
        return None;
    }
    Some(((tage(j, mo, t) * 24 + h) * 60 + mi) * 60_000 + se * 1000 + ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    use serde_json::json;

    const JETZT: i64 = 1_797_595_200_000; // 2026-12-18T12:00:00Z

    fn b64(daten: &[u8]) -> String {
        const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut aus = String::new();
        for c in daten.chunks(3) {
            let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
            for i in 0..4 {
                if i <= c.len() {
                    aus.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
                } else {
                    aus.push('=');
                }
            }
        }
        aus
    }

    struct Herausgeber {
        key: SigningKey,
        id: String,
    }

    impl Herausgeber {
        fn neu(saat: u8) -> Herausgeber {
            let key = SigningKey::from_bytes(&[saat; 32]);
            let mut spki = SPKI_KOPF.to_vec();
            spki.extend_from_slice(key.verifying_key().as_bytes());
            Herausgeber { key, id: hex16(&spki) }
        }
        fn datei(&self) -> String {
            let mut spki = SPKI_KOPF.to_vec();
            spki.extend_from_slice(self.key.verifying_key().as_bytes());
            json!({ "schluessel": [{ "id": self.id, "spki": b64(&spki) }] }).to_string()
        }
        fn umschlag_fuer(&self, inhalt: &Value, modul: &str, name: &str) -> String {
            let roh = inhalt.to_string().into_bytes();
            let mut alles = format!("{VORSATZ}{modul}\n{name}\n").into_bytes();
            alles.extend_from_slice(&roh);
            let sig = self.key.sign(&alles);
            json!({ "format": HUELLE, "version": 1, "modul": modul, "name": name, "inhalt": b64(&roh),
                "signaturen": [{ "schluessel": self.id, "signatur": b64(&sig.to_bytes()) }] })
            .to_string()
        }
        fn umschlag(&self, inhalt: &Value) -> String {
            self.umschlag_fuer(inhalt, "ranking", "serp-regeln")
        }
    }

    fn inhalt(folge: u64) -> Value {
        json!({ "format": INHALT, "version": 1, "modul": "ranking", "name": "serp-regeln", "folge": folge,
            "erstellt": "2026-12-18T10:00:00Z", "gueltigBis": "2027-02-01T00:00:00Z",
            "daten": { "captcha": format!("#neu-{folge}") } })
    }

    fn welt(h: &Herausgeber) -> Moduldaten {
        speicher::ersatz_leeren();
        crate::ersatz::entfernen();
        uhr::__setzen(&json!({ "zeitMs": JETZT }));
        Moduldaten::neu("ranking", "serp-regeln", r##"{"captcha":"#eingebaut"}"##, &h.datei()).unwrap()
    }

    #[test]
    fn zeit_wie_im_dienst() {
        assert_eq!(zeit_ms("2026-12-18T12:00:00Z"), Some(JETZT));
        assert_eq!(zeit_ms("2026-12-18T12:00:00.5Z"), Some(JETZT + 500));
        assert_eq!(zeit_ms("2026-13-18T12:00:00Z"), None);
        assert_eq!(base64(&b64(b"ab")).as_deref(), Some(&b"ab"[..]));
    }

    #[test]
    fn eingebaut_gilt_ohne_annahme() {
        let h = Herausgeber::neu(1);
        let m = welt(&h);
        assert_eq!(m.aktuell()["captcha"], "#eingebaut");
        assert_eq!(m.folge(), 0);
        assert!(m.meldung().is_none());
        assert_eq!(Moduldaten::neu("Ranking", "x", "{}", r#"{"schluessel":[]}"#).unwrap_err().code, "name_ungueltig");
        assert_eq!(
            Moduldaten::neu("ranking", "x", "{kaputt", r#"{"schluessel":[]}"#).unwrap_err().code,
            "eingebaut_ungueltig"
        );
        assert_eq!(
            Moduldaten::neu("ranking", "x", "{}", r#"{"schluessel":[{"id":"x","spki":"AAAA"}]}"#).unwrap_err().code,
            "schluessel_fehlerhaft"
        );
    }

    #[test]
    fn gueltige_fassung_wird_angenommen_und_abgelegt() {
        let h = Herausgeber::neu(1);
        let mut m = welt(&h);
        let u = h.umschlag(&inhalt(2));
        assert_eq!(m.annehmen(&u), Ok(true));
        assert_eq!(m.aktuell()["captcha"], "#neu-2");
        assert_eq!(m.folge(), 2);
        assert_eq!(speicher::lesen("moduldaten.ranking.serp-regeln").unwrap().as_deref(), Some(u.as_str()));
        assert_eq!(m.annehmen(&u), Ok(false));
        // Neustart: aus der Ablage.
        let mut neu = Moduldaten::neu("ranking", "serp-regeln", r##"{"captcha":"#eingebaut"}"##, &h.datei()).unwrap();
        assert_eq!(neu.laden(), Ok(true));
        assert_eq!(neu.folge(), 2);
    }

    #[test]
    fn jede_abweisung_hat_einen_code_und_die_alte_fassung_bleibt() {
        let h = Herausgeber::neu(1);
        let fremd = Herausgeber::neu(2);
        let mut m = welt(&h);
        assert_eq!(m.annehmen(&h.umschlag(&inhalt(3))), Ok(true));
        let mut abgelaufen = inhalt(4);
        abgelaufen["erstellt"] = json!("2026-10-01T00:00:00Z");
        abgelaufen["gueltigBis"] = json!("2026-11-01T00:00:00Z");
        let mut zukunft = inhalt(4);
        zukunft["erstellt"] = json!("2026-12-19T00:00:00Z");
        let mut fremdes_feld = inhalt(4);
        fremdes_feld["skript"] = json!("alert(1)");
        let mut ohne_daten = inhalt(4);
        ohne_daten["daten"] = Value::Null;
        let mut innen_anders = inhalt(4);
        innen_anders["name"] = json!("andere");
        let falsch_signiert = {
            let mut u: Value = serde_json::from_str(&fremd.umschlag(&inhalt(4))).unwrap();
            u["signaturen"][0]["schluessel"] = json!(h.id);
            u.to_string()
        };
        let faelle: Vec<(String, &str)> = vec![
            (falsch_signiert, "signatur_ungueltig"),
            (fremd.umschlag(&inhalt(4)), "signatur_ungueltig"),
            (h.umschlag(&abgelaufen), "abgelaufen"),
            (h.umschlag(&zukunft), "moduldaten_ungueltig"),
            (h.umschlag(&fremdes_feld), "moduldaten_ungueltig"),
            (h.umschlag(&ohne_daten), "moduldaten_ungueltig"),
            (h.umschlag(&innen_anders), "falsches_ziel"),
            (h.umschlag_fuer(&inhalt(4), "ranking", "andere"), "falsches_ziel"),
            (h.umschlag(&inhalt(2)), "veraltet"),
            ("{kein json".to_string(), "umschlag_ungueltig"),
        ];
        for (u, code) in faelle {
            assert_eq!(m.annehmen(&u).unwrap_err().code, code);
            assert_eq!(m.meldung().map(|f| f.code), Some(code));
            assert_eq!(m.folge(), 3, "{code}");
        }
        // Zu gross fuer die Grenze des Moduls.
        let mut klein = welt(&h).hoechstens(64);
        assert_eq!(klein.annehmen(&h.umschlag(&inhalt(5))).unwrap_err().code, "zu_gross");
        // Ohne Schluessel nimmt das Modul nichts an.
        let mut ohne = Moduldaten::neu("ranking", "serp-regeln", "{}", r#"{"schluessel":[]}"#).unwrap();
        assert_eq!(ohne.annehmen(&h.umschlag(&inhalt(5))).unwrap_err().code, "kein_schluessel");
    }

    fn ohne_spitze(daten: &Value) -> Result<(), Fehler> {
        match daten["captcha"].as_str() {
            Some(t) if !t.contains('<') => Ok(()),
            _ => Err(bad("captcha_ungueltig", "Kein schlichter Selektor.")),
        }
    }

    #[test]
    fn der_pruefer_des_moduls_weist_ab_bevor_etwas_gilt_oder_abgelegt_wird() {
        let h = Herausgeber::neu(1);
        let mut m = welt(&h).pruefer(ohne_spitze).unwrap();
        assert_eq!(m.annehmen(&h.umschlag(&inhalt(2))), Ok(true));
        let abgelegt = speicher::lesen("moduldaten.ranking.serp-regeln").unwrap();
        let mut boese = inhalt(3);
        boese["daten"]["captcha"] = json!("<script>");
        assert_eq!(m.annehmen(&h.umschlag(&boese)).unwrap_err().code, "captcha_ungueltig");
        assert_eq!(m.meldung().map(|f| f.code), Some("captcha_ungueltig"));
        assert_eq!((m.folge(), m.aktuell()["captcha"].as_str()), (2, Some("#neu-2")));
        assert_eq!(speicher::lesen("moduldaten.ranking.serp-regeln").unwrap(), abgelegt);
        // Eine abgelegte Fassung, die eine strengere Pruefung nicht mehr besteht, gilt nach dem Neustart nicht.
        speicher::schreiben("moduldaten.ranking.serp-regeln", &h.umschlag(&boese)).unwrap();
        let mut neu = Moduldaten::neu("ranking", "serp-regeln", r##"{"captcha":"#eingebaut"}"##, &h.datei())
            .unwrap()
            .pruefer(ohne_spitze)
            .unwrap();
        assert_eq!(neu.laden().unwrap_err().code, "captcha_ungueltig");
        assert_eq!((neu.folge(), neu.aktuell()["captcha"].as_str()), (0, Some("#eingebaut")));
        // Die eingebaute Fassung muss die Pruefung selbst bestehen.
        let kaputt = Moduldaten::neu("ranking", "serp-regeln", r#"{"captcha":"<b>"}"#, &h.datei()).unwrap();
        assert_eq!(kaputt.pruefer(ohne_spitze).unwrap_err().code, "eingebaut_ungueltig");
    }

    #[test]
    fn abgelaufene_fassung_faellt_auf_die_eingebaute_zurueck() {
        let h = Herausgeber::neu(1);
        let mut m = welt(&h);
        m.annehmen(&h.umschlag(&inhalt(2))).unwrap();
        uhr::__setzen(&json!({ "zeitMs": JETZT + 90 * 86_400_000_i64 }));
        assert_eq!(m.aktuell()["captcha"], "#eingebaut");
        assert_eq!(m.folge(), 0);
        // Ohne Uhr des Hosts gilt sie als nicht abgelaufen.
        uhr::__setzen(&json!({}));
        assert_eq!(m.folge(), 2);
    }

    #[test]
    fn abrufen_ueber_http_mit_dem_ersatz() {
        let h = Herausgeber::neu(1);
        let mut m = welt(&h);
        let u = h.umschlag(&inhalt(2));
        let stand = std::rc::Rc::new(std::cell::RefCell::new(
            json!({ "status": 404, "koerper": r#"{"fehler":{"code":"noch_nichts"}}"# }),
        ));
        let s = stand.clone();
        crate::ersatz::setzen(move |name, args| {
            assert_eq!(name, http::NAME);
            if args["url"] == "https://dienst.test/v1/moduldaten/ranking/serp-regeln" && args["methode"] == "GET" {
                json!({ "ok": true, "ergebnis": s.borrow().clone() })
            } else {
                json!({ "ok": false, "code": "jhmod.http_origin_nicht_freigegeben", "message": "nein" })
            }
        });
        assert_eq!(m.abrufen("https://dienst.test/"), Ok(false));
        *stand.borrow_mut() = json!({ "status": 200, "koerper": u });
        assert_eq!(m.abrufen("https://dienst.test"), Ok(true));
        assert_eq!(m.aktuell()["captcha"], "#neu-2");
        assert_eq!(m.abrufen("https://dienst.test"), Ok(false));
        *stand.borrow_mut() = json!({ "status": 404, "koerper": r#"{"fehler":{"code":"moduldaten_unbekannt"}}"# });
        assert_eq!(m.abrufen("https://dienst.test").unwrap_err().code, "abruf_status");
        *stand.borrow_mut() = json!({ "status": 503, "koerper": "" });
        assert_eq!(m.abrufen("https://dienst.test").unwrap_err().code, "abruf_status");
        assert_eq!(m.abrufen("https://fremd.test").unwrap_err().code, "abruf_abgewiesen");
        assert_eq!(m.folge(), 2);
        crate::ersatz::entfernen();
        assert_eq!(m.abrufen("https://dienst.test").unwrap_err().code, "abruf_fehlgeschlagen");
        assert_eq!(m.meldung().map(|f| f.code), Some("abruf_fehlgeschlagen"));
    }
}
