//! Der Flow-Optimierer des Hosts (Jihad): Werte eines Ablaufs lesen und Messungen melden.
//!
//! Ein Ablauf gehoert genau einem Modul (Katalog des Hosts); das Modul liest mit [`Ablauf::holen`], was gerade gilt (eine
//! laufende Probe eingeschlossen), und meldet mit [`Ablauf::melden`], wie es lief. Gemeldet werden **nur Zahlen und
//! ja/nein** aus der festen Liste des Hosts, nie Text, Namen oder Nummern; was der Host nicht kennt, verwirft er. Ob
//! gemessen wird, entscheidet ein Mensch beim Host je Instanz (ab Werk aus); ohne das Ja gibt [`Ablauf::messen`] `false`
//! und [`Ablauf::melden`] ruft gar nicht erst.
//!
//! Was der Host liefert, ist nur ein Vorschlag innerhalb seiner Grenzen: das Modul prueft jeden Wert noch einmal gegen
//! seine eigenen Datendateien ([`Ablauf::wert_mindestens`], [`Ablauf::wert_zwischen`]). Antwortet der Host nicht, ist das
//! Werkzeug nicht freigegeben oder kennt ein aelterer Host es nicht, gelten die eigenen Datendateien; der naechste Versuch
//! kommt erst nach `ruhe_ms`. Ein Modul faellt so nie aus, weil der Optimierer fehlt.
//!
//! Host-Werkzeuge: `flow_lesen` und `flow_melden` (im Manifest unter `werkzeuge`, Freigabe durch einen Menschen).
//!
//! ```
//! use jhmod_modul::flow::Ablauf;
//! use jhmod_modul::{ersatz, json};
//!
//! ersatz::setzen(|name, _| match name {
//!     "flow_lesen" => json!({ "ok": true, "ergebnis": { "werte": { "takt_ms": 9000 }, "fassung": "0123456789ab", "messen": false } }),
//!     _ => json!({ "ok": false, "code": "werkzeug_unbekannt", "message": "", "next": null }),
//! });
//! let mut a = Ablauf::neu("beispiel_takt", Some("laden"));
//! a.holen(1_000);
//! assert_eq!(a.wert_mindestens("takt_ms", 8000), 9000);
//! assert_eq!(a.wert_mindestens("takt_ms", 10_000), 10_000);
//! assert!(!a.messen());
//! ersatz::entfernen();
//! ```

use serde_json::{json, Map, Value};

use crate::Antwort;

/// Werkzeugname, unter dem der Host die Werte eines Ablaufs nennt.
pub const NAME_LESEN: &str = "flow_lesen";
/// Werkzeugname, unter dem der Host Messungen nimmt.
pub const NAME_MELDEN: &str = "flow_melden";
/// So lange gelten gelesene Werte, bevor [`Ablauf::holen`] neu fragt (Vorgabe; [`Ablauf::frisch`]).
pub const FRISCH_VORGABE_MS: i64 = 60_000;
/// So lange wartet [`Ablauf::holen`] nach einer Abweisung (Vorgabe; [`Ablauf::frisch`]).
pub const RUHE_VORGABE_MS: i64 = 600_000;
/// Hoechstens so viele Messungen je Meldung (wie der Host).
pub const JE_MELDUNG_MAX: usize = 20;

/// Ein Ablauf eines Moduls, je Instanz.
#[derive(Debug, Clone, PartialEq)]
pub struct Ablauf {
    name: String,
    instanz: Option<String>,
    frisch_ms: i64,
    ruhe_ms: i64,
    werte: Map<String, Value>,
    fassung: Option<String>,
    messen: bool,
    geholt_ms: Option<i64>,
    abgewiesen: Option<String>,
    zeit_ms: Option<i64>,
}

impl Ablauf {
    /// `name` aus dem Katalog des Hosts; `instanz` fuer einen Ablauf je Instanz (Konto), sonst `None`.
    pub fn neu(name: &str, instanz: Option<&str>) -> Self {
        Self {
            name: name.to_string(),
            instanz: instanz.map(str::to_string),
            frisch_ms: FRISCH_VORGABE_MS,
            ruhe_ms: RUHE_VORGABE_MS,
            werte: Map::new(),
            fassung: None,
            messen: false,
            geholt_ms: None,
            abgewiesen: None,
            zeit_ms: None,
        }
    }

    /// Wie lange gelesene Werte gelten und wie lange nach einer Abweisung Ruhe ist (aus einer Datendatei des Moduls).
    pub fn frisch(mut self, frisch_ms: i64, ruhe_ms: i64) -> Self {
        self.frisch_ms = frisch_ms.max(1);
        self.ruhe_ms = ruhe_ms.max(1);
        self
    }

    fn args(&self) -> Value {
        let mut a = json!({ "ablauf": self.name });
        if let Some(i) = &self.instanz {
            a["instanz"] = json!(i);
        }
        a
    }

