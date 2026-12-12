//! Bauer fuer die Art `rahmen` der Ansicht v4 (`docs/ANSICHT.md`): eine Seite des
//! Hosts in einer Box mit Bruecke.
//!
//! Das Modul nennt nur den **Handle** der Seite (`<handle>`), den ein Werkzeug
//! des Hosts ausgegeben hat, nie eine Adresse. Der Host loest ihn auf, setzt die
//! Box (ohne eigenen Ursprung, ohne Referrer) und haelt die Bruecke zwischen Seite
//! und Host; was die Seite darf, entscheidet allein der Host. Nachrichten der
//! Seite gehen an den Host, nicht an das Modul: es gibt kein Ereignis dazu.
//!
//! Fassung 4 gibt es nur, wo ein Element dieses Moduls steht: [`fassung`] sagt 4,
//! sobald eines vorkommt, sonst 1. Ein Kasten der Buehne mit `art` `rahmen` ist
//! kein solches Element (er traegt kein Feld `seite`).

use serde_json::{json, Value};

/// Fassung der Ansicht, die dieses Modul einfuehrt.
pub const FASSUNG: u32 = 4;

/// Die Arten, die erst ab [`FASSUNG`] gelten.
pub const ARTEN: [&str; 1] = ["rahmen"];

/// Element `rahmen`: zeigt die Seite zum Handle `seite` in der Box des Hosts.
/// `titel` ist der Name des Rahmens fuer Vorleser; leer heisst: der Handle.
pub fn rahmen(id: impl Into<String>, seite: impl Into<String>, titel: impl Into<String>) -> Value {
    json!({ "art": "rahmen", "id": id.into(), "seite": seite.into(), "titel": titel.into() })
}

/// Kleinste Fassung, die alles Enthaltene kennt: [`FASSUNG`] mit einem Rahmen, sonst 1.
pub fn fassung(v: &Value) -> u32 {
    fn hat(v: &Value) -> bool {
        match v {
            Value::Object(o) => {
                (o.get("art").and_then(Value::as_str).is_some_and(|a| ARTEN.contains(&a)) && o.contains_key("seite"))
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
