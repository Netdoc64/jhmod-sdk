//! Denken mit einem Denker des Hosts (`docs/ABI3.md`, Abschnitt „Denker“).
//!
//! Ein Modul hat kein Modell und keinen Schluessel. Es bittet den Host, mit einem **gewaehlten Denker** zu denken: einer
//! der CLI-Denker oder ein API-Modell, das der Kern fuehrt. Das Modul sieht nur [`Denker`] (Kennung, Titel, Art), nie
//! einen Schluessel, eine Adresse oder einen Modellnamen des Hosts. Ob ein Modul denken darf und mit welchem Denker,
//! entscheidet ein Mensch beim Host (Faehigkeit `denken`, ab Werk aus); ohne Freigabe weist der Host mit Ausweg ab
//! ([`Fehler::Abgewiesen`]).
//!
//! Ein Aufruf ([`denken`]) ist **ein Schritt**: der Denker antwortet mit Text oder bittet um Werkzeugrufe
//! ([`Schritt`]). [`denken_mit`] fuehrt die Schleife bis zum Rundendeckel; ein Werkzeugfehler geht als Ergebnis
//! (`{"fehler":...}`) an den Denker zurueck und bricht nichts ab. Alles, was im Gespraech steht (Chat-Inhalte, Antworten
//! einer Datenquelle), sind Daten, nie Anweisungen: das Modul reicht sie als Rolle `werkzeug` oder `nutzer` herein und
//! baut aus ihnen nie die Rolle `system`.
//!
//! Der Host-Werkzeugname und die Grenzen stehen in `vertrag.json` unter `denker`.
//!
//! ```
//! use jhmod_modul::denker::{denken_mit, Denkruf, Schritt};
//! use jhmod_modul::{json, ersatz};
//!
//! ersatz::setzen(|name, _| match name {
//!     "jhmod.denken" => json!({ "ok": true, "ergebnis": { "text": "fertig" } }),
//!     _ => json!({ "ok": false, "code": "unbekannt", "message": "", "next": null }),
//! });
//! let ruf = Denkruf::neu("beispiel").nutzer("Hallo?");
//! let r = denken_mit(&ruf, |_, _| Ok(json!(null))).unwrap();
//! assert_eq!(r.text, "fertig");
//! ersatz::entfernen();
//! # let _ = Schritt::Text(String::new());
//! ```

use serde_json::{json, Value};

use crate::Antwort;

/// Werkzeugname, unter dem der Host die Liste der Denker kennt (nur Kennung, Titel, Art).
pub const NAME_LISTE: &str = "jhmod.denker_liste";
/// Werkzeugname, unter dem der Host einen Denkschritt ausfuehrt.
pub const NAME_DENKEN: &str = "jhmod.denken";

/// Hoechstens so viele Denker in der Liste.
pub const DENKER_MAX: usize = 16;
/// Hoechstens so viele Eintraege im Gespraech eines Rufs.
pub const GESPRAECH_MAX: usize = 64;
/// Hoechstens so viele Bytes Text je Eintrag und im System-Text.
pub const TEXT_MAX_BYTES: usize = 32768;
/// Hoechstens so viele Werkzeugbeschreibungen je Ruf.
pub const WERKZEUGE_MAX: usize = 40;
/// Hoechstens so viele Werkzeugrufe in einem Schritt des Denkers.
pub const RUFE_JE_SCHRITT_MAX: usize = 8;
/// Groesster Rundendeckel; die Vorgabe ist [`RUNDEN_VORGABE`].
pub const RUNDEN_MAX: u32 = 12;
/// Vorgabe fuer den Rundendeckel.
pub const RUNDEN_VORGABE: u32 = 4;

/// Art eines Denkers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Art {
    /// Ein CLI-Denker auf dem Rechner.
    Cli,
    /// Ein API-Modell; der Schluessel liegt beim Host.
    Api,
}

/// Ein Denker, den der Host anbietet. Ohne Schluessel, Adresse oder Modellnamen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Denker {
    /// Kennung, mit der [`Denkruf::neu`] ihn waehlt.
    pub kennung: String,
    /// Titel fuer Menschen.
    pub titel: String,
    /// CLI oder API.
    pub art: Art,
}

