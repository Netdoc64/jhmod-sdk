//! Bauer fuer die Ansicht v3 „Medien“ (`docs/ANSICHT.md`): Video, Zeitleiste,
//! Buehne, Textliste und Bildwahl fuer Editoren, die mit Video arbeiten.
//!
//! Das Modul liefert nur Daten, der Host zeichnet. Videobilder laufen nie durch
//! das Modul: es nennt Medien nur ueber einen **Handle** (`<handle>`), den ein
//! Werkzeug des Hosts ausgegeben hat, nie ueber einen Pfad. Zeiten sind ganze
//! Millisekunden, Lagen und Groessen Anteile von 0 bis 1.
//!
//! Was der Mensch im Editor tut, kommt als [`crate::Ereignis::Anderes`]; mit
//! [`Medienereignis::aus`] liest das Modul es typisiert. Ein Modul aendert sein
//! Projekt nur ueber eigene Befehle, nie durch das Ereignis selbst.
//!
//! Fassung 3 gibt es nur, wo ein Element dieses Moduls steht: [`fassung`] sagt
//! 3, sobald eines vorkommt, sonst 1. Ein Modul ohne Medien laeuft so weiter auf
//! jedem Host, der Fassung 1 kennt.

use serde_json::{json, Value};

/// Fassung der Ansicht, die dieses Modul einfuehrt.
pub const FASSUNG: u32 = 3;

/// Die Arten, die erst ab [`FASSUNG`] gelten.
pub const ARTEN: [&str; 5] = ["video", "zeitleiste", "buehne", "textliste", "bildwahl"];

/// Zeichen eines Handles: Buchstaben, Ziffern, `.`, `_`, `-`; vorn ein Buchstabe
/// oder eine Ziffer, kein `..`, hoechstens `idMax` Zeichen. Der Host prueft das
/// ebenso; diese Funktion hilft Tests.
pub fn handle_gueltig(h: &str) -> bool {
    let mut z = h.chars();
    matches!(z.next(), Some(c) if c.is_ascii_alphanumeric())
        && z.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        && !h.contains("..")
}

fn handle_oder_null(h: &Option<String>) -> Value {
    h.clone().map(Value::from).unwrap_or(Value::Null)
}

/// Element `video`: spielt ein Medium ab, mit Abspielkopf und Markierung.
///
/// Ereignisse: [`Medienereignis::Abspielkopf`] (wenn der Mensch anhaelt oder
/// springt, nicht waehrend des Abspielens) und [`Medienereignis::Markiert`].
#[derive(Debug, Clone)]
pub struct Video {
    /// Eindeutig ueber die ganze Ansicht.
    pub id: String,
    /// Handle des Mediums.
    pub medien: String,
    /// Abspielkopf in ms.
    pub position_ms: u64,
    /// Sichtbarer Bereich: Anfang in ms.
    pub von_ms: u64,
    /// Sichtbarer Bereich: Ende in ms (`von_ms <= bis_ms`).
    pub bis_ms: u64,
    /// Markierung `(in_ms, out_ms)`, `in_ms <= out_ms`.
    pub markierung: Option<(u64, u64)>,
}

/// Neues Video ueber den Bereich `von_ms..bis_ms`, Abspielkopf am Anfang.
pub fn video(id: impl Into<String>, medien: impl Into<String>, von_ms: u64, bis_ms: u64) -> Video {
    Video { id: id.into(), medien: medien.into(), position_ms: von_ms, von_ms, bis_ms, markierung: None }
}

impl Video {
    /// Abspielkopf setzen.
    pub fn position(mut self, ms: u64) -> Self {
        self.position_ms = ms;
        self
    }
    /// Markierung setzen.
    pub fn markierung(mut self, in_ms: u64, out_ms: u64) -> Self {
        self.markierung = Some((in_ms, out_ms));
        self
    }
    /// Das Video als JSON-Element.
    pub fn wert(&self) -> Value {
        let mut v = json!({ "art": "video", "id": self.id, "medien": self.medien, "position_ms": self.position_ms,
                            "von_ms": self.von_ms, "bis_ms": self.bis_ms });
        if let Some((i, o)) = self.markierung {
            v["markierung"] = json!({ "in_ms": i, "out_ms": o });
        }
        v
    }
}

