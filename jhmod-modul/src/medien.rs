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
//!
//! Ab Fassung 10 ([`FASSUNG_BILD`]) tragen `video` und `buehne` optional das Feld
//! `bild`: wie der Host das Bild sofort zeigt (Farbe, Unschaerfe, Graustufen,
//! Negativ, Vignette, Spiegeln, beim Video ein Ausschnitt mit Schluesseln). Nur
//! Zahlen in festen Bereichen ([`BILD_BEREICHE`]), nie Stilangaben als Text. Ein
//! aelterer Host weist Fassung 10 ab: nenne `bild` erst, wenn das Ereignis
//! `schirm` mindestens [`FASSUNG_BILD`] meldet.

use serde_json::{json, Value};

/// Fassung der Ansicht, die dieses Modul einfuehrt.
pub const FASSUNG: u32 = 3;

/// Die Arten, die erst ab [`FASSUNG`] gelten.
pub const ARTEN: [&str; 5] = ["video", "zeitleiste", "buehne", "textliste", "bildwahl"];

/// Ab dieser Fassung gibt es das Feld `bild` an `video` und `buehne`.
pub const FASSUNG_BILD: u32 = 10;

/// Zahlenfelder von [`Bild`] mit kleinstem und groesstem Wert (`medienBildBereiche` im Vertrag).
/// Neutral sind `helligkeit` 0, `kontrast` 1, `saettigung` 1, `farbtemperatur` 6500 und alle uebrigen 0.
pub const BILD_BEREICHE: [(&str, f64, f64); 8] = [
    ("helligkeit", -1.0, 1.0),
    ("kontrast", 0.0, 3.0),
    ("saettigung", 0.0, 3.0),
    ("farbtemperatur", 1000.0, 40000.0),
    ("unschaerfe", 0.0, 0.1),
    ("graustufen", 0.0, 1.0),
    ("negativ", 0.0, 1.0),
    ("vignette", 0.0, 1.0),
];

/// Ein Schluessel des Ausschnitts: zur Zeit `t_ms` (Zeit des Mediums) zeigt der Host nur den Kasten mit Mittelpunkt
/// `x`/`y` und Groesse `b`/`h` (Anteile des Mediums). Zwischen zwei Schluesseln verschiebt er linear.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ausschnitt {
    /// Zeit des Mediums in ms.
    pub t_ms: u64,
    /// Mittelpunkt waagrecht.
    pub x: f64,
    /// Mittelpunkt senkrecht.
    pub y: f64,
    /// Breite (groesser 0).
    pub b: f64,
    /// Hoehe (groesser 0).
    pub h: f64,
}

/// Wie der Host das Bild eines `video` oder einer `buehne` zeigt (Feld `bild`, ab [`FASSUNG_BILD`]). Eine Vorschau,
/// kein Render: der Host naehert an, was er schnell zeichnen kann. Leere Felder aendern nichts.
///
/// Reihenfolge im Host: Ausschnitt, Farbe (Helligkeit, Kontrast, Saettigung, dann Farbtemperatur), Unschaerfe,
/// Graustufen, Negativ, Spiegeln, zuletzt die Vignette.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bild {
    werte: Vec<(&'static str, f64)>,
    spiegeln: bool,
    ausschnitt: Vec<Ausschnitt>,
}

/// Neues leeres Bild (aendert nichts).
pub fn bild() -> Bild {
    Bild::default()
}

