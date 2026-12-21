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

/// Vorsilbe der Rueckwaerts-Zuordnung: `jhmod.profil-von.<profil>` nennt das Konto, dem das Profil gehoert. So nimmt
/// ein Konto nie ein Profil, das ein anderes hält. Das Vorgabe-Konto steht als [`VORGABE_KONTO`] darin.
pub const ABLAGE_BESITZER: &str = "jhmod.profil-von.";

/// Name des Vorgabe-Kontos ([`Sitzung::neu`]) in der Rueckwaerts-Zuordnung.
pub const VORGABE_KONTO: &str = "-";

/// Codes, bei denen die Sitzung nicht mehr gilt und einmal neu geoeffnet wird. `sitzung_cdp_origin_verlassen`: die Seite
/// hatte die Origins des Moduls verlassen, der Host hat die Sitzung darum beendet.
const SITZUNG_WEG: &[&str] =
    &["sitzung_ki_getrennt", "sitzung_unbekannt", "run_inactive", "sitzung_cdp_origin_verlassen"];

/// Code des Hosts, solange die Seite noch leer ist (`about:blank` nach `profile_open`): nur `Page.navigate` geht dort.
pub const SEITE_LEER: &str = "cdp_seite_leer";

/// So lange (Sekunden) wartet die Startnavigation hoechstens, bis die Seite geladen ist.
const LADEFRIST_SEKUNDEN: u64 = 20;

/// Code der Abweisung, solange das eigene Profil dem Modul noch nicht gegeben ist.
pub const WARTET: &str = "profil_wartet_auf_freigabe";

/// So oft versucht eine Sitzung hoechstens, das eigene Profil anzulegen; danach erst wieder nach einem Neustart des Moduls.
const ANLEGEN_HOECHSTENS: u8 = 3;

/// Profil und Sitzung eines Moduls. Im Zustand des Moduls halten; die Sitzung lebt nur, solange der Host sie haelt.
#[derive(Debug, Default, Clone)]
pub struct Sitzung {
    konto: Option<String>,
    profil: Option<String>,
    lauf: Option<String>,
    anlegeversuche: u8,
    start: Option<String>,
}

impl Sitzung {
    /// Ohne Profil und ohne Sitzung; beides entsteht beim ersten [`Sitzung::senden`].
    pub fn neu() -> Self {
        Self::default()
    }

    /// Eine Sitzung fuer ein Konto (eine Instanz) des Moduls: eigenes Profil, eigene Ablage `jhmod.profil.<konto>`.
    /// Jedes Konto hat sein eigenes Profil; ein Profil gehoert hoechstens einem Konto. Ein leerer Name oder
    /// [`VORGABE_KONTO`] meint das Vorgabe-Konto wie [`Sitzung::neu`]. Wie viele Profile ein Modul haben darf, sagt
    /// `profile.hoechstens` im Manifest; darueber weist der Host das Anlegen ab.
    pub fn fuer(konto: &str) -> Self {
        let konto = konto.trim();
        if konto.is_empty() || konto == VORGABE_KONTO {
            return Self::neu();
        }
        Self { konto: Some(konto.to_string()), ..Self::default() }
    }

    /// Die Adresse, auf die eine leere Sitzung geht (eine Origin aus `cdp.origins` des Manifests). Der Host oeffnet das
    /// Fenster leer (`about:blank`) und weist dort alles ausser `Page.navigate` mit `cdp_seite_leer` ab; dann navigiert
    /// `senden` einmal hierher und schickt das Buendel noch einmal. Ohne Startadresse kommt die Abweisung zurueck.
    pub fn mit_start(mut self, adresse: &str) -> Self {
        self.start = Some(adresse.to_string()).filter(|a| !a.is_empty());
        self
    }

    /// Das Konto dieser Sitzung; `None` beim Vorgabe-Konto.
    pub fn konto(&self) -> Option<&str> {
        self.konto.as_deref()
    }

    fn ablage(&self) -> String {
        match &self.konto {
            Some(k) => format!("{ABLAGE}.{k}"),
            None => ABLAGE.to_string(),
        }
    }

    fn kontoname(&self) -> &str {
        self.konto.as_deref().unwrap_or(VORGABE_KONTO)
    }