/// Ein Abschnitt einer [`Spur`].
#[derive(Debug, Clone)]
pub struct Abschnitt {
    /// Eindeutig in der Spur.
    pub id: String,
    /// Anfang in ms.
    pub von_ms: u64,
    /// Ende in ms (`von_ms <= bis_ms`).
    pub bis_ms: u64,
    /// Beschriftung.
    pub text: String,
    /// Der Mensch darf ihn ziehen und teilen.
    pub ziehbar: bool,
}

/// Neuer Abschnitt, nicht ziehbar.
pub fn abschnitt(id: impl Into<String>, von_ms: u64, bis_ms: u64, text: impl Into<String>) -> Abschnitt {
    Abschnitt { id: id.into(), von_ms, bis_ms, text: text.into(), ziehbar: false }
}

impl Abschnitt {
    /// Ziehbar machen.
    pub fn ziehbar(mut self, ja: bool) -> Self {
        self.ziehbar = ja;
        self
    }
    /// Der Abschnitt als JSON.
    pub fn wert(&self) -> Value {
        json!({ "id": self.id, "von_ms": self.von_ms, "bis_ms": self.bis_ms, "text": self.text, "ziehbar": self.ziehbar })
    }
}

/// Eine Spur der [`Zeitleiste`].
#[derive(Debug, Clone)]
pub struct Spur {
    /// Eindeutig in der Zeitleiste.
    pub id: String,
    /// Beschriftung.
    pub titel: String,
    /// Die Abschnitte (hoechstens `listeMax`).
    pub abschnitte: Vec<Abschnitt>,
}

/// Neue leere Spur.
pub fn spur(id: impl Into<String>, titel: impl Into<String>) -> Spur {
    Spur { id: id.into(), titel: titel.into(), abschnitte: Vec::new() }
}

impl Spur {
    /// Einen Abschnitt hinzufuegen.
    pub fn abschnitt(mut self, a: Abschnitt) -> Self {
        self.abschnitte.push(a);
        self
    }
    /// Die Spur als JSON.
    pub fn wert(&self) -> Value {
        let a: Vec<Value> = self.abschnitte.iter().map(Abschnitt::wert).collect();
        json!({ "id": self.id, "titel": self.titel, "abschnitte": a })
    }
}

/// Element `zeitleiste`: Spuren mit Abschnitten ueber `0..dauer_ms`, darunter
/// optional eine Wellenform (Bild als Handle).
///
/// Ereignisse: [`Medienereignis::Abschnitt`] (gezogen, geteilt) und
/// [`Medienereignis::Abspielkopf`] (Klick auf eine freie Stelle).
#[derive(Debug, Clone)]
pub struct Zeitleiste {
    /// Eindeutig ueber die ganze Ansicht.
    pub id: String,
    /// Laenge in ms (groesser 0).
    pub dauer_ms: u64,
    /// Abspielkopf in ms.
    pub position_ms: u64,
    /// Handle eines Bilds der Wellenform ueber die ganze Dauer.
    pub wellenform: Option<String>,
    /// Die Spuren (hoechstens `listeMax`).
    pub spuren: Vec<Spur>,
}

/// Neue Zeitleiste ohne Spuren.
pub fn zeitleiste(id: impl Into<String>, dauer_ms: u64) -> Zeitleiste {
    Zeitleiste { id: id.into(), dauer_ms, position_ms: 0, wellenform: None, spuren: Vec::new() }
}

impl Zeitleiste {
    /// Abspielkopf setzen.
    pub fn position(mut self, ms: u64) -> Self {
        self.position_ms = ms;
        self
    }
    /// Wellenform setzen.
    pub fn wellenform(mut self, handle: impl Into<String>) -> Self {
        self.wellenform = Some(handle.into());
        self
    }
    /// Eine Spur hinzufuegen.
    pub fn spur(mut self, s: Spur) -> Self {
        self.spuren.push(s);
        self
    }
    /// Die Zeitleiste als JSON-Element.
    pub fn wert(&self) -> Value {
        let s: Vec<Value> = self.spuren.iter().map(Spur::wert).collect();
        json!({ "art": "zeitleiste", "id": self.id, "dauer_ms": self.dauer_ms, "position_ms": self.position_ms,
                "wellenform": handle_oder_null(&self.wellenform), "spuren": s })
    }
}

