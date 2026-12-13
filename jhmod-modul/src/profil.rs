//! Das eigene Browserprofil eines Moduls und seine Sitzung (Manifest `cdp` und `profile`).
//!
//! Ein Modul mit der Faehigkeit `cdp` schickt Befehle an Seiten in einem Profil, das ihm gehoert. Der Host verlangt
//! dafuer eine offene Sitzung: [`Sitzung::senden`] sorgt fuer Profil und Sitzung und haengt deren Kennung an jeden Ruf.
//!
//! Gebraucht werden im Manifest unter `werkzeuge`: `profile_list`, `profile_open`, `profil_erzeugen` und `cdp_senden`.
//! Jedes davon gibt ein Mensch frei; fehlt eines, kommt die Abweisung des Hosts mit ihrem Ausweg unveraendert zurueck.
//!
//! Was das Modul nie selbst kann: sich das Profil zuteilen. Ein neues Profil hat keine Rechte. Bis ein Mensch es dem
//! Modul gibt, antwortet [`Sitzung::senden`] mit `profil_wartet_auf_freigabe`.

use crate::{speicher, werkzeug, Antwort};
use serde_json::{json, Value};

/// Schluessel in der Ablage des Moduls: die Kennung des Profils, das dieses Modul angelegt hat.
pub const ABLAGE: &str = "jhmod.profil";

/// Codes, bei denen die Sitzung nicht mehr gilt und einmal neu geoeffnet wird.
const SITZUNG_WEG: &[&str] = &["sitzung_ki_getrennt", "sitzung_unbekannt", "run_inactive"];

/// Code der Abweisung, solange das eigene Profil dem Modul noch nicht gegeben ist.
pub const WARTET: &str = "profil_wartet_auf_freigabe";

/// So oft versucht eine Sitzung hoechstens, das eigene Profil anzulegen; danach erst wieder nach einem Neustart des Moduls.
const ANLEGEN_HOECHSTENS: u8 = 3;

/// Profil und Sitzung eines Moduls. Im Zustand des Moduls halten; die Sitzung lebt nur, solange der Host sie haelt.
#[derive(Debug, Default, Clone)]
pub struct Sitzung {
    profil: Option<String>,
    lauf: Option<String>,
    anlegeversuche: u8,
}

impl Sitzung {
    /// Ohne Profil und ohne Sitzung; beides entsteht beim ersten [`Sitzung::senden`].
    pub fn neu() -> Self {
        Self::default()
    }

    /// Die Kennung des Profils, sobald sie bekannt ist.
    pub fn profil(&self) -> Option<&str> {
        self.profil.as_deref()
    }

    /// Ob gerade eine Sitzung offen ist (soweit das Modul weiss).
    pub fn offen(&self) -> bool {
        self.lauf.is_some()
    }

    /// Schickt die Schritte an die Seite des eigenen Profils. `ziel` ist ein Satz fuer den Menschen, wozu das Profil
    /// offen ist. Gilt die Sitzung nicht mehr, wird sie einmal neu geoeffnet und der Ruf wiederholt.
    pub fn senden(&mut self, ziel: &str, schritte: &[Value]) -> Antwort {
        for versuch in 0..2 {
            if let Err(a) = self.sichern(ziel) {
                return a;
            }
            let antwort = werkzeug("cdp_senden", &json!({ "runId": self.lauf, "schritte": schritte }));
            match &antwort {
                Antwort::Abgewiesen { code, .. } if versuch == 0 && SITZUNG_WEG.contains(&code.as_str()) => {
                    self.lauf = None
                }
                _ => return antwort,
            }
        }
        Antwort::Fehler("Sitzung liess sich nicht halten".into())
    }

