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
//! `werte` (ab Fassung 9) ist eine angepasste Figur: Werte auf der mitgelieferten Figur des Hosts.
//! Es ist ein JSON-Objekt und Daten; der Host prueft es mit seinem eigenen Pruefer und fuehrt nichts
//! daraus aus. Die Form legt das Figurformat fest (Repo jhmod-figur), nicht dieses SDK.
//!
//! Fassung 8 gibt es nur, wo ein Element dieses Moduls steht: [`fassung`] sagt 8, sobald eines
//! vorkommt (9, wenn es `werte` traegt), sonst 1. Aeltere Hosts weisen Fassung 8 ab: zeig die Figur erst nach dem Ereignis
//! `schirm` mit `ansicht` >= 8.

use serde_json::{json, Value};

/// Fassung der Ansicht, die dieses Modul einfuehrt.
pub const FASSUNG: u32 = 8;

/// Ab dieser Fassung gibt es das Feld `werte` (angepasste Figur).
pub const FASSUNG_WERTE: u32 = 9;

/// Groesste angepasste Figur als JSON-Text in Bytes (`figurWerteMaxBytes` im Vertrag).
pub const WERTE_MAX_BYTES: usize = 8192;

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
    werte: Option<Value>,
    stimmung: String,
    geste: Option<String>,
}

/// Element `figur` mit der mitgelieferten Figur des Hosts in neutraler Stimmung; `alt` beschreibt
/// sie fuer Vorleser und steht, wenn der Host sie nicht zeichnen kann.
pub fn figur(id: impl Into<String>, alt: impl Into<String>) -> Figur {
    Figur { id: id.into(), alt: alt.into(), figur: None, werte: None, stimmung: NEUTRAL.to_string(), geste: None }
}

impl Figur {
    /// Zeigt statt der mitgelieferten Figur die Figurdatei hinter diesem Handle des Hosts. Eine
    /// angepasste Figur ([`Figur::werte`]) faellt dabei weg: beides zusammen weist der Host ab.
    pub fn datei(mut self, handle: impl Into<String>) -> Self {
        self.figur = Some(handle.into());
        self.werte = None;
        self
    }

    /// Zeigt die mitgelieferte Figur des Hosts mit diesen Werten (angepasste Figur). **Ab
    /// [`FASSUNG_WERTE`]:** erst nennen, wenn der Host mit `schirm` mindestens diese Fassung meldet.
    /// Was kein Objekt ist oder als Text groesser als [`WERTE_MAX_BYTES`], faellt weg; ebenso eine
    /// zuvor genannte Figurdatei.
    pub fn werte(mut self, werte: Value) -> Self {
        if werte.is_object() && werte.to_string().len() <= WERTE_MAX_BYTES {
            self.werte = Some(werte);
            self.figur = None;
        }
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
        if let Some(w) = self.werte {
            v["werte"] = w;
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

/// Kleinste Fassung, die alles Enthaltene kennt: [`FASSUNG`] mit einer Figur, [`FASSUNG_WERTE`], wenn
/// sie `werte` traegt, sonst 1.
pub fn fassung(v: &Value) -> u32 {
    match v {
        Value::Object(o)
            if o.get("art").and_then(Value::as_str).is_some_and(|a| ARTEN.contains(&a))
                && o.contains_key("stimmung") =>
        {
            if o.contains_key("werte") {
                FASSUNG_WERTE
            } else {
                FASSUNG
            }
        }
        Value::Object(o) => o.values().map(fassung).max().unwrap_or(1),
        Value::Array(a) => a.iter().map(fassung).max().unwrap_or(1),
        _ => 1,
    }
}
