//! Beispielmodul fuer ABI 5.
//!
//! Zeigt die Teile, die fast jedes Modul braucht: Zustand ueber viele
//! Ereignisse, eine Liste mit Suche, ein Formular im Dialog, einen gefaehrlichen
//! Knopf mit Nachfrage und einen Werkzeugruf, dessen Abweisung samt Ausweg
//! angezeigt wird.
//!
//! Dazu eine eigene Web-Oberflaeche (Ordner `ui/`, Ansicht 12): meldet der Host mit `schirm` mindestens
//! [`oberflaeche::FASSUNG`], zeigt das Modul die Liste dort; die Baukasten-Liste bleibt als Ersatz fuer Orte
//! ohne Oberflaeche (Handy). Die Oberflaeche schickt dieselben Knopf-Ereignisse und die eigene Meldung `umbenennen`.
//!
//! Das Werkzeug `beispiel_stand` ist ein Platzhalter: welche Werkzeuge es gibt
//! und welche ein Modul rufen darf, legt der Host fest.

use jhmod_modul::ansicht::{
    dialog, feld, formular, gruppe, hinweis, knopf, marke, schalter, suche, text, Ansicht, Feldtyp, Kachel, Ton,
};
use jhmod_modul::oberflaeche::{self, oberflaeche, Meldung};
use jhmod_modul::werkbank::schirm;
use jhmod_modul::{jhmod_modul, json, werkzeug, Antwort, Ereignis, Modul, Value};

/// Ein Eintrag der Liste.
#[derive(Debug, Clone, PartialEq)]
pub struct Eintrag {
    /// Laufende Nummer, Teil der Knopf-IDs.
    pub nr: u32,
    /// Name.
    pub name: String,
    /// Wie oft gezaehlt.
    pub stand: i64,
}

/// Zustand des Moduls.
#[derive(Debug, Default)]
pub struct Zaehler {
    eintraege: Vec<Eintrag>,
    naechste: u32,
    suche: String,
    nur_positive: bool,
    zu: bool,
    meldung: Option<(Ton, String)>,
    formular_offen: bool,
    formular_fehler: Option<String>,
    takte: u64,
    /// Hoechste Fassung, die der Host zeichnet (Ereignis `schirm`).
    schirm: u32,
}

impl Zaehler {
    /// Startzustand mit einem Eintrag.
    pub fn neu() -> Zaehler {
        let mut z = Zaehler::default();
        z.anlegen("Erster");
        z
    }

    fn anlegen(&mut self, name: &str) {
        self.naechste += 1;
        self.eintraege.push(Eintrag { nr: self.naechste, name: name.to_string(), stand: 0 });
    }

    fn eintrag(&mut self, nr: &str) -> Option<&mut Eintrag> {
        let nr: u32 = nr.parse().ok()?;
        self.eintraege.iter_mut().find(|e| e.nr == nr)
    }

    /// Ruft ein Werkzeug des Hosts und zeigt Ergebnis oder Abweisung.
    fn laden(&mut self) {
        self.meldung = Some(match werkzeug("beispiel_stand", &json!({})) {
            Antwort::Ok(v) => (Ton::Ok, format!("Host meldet: {v}")),
            Antwort::Abgewiesen { code, message, next } => {
                let mut t = if message.is_empty() { code } else { message };
                if let Some(n) = next {
                    t = format!("{t} — {n}");
                }
                (Ton::Warnung, t)
            }
            Antwort::Fehler(f) => (Ton::Fehler, f),
        });
    }

    /// Eigene Meldung der Oberflaeche: `umbenennen` mit `{ "nr": 1, "name": "Neu" }`.
    fn melden(&mut self, name: &str, daten: &Value) {
        if name != "umbenennen" {
            return;
        }
        let neu = daten.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_string();
        let nr = daten.get("nr").and_then(Value::as_u64).unwrap_or(0).to_string();
        match self.eintrag(&nr) {
            Some(e) if !neu.is_empty() => {
                e.name = neu.chars().take(80).collect();
                self.meldung = Some((Ton::Ok, "Umbenannt".into()));
            }
            _ => self.meldung = Some((Ton::Warnung, "Umbenennen ging nicht: Name leer oder Eintrag weg".into())),
        }
    }