/// Art eines [`Kasten`]s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KastenArt {
    /// Der Bildausschnitt: Lage und Groesse als Anteile des Mediums.
    Rahmen,
    /// Eine Ebene im Bild: Lage und Groesse als Anteile des Rahmens (des
    /// Ausgabebilds); ohne Rahmen als Anteile des Mediums.
    Ebene,
}

impl KastenArt {
    /// Alle Arten in der Reihenfolge des Vertrags.
    pub const ALLE: [KastenArt; 2] = [KastenArt::Rahmen, KastenArt::Ebene];

    /// Name im JSON.
    pub fn name(self) -> &'static str {
        match self {
            KastenArt::Rahmen => "rahmen",
            KastenArt::Ebene => "ebene",
        }
    }
}

/// Ein Kasten der [`Buehne`]. `x`/`y` ist der Mittelpunkt, `b`/`h` Breite und
/// Hoehe, alles Anteile von 0 bis 1.
#[derive(Debug, Clone)]
pub struct Kasten {
    /// Eindeutig in der Buehne.
    pub id: String,
    /// Rahmen oder Ebene.
    pub art: KastenArt,
    /// Mittelpunkt waagrecht.
    pub x: f64,
    /// Mittelpunkt senkrecht.
    pub y: f64,
    /// Breite.
    pub b: f64,
    /// Hoehe.
    pub h: f64,
    /// Der Mensch darf ihn verschieben und in der Groesse aendern.
    pub verschiebbar: bool,
    /// Handle eines Vorschaubilds (nur Ebenen).
    pub vorschau: Option<String>,
}

/// Neuer Kasten, nicht verschiebbar.
pub fn kasten(id: impl Into<String>, art: KastenArt, x: f64, y: f64, b: f64, h: f64) -> Kasten {
    Kasten { id: id.into(), art, x, y, b, h, verschiebbar: false, vorschau: None }
}

impl Kasten {
    /// Verschiebbar machen.
    pub fn verschiebbar(mut self, ja: bool) -> Self {
        self.verschiebbar = ja;
        self
    }
    /// Vorschaubild setzen.
    pub fn vorschau(mut self, handle: impl Into<String>) -> Self {
        self.vorschau = Some(handle.into());
        self
    }
    /// Der Kasten als JSON.
    pub fn wert(&self) -> Value {
        let mut v = json!({ "id": self.id, "art": self.art.name(), "x": self.x, "y": self.y, "b": self.b, "h": self.h,
                            "verschiebbar": self.verschiebbar });
        if let Some(h) = &self.vorschau {
            v["vorschau"] = h.clone().into();
        }
        v
    }
}

/// Element `buehne`: das Medium am Abspielkopf mit Kaesten darueber, z. B. ein
/// 9:16-Ausschnitt aus einem 16:9-Video und Ebenen darin.
///
/// Ereignis: [`Medienereignis::Kasten`] nach dem Verschieben oder Skalieren.
#[derive(Debug, Clone)]
pub struct Buehne {
    /// Eindeutig ueber die ganze Ansicht.
    pub id: String,
    /// Handle des Mediums.
    pub medien: String,
    /// Gezeigtes Bild in ms.
    pub position_ms: u64,
    /// Seitenverhaeltnis der Ausgabe als `B:H`, z. B. `9:16`.
    pub seitenverhaeltnis: String,
    /// Die Kaesten (hoechstens `listeMax`).
    pub kaesten: Vec<Kasten>,
}

/// Neue Buehne ohne Kaesten.
pub fn buehne(id: impl Into<String>, medien: impl Into<String>, seitenverhaeltnis: impl Into<String>) -> Buehne {
    Buehne {
        id: id.into(),
        medien: medien.into(),
        position_ms: 0,
        seitenverhaeltnis: seitenverhaeltnis.into(),
        kaesten: Vec::new(),
    }
}

