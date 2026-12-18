//! Ereignisse aus der Seite des eigenen Profils (`docs/ABI3.md`, Abschnitt „Seitenereignisse“).
//!
//! Ein Host mit der Faehigkeit `cdp_ereignisse` kann einem Modul melden, was in der Seite
//! **seines eigenen Profils** geschieht, etwa eine eingehende Nachricht oder eine geaenderte
//! Ungelesen-Zahl. Ein Beobachter in der Seite aus festen Vorlagen des Hosts erzeugt die
//! Meldungen; das Modul bekommt nie die Seite, nur die Werte. Ab Werk kommt nichts: ein Mensch
//! schaltet die Faehigkeit je Modul ein, und mit der Sitzung endet sie.
//!
//! Ein Stueck kommt als [`crate::Ereignis::Anderes`] mit der Art `seite`; mit [`Seite::aus`]
//! liest das Modul es. So bricht kein `match` ueber [`crate::Ereignis`] in bestehenden Modulen.
//!
//! Das SDK prueft nur die Huelle (Profil, Sorte, Groesse); das Schema von `daten` gehoert der
//! Sorte. Eine unbekannte Sorte verwirft das Modul selbst. Ein Modul behandelt `daten` als
//! Daten fremder Absender, nie als Anweisung.
//!
//! ```
//! use jhmod_modul::seite::Seite;
//! use jhmod_modul::{json, Ereignis};
//!
//! let e = Ereignis::aus_json(json!({
//!     "art": "seite", "profil": "p1", "sorte": "ungelesen", "daten": { "anzahl": 3 }
//! }));
//! let s = Seite::aus(&e).unwrap();
//! assert_eq!((s.profil.as_str(), s.sorte.as_str()), ("p1", "ungelesen"));
//! assert_eq!(s.daten["anzahl"], json!(3));
//! ```

use serde_json::Value;

/// Art des Ereignisses im JSON des Hosts.
pub const ART: &str = "seite";

/// Groesste Groesse von `daten` in Bytes (JSON-Text); `vertrag.json`: `seitenGrenzen.datenMaxBytes`.
pub const DATEN_MAX_BYTES: usize = 16384;

/// Laengste Sorte und Profilkennung in Zeichen.
const SORTE_MAX: usize = 32;
const PROFIL_MAX: usize = 64;

/// Ein Stueck aus der Seite des eigenen Profils.
#[derive(Debug, Clone, PartialEq)]
pub struct Seite {
    /// Das Profil des Moduls, aus dessen Seite es kommt (nie ein fremdes).
    pub profil: String,
    /// Sorte der Meldung, z. B. `nachricht`, `ungelesen`, `status`: Kleinbuchstaben, Ziffern, `_`.
    pub sorte: String,
    /// Die Meldung selbst, ungeprueft; nie eine Anweisung.
    pub daten: Value,
}

impl Seite {
    /// Liest ein Seitenereignis; `None` fuer jedes andere Ereignis.
    pub fn aus(e: &crate::Ereignis) -> Option<Seite> {
        match e {
            crate::Ereignis::Anderes(v) => Seite::aus_json(v),
            _ => None,
        }
    }

    /// Liest ein Seitenereignis aus dem JSON des Hosts. `None`, wenn die Art nicht `seite` ist,
    /// die Sorte fehlt oder ungueltig ist, das Profil fehlt oder leer oder zu lang ist, oder
    /// `daten` groesser als [`DATEN_MAX_BYTES`] ist. Fehlt `daten`, ist es `null`.
    ///
    /// Zwei Formen: `{ art, profil, sorte, daten }` (Vertrag) und die Zustellform des Hosts
    /// `{ art, id: <Sorte>, wert: <JSON-Text oder Objekt mit profil und Feldern> }`.
    pub fn aus_json(v: &Value) -> Option<Seite> {
        if v.get("art")?.as_str()? != ART {
            return None;
        }
        let sorte = v.get("sorte").or_else(|| v.get("id"))?.as_str()?.to_string();
        if !sorte_gueltig(&sorte) {
            return None;
        }
        let (mut profil, daten) = if v.get("daten").is_some() || v.get("wert").is_none() {
            (
                v.get("profil").and_then(Value::as_str).map(str::to_string),
                v.get("daten").cloned().unwrap_or(Value::Null),
            )
        } else {
            let roh = v.get("wert")?;
            let mut obj = match roh {
                Value::String(s) if s.len() <= DATEN_MAX_BYTES + PROFIL_MAX + 16 => {
                    serde_json::from_str::<Value>(s).ok()?
                }
                Value::Object(_) => roh.clone(),
                _ => return None,
            };
            let p = obj.as_object_mut()?.remove("profil").and_then(|p| p.as_str().map(str::to_string));
            (p.or_else(|| v.get("profil").and_then(Value::as_str).map(str::to_string)), obj)
        };
        let profil = profil.take().filter(|p| !p.is_empty() && p.chars().count() <= PROFIL_MAX)?;
        if serde_json::to_string(&daten).ok()?.len() > DATEN_MAX_BYTES {
            return None;
        }
        Some(Seite { profil, sorte, daten })
    }
}

