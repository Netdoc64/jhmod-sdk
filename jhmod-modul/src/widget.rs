//! Bauer fuer die Ansicht-Art widget (Ansicht 13, `docs/ANSICHT.md`): eine kleine Ansicht in fester Groesse auf dem
//! Desktop des Hosts.
//!
//! Der Host fragt mit dem Ereignis `widget` (Feld `groesse`) nach, aber nur bei Modulen, die im Manifest das Feld
//! `widget` tragen, und in einer eigenen Sitzung neben der grossen Ansicht. Das Modul antwortet in
//! [`crate::Modul::widget`] mit einem [`Widget`]: gleicher Wortschatz wie die Ansicht, aber nur die Arten aus
//! `widget.json` (`arten`) und hoechstens so viele Elemente, wie die Groesse fasst. Knoepfe melden dieselben
//! Ereignisse wie in der grossen Ansicht; ein Klick auf das Widget selbst oeffnet beim Host die grosse Ansicht.
//!
//! Ein Host, der Fassung 13 nicht kennt, sendet `widget` nie: ein Modul muss ohne Widget voll nutzbar sein.

use serde_json::{json, Value};

/// Fassung der Ansicht, die dieses Modul einfuehrt.
pub const FASSUNG: u32 = 13;

/// Grenzen des Widgets (Groessen, Arten, Elemente je Groesse), wie Host und Packwerkzeug sie lesen.
pub const GRENZEN: &str = include_str!("../widget.json");

/// Die festen Groessen in Rasterzellen (Spalten x Zeilen).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Groesse {
    /// `1x1`: ein Wert, ein Knopf.
    Klein,
    /// `2x1`: eine Zeile mit etwas mehr Platz.
    Breit,
    /// `2x2`: eine kurze Liste.
    Gross,
}

impl Groesse {
    /// Alle Groessen, klein zuerst.
    pub const ALLE: [Groesse; 3] = [Groesse::Klein, Groesse::Breit, Groesse::Gross];

    /// Name im Draht (`1x1`, `2x1`, `2x2`).
    pub fn name(self) -> &'static str {
        match self {
            Groesse::Klein => "1x1",
            Groesse::Breit => "2x1",
            Groesse::Gross => "2x2",
        }
    }

    /// Aus dem Namen im Draht; unbekannt: `None`.
    pub fn aus_name(n: &str) -> Option<Groesse> {
        Groesse::ALLE.into_iter().find(|g| g.name() == n)
    }

    /// Wie viele Elemente diese Groesse fasst (`widget.json`, `groessen.<name>.elementeMax`).
    pub fn elemente_max(self) -> usize {
        let v: Value = serde_json::from_str(GRENZEN).unwrap_or(Value::Null);
        v["groessen"][self.name()]["elementeMax"].as_u64().unwrap_or(0) as usize
    }
}

/// Fragt der Host nach dem Widget? Liest das Ereignis `widget` und gibt die verlangte Groesse.
pub fn anfrage(e: &crate::Ereignis) -> Option<Groesse> {
    match e {
        crate::Ereignis::Anderes(v) if v.get("art").and_then(Value::as_str) == Some("widget") => {
            v.get("groesse").and_then(Value::as_str).and_then(Groesse::aus_name)
        }
        _ => None,
    }
}

/// Die kleine Ansicht: Groesse, Titel, Inhalt aus den Bauern von [`crate::ansicht`] (nur die Arten aus `widget.json`).
#[derive(Debug, Clone)]
pub struct Widget {
    /// Die Groesse, nach der der Host gefragt hat.
    pub groesse: Groesse,
    /// Ueberschrift, kurz.
    pub titel: String,
    /// Elemente, das Wichtigste zuerst.
    pub inhalt: Vec<Value>,
}

impl Widget {
    /// Leeres Widget in der Groesse `groesse`.
    pub fn neu(groesse: Groesse, titel: impl Into<String>) -> Widget {
        Widget { groesse, titel: titel.into(), inhalt: Vec::new() }
    }

    /// Haengt ein Element an.
    pub fn mit(mut self, e: Value) -> Widget {
        self.inhalt.push(e);
        self
    }

    /// Das Widget als JSON-Wert (Ansicht 13 mit Wurzelfeld `widget`).
    pub fn wert(&self) -> Value {
        json!({ "ansicht": FASSUNG, "widget": { "groesse": self.groesse.name() }, "titel": self.titel, "inhalt": self.inhalt })
    }

    /// Das Widget als JSON-Text, so wie der Host es liest.
    pub fn json(&self) -> String {
        self.wert().to_string()
    }
}