impl Buehne {
    /// Gezeigtes Bild setzen.
    pub fn position(mut self, ms: u64) -> Self {
        self.position_ms = ms;
        self
    }
    /// Einen Kasten hinzufuegen.
    pub fn kasten(mut self, k: Kasten) -> Self {
        self.kaesten.push(k);
        self
    }
    /// Die Buehne als JSON-Element.
    pub fn wert(&self) -> Value {
        let k: Vec<Value> = self.kaesten.iter().map(Kasten::wert).collect();
        json!({ "art": "buehne", "id": self.id, "medien": self.medien, "position_ms": self.position_ms,
                "seitenverhaeltnis": self.seitenverhaeltnis, "kaesten": k })
    }
}

/// Ein Eintrag einer [`textliste`], z. B. ein Wort eines Transkripts.
#[derive(Debug, Clone)]
pub struct Eintrag {
    /// Nummer des Eintrags; im JSON als Text (`id`), im Ereignis als Zahl (`index`).
    pub index: u64,
    /// Zeit in ms.
    pub von_ms: u64,
    /// Der Text.
    pub text: String,
    /// Vom Menschen geaendert (der Host hebt ihn hervor).
    pub geaendert: bool,
}

/// Neuer Eintrag, nicht geaendert.
pub fn eintrag(index: u64, von_ms: u64, text: impl Into<String>) -> Eintrag {
    Eintrag { index, von_ms, text: text.into(), geaendert: false }
}

impl Eintrag {
    /// Als geaendert markieren.
    pub fn geaendert(mut self, ja: bool) -> Self {
        self.geaendert = ja;
        self
    }
    /// Der Eintrag als JSON.
    pub fn wert(&self) -> Value {
        json!({ "id": self.index.to_string(), "von_ms": self.von_ms, "text": self.text, "geaendert": self.geaendert })
    }
}

/// Element `textliste`: Eintraege mit Zeit, direkt editierbar.
///
/// Ereignisse: [`Medienereignis::Wort`] nach einer Aenderung und
/// [`Medienereignis::Abspielkopf`] beim Klick auf die Zeit.
pub fn textliste(id: impl Into<String>, eintraege: &[Eintrag]) -> Value {
    let e: Vec<Value> = eintraege.iter().map(Eintrag::wert).collect();
    json!({ "art": "textliste", "id": id.into(), "eintraege": e })
}

/// Ein Objekt der [`bildwahl`].
#[derive(Debug, Clone)]
pub struct Objekt {
    /// Eindeutig in der Bildwahl.
    pub id: String,
    /// Beschriftung.
    pub text: String,
    /// Handle eines Vorschaubilds.
    pub vorschau: Option<String>,
}

/// Neues Objekt ohne Vorschau.
pub fn objekt(id: impl Into<String>, text: impl Into<String>) -> Objekt {
    Objekt { id: id.into(), text: text.into(), vorschau: None }
}

impl Objekt {
    /// Vorschaubild setzen.
    pub fn vorschau(mut self, handle: impl Into<String>) -> Self {
        self.vorschau = Some(handle.into());
        self
    }
    /// Das Objekt als JSON.
    pub fn wert(&self) -> Value {
        let mut v = json!({ "id": self.id, "text": self.text });
        if let Some(h) = &self.vorschau {
            v["vorschau"] = h.clone().into();
        }
        v
    }
}

/// Element `bildwahl`: ein Raster aus Objekten mit Vorschaubild.
///
/// Ereignis: [`Medienereignis::Gewaehlt`].
pub fn bildwahl(id: impl Into<String>, objekte: &[Objekt]) -> Value {
    let o: Vec<Value> = objekte.iter().map(Objekt::wert).collect();
    json!({ "art": "bildwahl", "id": id.into(), "objekte": o })
}

/// Was der Mensch an einem [`Abschnitt`] getan hat.
#[derive(Debug, Clone, PartialEq)]
pub enum Aktion {
    /// Verschoben oder an einem Rand gezogen; die neuen Grenzen.
    Gezogen {
        /// Neuer Anfang in ms.
        von_ms: u64,
        /// Neues Ende in ms.
        bis_ms: u64,
    },
    /// Bei `bei_ms` (absolut in der Zeitleiste) geteilt.
    Geteilt {
        /// Teilungspunkt in ms.
        bei_ms: u64,
    },
}

