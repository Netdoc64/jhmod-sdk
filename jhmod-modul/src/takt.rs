//! Takt fuer Arbeit, die sich ueber den Tag verteilen soll: Tagesbudget, Abstand mit Zufall, aktive Stunden in
//! Ortszeit, Pausen nach einer Anzahl Schritte, Halt mit oder ohne Wiederanlauf, Verlangsamen nach einem Halt.
//!
//! Gedacht fuer Module, die eine fremde Seite in kleinen Schritten lesen (Ranking, Preise, Postfaecher) und dabei
//! nicht wie ein Roboter auftreten sollen. Die Zahlen gehoeren in eine Datendatei des Moduls, nie in Code;
//! [`Regeln::aus_json`] liest sie mit diesen Namen (alle optional):
//!
//! ```json
//! { "seitenJeTag": 150, "abstandSekunden": 180, "zufallSekunden": 240,
//!   "stundeVon": 8, "stundeBis": 22, "pauseNachSeiten": 15, "pauseMinuten": 20,
//!   "nachHaltFaktor": 2, "wiederAnlaufMinuten": { "freigabe": 10, "mensch": 5 } }
//! ```
//!
//! Die Uhr kommt vom Host ([`crate::uhr`]); die Stunden gelten in Ortszeit des Rechners, den der Host als
//! `versatzMin` nennt. Ohne Uhr ist nie etwas bereit. Ein Halt, dessen Name in `wiederAnlaufMinuten` steht, loest
//! sich nach dieser Zeit von selbst; alle anderen warten auf [`Takt::weiter`] (der Mensch).
//!
//! ```
//! use jhmod_modul::{json, takt::{Regeln, Takt}};
//!
//! let r = Regeln::aus_json(&json!({ "seitenJeTag": 2, "abstandSekunden": 60, "zufallSekunden": 0,
//!     "stundeVon": 0, "stundeBis": 24 }));
//! let mut t = Takt::default();
//! let jetzt = 1_797_591_600_000;
//! assert!(t.bereit(&r, jetzt).is_ok());
//! t.gezaehlt(&r, jetzt);
//! assert!(t.bereit(&r, jetzt + 1_000).is_err());          // Abstand
//! t.gezaehlt(&r, jetzt + 60_000);
//! assert!(t.bereit(&r, jetzt + 600_000).is_err());        // Budget
//! ```

use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::{speicher, uhr};

/// Die Zahlen des Takts, aus der Datendatei des Moduls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regeln {
    /// Schritte je Tag (`seitenJeTag`).
    pub je_tag: i64,
    /// Mindestabstand in Sekunden (`abstandSekunden`).
    pub abstand_s: i64,
    /// Zufall obendrauf, 0 bis so viele Sekunden (`zufallSekunden`).
    pub zufall_s: i64,
    /// Erste aktive Stunde in Ortszeit (`stundeVon`).
    pub stunde_von: i64,
    /// Erste Stunde danach, die nicht mehr aktiv ist (`stundeBis`).
    pub stunde_bis: i64,
    /// Nach so vielen Schritten eine Pause, 0 = nie (`pauseNachSeiten`).
    pub pause_nach: i64,
    /// Laenge der Pause in Minuten (`pauseMinuten`).
    pub pause_min: i64,
    /// Um so viel wird es nach einem Halt mit `langsamer` fuer den Rest des Tages langsamer.
    pub nach_halt_faktor: i64,
    /// Halt-Name → Minuten bis zum selbsttaetigen neuen Versuch.
    pub wieder_anlauf: BTreeMap<String, i64>,
}

impl Default for Regeln {
    fn default() -> Self {
        Regeln {
            je_tag: 150,
            abstand_s: 180,
            zufall_s: 240,
            stunde_von: 8,
            stunde_bis: 22,
            pause_nach: 15,
            pause_min: 20,
            nach_halt_faktor: 2,
            wieder_anlauf: BTreeMap::new(),
        }
    }
}

