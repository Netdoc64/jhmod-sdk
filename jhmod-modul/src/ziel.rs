//! Wohin die Ansicht geht (`vertrag.json` `zielEreignisse`): das Ereignis `ziel`.
//!
//! Ein Host, der die Ansicht nicht am PC zeigt, sagt es dem Modul gleich nach `start`, und noch einmal, wenn es sich
//! aendert: `{"art":"ziel","geraet":"handy","endeZuEnde":false}`. `endeZuEnde` sagt, ob der Weg vom Host bis zum
//! Geraet Ende-zu-Ende verschluesselt ist, sodass niemand dazwischen (Tunnel, Relais) Inhalte lesen kann.
//!
//! Was das Modul damit tut: Inhalte von Unterhaltungen (Namen, Nachrichten, Fragen von Kunden) zeigt es nur, wenn
//! [`Ziel::inhalte`] ja sagt, und nimmt dort auch keine solchen Inhalte entgegen (kein Antwortfeld). Ohne Ereignis
//! `ziel` ist die Ansicht am PC; dort aendert sich nichts. Ein aelterer Host schickt `ziel` nie.

use serde_json::Value;

/// Das Geraet, auf dem die Ansicht erscheint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Geraet {
    /// Die Fernbedienung (Handy-App).
    Handy,
    /// Ein Geraet, das dieses SDK noch nicht kennt: wie ein Handy ohne sicheren Weg behandeln.
    Anderes,
}

/// Was das Ereignis `ziel` sagt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ziel {
    /// Wohin die Ansicht geht.
    pub geraet: Geraet,
    /// Ist der Weg dorthin Ende-zu-Ende verschluesselt? Fehlt die Angabe, gilt nein.
    pub ende_zu_ende: bool,
}

impl Ziel {
    /// Darf die Ansicht Inhalte von Unterhaltungen zeigen oder annehmen? Nur ueber einen Ende-zu-Ende verschluesselten
    /// Weg.
    pub fn inhalte(&self) -> bool {
        self.ende_zu_ende
    }
}

/// Liest das Ereignis `ziel`; jedes andere Ereignis gibt `None`.
pub fn ziel(e: &crate::Ereignis) -> Option<Ziel> {
    match e {
        crate::Ereignis::Anderes(v) if v.get("art").and_then(Value::as_str) == Some("ziel") => {
            let geraet = match v.get("geraet").and_then(Value::as_str) {
                Some("handy") => Geraet::Handy,
                _ => Geraet::Anderes,
            };
            // Nur ein ausdrueckliches `true` gilt: alles andere heisst, jemand dazwischen kann mitlesen.
            Some(Ziel { geraet, ende_zu_ende: v.get("endeZuEnde") == Some(&Value::Bool(true)) })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ereignis;
    use serde_json::json;

    #[test]
    fn nur_ein_ausdrueckliches_ja_erlaubt_inhalte() {
        let e = |v| ziel(&Ereignis::aus_json(v));
        let inhalte =
            |weg: Value| e(json!({ "art": "ziel", "geraet": "handy", "endeZuEnde": weg })).map(|z| z.inhalte());
        assert_eq!(inhalte(json!(true)), Some(true));
        assert_eq!(inhalte(json!(false)), Some(false));
        assert_eq!(inhalte(json!("ja")), Some(false));
        assert_eq!(e(json!({ "art": "ziel", "geraet": "handy" })).map(|z| z.inhalte()), Some(false));
        assert_eq!(e(json!({ "art": "ziel", "geraet": "uhr" })).map(|z| z.geraet), Some(Geraet::Anderes));
        assert_eq!(e(json!({ "art": "schirm", "ansicht": 10 })), None);
        assert_eq!(ziel(&Ereignis::Start), None);
    }
}