    /// Uebernimmt eine Sitzung, die der Host fuer dieses Modul schon haelt (etwa nach einem Neustart des Moduls), ohne
    /// eine neue zu oeffnen. Liefert, ob danach eine Sitzung bekannt ist.
    pub fn uebernehmen(&mut self) -> bool {
        if self.lauf.is_none() {
            self.aus_ablage();
            // Nur die Sitzung des eigenen Profils; eine andere wird nie uebernommen und so auch nie geschlossen.
            let Some(eigen) = self.profil.clone() else { return false };
            if let Antwort::Ok(v) = werkzeug("profile_list", &json!({})) {
                self.lauf = v["profile"]
                    .as_array()
                    .and_then(|l| l.iter().find(|e| e["profil"].as_str() == Some(eigen.as_str())))
                    .and_then(|e| e["runId"].as_str())
                    .map(str::to_string);
            }
        }
        self.lauf.is_some()
    }

    /// Schliesst die Sitzung und das Fenster des Profils. Anmeldungen bleiben im Profil.
    pub fn schliessen(&mut self) {
        if let Some(lauf) = self.lauf.take() {
            let _ = werkzeug("profile_close", &json!({ "runId": lauf }));
        }
    }

    /// Sorgt fuer ein Profil und eine offene Sitzung. `Err` traegt die Antwort, die das Modul anzeigt.
    fn sichern(&mut self, ziel: &str) -> Result<(), Antwort> {
        if self.lauf.is_some() {
            return Ok(());
        }
        self.aus_ablage();
        let liste = match werkzeug("profile_list", &json!({})) {
            Antwort::Ok(v) => v["profile"].as_array().cloned().unwrap_or_default(),
            andere => return Err(andere),
        };
        let kennung = |e: &Value| e["profil"].as_str().map(str::to_string);
        let eintrag = liste.iter().find(|e| kennung(e).is_some() && kennung(e) == self.profil).or_else(|| {
            if self.profil.is_none() {
                liste.iter().find(|e| kennung(e).is_some())
            } else {
                None
            }
        });
        let Some(eintrag) = eintrag else {
            if self.profil.is_none() {
                self.anlegen()?;
            }
            return Err(Antwort::Abgewiesen {
                code: WARTET.into(),
                message: "Das Modul hat ein eigenes Browserprofil, darf es aber noch nicht benutzen.".into(),
                next: Some(
                    "Ein Mensch gibt dem Modul dieses Profil am Host frei (Lesen und die Adresse der Seite).".into(),
                ),
            });
        };
        if self.profil.is_none() {
            self.merken(kennung(eintrag).unwrap_or_default());
        }
        // Haelt dieses Modul das Profil schon, nennt die Liste die Sitzung.
        if let Some(lauf) = eintrag["runId"].as_str() {
            self.lauf = Some(lauf.to_string());
            return Ok(());
        }
        match werkzeug("profile_open", &json!({ "profile": self.profil, "goal": ziel })) {
            Antwort::Ok(v) => match v["runId"].as_str() {
                Some(lauf) => {
                    self.lauf = Some(lauf.to_string());
                    Ok(())
                }
                None => Err(Antwort::Fehler("profile_open ohne runId".into())),
            },
            andere => Err(andere),
        }
    }

    /// Legt das eigene Profil an; die Grenze `profile.hoechstens` prueft der Host.
    fn anlegen(&mut self) -> Result<(), Antwort> {
        if self.anlegeversuche >= ANLEGEN_HOECHSTENS {
            return Err(Antwort::Abgewiesen {
                code: "profil_nicht_angelegt".into(),
                message: "Das eigene Browserprofil liess sich mehrmals nicht anlegen. Es wird nicht weiter versucht.".into(),
                next: Some("Ein Mensch sieht am Host nach, warum das Anlegen abgewiesen wird, und oeffnet das Modul danach neu.".into()),
            });
        }
        self.anlegeversuche += 1;
        match werkzeug("profil_erzeugen", &json!({ "aktion": "erzeugen", "anzahl": 1 })) {
            Antwort::Ok(v) => match v["profile"].as_array().and_then(|l| l.first()).and_then(Value::as_str) {
                Some(neu) => {
                    self.merken(neu.to_string());
                    Ok(())
                }
                None => Err(Antwort::Fehler("profil_erzeugen ohne Profil".into())),
            },
            andere => Err(andere),
        }
    }