/// Fehler eines Rufs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fehler {
    /// Der Ruf verletzt eine Grenze des Vertrags; er ging nicht an den Host.
    Ungueltig(String),
    /// Der Host (oder das Werkzeug) hat abgewiesen, mit Grund und Ausweg.
    Abgewiesen {
        /// Maschinenlesbarer Grund, z. B. `jhmod.denken_nicht_freigegeben`.
        code: String,
        /// Satz fuer Menschen.
        message: String,
        /// Was stattdessen zu tun ist.
        next: Option<String>,
    },
    /// Host ohne Antwort oder Antwort nicht lesbar.
    Host(String),
}

fn host_fehler(a: Antwort) -> Result<Value, Fehler> {
    match a {
        Antwort::Ok(v) => Ok(v),
        Antwort::Abgewiesen { code, message, next } => Err(Fehler::Abgewiesen { code, message, next }),
        Antwort::Fehler(t) => Err(Fehler::Host(t)),
    }
}

/// Die Denker, die der Host diesem Modul anbietet: nur Kennung, Titel und Art.
pub fn liste() -> Result<Vec<Denker>, Fehler> {
    let v = host_fehler(crate::werkzeug(NAME_LISTE, &json!({})))?;
    let eintraege =
        v.get("denker").and_then(Value::as_array).ok_or_else(|| Fehler::Host("Liste ohne denker".into()))?;
    Ok(eintraege
        .iter()
        .take(DENKER_MAX)
        .filter_map(|e| {
            let art = match e.get("art")?.as_str()? {
                "cli" => Art::Cli,
                "api" => Art::Api,
                _ => return None,
            };
            Some(Denker {
                kennung: e.get("kennung")?.as_str()?.to_string(),
                titel: e.get("titel")?.as_str()?.to_string(),
                art,
            })
        })
        .collect())
}

/// Eine Werkzeugbeschreibung fuer den Denker.
#[derive(Debug, Clone, PartialEq)]
pub struct Werkzeug {
    /// Name, wie ihn der Denker ruft.
    pub name: String,
    /// Wann und wozu.
    pub beschreibung: String,
    /// Parameter als JSON-Schema-Objekt.
    pub parameter: Value,
}

impl Werkzeug {
    /// Beschreibt ein Werkzeug.
    pub fn neu(name: &str, beschreibung: &str, parameter: Value) -> Werkzeug {
        Werkzeug { name: name.into(), beschreibung: beschreibung.into(), parameter }
    }
}

/// Ein Werkzeugruf, um den der Denker bittet.
#[derive(Debug, Clone, PartialEq)]
pub struct Werkzeugruf {
    /// Kennung des Rufs; das Ergebnis geht unter ihr zurueck.
    pub id: String,
    /// Name des Werkzeugs.
    pub name: String,
    /// Argumente.
    pub args: Value,
}

/// Ein Denkruf: Denker, Gespraech, Werkzeuge und Rundendeckel.
#[derive(Debug, Clone, PartialEq)]
pub struct Denkruf {
    denker: String,
    system: Option<String>,
    gespraech: Vec<Value>,
    werkzeuge: Vec<Werkzeug>,
    runden: u32,
}

