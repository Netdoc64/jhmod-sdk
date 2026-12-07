//! Datenstroeme des Hosts (`docs/ABI3.md`, Abschnitt „Datenstroeme“).
//!
//! Ein Host kann einem Modul laufend Werte aus einer Quelle geben, etwa erkannte
//! Hand-Punkte einer Kamera. Das Modul bekommt nie das Geraet, nur die Werte,
//! und nur aus Quellen, die ein Mensch im Freigabe-Eintrag des Moduls
//! freigegeben hat.
//!
//! Ein Wert kommt als [`crate::Ereignis::Anderes`] mit der Art `strom`; mit
//! [`Strom::aus`] liest das Modul ihn. So bricht kein `match` ueber
//! [`crate::Ereignis`] in bestehenden Modulen.
//!
//! Das SDK prueft `daten` nicht: das Schema gehoert der Quelle und ihrer Fassung
//! `v`. Eine unbekannte Quelle oder Fassung verwirft das Modul selbst.
//!
//! ```
//! use jhmod_modul::strom::Strom;
//! use jhmod_modul::{json, Ereignis};
//!
//! let e = Ereignis::aus_json(json!({ "art": "strom", "quelle": "hand", "v": 1, "daten": { "t_ms": 40 } }));
//! let s = Strom::aus(&e).unwrap();
//! assert_eq!((s.quelle.as_str(), s.v), ("hand", 1));
//! assert_eq!(s.daten["t_ms"], json!(40));
//! ```

use serde_json::Value;

/// Art des Ereignisses im JSON des Hosts.
pub const ART: &str = "strom";

/// Ein Wert aus einem Datenstrom des Hosts.
#[derive(Debug, Clone, PartialEq)]
pub struct Strom {
    /// Name der Quelle, z. B. `hand`.
    pub quelle: String,
    /// Fassung des Schemas von `daten`.
    pub v: u32,
    /// Der Wert selbst, ungeprueft.
    pub daten: Value,
}

impl Strom {
    /// Liest einen Stromwert aus einem Ereignis; `None` fuer jedes andere
    /// Ereignis.
    pub fn aus(e: &crate::Ereignis) -> Option<Strom> {
        match e {
            crate::Ereignis::Anderes(v) => Strom::aus_json(v),
            _ => None,
        }
    }

    /// Liest einen Stromwert aus dem JSON des Hosts. `None`, wenn die Art nicht
    /// `strom` ist, `quelle` leer ist oder fehlt, oder `v` keine Zahl ab 1 ist.
    /// Fehlt `daten`, ist es `null`.
    pub fn aus_json(v: &Value) -> Option<Strom> {
        if v.get("art")?.as_str()? != ART {
            return None;
        }
        let quelle = v.get("quelle")?.as_str()?.to_string();
        let fassung = u32::try_from(v.get("v")?.as_u64()?).ok().filter(|n| *n >= 1)?;
        if quelle.is_empty() {
            return None;
        }
        Some(Strom { quelle, v: fassung, daten: v.get("daten").cloned().unwrap_or(Value::Null) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{json, Ereignis, VERTRAG};

    #[test]
    fn liest_einen_wert() {
        let e = Ereignis::aus_json(json!({ "art": "strom", "quelle": "hand", "v": 2, "daten": [1, 2] }));
        assert!(matches!(e, Ereignis::Anderes(_)), "strom bleibt Anderes, damit kein match bricht");
        assert_eq!(Strom::aus(&e), Some(Strom { quelle: "hand".into(), v: 2, daten: json!([1, 2]) }));
    }

    #[test]
    fn ohne_daten_ist_null() {
        let s = Strom::aus_json(&json!({ "art": "strom", "quelle": "q", "v": 1 })).unwrap();
        assert_eq!(s.daten, Value::Null);
    }

    #[test]
    fn verwirft_ungueltiges() {
        for v in [
            json!({ "art": "strom", "v": 1 }),
            json!({ "art": "strom", "quelle": "", "v": 1 }),
            json!({ "art": "strom", "quelle": "q" }),
            json!({ "art": "strom", "quelle": "q", "v": 0 }),
            json!({ "art": "strom", "quelle": "q", "v": -1 }),
            json!({ "art": "strom", "quelle": "q", "v": "1" }),
            json!({ "art": "strom", "quelle": "q", "v": 4294967296u64 }),
            json!({ "art": "anderes", "quelle": "q", "v": 1 }),
        ] {
            assert_eq!(Strom::aus_json(&v), None, "{v}");
        }
        assert_eq!(Strom::aus(&Ereignis::Takt), None);
    }

    #[test]
    fn felder_wie_im_vertrag() {
        let v: Value = serde_json::from_str(VERTRAG).unwrap();
        assert_eq!(v["stromEreignisse"][ART], json!(["art", "quelle", "v", "daten"]));
        assert!(v["ereignisse"].get(ART).is_none(), "strom ist kein Ereignis von Ereignis::aus_json");
    }
}
