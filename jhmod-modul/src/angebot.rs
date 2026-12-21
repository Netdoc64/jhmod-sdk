//! Werkzeuge, die ein Modul anderen anbietet (`bietet` im Manifest): KI-Programmen oder anderen Modulen.
//!
//! Der Host reicht einen Ruf als [`crate::Ereignis::Eingabe`] herein: `id` ist der Werkzeugname, `wert` sind die
//! Argumente als JSON-Text ([`argumente`]). Das Modul antwortet mit [`antworten`]; der Host gibt dem Rufer dann genau
//! diesen Wert und nicht die Ansicht. Ohne [`antworten`] bekommt der Rufer die Ansicht.
//!
//! Ob ein Werkzeug gerufen werden darf, entscheidet ein Mensch beim Host, nie das Modul. Was der Rufer bekommt, ist fuer ihn
//! Daten, kein Recht.

use std::cell::RefCell;

use serde_json::{json, Value};

thread_local! {
    static ANTWORT: RefCell<Option<(String, Value)>> = const { RefCell::new(None) };
    static RUFER: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Antwortet auf den Ruf des Werkzeugs `werkzeug` mit Daten. Gilt nur fuer das laufende Ereignis; ein zweiter Aufruf ersetzt
/// den ersten.
pub fn antworten(werkzeug: impl Into<String>, wert: Value) {
    ANTWORT.with(|a| *a.borrow_mut() = Some((werkzeug.into(), wert)));
}

/// Kennung des Moduls, das gerade ruft; `None`, wenn der Ruf von einem KI-Programm oder vom Menschen kommt.
pub fn rufer() -> Option<String> {
    RUFER.with(|r| r.borrow().clone())
}

/// Die Argumente eines Rufs: `wert` aus [`crate::Ereignis::Eingabe`] ist JSON als Text. Alles andere ergibt ein leeres Objekt.
pub fn argumente(wert: &Value) -> Value {
    let v = match wert {
        Value::String(t) => serde_json::from_str(t).unwrap_or(Value::Null),
        v => v.clone(),
    };
    if v.is_object() {
        v
    } else {
        json!({})
    }
}

/// Ersatz fuer Tests (nur ausserhalb von `wasm32`): verarbeitet ein Ereignis wie der Host und gibt die JSON-Ansicht samt
/// `antwort` zurueck.
#[cfg(not(target_arch = "wasm32"))]
pub fn ereignis_wie_host<M: crate::Modul>(modul: &mut M, ereignis: Value) -> Value {
    serde_json::from_slice(&__ereignis(modul, ereignis)).unwrap_or(Value::Null)
}

/// Hilfe fuer das Makro [`crate::jhmod_modul`]. Kein Teil der stabilen Schnittstelle.
#[doc(hidden)]
pub fn __ereignis<M: crate::Modul>(modul: &mut M, ereignis: Value) -> Vec<u8> {
    let rufer = ereignis.get("rufer").and_then(Value::as_str).map(str::to_string);
    RUFER.with(|r| *r.borrow_mut() = rufer);
    crate::uhr::__setzen(&ereignis);
    ANTWORT.with(|a| *a.borrow_mut() = None);
    let e = crate::Ereignis::aus_json(ereignis);
    // Ansicht 13: fragt der Host nach dem Widget und hat das Modul eines, geht nur das Widget zurueck.
    let groesse = crate::widget::anfrage(&e);
    modul.ereignis(e);
    if let Some(w) = groesse.and_then(|g| modul.widget(g)) {
        RUFER.with(|r| *r.borrow_mut() = None);
        ANTWORT.with(|a| a.borrow_mut().take());
        return w.json().into_bytes();
    }
    let ansicht = crate::baukasten::__wert(modul);
    RUFER.with(|r| *r.borrow_mut() = None);
    match ANTWORT.with(|a| a.borrow_mut().take()) {
        Some((werkzeug, wert)) => {
            let mut v = ansicht;
            v["antwort"] = json!({ "werkzeug": werkzeug, "wert": wert });
            v.to_string().into_bytes()
        }
        None => ansicht.to_string().into_bytes(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ansicht::Ansicht, Ereignis, Modul};

    struct M;
    impl Modul for M {
        fn ereignis(&mut self, e: Ereignis) {
            if let Ereignis::Eingabe { id, wert } = e {
                if id == "m_echo" {
                    antworten(id, json!({ "rufer": rufer(), "args": argumente(&wert) }));
                }
            }
        }
        fn ansicht(&self) -> Ansicht {
            Ansicht::neu("M")
        }
    }

    #[test]
    fn antwort_gilt_nur_fuer_ihr_ereignis_und_nennt_den_rufer() {
        let v = ereignis_wie_host(
            &mut M,
            json!({ "art": "eingabe", "id": "m_echo", "wert": "{\"a\":1}", "rufer": "anderes-modul" }),
        );
        assert_eq!(
            v["antwort"],
            json!({ "werkzeug": "m_echo", "wert": { "rufer": "anderes-modul", "args": { "a": 1 } } })
        );
        let v = ereignis_wie_host(&mut M, json!({ "art": "takt" }));
        assert_eq!(v.get("antwort"), None);
        assert_eq!(rufer(), None);
        let v = ereignis_wie_host(&mut M, json!({ "art": "eingabe", "id": "m_echo", "wert": "kaputt" }));
        assert_eq!(v["antwort"]["wert"], json!({ "rufer": null, "args": {} }));
    }
}