    /// Die Eintraege, die Suche und Filter zeigen.
    pub fn sichtbar(&self) -> Vec<&Eintrag> {
        let s = self.suche.to_lowercase();
        self.eintraege
            .iter()
            .filter(|e| s.is_empty() || e.name.to_lowercase().contains(&s))
            .filter(|e| !self.nur_positive || e.stand > 0)
            .collect()
    }
}

impl Modul for Zaehler {
    fn ereignis(&mut self, e: Ereignis) {
        match e {
            Ereignis::Start => self.meldung = None,
            Ereignis::Takt => self.takte += 1,
            Ereignis::Zeitplan | Ereignis::Halt => {}
            Ereignis::Eingabe { id, wert } => match id.as_str() {
                "suche" => self.suche = wert.as_str().unwrap_or_default().to_string(),
                "nur-positive" => self.nur_positive = wert.as_bool().unwrap_or(false),
                _ => {}
            },
            Ereignis::Knopf { id } => {
                let (was, nr) = id.split_once(':').unwrap_or((id.as_str(), ""));
                match was {
                    "liste" => self.zu = !self.zu,
                    "neu" => {
                        self.formular_offen = true;
                        self.formular_fehler = None;
                    }
                    "abbrechen" => self.formular_offen = false,
                    "laden" => self.laden(),
                    "plus" | "minus" => {
                        if let Some(e) = self.eintrag(nr) {
                            e.stand += if was == "plus" { 1 } else { -1 };
                        }
                    }
                    "weg" => {
                        let nr: u32 = nr.parse().unwrap_or(0);
                        self.eintraege.retain(|e| e.nr != nr);
                        self.meldung = Some((Ton::Info, "Eintrag entfernt".into()));
                    }
                    _ => {}
                }
            }
            Ereignis::Formular { id, knopf, werte } if id == "anlegen" && knopf == "speichern" => {
                let name = werte.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                if name.is_empty() {
                    self.formular_fehler = Some("Bitte einen Namen eingeben".into());
                } else {
                    self.anlegen(&name);
                    self.formular_offen = false;
                }
            }
            Ereignis::Anderes(ref v) => {
                if let Some(f) = schirm(&e) {
                    self.schirm = f;
                } else if let Some(m) = Meldung::aus_json(v) {
                    self.melden(m.name, m.daten);
                }
            }
            Ereignis::Formular { .. } => {}
        }
    }

    fn ansicht(&self) -> Ansicht {
        let mut a = Ansicht::neu("Zaehler");
        a.leiste.push(suche("suche", self.suche.clone(), "Eintraege filtern"));
        a.leiste.push(schalter("nur-positive", "nur ueber null", self.nur_positive));
        a.leiste.push(knopf("neu", "Neuer Eintrag").haupt().wert());
        a.leiste.push(knopf("laden", "Vom Host laden").hilfe("Ruft das Werkzeug beispiel_stand").wert());
        if let Some((ton, t)) = &self.meldung {
            a.inhalt.push(hinweis(t.clone(), *ton, None));
        }
        let sichtbar = self.sichtbar();
        if sichtbar.is_empty() {
            a.inhalt.push(text("Keine Eintraege. Mit „Neuer Eintrag“ anlegen.", Ton::Gedaempft));
        }
        let kacheln = sichtbar
            .iter()
            .map(|e| {
                let ton = if e.stand > 0 { Ton::Ok } else { Ton::Gedaempft };
                Kachel {
                    id: format!("eintrag:{}", e.nr),
                    titel: e.name.clone(),
                    untertitel: None,
                    marken: vec![marke(e.stand.to_string(), ton)],
                    fakten: vec![("Nummer".into(), e.nr.to_string())],
                    knoepfe: vec![
                        knopf(format!("plus:{}", e.nr), "+1"),
                        knopf(format!("minus:{}", e.nr), "−1"),
                        knopf(format!("weg:{}", e.nr), "Entfernen").gefahr(format!("„{}“ entfernen?", e.name)),
                    ],
                }
                .wert()
            })
            .collect();
        let info = Some(format!("{} von {}", sichtbar.len(), self.eintraege.len()));
        let liste = gruppe("liste", "Eintraege", self.zu, info, &[], kacheln);
        if self.schirm >= oberflaeche::FASSUNG {
            // Die Oberflaeche bekommt nur Daten; die Liste des Baukastens steht als Ersatz daneben.
            let daten = json!({
                "eintraege": sichtbar.iter().map(|e| json!({ "nr": e.nr, "name": e.name, "stand": e.stand })).collect::<Vec<_>>(),
                "gesamt": self.eintraege.len(),
            });
            a.inhalt.push(oberflaeche("ui", "Zaehler", daten, vec![liste]));
        } else {
            a.inhalt.push(liste);
        }
        if self.formular_offen {
            let mut name = feld("name", "Name", Feldtyp::Text, json!(""));
            name.pflicht = true;
            name.fehler = self.formular_fehler.clone();
            a.dialog = Some(dialog(
                "Neuer Eintrag",
                vec![formular("anlegen", &[name], &[knopf("speichern", "Anlegen").haupt()])],
                &[knopf("abbrechen", "Abbrechen")],
            ));
        }
        a
    }
}