/// Ein Ereignis der Ansicht v3. Der Host schickt es als
/// [`crate::Ereignis::Anderes`]; [`Medienereignis::aus`] liest es.
#[derive(Debug, Clone, PartialEq)]
pub enum Medienereignis {
    /// Der Mensch hat angehalten, gesprungen oder eine Zeit angeklickt.
    Abspielkopf {
        /// `id` des Elements.
        id: String,
        /// Neue Zeit in ms.
        position_ms: u64,
    },
    /// Die Markierung eines Videos.
    Markiert {
        /// `id` des Videos.
        id: String,
        /// Anfang in ms.
        in_ms: u64,
        /// Ende in ms.
        out_ms: u64,
    },
    /// Ein Abschnitt einer Zeitleiste.
    Abschnitt {
        /// `id` der Zeitleiste.
        id: String,
        /// `id` der Spur.
        spur: String,
        /// `id` des Abschnitts.
        abschnitt: String,
        /// Was geschah.
        aktion: Aktion,
    },
    /// Ein Kasten der Buehne wurde verschoben oder skaliert.
    Kasten {
        /// `id` der Buehne.
        id: String,
        /// `id` des Kastens.
        kasten: String,
        /// Neuer Mittelpunkt waagrecht.
        x: f64,
        /// Neuer Mittelpunkt senkrecht.
        y: f64,
        /// Neue Breite.
        b: f64,
        /// Neue Hoehe.
        h: f64,
    },
    /// Ein Eintrag einer Textliste wurde geaendert.
    Wort {
        /// `id` der Textliste.
        id: String,
        /// [`Eintrag::index`].
        index: u64,
        /// Neuer Text.
        text: String,
    },
    /// Ein Objekt einer Bildwahl wurde gewaehlt.
    Gewaehlt {
        /// `id` der Bildwahl.
        id: String,
        /// `id` des Objekts.
        objekt: String,
    },
}

impl Medienereignis {
    /// Liest ein Ereignis der Ansicht v3 aus [`crate::Ereignis::Anderes`].
    /// `None` bei jeder anderen Art und bei fehlenden oder falschen Feldern.
    pub fn aus(e: &crate::Ereignis) -> Option<Medienereignis> {
        match e {
            crate::Ereignis::Anderes(v) => Medienereignis::aus_json(v),
            _ => None,
        }
    }

    /// Liest ein Ereignis der Ansicht v3 aus dem JSON des Hosts.
    pub fn aus_json(v: &Value) -> Option<Medienereignis> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        let ms = |k: &str| v.get(k).and_then(Value::as_u64);
        let anteil = |k: &str| v.get(k).and_then(Value::as_f64).filter(|x| (0.0..=1.0).contains(x));
        let id = s("id")?;
        Some(match v.get("art")?.as_str()? {
            "abspielkopf" => Medienereignis::Abspielkopf { id, position_ms: ms("position_ms")? },
            "markiert" => Medienereignis::Markiert { id, in_ms: ms("in_ms")?, out_ms: ms("out_ms")? },
            "abschnitt" => {
                let aktion = match v.get("aktion")?.as_str()? {
                    "gezogen" => Aktion::Gezogen { von_ms: ms("von_ms")?, bis_ms: ms("bis_ms")? },
                    "geteilt" => Aktion::Geteilt { bei_ms: ms("bei_ms")? },
                    _ => return None,
                };
                Medienereignis::Abschnitt { id, spur: s("spur")?, abschnitt: s("abschnitt")?, aktion }
            }
            "kasten" => Medienereignis::Kasten {
                id,
                kasten: s("kasten")?,
                x: anteil("x")?,
                y: anteil("y")?,
                b: anteil("b")?,
                h: anteil("h")?,
            },
            "wort" => Medienereignis::Wort { id, index: ms("index")?, text: s("text")? },
            "gewaehlt" => Medienereignis::Gewaehlt { id, objekt: s("objekt")? },
            _ => return None,
        })
    }
}

/// [`FASSUNG`], wenn irgendwo ein Element aus [`ARTEN`] steht, sonst 1.
pub fn fassung(v: &Value) -> u32 {
    fn hat(v: &Value) -> bool {
        match v {
            Value::Object(o) => {
                o.get("art").and_then(Value::as_str).is_some_and(|a| ARTEN.contains(&a)) || o.values().any(hat)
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