impl Regeln {
    /// Liest die Regeln; fehlende oder unbrauchbare Felder behalten den Wert ab Werk.
    pub fn aus_json(v: &Value) -> Regeln {
        let d = Regeln::default();
        let n = |k: &str, ersatz: i64, min: i64, max: i64| {
            v.get(k).and_then(Value::as_i64).filter(|x| (min..=max).contains(x)).unwrap_or(ersatz)
        };
        let alt = |neu: &str, alt: &str, ersatz: i64| n(neu, n(alt, ersatz, 1, 1000), 1, 1000);
        let wieder_anlauf = v
            .get("wiederAnlaufMinuten")
            .and_then(Value::as_object)
            .map(|o| o.iter().filter_map(|(k, m)| m.as_i64().filter(|m| *m > 0).map(|m| (k.clone(), m))).collect())
            .unwrap_or_default();
        Regeln {
            je_tag: n("seitenJeTag", d.je_tag, 1, 1_000_000),
            abstand_s: n("abstandSekunden", d.abstand_s, 0, 86_400),
            zufall_s: n("zufallSekunden", d.zufall_s, 0, 86_400),
            stunde_von: n("stundeVon", d.stunde_von, 0, 24),
            stunde_bis: n("stundeBis", d.stunde_bis, 0, 24),
            pause_nach: n("pauseNachSeiten", d.pause_nach, 0, 1_000_000),
            pause_min: n("pauseMinuten", d.pause_min, 0, 1440),
            nach_halt_faktor: alt("nachHaltFaktor", "nachCaptchaFaktor", d.nach_halt_faktor),
            wieder_anlauf,
        }
    }

    /// Wie [`Regeln::aus_json`] aus Text (etwa `include_str!("../daten/takt.json")`).
    pub fn aus_text(t: &str) -> Regeln {
        Regeln::aus_json(&t.parse().unwrap_or(Value::Null))
    }
}

/// Warum gerade nichts dran ist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warten {
    /// Der Host nennt keine Uhr: ohne Uhr tut der Takt nichts.
    OhneUhr,
    /// Ein Halt steht (Name wie bei [`Takt::halten`]).
    Halt(String),
    /// Ausserhalb der aktiven Stunden (Ortszeit).
    Ruhezeit {
        /// Erste aktive Stunde.
        von: i64,
        /// Erste Stunde danach.
        bis: i64,
    },
    /// Das Tagesbudget ist aufgebraucht.
    Budget(i64),
    /// Der naechste Schritt ist ab diesem Zeitpunkt (ms seit 1970) dran.
    Abstand(i64),
}

impl Warten {
    /// Ein Satz fuer die Ansicht.
    pub fn satz(&self) -> String {
        match self {
            Warten::OhneUhr => "Jihad nennt keine Uhrzeit; ohne Uhr wartet der Takt.".into(),
            Warten::Halt(h) => format!("angehalten: {h}"),
            Warten::Ruhezeit { von, bis } => format!("außerhalb der Zeit {von}–{bis} Uhr"),
            Warten::Budget(b) => format!("Tagesbudget von {b} erreicht"),
            Warten::Abstand(ab) => format!("nächster Schritt {}", uhr_kurz(*ab)),
        }
    }
}

/// Der Zustand, im Speicher des Moduls unter einem Schluessel nach Wahl.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Takt {
    /// Tagnummer in Ortszeit, zu der die Zaehler gehoeren.
    pub tag: i64,
    /// Schritte heute.
    pub schritte: i64,
    /// Schritte seit der letzten Pause.
    pub seit_pause: i64,
    /// Ab hier ist der naechste Schritt dran (ms seit 1970).
    pub naechste_ms: i64,
    /// 1 normal, groesser nach einem verlangsamenden Halt (bis zum Ende des Tages).
    pub faktor: i64,
    /// Name des Halts, `None` = es laeuft.
    pub halt: Option<String>,
    /// Satz zum Halt, etwa die Abweisung des Hosts.
    pub grund: String,
    /// Zeit des letzten Schritts.
    pub zuletzt_ms: i64,
}

fn ort_tag(jetzt: i64) -> i64 {
    uhr::zerlegen(jetzt + uhr::versatz_min().unwrap_or(0) * 60_000).tagnummer
}