    fn aus_ablage(&mut self) {
        if self.profil.is_none() {
            self.profil = speicher::lesen(ABLAGE).ok().flatten().filter(|p| !p.is_empty());
        }
    }

    fn merken(&mut self, kennung: String) {
        let _ = speicher::schreiben(ABLAGE, &kennung);
        self.profil = Some(kennung);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ersatz;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Ein Host mit einem Profil je Zustand: `gegeben` = der Mensch hat es dem Modul freigegeben.
    #[derive(Default)]
    struct Host {
        profil: Option<String>,
        gegeben: bool,
        lauf: Option<String>,
        geoeffnet: u32,
        rufe: Vec<String>,
    }

    fn host() -> Rc<RefCell<Host>> {
        speicher::ersatz_leeren();
        let h = Rc::new(RefCell::new(Host::default()));
        let k = h.clone();
        ersatz::setzen(move |name, args| {
            let mut h = k.borrow_mut();
            h.rufe.push(name.to_string());
            let nein =
                |code: &str| json!({ "ok": false, "code": code, "message": "nein", "next": "frag den Menschen" });
            match name {
                "profile_list" => {
                    let liste: Vec<Value> = match (&h.profil, h.gegeben) {
                        (Some(p), true) => vec![match &h.lauf {
                            Some(l) => json!({ "profil": p, "runId": l }),
                            None => json!({ "profil": p }),
                        }],
                        _ => vec![],
                    };
                    json!({ "ok": true, "ergebnis": { "profile": liste } })
                }
                "profil_erzeugen" => {
                    if h.profil.is_some() {
                        return nein("profil_grenze");
                    }
                    h.profil = Some("p1".into());
                    json!({ "ok": true, "ergebnis": { "profile": ["p1"], "erledigt": true } })
                }
                "profile_open" => {
                    h.geoeffnet += 1;
                    let lauf = format!("lauf{}", h.geoeffnet);
                    h.lauf = Some(lauf.clone());
                    json!({ "ok": true, "ergebnis": { "runId": lauf, "startPath": "/" } })
                }
                "cdp_senden" => match (&h.lauf, args["runId"].as_str()) {
                    (Some(l), Some(r)) if l == r => {
                        json!({ "ok": true, "ergebnis": { "ok": true, "ergebnisse": [1] } })
                    }
                    _ => nein("sitzung_ki_getrennt"),
                },
                "profile_close" => {
                    h.lauf = None;
                    json!({ "ok": true, "ergebnis": {} })
                }
                _ => nein("werkzeug_nicht_im_modul"),
            }
        });
        h
    }

    fn code(a: &Antwort) -> String {
        match a {
            Antwort::Abgewiesen { code, .. } => code.clone(),
            Antwort::Ok(_) => "ok".into(),
            Antwort::Fehler(f) => format!("fehler: {f}"),
        }
    }

    #[test]
    fn ohne_profil_legt_es_eins_an_und_wartet_auf_den_menschen() {
        let h = host();
        let mut s = Sitzung::neu();
        assert_eq!(code(&s.senden("lesen", &[json!({})])), WARTET);
        assert_eq!(s.profil(), Some("p1"));
        assert_eq!(speicher::lesen(ABLAGE).unwrap().as_deref(), Some("p1"));
        // Der zweite Versuch legt kein zweites Profil an, auch nicht nach einem Neustart des Moduls.
        let mut neu = Sitzung::neu();
        assert_eq!(code(&neu.senden("lesen", &[json!({})])), WARTET);
        assert_eq!(h.borrow().rufe.iter().filter(|r| *r == "profil_erzeugen").count(), 1);
        assert!(!h.borrow().rufe.iter().any(|r| r == "cdp_senden" || r == "profile_open"));
    }

    #[test]
    fn mit_freigegebenem_profil_oeffnet_es_die_sitzung_und_sendet_mit_ihrer_kennung() {
        let h = host();
        let mut s = Sitzung::neu();
        let _ = s.senden("lesen", &[json!({})]);
        h.borrow_mut().gegeben = true;
        assert_eq!(code(&s.senden("lesen", &[json!({})])), "ok");
        assert!(s.offen());
        assert_eq!(code(&s.senden("lesen", &[json!({})])), "ok");
        assert_eq!(h.borrow().geoeffnet, 1);
    }

    #[test]
    fn eine_verlorene_sitzung_wird_einmal_neu_geoeffnet() {
        let h = host();
        h.borrow_mut().profil = Some("p1".into());
        h.borrow_mut().gegeben = true;
        let mut s = Sitzung::neu();
        assert_eq!(code(&s.senden("lesen", &[json!({})])), "ok");
        h.borrow_mut().lauf = None;
        assert_eq!(code(&s.senden("lesen", &[json!({})])), "ok");
        assert_eq!(h.borrow().geoeffnet, 2);
    }

    #[test]
    fn eine_sitzung_die_der_host_schon_haelt_wird_uebernommen() {
        let h = host();
        {
            let mut h = h.borrow_mut();
            h.profil = Some("p1".into());
            h.gegeben = true;
            h.lauf = Some("alt".into());
        }
        let mut s = Sitzung::neu();
        assert!(!s.uebernehmen(), "ohne bekanntes eigenes Profil wird keine Sitzung uebernommen");
        assert_eq!(code(&s.senden("lesen", &[json!({})])), "ok");
        assert_eq!(h.borrow().geoeffnet, 0);
        // Nach einem Neustart kennt das Modul sein Profil aus der Ablage und uebernimmt genau dessen Sitzung.
        assert!(Sitzung::neu().uebernehmen());
        speicher::schreiben(ABLAGE, "anderes").unwrap();
        assert!(!Sitzung::neu().uebernehmen(), "die Sitzung eines anderen Profils wird nie uebernommen");
        speicher::schreiben(ABLAGE, "p1").unwrap();
        s.schliessen();
        assert!(!s.offen() && h.borrow().lauf.is_none());
        assert!(!Sitzung::neu().uebernehmen() && h.borrow().geoeffnet == 0, "ohne Sitzung beim Host bleibt alles zu");
    }

    #[test]
    fn scheitert_das_anlegen_wird_es_nur_begrenzt_oft_versucht() {
        let _h = host();
        let rufe = Rc::new(RefCell::new(0u32));
        let z = rufe.clone();
        ersatz::setzen(move |name, _| match name {
            "profile_list" => json!({ "ok": true, "ergebnis": { "profile": [] } }),
            "profil_erzeugen" => {
                *z.borrow_mut() += 1;
                json!({ "ok": false, "code": "faehigkeit_gesperrt", "message": "nein", "next": "frag den Menschen" })
            }
            _ => panic!("{name}"),
        });
        let mut s = Sitzung::neu();
        for _ in 0..ANLEGEN_HOECHSTENS {
            assert_eq!(code(&s.senden("lesen", &[json!({})])), "faehigkeit_gesperrt");
        }
        assert_eq!(code(&s.senden("lesen", &[json!({})])), "profil_nicht_angelegt");
        assert_eq!(code(&s.senden("lesen", &[json!({})])), "profil_nicht_angelegt");
        assert_eq!(*rufe.borrow(), u32::from(ANLEGEN_HOECHSTENS));
    }

    #[test]
    fn eine_abweisung_des_hosts_kommt_mit_ihrem_code_zurueck() {
        let _h = host();
        ersatz::setzen(
            |_, _| json!({ "ok": false, "code": "werkzeug_nicht_im_modul", "message": "fehlt", "next": "freigeben" }),
        );
        let mut s = Sitzung::neu();
        assert_eq!(code(&s.senden("lesen", &[json!({})])), "werkzeug_nicht_im_modul");
    }
}