impl Bild {
    /// Setzt ein Zahlenfeld aus [`BILD_BEREICHE`], auf seinen Bereich beschnitten. Unbekannte Namen und Werte, die
    /// keine Zahl sind, aendern nichts.
    pub fn setzen(mut self, name: &str, x: f64) -> Self {
        let Some(&(n, min, max)) = BILD_BEREICHE.iter().find(|(n, _, _)| *n == name) else { return self };
        if !x.is_finite() {
            return self;
        }
        self.werte.retain(|(k, _)| *k != n);
        self.werte.push((n, x.clamp(min, max)));
        self
    }
    /// Helligkeit, zum Bild addiert (-1 bis 1, neutral 0).
    pub fn helligkeit(self, x: f64) -> Self {
        self.setzen("helligkeit", x)
    }
    /// Kontrast um das mittlere Grau (0 bis 3, neutral 1).
    pub fn kontrast(self, x: f64) -> Self {
        self.setzen("kontrast", x)
    }
    /// Saettigung (0 bis 3, neutral 1; 0 ist grau).
    pub fn saettigung(self, x: f64) -> Self {
        self.setzen("saettigung", x)
    }
    /// Farbtemperatur in Kelvin (1000 bis 40000, neutral 6500; weniger ist waermer), Helligkeit bleibt.
    pub fn farbtemperatur(self, kelvin: f64) -> Self {
        self.setzen("farbtemperatur", kelvin)
    }
    /// Weichzeichnen: Staerke (Sigma) als Anteil der gezeigten Bildbreite (0 bis 0,1).
    pub fn unschaerfe(self, x: f64) -> Self {
        self.setzen("unschaerfe", x)
    }
    /// Graustufen (0 bis 1).
    pub fn graustufen(self, x: f64) -> Self {
        self.setzen("graustufen", x)
    }
    /// Negativ (0 bis 1).
    pub fn negativ(self, x: f64) -> Self {
        self.setzen("negativ", x)
    }
    /// Abgedunkelte Raender (0 bis 1).
    pub fn vignette(self, x: f64) -> Self {
        self.setzen("vignette", x)
    }
    /// Waagrecht spiegeln. Nur am `video`; an der `buehne` laesst der Bauer es weg, die Kaesten gelten dort im
    /// ungespiegelten Medium.
    pub fn spiegeln(mut self, ja: bool) -> Self {
        self.spiegeln = ja;
        self
    }
    /// Einen Schluessel des Ausschnitts setzen (nur am `video`). Lagen werden auf 0 bis 1 beschnitten, Groessen auf
    /// mehr als 0 bis 1; ein Schluessel zur selben Zeit ersetzt den alten. Die Schluessel stehen nach der Zeit.
    pub fn ausschnitt(mut self, t_ms: u64, x: f64, y: f64, b: f64, h: f64) -> Self {
        let anteil = |v: f64, min: f64| if v.is_finite() { v.clamp(min, 1.0) } else { 0.5 };
        let k = Ausschnitt { t_ms, x: anteil(x, 0.0), y: anteil(y, 0.0), b: anteil(b, 0.001), h: anteil(h, 0.001) };
        self.ausschnitt.retain(|a| a.t_ms != t_ms);
        self.ausschnitt.push(k);
        self.ausschnitt.sort_by_key(|a| a.t_ms);
        self
    }
    /// Die Schluessel des Ausschnitts.
    pub fn ausschnitte(&self) -> &[Ausschnitt] {
        &self.ausschnitt
    }
    /// Wert eines Zahlenfelds, wenn gesetzt.
    pub fn zahl(&self, name: &str) -> Option<f64> {
        self.werte.iter().find(|(k, _)| *k == name).map(|(_, v)| *v)
    }
    /// Nichts gesetzt: dann bleibt das Feld weg.
    pub fn leer(&self) -> bool {
        self.werte.is_empty() && !self.spiegeln && self.ausschnitt.is_empty()
    }
    /// Ohne Ausschnitt und Spiegeln, wie an der `buehne`.
    pub fn ohne_lage(mut self) -> Self {
        self.spiegeln = false;
        self.ausschnitt.clear();
        self
    }
    /// Das Bild als JSON. `ausschnitt` hoechstens `listeMax` Schluessel (`grenzen.ansicht` im Vertrag): darueber
    /// weist der Host ab, der Aufrufer duennt vorher aus.
    pub fn wert(&self) -> Value {
        let mut v = serde_json::Map::new();
        for (k, x) in &self.werte {
            v.insert((*k).to_string(), json!(x));
        }
        if self.spiegeln {
            v.insert("spiegeln".into(), json!(true));
        }
        if !self.ausschnitt.is_empty() {
            let a: Vec<Value> = self
                .ausschnitt
                .iter()
                .map(|a| json!({ "t_ms": a.t_ms, "x": a.x, "y": a.y, "b": a.b, "h": a.h }))
                .collect();
            v.insert("ausschnitt".into(), Value::Array(a));
        }
        Value::Object(v)
    }
}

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
    /// Wie das Bild aussieht (ab [`FASSUNG_BILD`]); `None` oder leer: wie das Medium.
    pub bild: Option<Bild>,
}

