//! Die Uhr des Hosts: Zeit in Millisekunden seit 1970 (UTC), die der Host jedem Ereignis mitgibt (`zeitMs`),
//! und der Versatz der Ortszeit dieses Rechners (`versatzMin`, Minuten, Sommerzeit eingerechnet).
//!
//! Ein Modul hat keine eigene Uhr (kein WASI). Gilt nur fuer das laufende Ereignis; ein Host ohne Uhr (aeltere
//! Laeufer, `shell.mjs`) liefert nichts, dann ist [`jetzt_ms`] `None`. Wer Fristen oder Pausen prueft, behandelt
//! `None` als "nicht abgelaufen" und tut nichts, was eine Frist voraussetzt.
//!
//! Ortszeit: [`ort_ms`] und [`ort`] rechnen mit dem Versatz, den der Host fuer JETZT nennt. Keine Zeitzone im Modul
//! nachbauen: der Rechner des Menschen kennt seine Zone, Jihad gibt sie zentral weiter. Ein Host ohne Versatz
//! (aeltere Fassung) liefert `None`; dann gilt UTC und [`versatz_bekannt`] ist `false`.

use std::cell::Cell;

use serde_json::Value;

/// Groesster Versatz, den das SDK annimmt (UTC+14 / UTC-12 und etwas Luft).
const VERSATZ_HOECHST_MIN: i64 = 16 * 60;

thread_local! {
    static ZEIT: Cell<Option<i64>> = const { Cell::new(None) };
    static VERSATZ: Cell<Option<i64>> = const { Cell::new(None) };
}

/// Zeit des laufenden Ereignisses in Millisekunden seit 1970, `None` ohne Uhr des Hosts.
pub fn jetzt_ms() -> Option<i64> {
    ZEIT.with(Cell::get)
}

/// Ortszeit minus UTC in Minuten fuer den Zeitpunkt des Ereignisses; `None`, wenn der Host keinen nennt.
pub fn versatz_min() -> Option<i64> {
    VERSATZ.with(Cell::get)
}

/// Ob der Host einen Versatz genannt hat. Ohne ihn rechnen [`ort_ms`] und [`ort`] in UTC.
pub fn versatz_bekannt() -> bool {
    versatz_min().is_some()
}

/// Ortszeit des Ereignisses als "Millisekunden seit 1970, als waere Ortszeit UTC". `None` ohne Uhr.
pub fn ort_ms() -> Option<i64> {
    jetzt_ms().map(|z| z + versatz_min().unwrap_or(0) * 60_000)
}

/// Ein Zeitpunkt in Ortszeit, zerlegt. `wochentag` 0 = Montag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ortszeit {
    /// Jahr, etwa 2026.
    pub jahr: i64,
    /// Monat 1 bis 12.
    pub monat: u32,
    /// Tag im Monat 1 bis 31.
    pub tag: u32,
    /// Stunde 0 bis 23.
    pub stunde: u32,
    /// Minute 0 bis 59.
    pub minute: u32,
    /// Wochentag, 0 = Montag bis 6 = Sonntag.
    pub wochentag: u32,
    /// Tage seit 1970 in Ortszeit: wechselt um Mitternacht vor Ort.
    pub tagnummer: i64,
}

/// Die Ortszeit des laufenden Ereignisses, `None` ohne Uhr.
pub fn ort() -> Option<Ortszeit> {
    ort_ms().map(zerlegen)
}

/// Zerlegt "Millisekunden seit 1970" (bereits in Ortszeit verschoben, siehe [`ort_ms`]).
pub fn zerlegen(ms: i64) -> Ortszeit {
    let tagnummer = ms.div_euclid(86_400_000);
    let im_tag = ms.rem_euclid(86_400_000) / 60_000;
    // Tage → Datum (Howard Hinnant, civil_from_days).
    let z = tagnummer + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let tag = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let monat = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let jahr = yoe + era * 400 + i64::from(monat <= 2);
    Ortszeit {
        jahr,
        monat,
        tag,
        stunde: (im_tag / 60) as u32,
        minute: (im_tag % 60) as u32,
        wochentag: (tagnummer + 3).rem_euclid(7) as u32,
        tagnummer,
    }
}

/// Hilfe fuer [`crate::angebot::__ereignis`]: liest `zeitMs` und `versatzMin` aus dem Ereignis. Nur ganze Zahlen
/// gelten; die Zeit nicht negativ, der Versatz innerhalb von 16 Stunden.
#[doc(hidden)]
pub fn __setzen(ereignis: &Value) {
    let z = ereignis.get("zeitMs").and_then(Value::as_i64).filter(|z| *z >= 0);
    let v =
        ereignis.get("versatzMin").and_then(Value::as_i64).filter(|v| v.abs() <= VERSATZ_HOECHST_MIN && z.is_some());
    ZEIT.with(|c| c.set(z));
    VERSATZ.with(|c| c.set(v));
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
    fn der_versatz_gibt_die_ortszeit() {
        // 18.12.2026 11:00 UTC, Berlin im Winter +60.
        __setzen(&json!({ "zeitMs": 1_797_591_600_000_i64, "versatzMin": 60 }));
        assert!(versatz_bekannt());
        let o = ort().unwrap();
        assert_eq!((o.jahr, o.monat, o.tag, o.stunde, o.minute), (2026, 12, 18, 12, 0));
        assert_eq!(o.wochentag, 4, "Freitag");
        // Ohne Versatz: UTC, und das Modul sieht es.
        __setzen(&json!({ "zeitMs": 1_797_591_600_000_i64 }));
        assert!(!versatz_bekannt());
        assert_eq!(ort().unwrap().stunde, 11);
        // Unsinn zaehlt nicht, ein Versatz ohne Zeit auch nicht.
        for kaputt in [json!(17 * 60), json!("60"), json!(1.5)] {
            __setzen(&json!({ "zeitMs": 0, "versatzMin": kaputt }));
            assert_eq!(versatz_min(), None);
        }
        __setzen(&json!({ "versatzMin": 60 }));
        assert_eq!((versatz_min(), ort()), (None, None));
    }

    #[test]
    fn zerlegen_kennt_schaltjahre_und_negative_versaetze() {
        let o = zerlegen(951_782_400_000); // 29.02.2000 00:00
        assert_eq!((o.jahr, o.monat, o.tag, o.wochentag), (2000, 2, 29, 1));
        let o = zerlegen(-60_000); // 31.12.1969 23:59
        assert_eq!((o.jahr, o.monat, o.tag, o.stunde, o.minute, o.tagnummer), (1969, 12, 31, 23, 59, -1));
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