jhmod_modul!(Zaehler, Zaehler::neu(), abi = 4);

#[cfg(test)]
mod tests {
    use super::*;
    use jhmod_modul::ersatz;

    fn knopf_ereignis(z: &mut Zaehler, id: &str) {
        z.ereignis(Ereignis::Knopf { id: id.into() });
    }

    #[test]
    fn zaehlen_und_entfernen() {
        let mut z = Zaehler::neu();
        z.ereignis(Ereignis::Start);
        knopf_ereignis(&mut z, "plus:1");
        knopf_ereignis(&mut z, "plus:1");
        knopf_ereignis(&mut z, "minus:1");
        assert_eq!(z.eintraege[0].stand, 1);
        knopf_ereignis(&mut z, "weg:1");
        assert!(z.eintraege.is_empty());
        assert!(z.ansicht().json().contains("Keine Eintraege"));
    }

    #[test]
    fn formular_prueft_den_namen() {
        let mut z = Zaehler::neu();
        knopf_ereignis(&mut z, "neu");
        let leer = json!({ "name": "  " }).as_object().unwrap().clone();
        z.ereignis(Ereignis::Formular { id: "anlegen".into(), knopf: "speichern".into(), werte: leer });
        assert!(z.formular_offen);
        assert!(z.ansicht().json().contains("Bitte einen Namen"));
        let gut = json!({ "name": "Zweiter" }).as_object().unwrap().clone();
        z.ereignis(Ereignis::Formular { id: "anlegen".into(), knopf: "speichern".into(), werte: gut });
        assert!(!z.formular_offen);
        assert_eq!(z.eintraege.len(), 2);
    }

    #[test]
    fn suche_und_schalter_filtern() {
        let mut z = Zaehler::neu();
        z.anlegen("Zweiter");
        z.ereignis(Ereignis::Eingabe { id: "suche".into(), wert: json!("zwei") });
        assert_eq!(z.sichtbar().len(), 1);
        z.ereignis(Ereignis::Eingabe { id: "nur-positive".into(), wert: json!(true) });
        assert!(z.sichtbar().is_empty());
    }

    #[test]
    fn abweisung_mit_ausweg_wird_gezeigt() {
        ersatz::setzen(
            |_, _| json!({ "ok": false, "code": "werkzeug_nicht_im_modul", "message": "Nicht freigegeben", "next": "Freigabe beim Host anfragen" }),
        );
        let mut z = Zaehler::neu();
        knopf_ereignis(&mut z, "laden");
        let a = z.ansicht().json();
        assert!(a.contains("Nicht freigegeben — Freigabe beim Host anfragen"), "{a}");
        ersatz::setzen(|name, _| json!({ "ok": true, "ergebnis": { "werkzeug": name } }));
        knopf_ereignis(&mut z, "laden");
        assert!(z.ansicht().json().contains("beispiel_stand"));
    }