/// Neues Video ueber den Bereich `von_ms..bis_ms`, Abspielkopf am Anfang.
pub fn video(id: impl Into<String>, medien: impl Into<String>, von_ms: u64, bis_ms: u64) -> Video {
    Video { id: id.into(), medien: medien.into(), position_ms: von_ms, von_ms, bis_ms, markierung: None, bild: None }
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
    /// Aussehen des Bilds setzen (**ab [`FASSUNG_BILD`]**: erst nennen, wenn `schirm` mindestens diese Fassung
    /// meldet). Ein leeres Bild laesst das Feld weg.
    pub fn bild(mut self, b: Bild) -> Self {
        self.bild = (!b.leer()).then_some(b);
        self
    }
    /// Das Video als JSON-Element.
    pub fn wert(&self) -> Value {
        let mut v = json!({ "art": "video", "id": self.id, "medien": self.medien, "position_ms": self.position_ms,
                            "von_ms": self.von_ms, "bis_ms": self.bis_ms });
        if let Some((i, o)) = self.markierung {
            v["markierung"] = json!({ "in_ms": i, "out_ms": o });
        }
        if let Some(b) = self.bild.as_ref().filter(|b| !b.leer()) {
            v["bild"] = b.wert();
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
    /// Wie das Bild aussieht (ab [`FASSUNG_BILD`]), ohne Ausschnitt und Spiegeln.
    pub bild: Option<Bild>,
}

/// Neue Buehne ohne Kaesten.
pub fn buehne(id: impl Into<String>, medien: impl Into<String>, seitenverhaeltnis: impl Into<String>) -> Buehne {
    Buehne {
        id: id.into(),
        medien: medien.into(),
        position_ms: 0,
        seitenverhaeltnis: seitenverhaeltnis.into(),
        kaesten: Vec::new(),
        bild: None,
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
    /// Aussehen des Bilds setzen (**ab [`FASSUNG_BILD`]**). Ausschnitt und Spiegeln fallen weg: die Kaesten gelten
    /// im ganzen, ungespiegelten Medium.
    pub fn bild(mut self, b: Bild) -> Self {
        let b = b.ohne_lage();
        self.bild = (!b.leer()).then_some(b);
        self
    }
    /// Die Buehne als JSON-Element.
    pub fn wert(&self) -> Value {
        let k: Vec<Value> = self.kaesten.iter().map(Kasten::wert).collect();
        let mut v = json!({ "art": "buehne", "id": self.id, "medien": self.medien, "position_ms": self.position_ms,
                "seitenverhaeltnis": self.seitenverhaeltnis, "kaesten": k });
        if let Some(b) = self.bild.as_ref().filter(|b| !b.leer()) {
            v["bild"] = b.wert();
        }
        v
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

/// [`FASSUNG_BILD`], wenn ein `video` oder eine `buehne` das Feld `bild` traegt, [`FASSUNG`], wenn irgendwo ein
/// Element aus [`ARTEN`] steht, sonst 1.
pub fn fassung(v: &Value) -> u32 {
    match v {
        Value::Object(o) => {
            let art = o.get("art").and_then(Value::as_str);
            let eigen = match art {
                Some("video" | "buehne") if o.contains_key("bild") => FASSUNG_BILD,
                Some(a) if ARTEN.contains(&a) => FASSUNG,
                _ => 1,
            };
            o.values().map(fassung).fold(eigen, u32::max)
        }
        Value::Array(a) => a.iter().map(fassung).max().unwrap_or(1),
        _ => 1,
    }
}
