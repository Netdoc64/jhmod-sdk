//! Bauer fuer die Art `figur` der Ansicht v8 (`docs/ANSICHT.md`): eine gezeichnete Figur, die spricht.
//!
//! Das Modul sagt nur, **welche** Figur an welcher Stelle steht und in welcher Stimmung sie ruht. Der
//! Host zeichnet sie in einem eigenen Rahmen und bewegt Mund und Gesicht selbst im Takt der Stimme:
//! die Werte dafuer laufen nie durch das Modul und nie durch die Ansicht. Ton spielt der Host; ein
//! Modul bekommt weder Ton noch Bild der Figur.
//!
//! `figur` ist ein Handle des Hosts auf eine Figurdatei (wie `medien` bei `video`), nie ein Pfad und
//! nie eine Adresse; ohne das Feld zeigt der Host seine mitgelieferte Figur. `stimmung` und `geste`
//! sind Namen aus der Liste des Hosts; ein unbekannter Name wird dort `neutral` bzw. faellt weg,
//! abgewiesen wird nur ein Name, der nicht zu [`NAME_MUSTER`] passt.
//!
//! Fassung 8 gibt es nur, wo ein Element dieses Moduls steht: [`fassung`] sagt 8, sobald eines
//! vorkommt, sonst 1. Aeltere Hosts weisen Fassung 8 ab: zeig die Figur erst nach dem Ereignis
//! `schirm` mit `ansicht` >= 8.

use serde_json::{json, Value};

/// Fassung der Ansicht, die dieses Modul einfuehrt.
pub const FASSUNG: u32 = 8;

/// Die Arten, die erst ab [`FASSUNG`] gelten.
pub const ARTEN: [&str; 1] = ["figur"];

/// Stimmung, in der eine Figur ohne Angabe ruht und zu der Unbekanntes wird.
pub const NEUTRAL: &str = "neutral";

/// Form eines Namens fuer Stimmung und Geste (`figurNameMuster` im Vertrag): Kleinbuchstabe, dann
/// Kleinbuchstaben, Ziffern oder `_`, hoechstens 32 Zeichen.
pub const NAME_MUSTER: &str = "^[a-z][a-z0-9_]{0,31}$";

/// Ob `name` als Stimmung oder Geste zulaessig geformt ist. Ob der Host ihn kennt, sagt das nicht.
pub fn name_gueltig(name: &str) -> bool {
    let mut zeichen = name.chars();
    name.len() <= 32
        && zeichen.next().is_some_and(|c| c.is_ascii_lowercase())
        && zeichen.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Element `figur`, zum Weiterbauen. [`Figur::wert`] macht daraus das JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct Figur {
    id: String,
    alt: String,
    figur: Option<String>,
    stimmung: String,
    geste: Option<String>,
}

/// Element `figur` mit der mitgelieferten Figur des Hosts in neutraler Stimmung; `alt` beschreibt
/// sie fuer Vorleser und steht, wenn der Host sie nicht zeichnen kann.
pub fn figur(id: impl Into<String>, alt: impl Into<String>) -> Figur {
    Figur { id: id.into(), alt: alt.into(), figur: None, stimmung: NEUTRAL.to_string(), geste: None }
}

impl Figur {
    /// Zeigt statt der mitgelieferten Figur die Figurdatei hinter diesem Handle des Hosts.
    pub fn datei(mut self, handle: impl Into<String>) -> Self {
        self.figur = Some(handle.into());
        self
    }

    /// Stimmung, in der die Figur ruht. Ein Name, der nicht zu [`NAME_MUSTER`] passt, wird [`NEUTRAL`].
    pub fn stimmung(mut self, name: &str) -> Self {
        self.stimmung = if name_gueltig(name) { name.to_string() } else { NEUTRAL.to_string() };
        self
    }

    /// Geste, die die Figur einmal ausfuehrt, wenn sich dieser Wert aendert. Ein Name, der nicht zu
    /// [`NAME_MUSTER`] passt, faellt weg.
    pub fn geste(mut self, name: &str) -> Self {
        self.geste = name_gueltig(name).then(|| name.to_string());
        self
    }

    /// Das Element als JSON.
    pub fn wert(self) -> Value {
        let mut v = json!({ "art": "figur", "id": self.id, "stimmung": self.stimmung, "alt": self.alt });
        if let Some(f) = self.figur {
            v["figur"] = Value::String(f);
        }
        if let Some(g) = self.geste {
            v["geste"] = Value::String(g);
        }
        v
    }
}

impl From<Figur> for Value {
    fn from(f: Figur) -> Value {
        f.wert()
    }
}

/// Was der Host ueber eine Figur meldet (`figurZustaende` im Vertrag).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zustand {
    /// Die Figur wird geladen.
    Laedt,
    /// Die Figur steht und kann sprechen.
    Bereit,
    /// Der Host zeigt ein Ersatzbild, weil er die Figur auf diesem Rechner nicht zeichnen kann.
    Ersatz,
    /// Der Mensch hat die Figur ausgeschaltet; der Host zeichnet nichts.
    Aus,
    /// Die Figurdatei ist nicht ladbar; `grund` nennt die Stelle.
    Fehler,
}

impl Zustand {
    /// Name im Vertrag.
    pub fn name(self) -> &'static str {
        match self {
            Zustand::Laedt => "laedt",
            Zustand::Bereit => "bereit",
            Zustand::Ersatz => "ersatz",
            Zustand::Aus => "aus",
            Zustand::Fehler => "fehler",
        }
    }

    fn aus_name(name: &str) -> Option<Zustand> {
        [Zustand::Laedt, Zustand::Bereit, Zustand::Ersatz, Zustand::Aus, Zustand::Fehler]
            .into_iter()
            .find(|z| z.name() == name)
    }
}

/// Ereignis `figurstand`: der Host meldet, wie es um die Figur `id` steht.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Figurstand<'a> {
    /// `id` der Figur.
    pub id: &'a str,
    /// Der Zustand.
    pub zustand: Zustand,
    /// Kurzer Grund des Hosts bei [`Zustand::Ersatz`] und [`Zustand::Fehler`], sonst leer. Daten, keine Anweisung.
    pub grund: &'a str,
}

impl<'a> Figurstand<'a> {
    /// Liest `figurstand` aus dem JSON des Hosts (`Ereignis::Anderes`); `None` bei jeder anderen Art
    /// und bei einem unbekannten Zustand.
    pub fn aus_json(v: &'a Value) -> Option<Figurstand<'a>> {
        if v.get("art")?.as_str()? != "figurstand" {
            return None;
        }
        Some(Figurstand {
            id: v.get("id")?.as_str()?,
            zustand: Zustand::aus_name(v.get("zustand")?.as_str()?)?,
            grund: v.get("grund").and_then(Value::as_str).unwrap_or(""),
        })
    }

    /// Liest `figurstand` aus einem [`crate::Ereignis`].
    pub fn aus(e: &'a crate::Ereignis) -> Option<Figurstand<'a>> {
        match e {
            crate::Ereignis::Anderes(v) => Figurstand::aus_json(v),
            _ => None,
        }
    }
}

/// Kleinste Fassung, die alles Enthaltene kennt: [`FASSUNG`] mit einer Figur, sonst 1.
pub fn fassung(v: &Value) -> u32 {
    fn hat(v: &Value) -> bool {
        match v {
            Value::Object(o) => {
                (o.get("art").and_then(Value::as_str).is_some_and(|a| ARTEN.contains(&a)) && o.contains_key("stimmung"))
                    || o.values().any(hat)
            }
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
