//! Die Uhr des Hosts: Zeit in Millisekunden seit 1970 (UTC), die der Host jedem Ereignis mitgibt (`zeitMs`).
//!
//! Ein Modul hat keine eigene Uhr (kein WASI). Gilt nur fuer das laufende Ereignis; ein Host ohne Uhr (aeltere
//! Laeufer, `shell.mjs`) liefert nichts, dann ist [`jetzt_ms`] `None`. Wer Fristen oder Pausen prueft, behandelt
//! `None` als "nicht abgelaufen" und tut nichts, was eine Frist voraussetzt.

use std::cell::Cell;

use serde_json::Value;

thread_local! {
    static ZEIT: Cell<Option<i64>> = const { Cell::new(None) };
}

/// Zeit des laufenden Ereignisses in Millisekunden seit 1970, `None` ohne Uhr des Hosts.
pub fn jetzt_ms() -> Option<i64> {
    ZEIT.with(Cell::get)
}

/// Hilfe fuer [`crate::angebot::__ereignis`]: liest `zeitMs` aus dem Ereignis. Nur eine nicht negative ganze Zahl gilt.
#[doc(hidden)]
pub fn __setzen(ereignis: &Value) {
    let z = ereignis.get("zeitMs").and_then(Value::as_i64).filter(|z| *z >= 0);
    ZEIT.with(|c| c.set(z));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn die_uhr_gilt_nur_mit_gueltigem_zeitms() {
        __setzen(&json!({ "art": "takt", "zeitMs": 1_700_000_000_123_i64 }));
        assert_eq!(jetzt_ms(), Some(1_700_000_000_123));
        __setzen(&json!({ "art": "takt" }));
        assert_eq!(jetzt_ms(), None);
        for kaputt in [json!("5"), json!(-1), json!(1.5), json!(null)] {
            __setzen(&json!({ "zeitMs": kaputt }));
            assert_eq!(jetzt_ms(), None);
        }
    }

    #[test]
    fn das_ereignis_setzt_die_uhr_vor_dem_modul() {
        use crate::{ansicht::Ansicht, Ereignis, Modul};
        use std::cell::RefCell;
        thread_local! { static GESEHEN: RefCell<Vec<Option<i64>>> = const { RefCell::new(Vec::new()) }; }
        struct M;
        impl Modul for M {
            fn ereignis(&mut self, _: Ereignis) {
                GESEHEN.with(|g| g.borrow_mut().push(jetzt_ms()));
            }
            fn ansicht(&self) -> Ansicht {
                Ansicht::neu("M")
            }
        }
        crate::angebot::ereignis_wie_host(&mut M, json!({ "art": "takt", "zeitMs": 42 }));
        crate::angebot::ereignis_wie_host(&mut M, json!({ "art": "takt" }));
        assert_eq!(GESEHEN.with(|g| g.borrow().clone()), vec![Some(42), None]);
    }
}