    #[test]
    fn ids_sind_eindeutig() {
        let mut z = Zaehler::neu();
        z.anlegen("Zweiter");
        knopf_ereignis(&mut z, "neu");
        let mut ids = Vec::new();
        fn sammeln(v: &Value, ids: &mut Vec<String>) {
            match v {
                Value::Object(o) => {
                    if o.contains_key("art") {
                        if let Some(id) = o.get("id").and_then(Value::as_str) {
                            ids.push(id.to_string());
                        }
                    }
                    o.values().for_each(|w| sammeln(w, ids));
                }
                Value::Array(a) => a.iter().for_each(|w| sammeln(w, ids)),
                _ => {}
            }
        }
        sammeln(&z.ansicht().wert(), &mut ids);
        let mut einmal = ids.clone();
        einmal.sort();
        einmal.dedup();
        assert_eq!(einmal.len(), ids.len(), "{ids:?}");
    }

    /// Die Handy-Ansicht (jhmod.json, `fernbedienung`): alle Arten der Ansicht sind entweder
    /// deklariert oder stehen auf der Liste, die das Handy ignoriert (ANSICHT.md, Abschnitt Handy).
    #[test]
    fn handy_ansicht_bleibt_in_der_teilmenge() {
        let manifest = include_str!("../jhmod.json");
        let von = manifest.find("\"arten\"").expect("fernbedienung.arten fehlt");
        let liste = &manifest[von..];
        let liste = &liste[liste.find('[').unwrap() + 1..liste.find(']').unwrap()];
        let arten: Vec<&str> = liste.split(',').map(|a| a.trim().trim_matches('"')).collect();
        let ignoriert = ["marke", "hinweis", "suche", "auswahl", "schalter"];
        let mut z = Zaehler::neu();
        knopf_ereignis(&mut z, "neu");
        let mut gesehen = Vec::new();
        fn sammeln(v: &Value, out: &mut Vec<String>) {
            match v {
                Value::Object(o) => {
                    if let Some(a) = o.get("art").and_then(Value::as_str) {
                        out.push(a.to_string());
                    }
                    o.values().for_each(|w| sammeln(w, out));
                }
                Value::Array(a) => a.iter().for_each(|w| sammeln(w, out)),
                _ => {}
            }
        }
        sammeln(&z.ansicht().wert(), &mut gesehen);
        for a in &gesehen {
            assert!(arten.contains(&a.as_str()) || ignoriert.contains(&a.as_str()), "Art {a} nicht fuers Handy");
        }
        for a in ["knopf", "kachel", "gruppe", "formular", "text"] {
            assert!(arten.contains(&a), "{a} fehlt im Manifest");
        }
    }

    #[test]
    fn knopf_ereignis_vom_handy_zaehlt() {
        let mut z = Zaehler::neu();
        z.ereignis(Ereignis::Knopf { id: "plus:1".into() });
        assert!(z.ansicht().json().contains("\"text\":\"1\""));
    }

    #[test]
    fn oberflaeche_erst_ab_schirm_12() {
        let mut z = Zaehler::neu();
        assert_eq!(z.ansicht().wert()["ansicht"], json!(1), "ohne schirm die Baukasten-Liste");
        z.ereignis(Ereignis::aus_json(json!({ "art": "schirm", "ansicht": 10 })));
        assert!(!z.ansicht().json().contains("\"oberflaeche\""));
        z.ereignis(Ereignis::aus_json(json!({ "art": "schirm", "ansicht": 12 })));
        let a = z.ansicht().wert();
        assert_eq!(a["ansicht"], json!(12));
        let ui = a["inhalt"].as_array().unwrap().iter().find(|e| e["art"] == "oberflaeche").unwrap();
        assert_eq!(ui["daten"]["eintraege"][0]["name"], json!("Erster"));
        assert_eq!(ui["ersatz"][0]["art"], json!("gruppe"), "Ersatz fuer das Handy");
    }

    #[test]
    fn umbenennen_aus_der_oberflaeche() {
        let mut z = Zaehler::neu();
        z.ereignis(Ereignis::aus_json(
            json!({ "art": "oberflaeche", "name": "umbenennen", "daten": { "nr": 1, "name": " Neu " } }),
        ));
        assert_eq!(z.eintraege[0].name, "Neu");
        z.ereignis(Ereignis::aus_json(
            json!({ "art": "oberflaeche", "name": "umbenennen", "daten": { "nr": 9, "name": "X" } }),
        ));
        assert!(z.ansicht().json().contains("Umbenennen ging nicht"));
    }
}
