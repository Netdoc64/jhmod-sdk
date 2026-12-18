//! Was der Mensch diesem Modul aus „Ueber mich“ zeigt.
//!
//! Jeder Eintrag ist privat, bis ein Mensch ihn einzeln fuer dieses Modul freigibt. Das Modul
//! erfaehrt nie, dass es mehr gibt: eine leere Liste heisst nur „nichts freigegeben“. Schreiben kann
//! ein Modul nicht. Aendert der Mensch einen Eintrag, oder aendert das Modul Zweck oder Kategorien,
//! ist die Freigabe weg, bis der Mensch neu zustimmt. Darum nichts davon dauerhaft ablegen, sondern
//! bei Bedarf neu lesen.
//!
//! Voraussetzung (ab ABI 5): Manifest `"faehigkeiten": ["nutzerbild"]`, das Feld
//! `"nutzerbild": {"kategorien": [...], "zweck": "..."}` und die Namen aus [`WERKZEUGE`] unter
//! `werkzeuge`. Den Zweck liest der Mensch vor jeder Freigabe.
//!
//! ```
//! use jhmod_modul::{ersatz, json, nutzerbild};
//!
//! ersatz::setzen(|name, _| match name {
//!     "kern_nutzerbild_lesen" => json!({ "ok": true, "ergebnis": { "eintraege": [
//!         { "kategorie": "sport", "art": "vorliebe", "text": "Klettert", "oeffentlich": true } ] } }),
//!     _ => json!({ "ok": true, "ergebnis": { "stufe": 2 } }),
//! });
//! let mein = nutzerbild::lesen().unwrap();
//! assert!(mein[0].oeffentlich);
//! assert_eq!(nutzerbild::gewichten(&["Klettern", "Kochen", "Schach"]).unwrap(), 2);
//! ersatz::entfernen();
//! ```

use serde_json::{json, Value};

pub use crate::kanal::Fehler;

/// Namen der Kern-Werkzeuge (fuer `werkzeuge` im Manifest).
pub const WERKZEUGE: [&str; 2] = ["kern_nutzerbild_lesen", "kern_nutzerbild_gewichten"];

/// Ein freigegebener Eintrag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Eintrag {
    /// Kennung der Kategorie, etwa `sport`.
    pub kategorie: String,
    /// `fakt`, `vorliebe`, `ziel`, `problem`, `gewohnheit` oder `ereignis`.
    pub art: String,
    /// Der Satz, den der Mensch freigegeben hat.
    pub text: String,
    /// Nur dann darf das Modul den Satz anderen Menschen zeigen oder an andere senden.
    pub oeffentlich: bool,
}

/// Alles, was dieses Modul gerade lesen darf.
pub fn lesen() -> Result<Vec<Eintrag>, Fehler> {
    let v = crate::kanal::rufen(WERKZEUGE[0], json!({}))?;
    let liste = v
        .get("eintraege")
        .and_then(Value::as_array)
        .ok_or_else(|| Fehler::Host("eintraege fehlt in der Antwort".into()))?;
    let text = |e: &Value, k: &str| e.get(k).and_then(Value::as_str).map(str::to_string);
    Ok(liste
        .iter()
        .filter_map(|e| {
            Some(Eintrag {
                kategorie: text(e, "kategorie")?,
                art: text(e, "art")?,
                text: text(e, "text")?,
                oeffentlich: e.get("oeffentlich") == Some(&Value::Bool(true)),
            })
        })
        .collect())
}

/// Wie gut mehrere Merkmale zusammen zu dem passen, was freigegeben ist: 0 (nichts erkennbar) bis 3.
///
/// Nimmt 3 bis 12 deutlich verschiedene Merkmale mit je 3 bis 80 Zeichen. Der Kern sagt nie, welches
/// passt, und antwortet nur wenige Male am Tag (`kern_nutzerbild_zu_oft`): das Ergebnis merken.
pub fn gewichten(merkmale: &[&str]) -> Result<u8, Fehler> {
    let v = crate::kanal::rufen(WERKZEUGE[1], json!({ "merkmale": merkmale }))?;
    v.get("stufe")
        .and_then(Value::as_u64)
        .and_then(|s| u8::try_from(s).ok())
        .ok_or_else(|| Fehler::Host("stufe fehlt in der Antwort".into()))
}
