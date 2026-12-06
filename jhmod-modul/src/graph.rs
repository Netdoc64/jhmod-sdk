//! Bauer fuer die Art `graph` der Ansicht v2 (`docs/ANSICHT.md`): Knoten mit
//! benannten Ein- und Ausgaengen, verbunden durch Kanten. Ein Ablauf-Editor
//! zeigt so seinen Plan. Der Host prueft, dass jede Kante zu bekannten Knoten
//! und Anschluessen fuehrt, und zeichnet nur Text und Formen.
//!
//! Ein Graph gibt es erst in Fassung 2 der Ansicht. [`fassung`] sagt, welche
//! Fassung eine Ansicht braucht: 2, sobald sie einen Graph enthaelt, sonst 1.
//! So laeuft ein Modul ohne Graph weiter auf jedem Host, der Fassung 1 kennt.

use serde_json::{json, Value};

/// Fassung der Ansicht, die [`graph`] einfuehrt.
pub const FASSUNG: u32 = 2;

/// Ein Knoten des Graphen.
#[derive(Debug, Clone)]
pub struct Knoten {
    /// Eindeutig im Graphen; der Knopf-Klick meldet `<graph-id>:<knoten-id>`.
    pub id: String,
    /// Beschriftung.
    pub titel: String,
    /// Lage (Pixel, von links oben), beschraenkt auf +-100000.
    pub x: i32,
    /// Lage (Pixel, von links oben), beschraenkt auf +-100000.
    pub y: i32,
    /// Namen der Eingaenge.
    pub eingaenge: Vec<String>,
    /// Namen der Ausgaenge.
    pub ausgaenge: Vec<String>,
}

/// Neuer Knoten ohne Anschluesse.
pub fn knoten(id: impl Into<String>, titel: impl Into<String>, x: i32, y: i32) -> Knoten {
    Knoten { id: id.into(), titel: titel.into(), x, y, eingaenge: Vec::new(), ausgaenge: Vec::new() }
}

impl Knoten {
    /// Einen Eingang hinzufuegen.
    pub fn eingang(mut self, name: impl Into<String>) -> Self {
        self.eingaenge.push(name.into());
        self
    }
    /// Einen Ausgang hinzufuegen.
    pub fn ausgang(mut self, name: impl Into<String>) -> Self {
        self.ausgaenge.push(name.into());
        self
    }
    /// Der Knoten als JSON.
    pub fn wert(&self) -> Value {
        json!({ "id": self.id, "titel": self.titel, "x": self.x, "y": self.y,
                "eingaenge": self.eingaenge, "ausgaenge": self.ausgaenge })
    }
}

/// Element `graph`. Klick auf einen Knoten meldet [`crate::Ereignis::Knopf`]
/// mit `<graph-id>:<knoten-id>`.
#[derive(Debug, Clone, Default)]
pub struct Graph {
    /// Eindeutig ueber die ganze Ansicht.
    pub id: String,
    /// Die Knoten (hoechstens `knotenMax`).
    pub knoten: Vec<Knoten>,
    /// Kanten `(von, aus, nach, ein)` (hoechstens `kantenMax`): vom Ausgang
    /// `aus` des Knotens `von` zum Eingang `ein` des Knotens `nach`.
    pub kanten: Vec<(String, String, String, String)>,
}

/// Neuer leerer Graph.
pub fn graph(id: impl Into<String>) -> Graph {
    Graph { id: id.into(), ..Graph::default() }
}

impl Graph {
    /// Einen Knoten hinzufuegen.
    pub fn knoten(mut self, k: Knoten) -> Self {
        self.knoten.push(k);
        self
    }
    /// Eine Kante hinzufuegen.
    pub fn kante(
        mut self,
        von: impl Into<String>,
        aus: impl Into<String>,
        nach: impl Into<String>,
        ein: impl Into<String>,
    ) -> Self {
        self.kanten.push((von.into(), aus.into(), nach.into(), ein.into()));
        self
    }
    /// Der Graph als JSON-Element.
    pub fn wert(&self) -> Value {
        let knoten: Vec<Value> = self.knoten.iter().map(Knoten::wert).collect();
        let kanten: Vec<Value> = self
            .kanten
            .iter()
            .map(|(von, aus, nach, ein)| json!({ "von": von, "aus": aus, "nach": nach, "ein": ein }))
            .collect();
        json!({ "art": "graph", "id": self.id, "knoten": knoten, "kanten": kanten })
    }
}

/// Die Fassung, die ein Ansichts-JSON braucht: [`FASSUNG`], wenn irgendwo ein
/// Element `graph` steht, sonst 1.
pub fn fassung(v: &Value) -> u32 {
    fn hat(v: &Value) -> bool {
        match v {
            Value::Object(o) => o.get("art").and_then(Value::as_str) == Some("graph") || o.values().any(hat),
            Value::Array(a) => a.iter().any(hat),
            _ => false,
        }
    }
    if hat(v) {
        FASSUNG
    } else {
        1
    }
}
