//! {{beschreibung}}
//!
//! Gebaut mit dem JHMOD-SDK (`jhmod-modul`, ABI 4):
//!
//!   cargo test
//!   cargo build --release --target wasm32-unknown-unknown

use jhmod_modul::ansicht::{hinweis, knopf, text, Ansicht, Ton};
use jhmod_modul::{jhmod_modul, json, werkzeug, Antwort, Ereignis, Modul};

/// Zustand des Moduls. Er bleibt ueber alle Ereignisse einer Sitzung erhalten.
#[derive(Debug, Default)]
pub struct MeinModul {
    klicks: u32,
    meldung: Option<(Ton, String)>,
}

impl Modul for MeinModul {
    fn ereignis(&mut self, e: Ereignis) {
        match e {
            Ereignis::Knopf { id } if id == "klick" => self.klicks += 1,
            Ereignis::Knopf { id } if id == "laden" => {
                // Werkzeugname und Argumente legt der Host fest; ein Modul darf
                // nur rufen, was ihm freigegeben ist.
                self.meldung = Some(match werkzeug("beispiel_stand", &json!({})) {
                    Antwort::Ok(v) => (Ton::Ok, v.to_string()),
                    Antwort::Abgewiesen { message, next, .. } => {
                        (Ton::Warnung, next.map_or(message.clone(), |n| format!("{message} — {n}")))
                    }
                    Antwort::Fehler(f) => (Ton::Fehler, f),
                });
            }
            _ => {}
        }
    }

    fn ansicht(&self) -> Ansicht {
        let mut a = Ansicht::neu("{{project-name}}");
        a.leiste.push(knopf("klick", "Klick").haupt().wert());
        a.leiste.push(knopf("laden", "Laden").wert());
        if let Some((ton, t)) = &self.meldung {
            a.inhalt.push(hinweis(t.clone(), *ton, None));
        }
        a.inhalt.push(text(format!("{} Klicks", self.klicks), Ton::Normal));
        a
    }
}

jhmod_modul!(MeinModul, MeinModul::default());

#[cfg(test)]
mod tests {
    use super::*;
    use jhmod_modul::ersatz;

    #[test]
    fn klick_zaehlt() {
        let mut m = MeinModul::default();
        m.ereignis(Ereignis::Start);
        m.ereignis(Ereignis::Knopf { id: "klick".into() });
        assert!(m.ansicht().json().contains("1 Klicks"));
    }

    #[test]
    fn abweisung_wird_gezeigt() {
        ersatz::setzen(|_, _| json!({ "ok": false, "code": "gesperrt", "message": "Gesperrt", "next": "Freigabe anfragen" }));
        let mut m = MeinModul::default();
        m.ereignis(Ereignis::Knopf { id: "laden".into() });
        assert!(m.ansicht().json().contains("Gesperrt — Freigabe anfragen"));
    }
}