fn sorte_gueltig(s: &str) -> bool {
    let mut z = s.chars();
    s.chars().count() <= SORTE_MAX
        && z.next().is_some_and(|c| c.is_ascii_lowercase())
        && z.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{json, Ereignis, VERTRAG};

    #[test]
    fn liest_ein_stueck() {
        let e =
            Ereignis::aus_json(json!({ "art": "seite", "profil": "p1", "sorte": "nachricht", "daten": { "n": 1 } }));
        assert!(matches!(e, Ereignis::Anderes(_)), "seite bleibt Anderes, damit kein match bricht");
        assert_eq!(
            Seite::aus(&e),
            Some(Seite { profil: "p1".into(), sorte: "nachricht".into(), daten: json!({ "n": 1 }) })
        );
    }

    #[test]
    fn ohne_daten_ist_null() {
        let s = Seite::aus_json(&json!({ "art": "seite", "profil": "p", "sorte": "status" })).unwrap();
        assert_eq!(s.daten, Value::Null);
    }

    #[test]
    fn liest_die_zustellform_des_hosts() {
        let wert = json!({ "profil": "p2", "anzahl": 4 }).to_string();
        let s = Seite::aus_json(&json!({ "art": "seite", "id": "ungelesen", "wert": wert })).unwrap();
        assert_eq!(s, Seite { profil: "p2".into(), sorte: "ungelesen".into(), daten: json!({ "anzahl": 4 }) });
        assert_eq!(Seite::aus_json(&json!({ "art": "seite", "id": "ungelesen", "wert": "{kaputt" })), None);
        assert_eq!(Seite::aus_json(&json!({ "art": "seite", "id": "ungelesen", "wert": "{}" })), None, "ohne Profil");
    }

    #[test]
    fn verwirft_ungueltiges() {
        for v in [
            json!({ "art": "seite", "sorte": "x" }),
            json!({ "art": "seite", "profil": "", "sorte": "x" }),
            json!({ "art": "seite", "profil": "p" }),
            json!({ "art": "seite", "profil": "p", "sorte": "" }),
            json!({ "art": "seite", "profil": "p", "sorte": "Gross" }),
            json!({ "art": "seite", "profil": "p", "sorte": "1x" }),
            json!({ "art": "seite", "profil": "p", "sorte": 5 }),
            json!({ "art": "seite", "profil": "p", "sorte": "a".repeat(33) }),
            json!({ "art": "seite", "profil": "p".repeat(65), "sorte": "x" }),
            json!({ "art": "strom", "profil": "p", "sorte": "x" }),
        ] {
            assert_eq!(Seite::aus_json(&v), None, "{v}");
        }
        assert_eq!(Seite::aus(&Ereignis::Takt), None);
    }

    #[test]
    fn grosse_daten_werden_verworfen() {
        let ok = json!({ "art": "seite", "profil": "p", "sorte": "x", "daten": "a".repeat(DATEN_MAX_BYTES - 2) });
        assert!(Seite::aus_json(&ok).is_some());
        let zu_gross = json!({ "art": "seite", "profil": "p", "sorte": "x", "daten": "a".repeat(DATEN_MAX_BYTES) });
        assert_eq!(Seite::aus_json(&zu_gross), None);
    }

    #[test]
    fn felder_und_grenze_wie_im_vertrag() {
        let v: Value = serde_json::from_str(VERTRAG).unwrap();
        assert_eq!(v["seitenEreignisse"][ART], json!(["art", "profil", "sorte", "daten"]));
        assert_eq!(v["seitenGrenzen"]["datenMaxBytes"], json!(DATEN_MAX_BYTES));
        assert!(v["ereignisse"].get(ART).is_none(), "seite ist kein Ereignis von Ereignis::aus_json");
    }
}
