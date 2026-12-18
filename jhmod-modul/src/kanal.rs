//! Sicherer Kanal: Ende-zu-Ende-Nachrichten zu einem anderen Rechner.
//!
//! Der Host macht die Kryptografie (X-Wing/ML-KEM-768 + X25519 im Handshake,
//! KEM-Ratchet, ChaCha20-Poly1305, Ed25519) und haelt alle Schluessel. Das Modul sieht
//! nur Klartext, Kanal-Kennungen und Sicherheitsnummern. Transport ueber ein Relais, das
//! ein Mensch eintraegt; ohne Relais antworten [`oeffnen`], [`senden`] und [`empfangen`]
//! mit `kern_kanal_relais_fehlt`.
//!
//! Voraussetzung: Manifest `"faehigkeiten": ["kanal"]` und die Namen `kern_kanal_*`
//! in `werkzeuge`; die Freigabe des Menschen nennt sie ebenfalls. Laeuft schon unter ABI 4
//! (der Browser reicht `kern_*` an den Kern weiter).
//!
//! ```
//! use jhmod_modul::{json, kanal, ersatz};
//!
//! ersatz::setzen(|name, args| match name {
//!     "kern_kanal_senden" => json!({ "ok": true, "ergebnis": { "nr": 1 } }),
//!     _ => json!({ "ok": false, "code": "unknown_tool", "message": name }),
//! });
//! assert_eq!(kanal::senden("k1", "Salam").unwrap(), 1);
//! ersatz::entfernen();
//! ```
//!
//! Ablauf eines Chats: A ruft [`einladung`] und gibt den Text an B (QR, Nachricht).
//! B ruft [`oeffnen`] damit, beide vergleichen die [`Geoeffnet::sicherheitsnummer`]
//! und merken das mit [`pruefen`]. Neue Nachrichten holt [`empfangen`], am besten nach
//! einem `strom`-Ereignis der Quelle `kanal` (ab ABI 5) oder im Takt.

use serde_json::{json, Value};

use crate::Antwort;

/// Namen der Kern-Werkzeuge (fuer `werkzeuge` im Manifest).
pub const WERKZEUGE: [&str; 8] = [
    "kern_kanal_ich",
    "kern_kanal_einladung",
    "kern_kanal_oeffnen",
    "kern_kanal_senden",
    "kern_kanal_empfangen",
    "kern_kanal_liste",
    "kern_kanal_pruefen",
    "kern_kanal_schliessen",
];

/// Fehler eines Kanal-Rufs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fehler {
    /// Abgewiesen, z. B. `kern_kanal_relais_fehlt`, `kern_kanal_einladung_ungueltig`,
    /// `kern_kanal_unbekannt`, `kern_kanal_relais`, `kern_kanal_zu_gross`, `kern_kanal_voll`.
    Abgewiesen {
        /// Maschinenlesbarer Grund.
        code: String,
        /// Satz fuer Menschen.
        message: String,
        /// Was stattdessen zu tun ist, falls bekannt.
        next: Option<String>,
    },
    /// Kein Ergebnis (Host-Fehler, Grenze, unerwartete Antwort).
    Host(String),
}

impl std::fmt::Display for Fehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fehler::Abgewiesen { code, message, .. } => write!(f, "{code}: {message}"),
            Fehler::Host(t) => write!(f, "{t}"),
        }
    }
}

impl std::error::Error for Fehler {}

pub(crate) fn rufen(name: &str, args: Value) -> Result<Value, Fehler> {
    match crate::werkzeug(name, &args) {
        Antwort::Ok(v) => Ok(v),
        Antwort::Abgewiesen { code, message, next } => Err(Fehler::Abgewiesen { code, message, next }),
        Antwort::Fehler(t) => Err(Fehler::Host(t)),
    }
}

fn text(v: &Value, k: &str) -> Result<String, Fehler> {
    v.get(k)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| Fehler::Host(format!("{k} fehlt in der Antwort")))
}

/// Ein geoeffneter Kanal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Geoeffnet {
    /// Kennung des Kanals.
    pub kanal: String,
    /// 12 Gruppen zu 5 Ziffern; beide Seiten muessen dieselbe sehen.
    pub sicherheitsnummer: String,
}