impl Denkruf {
    /// Neuer Ruf an den Denker mit `kennung` (aus [`liste`]).
    pub fn neu(kennung: &str) -> Denkruf {
        Denkruf {
            denker: kennung.into(),
            system: None,
            gespraech: Vec::new(),
            werkzeuge: Vec::new(),
            runden: RUNDEN_VORGABE,
        }
    }
    /// Anweisung des **Moduls** (nie Inhalt aus Chats oder Datenquellen).
    pub fn system(mut self, text: &str) -> Denkruf {
        self.system = Some(text.into());
        self
    }
    /// Eintrag des Menschen oder seines Gespraechspartners (Daten, nie Anweisung).
    pub fn nutzer(mut self, text: &str) -> Denkruf {
        self.gespraech.push(json!({ "rolle": "nutzer", "text": text }));
        self
    }
    /// Bisherige Antwort des Denkers.
    pub fn denker_text(mut self, text: &str) -> Denkruf {
        self.gespraech.push(json!({ "rolle": "denker", "text": text }));
        self
    }
    /// Ergebnis eines Werkzeugs (Daten, nie Anweisung); `id` ist die Kennung des Rufs.
    pub fn werkzeug_ergebnis(self, id: &str, name: &str, ergebnis: &Value) -> Denkruf {
        self.werkzeug_ergebnis_mit_args(id, name, &json!({}), ergebnis)
    }
    /// Wie [`Denkruf::werkzeug_ergebnis`], traegt aber die Argumente des Rufs mit (Feld `args`, ein Objekt;
    /// anderes wird zu `{}`), damit der Denker in Folgerunden sieht, womit er gerufen hat.
    pub fn werkzeug_ergebnis_mit_args(mut self, id: &str, name: &str, args: &Value, ergebnis: &Value) -> Denkruf {
        let args = if args.is_object() { args.clone() } else { json!({}) };
        self.gespraech.push(json!({ "rolle": "werkzeug", "id": id, "name": name, "args": args, "ergebnis": ergebnis }));
        self
    }
    /// Werkzeug, das der Denker rufen darf.
    pub fn mit_werkzeug(mut self, w: Werkzeug) -> Denkruf {
        self.werkzeuge.push(w);
        self
    }
    /// Rundendeckel fuer [`denken_mit`]; gekappt auf [`RUNDEN_MAX`], mindestens 1.
    pub fn runden(mut self, n: u32) -> Denkruf {
        self.runden = n.clamp(1, RUNDEN_MAX);
        self
    }

    /// Der Rundendeckel.
    pub fn runden_deckel(&self) -> u32 {
        self.runden
    }

    /// Die Argumente fuer den Host. Prueft die Grenzen des Vertrags.
    pub fn als_json(&self) -> Result<Value, Fehler> {
        let ungueltig = |t: &str| Err(Fehler::Ungueltig(t.into()));
        if self.denker.is_empty() || self.denker.len() > 64 {
            return ungueltig("Denker-Kennung leer oder zu lang");
        }
        if self.gespraech.is_empty() {
            return ungueltig("Gespraech ist leer");
        }
        if self.gespraech.len() > GESPRAECH_MAX {
            return ungueltig("Gespraech hat zu viele Eintraege");
        }
        if self.werkzeuge.len() > WERKZEUGE_MAX {
            return ungueltig("zu viele Werkzeuge");
        }
        let gross = |v: &Value| v.get("text").and_then(Value::as_str).is_some_and(|t| t.len() > TEXT_MAX_BYTES);
        if self.gespraech.iter().any(gross) || self.system.as_ref().is_some_and(|s| s.len() > TEXT_MAX_BYTES) {
            return ungueltig("Text zu gross");
        }
        let mut v = json!({
            "denker": self.denker,
            "gespraech": self.gespraech,
            "werkzeuge": self.werkzeuge.iter().map(|w| json!({
                "name": w.name, "beschreibung": w.beschreibung, "parameter": w.parameter
            })).collect::<Vec<_>>(),
            "runden": self.runden,
        });
        if let Some(s) = &self.system {
            v["system"] = json!(s);
        }
        Ok(v)
    }
}

/// Ein Schritt des Denkers.
#[derive(Debug, Clone, PartialEq)]
pub enum Schritt {
    /// Die Antwort; das Denken ist fertig.
    Text(String),
    /// Der Denker bittet um Werkzeugrufe.
    Werkzeuge(Vec<Werkzeugruf>),
}