    /// Ob ein anderes Konto dieses Profil haelt.
    fn fremd(&self, profil: &str) -> bool {
        let besitzer = speicher::lesen(&format!("{ABLAGE_BESITZER}{profil}")).ok().flatten();
        match besitzer {
            Some(b) => b != self.kontoname(),
            // Altbestand ohne Zuordnung: das Profil des Vorgabe-Kontos gehoert nie einem benannten Konto.
            None => self.konto.is_some() && speicher::lesen(ABLAGE).ok().flatten().as_deref() == Some(profil),
        }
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
    ///
    /// Ohne Schritte sorgt es nur fuer Profil und Sitzung und schickt nichts: der Host wiese ein leeres `cdp_senden` ab
    /// (`cdp_schritt_ungueltig`). Die Antwort ist dann `{"ok":true,"ergebnisse":[]}` oder die Abweisung beim Oeffnen.
    pub fn senden(&mut self, ziel: &str, schritte: &[Value]) -> Antwort {
        if schritte.is_empty() {
            return match self.sichern(ziel) {
                Ok(()) => Antwort::Ok(json!({ "ok": true, "ergebnisse": [] })),
                Err(a) => a,
            };
        }
        for versuch in 0..2 {
            if let Err(a) = self.sichern(ziel) {
                return a;
            }
            let antwort = werkzeug("cdp_senden", &json!({ "runId": self.lauf, "schritte": schritte }));
            match &antwort {
                Antwort::Abgewiesen { code, .. } if versuch == 0 && SITZUNG_WEG.contains(&code.as_str()) => {
                    self.lauf = None
                }
                // Die Seite ist noch leer (etwa eine uebernommene Sitzung): einmal zur Startadresse, dann noch einmal.
                Antwort::Abgewiesen { code, .. } if versuch == 0 && code == SEITE_LEER && self.start.is_some() => {
                    self.starten();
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
        let eintrag = liste
            .iter()
            .find(|e| kennung(e).is_some() && kennung(e) == self.profil && !self.fremd(&kennung(e).unwrap_or_default()))
            .or_else(|| {
                if self.profil.is_none() {
                    liste.iter().find(|e| kennung(e).is_some_and(|k| !self.fremd(&k)) && self.frei(e))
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
                // Zur Startadresse erst, wenn der Host die Seite leer nennt (cdp_seite_leer in senden): ein Buendel, das
                // selbst mit Page.navigate beginnt, kommt so ohne Umweg an.
                Some(lauf) => {
                    self.lauf = Some(lauf.to_string());
                    Ok(())
                }
                None => Err(Antwort::Fehler("profile_open ohne runId".into())),
            },
            andere => Err(andere),
        }
    }

    /// Fuehrt die leere Seite zur Startadresse und wartet, bis sie geladen ist. Was der Host dazu sagt, zeigt der naechste Ruf.
    fn starten(&mut self) {
        let Some(start) = self.start.clone() else { return };
        let schritte = json!([
            { "methode": "Page.navigate", "params": { "url": start } },
            { "warten_bis": { "ausdruck": "document.readyState !== 'loading' && location.protocol === 'https:'", "frist": LADEFRIST_SEKUNDEN } },
        ]);
        let _ = werkzeug("cdp_senden", &json!({ "runId": self.lauf, "schritte": schritte }));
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

    /// Ein Profil, das schon einem Konto zugeordnet ist, wird nie zufaellig gewaehlt (auch nicht vom eigenen).
    fn frei(&self, e: &Value) -> bool {
        let k = e["profil"].as_str().unwrap_or_default();
        speicher::lesen(&format!("{ABLAGE_BESITZER}{k}")).ok().flatten().is_none()
    }

    fn aus_ablage(&mut self) {
        if self.profil.is_none() {
            self.profil = speicher::lesen(&self.ablage()).ok().flatten().filter(|p| !p.is_empty());
        }
    }

    fn merken(&mut self, kennung: String) {
        let _ = speicher::schreiben(&self.ablage(), &kennung);
        let _ = speicher::schreiben(&format!("{ABLAGE_BESITZER}{kennung}"), self.kontoname());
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
        leer: bool,
        leer_beim_oeffnen: bool,
        navigiert: Vec<String>,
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
                    // Wie der Host: das Fenster beginnt leer.
                    h.leer = h.leer_beim_oeffnen;
                    json!({ "ok": true, "ergebnis": { "runId": lauf, "startPath": "/" } })
                }
                "cdp_senden" => match (h.lauf.clone(), args["runId"].as_str()) {
                    (Some(l), Some(r)) if l == r => {
                        let erst = &args["schritte"][0];
                        if erst["methode"] == "Page.navigate" {
                            h.leer = false;
                            h.navigiert.push(erst["params"]["url"].as_str().unwrap_or_default().to_string());
                        } else if h.leer {
                            return nein(SEITE_LEER);
                        }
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

    // Befund B1 (wa-kette): nach profile_open steht das Fenster auf about:blank; ohne Startadresse bleibt jeder Ruf dort.
    #[test]
    fn mit_startadresse_geht_eine_frische_sitzung_zuerst_dorthin() {
        let h = host();
        {
            let mut h = h.borrow_mut();
            h.profil = Some("p1".into());
            h.gegeben = true;
            h.leer_beim_oeffnen = true;
        }
        let mut s = Sitzung::neu().mit_start("https://web.whatsapp.com/");
        assert_eq!(code(&s.senden("lesen", &[json!({ "methode": "Runtime.evaluate" })])), "ok");
        assert_eq!(h.borrow().navigiert, vec!["https://web.whatsapp.com/"]);
        // Eine Sitzung auf leerer Seite (uebernommen): cdp_seite_leer fuehrt einmal zur Startadresse, dann geht der Ruf.
        h.borrow_mut().leer = true;
        assert_eq!(code(&s.senden("lesen", &[json!({ "methode": "Runtime.evaluate" })])), "ok");
        assert_eq!(h.borrow().navigiert.len(), 2);
        assert_eq!(h.borrow().geoeffnet, 1);
        // Ohne Startadresse kommt die Abweisung des Hosts unveraendert zurueck.
        let h2 = host();
        {
            let mut h = h2.borrow_mut();
            h.profil = Some("p1".into());
            h.gegeben = true;
            h.leer_beim_oeffnen = true;
        }
        let mut ohne = Sitzung::neu();
        assert_eq!(code(&ohne.senden("lesen", &[json!({ "methode": "Runtime.evaluate" })])), SEITE_LEER);
        assert!(h2.borrow().navigiert.is_empty());
    }

    // Befund B8 (wa-kette): ein leeres Buendel ging als cdp_senden mit schritte: [] hinaus und wurde abgewiesen.
    #[test]
    fn ein_leeres_buendel_oeffnet_nur_die_sitzung_und_schickt_nichts() {
        let h = host();
        let mut s = Sitzung::neu();
        assert_eq!(code(&s.senden("lesen", &[])), WARTET, "ohne Profil wartet es wie sonst");
        h.borrow_mut().gegeben = true;
        assert_eq!(code(&s.senden("lesen", &[])), "ok");
        assert!(s.offen());
        assert!(!h.borrow().rufe.iter().any(|r| r == "cdp_senden"), "{:?}", h.borrow().rufe);
    }

    #[test]
    fn hat_der_host_die_sitzung_wegen_verlassener_origin_beendet_wird_sie_neu_geoeffnet() {
        assert!(SITZUNG_WEG.contains(&"sitzung_cdp_origin_verlassen"));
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

    /// Ein Host mit mehreren Profilen; alle sind dem Modul gegeben, jedes hat eine eigene Sitzung.
    fn host_mit_profilen(vorhanden: &[&str]) -> Rc<RefCell<Vec<String>>> {
        speicher::ersatz_leeren();
        let profile: Rc<RefCell<Vec<String>>> =
            Rc::new(RefCell::new(vorhanden.iter().map(|p| p.to_string()).collect()));
        let laeufe: Rc<RefCell<Vec<(String, String)>>> = Rc::default();
        let gesendet: Rc<RefCell<Vec<String>>> = Rc::default();
        let (p, l, g) = (profile.clone(), laeufe.clone(), gesendet.clone());
        ersatz::setzen(move |name, args| match name {
            "profile_list" => {
                let liste: Vec<Value> = p
                    .borrow()
                    .iter()
                    .map(|k| match l.borrow().iter().find(|(pk, _)| pk == k) {
                        Some((_, r)) => json!({ "profil": k, "runId": r }),
                        None => json!({ "profil": k }),
                    })
                    .collect();
                json!({ "ok": true, "ergebnis": { "profile": liste } })
            }
            "profil_erzeugen" => {
                let neu = format!("p{}", p.borrow().len() + 1);
                p.borrow_mut().push(neu.clone());
                json!({ "ok": true, "ergebnis": { "profile": [neu] } })
            }
            "profile_open" => {
                let k = args["profile"].as_str().unwrap_or_default().to_string();
                let r = format!("lauf-{k}");
                l.borrow_mut().push((k, r.clone()));
                json!({ "ok": true, "ergebnis": { "runId": r } })
            }
            "cdp_senden" => {
                g.borrow_mut().push(args["runId"].as_str().unwrap_or_default().to_string());
                json!({ "ok": true, "ergebnis": { "ok": true, "ergebnisse": [1] } })
            }
            _ => json!({ "ok": false, "code": "werkzeug_nicht_im_modul", "message": "nein", "next": "frag" }),
        });
        gesendet
    }

    /// Sendet; ein neu angelegtes Profil wartet beim ersten Ruf, im Ersatz ist es dem Modul sofort gegeben.
    fn sende(s: &mut Sitzung) -> String {
        let erst = code(&s.senden("lesen", &[json!({})]));
        if erst == WARTET {
            code(&s.senden("lesen", &[json!({})]))
        } else {
            erst
        }
    }

    #[test]
    fn zwei_konten_halten_zwei_getrennte_profile() {
        let gesendet = host_mit_profilen(&[]);
        let (mut a, mut b) = (Sitzung::fuer("firma-a"), Sitzung::fuer("firma-b"));
        assert_eq!(sende(&mut a), "ok");
        assert_eq!(sende(&mut b), "ok");
        assert_ne!(a.profil(), b.profil());
        assert_eq!(a.konto(), Some("firma-a"));
        // Jeder Ruf geht ueber die Sitzung des eigenen Profils, nie ueber die des anderen.
        assert_eq!(sende(&mut a), "ok");
        assert_eq!(*gesendet.borrow(), vec!["lauf-p1", "lauf-p2", "lauf-p1"]);
        assert_eq!(speicher::lesen("jhmod.profil.firma-a").unwrap().as_deref(), Some("p1"));
        assert_eq!(speicher::lesen("jhmod.profil.firma-b").unwrap().as_deref(), Some("p2"));
        // Nach einem Neustart findet jedes Konto sein eigenes wieder.
        let mut a2 = Sitzung::fuer("firma-a");
        assert!(a2.uebernehmen() && a2.profil() == Some("p1"));
    }

    #[test]
    fn ein_konto_nimmt_nie_das_profil_eines_anderen() {
        // Der Host kennt nur ein Profil, das schon firma-a gehoert: firma-b bekommt es nicht, sondern legt ein eigenes an.
        let _g = host_mit_profilen(&["p1"]);
        let mut a = Sitzung::fuer("firma-a");
        assert_eq!(sende(&mut a), "ok");
        assert_eq!(a.profil(), Some("p1"));
        let mut b = Sitzung::fuer("firma-b");
        assert_eq!(sende(&mut b), "ok");
        assert_eq!(b.profil(), Some("p2"));
        // Auch die Ablage eines anderen Kontos auf dieses Profil biegt es nicht um.
        speicher::schreiben("jhmod.profil.firma-b", "p1").unwrap();
        let mut b2 = Sitzung::fuer("firma-b");
        assert_eq!(code(&b2.senden("lesen", &[json!({})])), WARTET, "p1 gehoert firma-a");
    }

    #[test]
    fn das_vorgabe_konto_und_benannte_konten_teilen_kein_profil() {
        let _g = host_mit_profilen(&[]);
        let mut v = Sitzung::neu();
        assert_eq!(sende(&mut v), "ok");
        assert_eq!(speicher::lesen(ABLAGE).unwrap().as_deref(), Some("p1"));
        let mut k = Sitzung::fuer("x");
        assert_eq!(sende(&mut k), "ok");
        assert_eq!(k.profil(), Some("p2"));
        assert!(Sitzung::fuer("").konto().is_none() && Sitzung::fuer("-").konto().is_none());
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