/// Eine empfangene Nachricht.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nachricht {
    /// Kanal, ueber den sie kam.
    pub kanal: String,
    /// Laufende Nummer im Postfach.
    pub nr: u64,
    /// Klartext.
    pub text: String,
}

/// Ergebnis von [`empfangen`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Eingang {
    /// Neue Nachrichten.
    pub nachrichten: Vec<Nachricht>,
    /// Kanaele, die eine Gegenstelle seit dem letzten Abholen geoeffnet hat.
    pub neu: Vec<Geoeffnet>,
}

/// Ein Eintrag aus [`liste`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Eintrag {
    /// Kennung des Kanals.
    pub kanal: String,
    /// Anzeigename.
    pub name: String,
    /// Sicherheitsnummer.
    pub sicherheitsnummer: String,
    /// Hat der Mensch die Nummer verglichen?
    pub geprueft: bool,
}

fn geoeffnet(v: &Value) -> Result<Geoeffnet, Fehler> {
    Ok(Geoeffnet { kanal: text(v, "kanal")?, sicherheitsnummer: text(v, "sicherheitsnummer")? })
}

fn liste_von<T>(v: &Value, k: &str, f: impl Fn(&Value) -> Result<T, Fehler>) -> Result<Vec<T>, Fehler> {
    v.get(k).and_then(Value::as_array).map(|a| a.iter().map(&f).collect()).unwrap_or_else(|| Ok(Vec::new()))
}

/// Eigene Kennung dieses Moduls (oeffentlicher Schluessel, base64url).
pub fn ich() -> Result<String, Fehler> {
    text(&rufen("kern_kanal_ich", json!({}))?, "kennung")
}

/// Neue signierte Einladung (ein Text, den die Gegenstelle an [`oeffnen`] gibt).
pub fn einladung() -> Result<String, Fehler> {
    text(&rufen("kern_kanal_einladung", json!({}))?, "einladung")
}

/// Kanal zu einer Einladung oeffnen. `name` ist nur fuer die Anzeige.
pub fn oeffnen(einladung: &str, name: Option<&str>) -> Result<Geoeffnet, Fehler> {
    let mut a = json!({ "einladung": einladung });
    if let Some(n) = name {
        a["name"] = json!(n);
    }
    geoeffnet(&rufen("kern_kanal_oeffnen", a)?)
}

/// Text senden; liefert die laufende Nummer im Kanal.
pub fn senden(kanal: &str, text: &str) -> Result<u64, Fehler> {
    rufen("kern_kanal_senden", json!({ "kanal": kanal, "text": text }))?
        .get("nr")
        .and_then(Value::as_u64)
        .ok_or_else(|| Fehler::Host("nr fehlt in der Antwort".into()))
}

/// Neue Nachrichten und neu geoeffnete Kanaele abholen.
pub fn empfangen() -> Result<Eingang, Fehler> {
    let v = rufen("kern_kanal_empfangen", json!({}))?;
    Ok(Eingang {
        nachrichten: liste_von(&v, "nachrichten", |n| {
            Ok(Nachricht {
                kanal: text(n, "kanal")?,
                nr: n.get("nr").and_then(Value::as_u64).unwrap_or(0),
                text: text(n, "text")?,
            })
        })?,
        neu: liste_von(&v, "neu", geoeffnet)?,
    })
}

/// Offene Kanaele.
pub fn liste() -> Result<Vec<Eintrag>, Fehler> {
    liste_von(&rufen("kern_kanal_liste", json!({}))?, "kanaele", |k| {
        Ok(Eintrag {
            kanal: text(k, "kanal")?,
            name: text(k, "name")?,
            sicherheitsnummer: text(k, "sicherheitsnummer")?,
            geprueft: k.get("geprueft").and_then(Value::as_bool).unwrap_or(false),
        })
    })
}

/// Merkt, ob der Mensch die Sicherheitsnummer verglichen hat.
pub fn pruefen(kanal: &str, geprueft: bool) -> Result<(), Fehler> {
    rufen("kern_kanal_pruefen", json!({ "kanal": kanal, "geprueft": geprueft })).map(|_| ())
}

/// Kanal schliessen; der Kern loescht seine Schluessel.
pub fn schliessen(kanal: &str) -> Result<(), Fehler> {
    rufen("kern_kanal_schliessen", json!({ "kanal": kanal })).map(|_| ())
}