fn ort_stunde(jetzt: i64) -> i64 {
    i64::from(uhr::zerlegen(jetzt + uhr::versatz_min().unwrap_or(0) * 60_000).stunde)
}

/// „heute 14:32“, „morgen 08:05“, „gestern 09:05“ oder „03.12. 10:00“ in Ortszeit, gemessen an der Uhr des Ereignisses.
pub fn uhr_kurz(ms: i64) -> String {
    let v = uhr::versatz_min().unwrap_or(0) * 60_000;
    let o = uhr::zerlegen(ms + v);
    let zeit = format!("{:02}:{:02}", o.stunde, o.minute);
    let Some(jetzt) = uhr::jetzt_ms() else { return format!("{:02}.{:02}. {zeit}", o.tag, o.monat) };
    match o.tagnummer - uhr::zerlegen(jetzt + v).tagnummer {
        0 => format!("heute {zeit}"),
        1 => format!("morgen {zeit}"),
        -1 => format!("gestern {zeit}"),
        _ => format!("{:02}.{:02}. {zeit}", o.tag, o.monat),
    }
}

impl Takt {
    /// Liest den Zustand; fehlt er oder ist er kaputt, beginnt ein neuer.
    pub fn laden(schluessel: &str) -> Takt {
        let v: Value = match speicher::lesen(schluessel) {
            Ok(Some(t)) => t.parse().unwrap_or_default(),
            _ => Value::Null,
        };
        let n = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0);
        let t = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
        Takt {
            tag: n("tag"),
            schritte: n("schritte"),
            seit_pause: n("seit_pause"),
            naechste_ms: n("naechste_ms"),
            faktor: n("faktor").max(1),
            halt: Some(t("halt")).filter(|h| !h.is_empty()),
            grund: t("grund"),
            zuletzt_ms: n("zuletzt_ms"),
        }
    }

    /// Der Zustand als JSON, wie er im Speicher steht.
    pub fn als_json(&self) -> Value {
        json!({ "tag": self.tag, "schritte": self.schritte, "seit_pause": self.seit_pause,
            "naechste_ms": self.naechste_ms, "faktor": self.faktor.max(1), "halt": self.halt,
            "grund": self.grund, "zuletzt_ms": self.zuletzt_ms })
    }

    /// Schreibt den Zustand unter `schluessel` in den Speicher des Moduls.
    pub fn sichern(&self, schluessel: &str) -> Result<(), speicher::Fehler> {
        speicher::schreiben(schluessel, &self.als_json().to_string())
    }

    /// Neuer Tag (Ortszeit): Zaehler und Faktor zurueck. Ein Halt bleibt.
    pub fn tag_pruefen(&mut self, jetzt: i64) {
        let heute = ort_tag(jetzt);
        if self.tag != heute {
            self.tag = heute;
            self.schritte = 0;
            self.seit_pause = 0;
            self.faktor = 1;
        }
    }

    /// Das Budget fuer heute, geteilt durch den Faktor.
    pub fn budget(&self, r: &Regeln) -> i64 {
        (r.je_tag / self.faktor.max(1)).max(1)
    }

    /// Ob jetzt ein Schritt dran ist. Ein Halt mit Wiederanlauf loest sich hier, wenn seine Zeit um ist; haelt es
    /// wieder, setzt das Modul ihn mit [`Takt::halten`] neu.
    pub fn bereit(&mut self, r: &Regeln, jetzt: i64) -> Result<(), Warten> {
        if jetzt <= 0 {
            return Err(Warten::OhneUhr);
        }
        self.tag_pruefen(jetzt);
        if let Some(h) = &self.halt {
            if !r.wieder_anlauf.contains_key(h) || jetzt < self.naechste_ms {
                return Err(Warten::Halt(h.clone()));
            }
            self.halt = None;
            self.grund.clear();
        }
        let stunde = ort_stunde(jetzt);
        if stunde < r.stunde_von || stunde >= r.stunde_bis {
            return Err(Warten::Ruhezeit { von: r.stunde_von, bis: r.stunde_bis });
        }
        if self.schritte >= self.budget(r) {
            return Err(Warten::Budget(self.budget(r)));
        }
        if jetzt < self.naechste_ms {
            return Err(Warten::Abstand(self.naechste_ms));
        }
        Ok(())
    }

    /// Wie [`Takt::bereit`] mit der Uhr des laufenden Ereignisses.
    pub fn bereit_jetzt(&mut self, r: &Regeln) -> Result<(), Warten> {
        self.bereit(r, uhr::jetzt_ms().unwrap_or(0))
    }

    /// Nach einem Schritt: zaehlen und den naechsten Zeitpunkt mit Zufall setzen.
    pub fn gezaehlt(&mut self, r: &Regeln, jetzt: i64) {
        self.schritte += 1;
        self.seit_pause += 1;
        self.zuletzt_ms = jetzt;
        let f = self.faktor.max(1);
        let mut warte = (r.abstand_s + streuung(jetzt, self.schritte, r.zufall_s)) * f;
        if r.pause_nach > 0 && self.seit_pause >= r.pause_nach {
            self.seit_pause = 0;
            warte += r.pause_min * 60 * f;
        }
        self.naechste_ms = jetzt + warte * 1000;
    }

    /// Haelt an. Steht der Name in `wiederAnlaufMinuten`, versucht [`Takt::bereit`] es nach dieser Zeit selbst.
    pub fn halten(&mut self, r: &Regeln, name: &str, grund: impl Into<String>, jetzt: i64) {
        self.halt = Some(name.to_string());
        self.grund = grund.into();
        if let Some(min) = r.wieder_anlauf.get(name) {
            self.naechste_ms = jetzt + min * 60_000;
        }
    }

    /// Der Mensch sagt weiter. Mit `langsamer` (etwa nach einem CAPTCHA) wird es fuer den Rest des Tages um
    /// `nachHaltFaktor` langsamer.
    pub fn weiter(&mut self, r: &Regeln, jetzt: i64, langsamer: bool) {
        if langsamer {
            self.faktor = (self.faktor.max(1) * r.nach_halt_faktor).max(1);
        }
        self.halt = None;
        self.grund.clear();
        self.naechste_ms = self.naechste_ms.min(jetzt);
    }
}

