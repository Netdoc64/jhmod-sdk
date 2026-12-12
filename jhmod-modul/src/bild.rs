//! Bauer fuer die Art `bild` der Ansicht v5 (`docs/ANSICHT.md`): ein eingebettetes Bild,
//! etwa das Kachelbild eines Profils.
//!
//! Die Quelle ist eine `data:`-Adresse mit `image/jpeg`, `image/png` oder `image/webp` in Base64,
//! nie eine Web-Adresse: der Host laedt nichts nach. Sie darf hoechstens `grenzen.ansicht.bildMax`
//! Zeichen lang sein (die ganze Ansicht bleibt unter `ansichtMaxBytes`). `alt` beschreibt das Bild
//! fuer Vorleser und steht, wenn das Bild nicht darstellbar ist.
//!
//! Fassung 5 gibt es nur, wo ein Element dieses Moduls steht: [`fassung`] sagt 5, sobald eines
//! vorkommt, sonst 1. Das Feld `vorschau` von Kaesten und Objekten (Fassung 3) bleibt unberuehrt.

use serde_json::{json, Value};

/// Fassung der Ansicht, die dieses Modul einfuehrt.
pub const FASSUNG: u32 = 5;

/// Die Arten, die erst ab [`FASSUNG`] gelten.
pub const ARTEN: [&str; 1] = ["bild"];

/// Erlaubte Bildarten der Quelle (Teil nach `data:image/`).
pub const BILDARTEN: [&str; 3] = ["jpeg", "png", "webp"];

/// Ob `q` eine erlaubte Bildquelle ist: `data:image/<art>;base64,<Base64>` mit nicht leerer Nutzlast.
pub fn quelle_gueltig(q: &str) -> bool {
    let Some(rest) = q.strip_prefix("data:image/") else { return false };
    let Some((art, daten)) = rest.split_once(";base64,") else { return false };
    BILDARTEN.contains(&art)
        && !daten.is_empty()
        && daten.trim_end_matches('=').chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/')
        && daten.len() - daten.trim_end_matches('=').len() <= 2
}

/// Element `bild`: zeigt das Bild der `data:`-Adresse `quelle`; `alt` beschreibt es.
pub fn bild(id: impl Into<String>, quelle: impl Into<String>, alt: impl Into<String>) -> Value {
    json!({ "art": "bild", "id": id.into(), "quelle": quelle.into(), "alt": alt.into() })
}

/// Element `bild` mit `klickbar: true`: ein Klick auf das Bild meldet [`Bildklick`] mit dem Ort als Anteil
/// des Bildes. Ohne `klickbar` meldet das Bild nichts.
pub fn bild_klickbar(id: impl Into<String>, quelle: impl Into<String>, alt: impl Into<String>) -> Value {
    let mut v = bild(id, quelle, alt);
    v["klickbar"] = Value::Bool(true);
    v
}

/// Ereignis `bildklick` eines klickbaren Bildes: `x` und `y` sind Anteile des Bildes von 0 bis 1,
/// links oben ist 0/0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bildklick<'a> {
    /// `id` des Bildes.
    pub id: &'a str,
    /// Waagrecht, 0 links bis 1 rechts.
    pub x: f64,
    /// Senkrecht, 0 oben bis 1 unten.
    pub y: f64,
}

impl<'a> Bildklick<'a> {
    /// Liest `bildklick` aus dem JSON des Hosts (`Ereignis::Anderes`); `None` bei jeder anderen Art
    /// und bei Anteilen ausserhalb von 0 bis 1.
    pub fn aus_json(v: &'a Value) -> Option<Bildklick<'a>> {
        if v.get("art")?.as_str()? != "bildklick" {
            return None;
        }
        let anteil = |k: &str| v.get(k).and_then(Value::as_f64).filter(|x| (0.0..=1.0).contains(x));
        Some(Bildklick { id: v.get("id")?.as_str()?, x: anteil("x")?, y: anteil("y")? })
    }

    /// Liest `bildklick` aus einem [`crate::Ereignis`].
    pub fn aus(e: &'a crate::Ereignis) -> Option<Bildklick<'a>> {
        match e {
            crate::Ereignis::Anderes(v) => Bildklick::aus_json(v),
            _ => None,
        }
    }
}

/// Quelle aus Base64-Daten eines JPEG (`data:image/jpeg;base64,...`).
pub fn jpeg_quelle(base64: &str) -> String {
    format!("data:image/jpeg;base64,{base64}")
}

/// Kleinste Fassung, die alles Enthaltene kennt: [`FASSUNG`] mit einem Bild, sonst 1.
pub fn fassung(v: &Value) -> u32 {
    fn hat(v: &Value) -> bool {
        match v {
            Value::Object(o) => {
                (o.get("art").and_then(Value::as_str).is_some_and(|a| ARTEN.contains(&a)) && o.contains_key("quelle"))
                    || o.values().any(hat)
            }
            Value::Array(a) => a.iter().any(hat),
            _ => false,
        }
    }
    if hat(v) {
        FASSUNG
    } else {
        1
    }
}