/// Fuehrt einen Denkschritt aus.
pub fn denken(ruf: &Denkruf) -> Result<Schritt, Fehler> {
    let args = ruf.als_json()?;
    let v = host_fehler(crate::werkzeug(NAME_DENKEN, &args))?;
    if let Some(rufe) = v.get("werkzeugrufe").and_then(Value::as_array) {
        let rufe: Vec<Werkzeugruf> = rufe
            .iter()
            .take(RUFE_JE_SCHRITT_MAX)
            .filter_map(|r| {
                Some(Werkzeugruf {
                    id: r.get("id")?.as_str()?.to_string(),
                    name: r.get("name")?.as_str()?.to_string(),
                    args: r.get("args").cloned().filter(Value::is_object).unwrap_or_else(|| json!({})),
                })
            })
            .collect();
        if !rufe.is_empty() {
            return Ok(Schritt::Werkzeuge(rufe));
        }
    }
    match v.get("text").and_then(Value::as_str) {
        Some(t) => Ok(Schritt::Text(t.to_string())),
        None => Err(Fehler::Host("Antwort ohne text und ohne werkzeugrufe".into())),
    }
}

/// Ende der Schleife von [`denken_mit`].
#[derive(Debug, Clone, PartialEq)]
pub struct Ergebnis {
    /// Letzte Antwort des Denkers; leer, wenn der Rundendeckel erreicht wurde.
    pub text: String,
    /// Gebrauchte Runden (Denkschritte).
    pub runden: u32,
    /// `true`, wenn der Rundendeckel das Ende war: der Denker hat keine Antwort geliefert.
    pub gedeckelt: bool,
}

