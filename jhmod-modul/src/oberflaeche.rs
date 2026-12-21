//! Bauer fuer die Art `oberflaeche` der Ansicht v12 (`docs/ANSICHT.md`, `docs/OBERFLAECHE.md`): eine
//! eigene Web-Oberflaeche des Moduls (HTML, CSS, JS aus dem Ordner `ui/` des Moduls).
//!
//! Das Modul nennt nur `id`, `titel` und `daten`, nie eine Adresse: die Oberflaeche kommt aus seinem
//! eigenen Paket (`werkzeuge/packen.mjs` legt `ui/` als Abschnitt `jhmod.ui` ins `.wasm`). Der Host
//! zeigt sie abgeschottet auf einem eigenen Ursprung und haelt die Bruecke. `daten` reicht er
//! unveraendert an die Oberflaeche weiter; aendert sich nur `daten`, laedt sie nicht neu.
//!
//! `ersatz` sind gewoehnliche Elemente der Ansicht. Der Host zeigt sie, wo die Oberflaeche nicht laufen
//! kann (Handy, ein Host ohne Oberflaechen, gesperrt). Hoechstens eine Oberflaeche je Ansicht.
//!
//! Was die Oberflaeche meldet, kommt als [`Ereignis::Knopf`](crate::Ereignis), `Eingabe` und `Formular`
//! wie aus dem Baukasten, eigene Meldungen als [`Meldung`] (`art` `oberflaeche`, mit `name` und `daten`).

use serde_json::{json, Value};

/// Fassung der Ansicht, die dieses Modul einfuehrt.
pub const FASSUNG: u32 = 12;

/// Die Arten, die erst ab [`FASSUNG`] gelten.
pub const ARTEN: [&str; 1] = ["oberflaeche"];

/// Name des Abschnitts im `.wasm`, in dem die Dateien aus `ui/` stehen.
pub const ABSCHNITT: &str = "jhmod.ui";

/// Element `oberflaeche`: zeigt die eigene Web-Oberflaeche des Moduls. `titel` ist ihr Name fuer Vorleser,
/// `daten` ein beliebiger JSON-Wert fuer die Oberflaeche (die ganze Ansicht bleibt unter `ansichtMaxBytes`),
/// `ersatz` die Elemente fuer Orte ohne Oberflaeche.
pub fn oberflaeche(id: impl Into<String>, titel: impl Into<String>, daten: Value, ersatz: Vec<Value>) -> Value {
    json!({ "art": "oberflaeche", "id": id.into(), "titel": titel.into(), "daten": daten, "ersatz": ersatz })
}

/// Eigene Meldung der Oberflaeche: `name` nach `[a-z][a-z0-9_-]{0,39}`, `daten` beliebig (oder `Null`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meldung<'a> {
    /// Name der Meldung, von der Oberflaeche gewaehlt.
    pub name: &'a str,
    /// Mitgegebene Daten, `Null` ohne.
    pub daten: &'a Value,
}

static NULL: Value = Value::Null;

impl<'a> Meldung<'a> {
    /// Liest `oberflaeche` aus dem JSON des Hosts (`Ereignis::Anderes`); `None` bei jeder anderen Art.
    pub fn aus_json(v: &'a Value) -> Option<Meldung<'a>> {
        if v.get("art")?.as_str()? != "oberflaeche" {
            return None;
        }
        let name = v.get("name")?.as_str()?;
        Some(Meldung { name, daten: v.get("daten").unwrap_or(&NULL) })
    }

    /// Liest `oberflaeche` aus einem [`crate::Ereignis`].
    pub fn aus(e: &'a crate::Ereignis) -> Option<Meldung<'a>> {
        match e {
            crate::Ereignis::Anderes(v) => Meldung::aus_json(v),
            _ => None,
        }
    }
}

/// Kleinste Fassung, die alles Enthaltene kennt: [`FASSUNG`] mit einer Oberflaeche, sonst 1.
pub fn fassung(v: &Value) -> u32 {
    fn hat(v: &Value) -> bool {
        match v {
            Value::Object(o) => {
                (o.get("art").and_then(Value::as_str).is_some_and(|a| ARTEN.contains(&a)) && o.contains_key("ersatz"))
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