/// Ein kleiner, nicht kryptografischer Zufall aus Zeit und Zaehler, 0 bis `bis`. Reicht, damit Abstaende nicht
/// gleich aussehen; braucht keine Faehigkeit `zufall`.
pub fn streuung(jetzt: i64, n: i64, bis: i64) -> i64 {
    if bis <= 0 {
        return 0;
    }
    let mut x = (jetzt as u64) ^ ((n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)) ^ 0x2545_F491_4F6C_DD1D;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    (x % (bis as u64 + 1)) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    const MITTAG_UTC: i64 = 1_797_591_600_000; // 18.12.2026 11:00 UTC

    fn uhr_setzen(versatz: i64) {
        uhr::__setzen(&json!({ "zeitMs": MITTAG_UTC, "versatzMin": versatz }));
    }

    fn regeln() -> Regeln {
        Regeln::aus_json(&json!({ "seitenJeTag": 4, "abstandSekunden": 100, "zufallSekunden": 50,
            "stundeVon": 8, "stundeBis": 22, "pauseNachSeiten": 2, "pauseMinuten": 10,
            "nachCaptchaFaktor": 2, "wiederAnlaufMinuten": { "freigabe": 10, "kaputt": -1 } }))
    }

    #[test]
    fn regeln_lesen_alte_namen_und_lassen_unsinn_weg() {
        let r = regeln();
        assert_eq!((r.je_tag, r.nach_halt_faktor), (4, 2));
        assert_eq!(r.wieder_anlauf.len(), 1);
        let d = Regeln::aus_json(&json!({ "seitenJeTag": -3, "stundeBis": 99 }));
        assert_eq!((d.je_tag, d.stunde_bis), (150, 22));
        assert_eq!(Regeln::aus_text("kein json"), Regeln::default());
    }

    #[test]
    fn abstand_pause_budget_und_faktor() {
        uhr_setzen(60);
        let r = regeln();
        let mut t = Takt::default();
        assert!(t.bereit(&r, MITTAG_UTC).is_ok());
        t.gezaehlt(&r, MITTAG_UTC);
        let erster = t.naechste_ms - MITTAG_UTC;
        assert!((100_000..=150_000).contains(&erster), "Abstand mit Zufall: {erster}");
        assert!(matches!(t.bereit(&r, MITTAG_UTC + 1), Err(Warten::Abstand(_))));
        t.gezaehlt(&r, t.naechste_ms);
        assert!(t.naechste_ms - t.zuletzt_ms >= 700_000, "Pause nach zwei Schritten");
        t.halten(&r, "captcha", "", MITTAG_UTC);
        assert_eq!(t.bereit(&r, MITTAG_UTC + 86_000_000 / 4), Err(Warten::Halt("captcha".into())));
        t.weiter(&r, MITTAG_UTC, true);
        assert_eq!(t.budget(&r), 2);
        assert_eq!(t.bereit(&r, MITTAG_UTC + 3_600_000), Err(Warten::Budget(2)));
    }

    #[test]
    fn halt_mit_wiederanlauf_loest_sich_selbst() {
        uhr_setzen(60);
        let r = regeln();
        let mut t = Takt::default();
        t.halten(&r, "freigabe", "Profil noch nicht frei", MITTAG_UTC);
        assert!(matches!(t.bereit(&r, MITTAG_UTC + 60_000), Err(Warten::Halt(_))));
        assert!(t.bereit(&r, MITTAG_UTC + 10 * 60_000).is_ok());
        assert_eq!((t.halt.as_deref(), t.grund.as_str()), (None, ""));
    }

    #[test]
    fn die_stunden_gelten_in_ortszeit() {
        let r = regeln();
        let mut t = Takt::default();
        let sieben_utc = MITTAG_UTC - 4 * 3_600_000; // 07:00 UTC
        uhr_setzen(60); // 08:00 in Berlin: schon offen
        assert!(t.bereit(&r, sieben_utc).is_ok());
        uhr_setzen(-300); // 02:00 in New York: Ruhezeit
        assert_eq!(t.bereit(&r, sieben_utc), Err(Warten::Ruhezeit { von: 8, bis: 22 }));
        assert_eq!(t.bereit(&r, 0), Err(Warten::OhneUhr));
    }

    #[test]
    fn neuer_tag_in_ortszeit_setzt_zaehler_zurueck() {
        uhr_setzen(60);
        let r = regeln();
        let mut t = Takt { faktor: 2, schritte: 4, ..Takt::default() };
        t.tag_pruefen(MITTAG_UTC);
        let heute = t.tag;
        t.schritte = 4;
        // 23:30 UTC ist in Berlin schon der naechste Tag.
        t.tag_pruefen(MITTAG_UTC + 12 * 3_600_000 + 30 * 60_000);
        assert_eq!((t.tag, t.schritte, t.faktor), (heute + 1, 0, 1));
        let _ = r;
    }

    #[test]
    fn speichern_und_laden() {
        speicher::ersatz_leeren();
        let mut t =
            Takt { tag: 5, schritte: 3, faktor: 2, halt: Some("mensch".into()), grund: "x".into(), ..Takt::default() };
        t.naechste_ms = 42;
        t.sichern("takt").unwrap();
        assert_eq!(Takt::laden("takt"), t);
        assert_eq!(Takt::laden("fehlt").faktor, 1);
    }

    #[test]
    fn uhr_kurz_spricht_wie_ein_mensch() {
        uhr_setzen(60);
        assert_eq!(uhr_kurz(MITTAG_UTC), "heute 12:00");
        assert_eq!(uhr_kurz(MITTAG_UTC + 86_400_000), "morgen 12:00");
        assert_eq!(uhr_kurz(MITTAG_UTC - 86_400_000), "gestern 12:00");
        assert_eq!(uhr_kurz(MITTAG_UTC - 5 * 86_400_000), "13.12. 12:00");
    }
}
