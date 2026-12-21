//! Rechtsklick-Menue des Moduls (Manifest-Feld `menue`, Grenzen in `menue.json`).
//!
//! Der Host zeigt die Eintraege an Leiste, Desktop, Kachel und am Handy (langes Druecken). Ein Klick kommt als
//! Ereignis `{"art":"menue","eintrag":"<id>"}` an, bei einem Menue an einem Element der Ansicht mit `element`.
//!
//! ```
//! use jhmod_modul::{menue, Ereignis};
//! let e = Ereignis::aus_json(jhmod_modul::json!({ "art": "menue", "eintrag": "neu" }));
//! assert_eq!(menue::wahl(&e).map(|w| w.eintrag), Some("neu".to_string()));
//! ```

use crate::Ereignis;

/// Grenzen und Format der Eintraege, dieselbe Datei wie fuer den Host.
pub const GRENZEN: &str = include_str!("../menue.json");

/// Ein gewaehlter Eintrag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wahl {
    /// `id` des Eintrags.
    pub eintrag: String,
    /// Kennung des Elements der Ansicht, an dessen Menue geklickt wurde; `None` beim Modul-Menue.
    pub element: Option<String>,
}

/// Ist das Ereignis ein Klick auf einen Menue-Eintrag? Sonst `None`.
pub fn wahl(e: &Ereignis) -> Option<Wahl> {
    let Ereignis::Anderes(v) = e else { return None };
    if v.get("art").and_then(|a| a.as_str()) != Some("menue") {
        return None;
    }
    let eintrag = v.get("eintrag")?.as_str()?.to_string();
    let element = v.get("element").and_then(|x| x.as_str()).map(str::to_string);
    Some(Wahl { eintrag, element })
}