    /// Uebernimmt die Antwort des Hosts. Eine Fassung, die keine ist, macht die Werte nicht ungueltig, aber es wird
    /// nichts gemeldet.
    fn uebernehmen(&mut self, v: &Value) {
        if let Some(w) = v["werte"].as_object() {
            self.werte = w.clone();
        }
        self.fassung = v["fassung"]
            .as_str()
            .filter(|f| f.len() == 12 && f.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(str::to_string);
        self.messen = v["messen"] == true && self.fassung.is_some();
        self.zeit_ms = v["zeitMs"].as_i64().filter(|t| *t > 0);
        self.abgewiesen = None;
    }

    fn abweisen(&mut self, a: Antwort) {
        // Die zuletzt gelesenen Werte bleiben (der letzte gute Stand); gemessen wird nicht mehr, bis der Host wieder antwortet.
        self.messen = false;
        self.abgewiesen = Some(match a {
            Antwort::Abgewiesen { code, .. } => code,
            Antwort::Fehler(f) => f,
            Antwort::Ok(_) => String::new(),
        });
    }

    /// Fragt den Host, wenn die Werte aelter als `frisch_ms` sind (nach einer Abweisung: `ruhe_ms`). `true`, wenn gefragt wurde.
    pub fn holen(&mut self, jetzt_ms: i64) -> bool {
        let warte = if self.abgewiesen.is_some() { self.ruhe_ms } else { self.frisch_ms };
        if self.geholt_ms.is_some_and(|g| jetzt_ms >= g && jetzt_ms - g < warte) {
            return false;
        }
        self.geholt_ms = Some(jetzt_ms);
        match crate::werkzeug(NAME_LESEN, &self.args()) {
            Antwort::Ok(v) => self.uebernehmen(&v),
            a => self.abweisen(a),
        }
        true
    }

    /// Fragt den Host sofort (ausser in der Ruhe nach einer Abweisung) und gibt seine Uhrzeit zurueck: so misst ein Modul
    /// eine Dauer innerhalb eines Ereignisses, dessen Uhr (`uhr::jetzt_ms`) still steht. `None` ohne Antwort.
    pub fn auffrischen(&mut self, jetzt_ms: i64) -> Option<i64> {
        if self.abgewiesen.is_some() && self.geholt_ms.is_some_and(|g| jetzt_ms >= g && jetzt_ms - g < self.ruhe_ms) {
            return None;
        }
        self.geholt_ms = None;
        self.zeit_ms = None;
        self.holen(jetzt_ms);
        self.zeit_ms
    }

    /// Meldet Messungen (je ein Objekt aus Zahlen und ja/nein); die Fassung setzt diese Funktion. Ohne das Ja des
    /// Menschen ruft sie nicht. Die Antwort traegt die Werte, die ab jetzt gelten. Zurueck: wie viele der Host nahm.
    pub fn melden(&mut self, jetzt_ms: i64, messungen: &[Value]) -> u64 {
        let Some(fassung) = self.fassung.clone().filter(|_| self.messen) else { return 0 };
        let liste: Vec<Value> = messungen
            .iter()
            .take(JE_MELDUNG_MAX)
            .filter_map(|m| m.as_object())
            .map(|m| {
                let mut o: Map<String, Value> = m
                    .iter()
                    .filter(|(_, w)| w.is_u64() || w.is_boolean())
                    .map(|(k, w)| (k.clone(), w.clone()))
                    .collect();
                o.insert("fassung".into(), json!(fassung));
                Value::Object(o)
            })
            .collect();
        if liste.is_empty() {
            return 0;
        }
        let mut a = self.args();
        a["messungen"] = Value::Array(liste);
        self.geholt_ms = Some(jetzt_ms);
        match crate::werkzeug(NAME_MELDEN, &a) {
            Antwort::Ok(v) => {
                self.uebernehmen(&v);
                v["genommen"].as_u64().unwrap_or(0)
            }
            a => {
                self.abweisen(a);
                0
            }
        }
    }

    /// Der Wert, den der Host nennt, aber nie unter `mindestens` (die Untergrenze aus der eigenen Datendatei). Ohne Wert
    /// vom Host: `mindestens`.
    pub fn wert_mindestens(&self, name: &str, mindestens: u64) -> u64 {
        self.werte.get(name).and_then(Value::as_u64).map_or(mindestens, |w| w.max(mindestens))
    }

    /// Der Wert, den der Host nennt, in `min..=max` (aus der eigenen Datendatei); ohne Wert vom Host: `vorgabe`.
    pub fn wert_zwischen(&self, name: &str, min: u64, max: u64, vorgabe: u64) -> u64 {
        self.werte.get(name).and_then(Value::as_u64).unwrap_or(vorgabe).clamp(min, max.max(min))
    }

    /// Ob ein Mensch das Messen fuer diese Instanz eingeschaltet hat (und der Host gerade antwortet).
    pub fn messen(&self) -> bool {
        self.messen
    }

    /// Der Code der letzten Abweisung, solange der Host nicht wieder geantwortet hat.
    pub fn abgewiesen(&self) -> Option<&str> {
        self.abgewiesen.as_deref()
    }

    /// Der Name des Ablaufs im Katalog des Hosts.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Die Instanz, fuer die dieser Ablauf gilt.
    pub fn instanz(&self) -> Option<&str> {
        self.instanz.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ersatz;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn host(messen: bool, rufe: Rc<RefCell<Vec<(String, Value)>>>) {
        ersatz::setzen(move |name, args| {
            rufe.borrow_mut().push((name.to_string(), args.clone()));
            match name {
                NAME_LESEN | NAME_MELDEN => {
                    json!({ "ok": true, "ergebnis": { "werte": { "takt_ms": 12000, "runden": 9 }, "fassung": "abcdef012345", "messen": messen, "zeitMs": 5000 + rufe.borrow().len() as i64,
                    "genommen": args["messungen"].as_array().map_or(0, Vec::len) } })
                }
                _ => json!({ "ok": false, "code": "werkzeug_unbekannt", "message": "", "next": null }),
            }
        });
    }

    #[test]
    fn holt_nur_wenn_faellig_und_prueft_gegen_eigene_grenzen() {
        let rufe = Rc::new(RefCell::new(Vec::new()));
        host(false, rufe.clone());
        let mut a = Ablauf::neu("x", Some("laden")).frisch(1000, 5000);
        assert!(a.holen(10));
        assert!(!a.holen(500));
        assert!(a.holen(1010));
        assert_eq!(rufe.borrow()[0].1, json!({ "ablauf": "x", "instanz": "laden" }));
        assert_eq!(a.wert_mindestens("takt_ms", 8000), 12000);
        assert_eq!(a.wert_mindestens("takt_ms", 15000), 15000);
        assert_eq!(a.wert_zwischen("runden", 1, 6, 4), 6);
        assert_eq!(a.wert_zwischen("fehlt", 1, 6, 4), 4);
        // Ohne Ja wird nicht gemeldet.
        assert_eq!(a.melden(2000, &[json!({ "dauer_ms": 5 })]), 0);
        assert_eq!(rufe.borrow().len(), 2);
        ersatz::entfernen();
    }

    #[test]
    fn meldet_nur_zahlen_und_ja_nein_mit_der_fassung() {
        let rufe = Rc::new(RefCell::new(Vec::new()));
        host(true, rufe.clone());
        let mut a = Ablauf::neu("x", None);
        a.holen(0);
        assert!(a.messen());
        let n = a.melden(
            1,
            &[
                json!({ "dauer_ms": 5, "uebergabe": true, "text": "geheim", "minus": -1, "fassung": "falsch" }),
                json!("geheim"),
            ],
        );
        assert_eq!(n, 1);
        let (name, args) = rufe.borrow()[1].clone();
        assert_eq!(name, NAME_MELDEN);
        assert_eq!(
            args,
            json!({ "ablauf": "x", "messungen": [{ "dauer_ms": 5, "uebergabe": true, "fassung": "abcdef012345" }] })
        );
        ersatz::entfernen();
    }

    #[test]
    fn auffrischen_fragt_sofort_und_nennt_die_uhr_des_hosts() {
        let rufe = Rc::new(RefCell::new(Vec::new()));
        host(true, rufe.clone());
        let mut a = Ablauf::neu("x", None);
        a.holen(0);
        let t0 = a.auffrischen(1).expect("Uhr des Hosts");
        let t1 = a.auffrischen(2).expect("Uhr des Hosts");
        assert!(t1 > t0, "jede Frage geht an den Host");
        assert_eq!(rufe.borrow().len(), 3);
        ersatz::entfernen();
    }

    #[test]
    fn ohne_host_gelten_die_eigenen_werte_und_es_ruht() {
        let rufe = Rc::new(RefCell::new(Vec::new()));
        host(true, rufe.clone());
        let mut a = Ablauf::neu("x", Some("laden")).frisch(1000, 5000);
        a.holen(0);
        let r = rufe.clone();
        ersatz::setzen(move |name, _| {
            r.borrow_mut().push((name.to_string(), json!(null)));
            json!({ "ok": false, "code": "werkzeug_nicht_freigegeben", "message": "nein", "next": null })
        });
        assert!(a.holen(1000));
        assert_eq!(a.abgewiesen(), Some("werkzeug_nicht_freigegeben"));
        assert!(!a.messen(), "ohne Antwort wird nicht gemessen");
        assert_eq!(a.wert_mindestens("takt_ms", 8000), 12000, "der letzte gute Stand bleibt");
        assert!(!a.holen(3000), "Ruhe nach der Abweisung");
        assert!(a.holen(6001));
        ersatz::entfernen();
    }
}