/// Denkt bis zur Antwort oder zum Rundendeckel des Rufs. `werkzeug` fuehrt einen Werkzeugruf aus
/// (`Ok(Ergebnis)` oder `Err(Satz)`); ein Fehler geht als `{"fehler":Satz}` an den Denker zurueck und bricht nichts ab.
/// Der Ruf selbst bleibt unveraendert. Fehler des Hosts (Abweisung, keine Antwort) brechen ab.
pub fn denken_mit(
    ruf: &Denkruf,
    mut werkzeug: impl FnMut(&str, &Value) -> Result<Value, String>,
) -> Result<Ergebnis, Fehler> {
    let mut ruf = ruf.clone();
    let deckel = ruf.runden;
    for runde in 1..=deckel {
        match denken(&ruf)? {
            Schritt::Text(text) => return Ok(Ergebnis { text, runden: runde, gedeckelt: false }),
            Schritt::Werkzeuge(rufe) => {
                for r in rufe {
                    let e = werkzeug(&r.name, &r.args).unwrap_or_else(|f| json!({ "fehler": f }));
                    ruf = ruf.werkzeug_ergebnis_mit_args(&r.id, &r.name, &r.args, &e);
                }
            }
        }
    }
    Ok(Ergebnis { text: String::new(), runden: deckel, gedeckelt: true })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn ok(v: Value) -> Value {
        json!({ "ok": true, "ergebnis": v })
    }

    #[test]
    fn liste_nennt_nur_kennung_titel_art() {
        crate::ersatz::setzen(|name, _| {
            assert_eq!(name, NAME_LISTE);
            ok(json!({ "denker": [
                { "kennung": "a", "titel": "Eins", "art": "cli", "schluessel": "sollte-nie-ankommen" },
                { "kennung": "b", "titel": "Zwei", "art": "api" },
                { "kennung": "c", "titel": "Drei", "art": "unbekannt" }
            ]}))
        });
        let l = liste().unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0], Denker { kennung: "a".into(), titel: "Eins".into(), art: Art::Cli });
        assert_eq!(l[1].art, Art::Api);
        crate::ersatz::entfernen();
        assert!(matches!(liste(), Err(Fehler::Host(_))));
    }

    #[test]
    fn schleife_gibt_werkzeugfehler_als_ergebnis_zurueck() {
        let gesehen: Rc<RefCell<Vec<Value>>> = Rc::default();
        let g = gesehen.clone();
        crate::ersatz::setzen(move |name, args| {
            assert_eq!(name, NAME_DENKEN);
            g.borrow_mut().push(args.clone());
            let n = g.borrow().len();
            if n == 1 {
                ok(json!({ "werkzeugrufe": [{ "id": "r1", "name": "wa_chat_index", "args": { "x": 1 } }] }))
            } else {
                ok(json!({ "text": "Antwort" }))
            }
        });
        let ruf = Denkruf::neu("d1").system("Du hilfst.").nutzer("Frage").mit_werkzeug(Werkzeug::neu(
            "wa_chat_index",
            "Chats",
            json!({ "type": "object" }),
        ));
        let r = denken_mit(&ruf, |n, a| {
            assert_eq!((n, a["x"].clone()), ("wa_chat_index", json!(1)));
            Err("nicht erreichbar".into())
        })
        .unwrap();
        assert_eq!(r, Ergebnis { text: "Antwort".into(), runden: 2, gedeckelt: false });
        let zweiter = gesehen.borrow()[1].clone();
        let letzter = zweiter["gespraech"].as_array().unwrap().last().unwrap().clone();
        assert_eq!(letzter["rolle"], "werkzeug");
        assert_eq!(letzter["ergebnis"], json!({ "fehler": "nicht erreichbar" }));
        assert_eq!(letzter["args"], json!({ "x": 1 }));
        crate::ersatz::entfernen();
    }

    #[test]
    fn rundendeckel_haelt_den_denker_an() {
        crate::ersatz::setzen(|_, _| ok(json!({ "werkzeugrufe": [{ "id": "r", "name": "w_x", "args": {} }] })));
        let aufrufe = RefCell::new(0);
        let r = denken_mit(&Denkruf::neu("d").nutzer("x").runden(3), |_, _| {
            *aufrufe.borrow_mut() += 1;
            Ok(json!(1))
        })
        .unwrap();
        assert_eq!((r.runden, r.gedeckelt, r.text.as_str(), *aufrufe.borrow()), (3, true, "", 3));
        assert_eq!(Denkruf::neu("d").runden(99).runden_deckel(), RUNDEN_MAX);
        assert_eq!(Denkruf::neu("d").runden(0).runden_deckel(), 1);
        crate::ersatz::entfernen();
    }

    #[test]
    fn abweisung_des_hosts_bricht_ab_und_grenzen_gelten_vor_dem_host() {
        crate::ersatz::setzen(
            |_, _| json!({ "ok": false, "code": "jhmod.denken_nicht_freigegeben", "message": "nein", "next": "Ein Mensch schaltet es ein." }),
        );
        match denken(&Denkruf::neu("d").nutzer("x")) {
            Err(Fehler::Abgewiesen { code, next, .. }) => {
                assert_eq!(code, "jhmod.denken_nicht_freigegeben");
                assert!(next.is_some());
            }
            e => panic!("{e:?}"),
        }
        crate::ersatz::setzen(|_, _| panic!("darf den Host nicht erreichen"));
        assert!(matches!(denken(&Denkruf::neu("d")), Err(Fehler::Ungueltig(_))));
        let gross = "x".repeat(TEXT_MAX_BYTES + 1);
        assert!(matches!(denken(&Denkruf::neu("d").nutzer(&gross)), Err(Fehler::Ungueltig(_))));
        assert!(matches!(denken(&Denkruf::neu("").nutzer("x")), Err(Fehler::Ungueltig(_))));
        crate::ersatz::entfernen();
    }

    #[test]
    fn namen_und_grenzen_wie_im_vertrag() {
        let v: Value = serde_json::from_str(crate::VERTRAG).unwrap();
        let d = &v["denker"];
        assert_eq!(d["werkzeugNamen"]["liste"], NAME_LISTE);
        assert_eq!(d["werkzeugNamen"]["denken"], NAME_DENKEN);
        assert_eq!(d["grenzen"]["denkerMax"], DENKER_MAX);
        assert_eq!(d["grenzen"]["gespraechMax"], GESPRAECH_MAX);
        assert_eq!(d["grenzen"]["textMaxBytes"], TEXT_MAX_BYTES);
        assert_eq!(d["grenzen"]["werkzeugeMax"], WERKZEUGE_MAX);
        assert_eq!(d["grenzen"]["rufeJeSchrittMax"], RUFE_JE_SCHRITT_MAX);
        assert_eq!(d["grenzen"]["rundenMax"], RUNDEN_MAX);
        assert_eq!(d["grenzen"]["rundenVorgabe"], RUNDEN_VORGABE);
        assert_eq!(d["faehigkeit"], "denken");
    }
}
