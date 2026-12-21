//! Bauer fuer den Baukasten der Ansicht 11 (`docs/ANSICHT.md`, Abschnitt „Fassung 11: Baukasten“).
//!
//! Damit sieht ein Modul aus wie eine frei gebaute Web-Anwendung, ohne eine Zeile HTML: ein Rahmen mit
//! Kopfzeile, Pfad und Hauptaktionen, Reiter oder Seitenleiste, Werkzeugleiste, Meldungen, die von selbst
//! verschwinden ([`Oberflaeche`]); Layout ([`spalten`], [`raster`], [`teiler`], [`Karte`], [`trenner`]);
//! Daten ([`Tabelle`], [`Liste`]); Zustaende ([`leer`], [`fortschritt`], [`schritte`]); [`avatar`],
//! [`knopfgruppe`] und Knoepfe mit Zeichen, Tastenkuerzel, Grund fuers Aus, Ladezustand und Menue
//! ([`Aktion`], ueber [`AlsAktion`] an jedem [`Knopf`]).
//!
//! Aussehen, Abstaende, hell und dunkel, Tastatur und Vorleser gehoeren dem Host. Das Modul nennt nur, was
//! wo steht. Ein Host, der Fassung 11 nicht kennt, weist die ganze Ansicht ab: zeig den Baukasten erst,
//! wenn das Ereignis `schirm` mindestens [`FASSUNG_BAUKASTEN`] nennt ([`host_kann`]), sonst die einfache
//! Ansicht.

use serde_json::{json, Map, Value};

use crate::ansicht::{Ansicht, Knopf, Stil, Ton};

/// Fassung der Ansicht, ab der es den Baukasten gibt.
pub const FASSUNG_BAUKASTEN: u32 = 11;

/// Arten, die erst ab [`FASSUNG_BAUKASTEN`] gelten.
pub const ARTEN: [&str; 12] = [
    "spalten",
    "raster",
    "teiler",
    "karte",
    "trenner",
    "tabelle",
    "liste",
    "leer",
    "fortschritt",
    "schritte",
    "avatar",
    "knopfgruppe",
];

/// Namen der Zeichen (`symbole` im Vertrag). Gezeichnet werden sie vom Host im Stil des Designs.
pub const ZEICHEN: [&str; 68] = [
    "blitz",
    "uhr",
    "ablauf",
    "welt",
    "weiche",
    "stift",
    "filter",
    "teilen",
    "sammeln",
    "zahl",
    "zusammen",
    "modul",
    "nachricht",
    "glocke",
    "datei",
    "frage",
    "plus",
    "minus",
    "schliessen",
    "haken",
    "pfeil_links",
    "pfeil_rechts",
    "pfeil_hoch",
    "pfeil_runter",
    "winkel_rechts",
    "winkel_runter",
    "mehr",
    "menue",
    "suche",
    "zahnrad",
    "regler",
    "loeschen",
    "kopieren",
    "herunterladen",
    "hochladen",
    "aktualisieren",
    "abspielen",
    "pause",
    "stopp",
    "schere",
    "film",
    "bild",
    "musik",
    "ordner",
    "stern",
    "herz",
    "info",
    "warnung",
    "fehler",
    "nutzer",
    "nutzer_viele",
    "link",
    "schloss",
    "auge",
    "sortieren",
    "liste",
    "raster",
    "kalender",
    "zurueck",
    "vor",
    "export",
    "haus",
    "ki",
    "mikrofon",
    "schrift",
    "farbe",
    "ebenen",
    "werkzeug",
];

/// Kennt der Host den Baukasten? `schirm` ist die Fassung aus dem Ereignis `schirm` (0, solange keins kam).
pub fn host_kann(schirm: u32) -> bool {
    schirm >= FASSUNG_BAUKASTEN
}

/// Ist `name` ein Zeichen des Baukastens?
pub fn zeichen_gueltig(name: &str) -> bool {
    ZEICHEN.contains(&name)
}

/// Passt `k` als Tastenkuerzel, etwa `Strg+S`, `Umschalt+N`, `Entf`, `F2` (`kuerzelMuster` im Vertrag)?
pub fn kuerzel_gueltig(k: &str) -> bool {
    let teile: Vec<&str> = k.split('+').collect();
    let (taste, vorn) = match teile.split_last() {
        Some(x) => x,
        None => return false,
    };
    if vorn.len() > 3 || !vorn.iter().all(|t| matches!(*t, "Strg" | "Alt" | "Umschalt")) {
        return false;
    }
    let einzeln = taste.len() == 1 && taste.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    let f = taste.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| (1..=12).contains(&n))
        && !taste[1..].starts_with('0');
    einzeln || f || matches!(*taste, "Entf" | "Eingabe" | "Pos1" | "Ende" | "Leertaste")
}

fn setze(o: &mut Map<String, Value>, k: &str, v: impl Into<Value>) {
    o.insert(k.into(), v.into());
}

fn obj(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(o) => o,
        _ => Map::new(),
    }
}

// ---------------------------------------------------------------- Knopf mit Baukasten-Feldern

/// Ein Knopf der Fassung 11: [`Knopf`] plus Zeichen, Kuerzel, Ladezustand, Grund fuers Aus, Umschalter und Menue.
/// Entsteht aus jedem Knopf ueber [`AlsAktion`]: `knopf("speichern", "Speichern").haupt().symbol("haken")`.
#[derive(Debug, Clone)]
pub struct Aktion {
    /// Der gewoehnliche Knopf (id, Text, Stil, aus, hilfe, nachfrage).
    pub knopf: Knopf,
    /// Zeichen aus [`ZEICHEN`].
    pub symbol: Option<String>,
    /// Nur das Zeichen zeigen; der Text bleibt fuer Vorleser und erscheint als Tipp.
    pub nur_symbol: bool,
    /// Tastenkuerzel, etwa `Strg+S`.
    pub kuerzel: Option<String>,
    /// Laeuft gerade: der Host zeigt einen Kreisel und sperrt den Knopf.
    pub laedt: bool,
    /// Warum der Knopf aus ist; der Host zeigt den Satz bei Maus, Fokus und Antippen.
    pub grund: Option<String>,
    /// Umschalter: an oder aus (`aria-pressed`). `None`: kein Umschalter.
    pub gewaehlt: Option<bool>,
    /// Ein Menue, das der Knopf aufklappt; der Knopf selbst meldet dann nichts.
    pub menue: Vec<Aktion>,
}

/// Macht aus einem [`Knopf`] eine [`Aktion`] und setzt deren Felder.
pub trait AlsAktion: Sized {
    /// Die Aktion.
    fn aktion(self) -> Aktion;
    /// Zeichen davor. Ein unbekannter Name wird weggelassen.
    fn symbol(self, name: &str) -> Aktion {
        let mut a = self.aktion();
        a.symbol = zeichen_gueltig(name).then(|| name.to_string());
        a
    }
    /// Nur das Zeichen zeigen, der Text wird zum Tipp. Ein unbekannter Name laesst den Text stehen.
    fn nur_symbol(self, name: &str) -> Aktion {
        let mut a = self.symbol(name);
        a.nur_symbol = a.symbol.is_some();
        a
    }
    /// Tastenkuerzel. Ein ungueltiges wird weggelassen ([`kuerzel_gueltig`]).
    fn kuerzel(self, k: &str) -> Aktion {
        let mut a = self.aktion();
        a.kuerzel = kuerzel_gueltig(k).then(|| k.to_string());
        a
    }
    /// Laeuft gerade.
    fn laedt(self, ja: bool) -> Aktion {
        let mut a = self.aktion();
        a.laedt = ja;
        a
    }
    /// Aus, mit einem Satz, warum. Kein Knopf ohne Antwort: der Host zeigt ihn beim Klick.
    fn aus_weil(self, grund: impl Into<String>) -> Aktion {
        let mut a = self.aktion();
        a.knopf.aus = true;
        a.grund = Some(grund.into());
        a
    }
    /// Umschalter mit Stand.
    fn gewaehlt(self, an: bool) -> Aktion {
        let mut a = self.aktion();
        a.gewaehlt = Some(an);
        a
    }
    /// Menue mit diesen Punkten (ohne eigenes Menue).
    fn menue(self, punkte: Vec<Aktion>) -> Aktion {
        let mut a = self.aktion();
        a.menue = punkte
            .into_iter()
            .map(|mut p| {
                p.menue.clear();
                p
            })
            .collect();
        a
    }
}

impl AlsAktion for Knopf {
    fn aktion(self) -> Aktion {
        Aktion {
            knopf: self,
            symbol: None,
            nur_symbol: false,
            kuerzel: None,
            laedt: false,
            grund: None,
            gewaehlt: None,
            menue: Vec::new(),
        }
    }
}

impl AlsAktion for Aktion {
    fn aktion(self) -> Aktion {
        self
    }
}

impl From<Knopf> for Aktion {
    fn from(k: Knopf) -> Aktion {
        k.aktion()
    }
}

impl Aktion {
    /// Als Hauptaktion zeigen.
    pub fn haupt(mut self) -> Self {
        self.knopf.stil = Stil::Haupt;
        self
    }
    /// Gefaehrlich: der Host fragt mit `nachfrage`, bevor das Ereignis kommt.
    pub fn gefahr(mut self, nachfrage: impl Into<String>) -> Self {
        self.knopf = self.knopf.gefahr(nachfrage);
        self
    }
    /// Erklaerung beim Zeigen.
    pub fn hilfe(mut self, h: impl Into<String>) -> Self {
        self.knopf = self.knopf.hilfe(h);
        self
    }
    /// Abschalten ohne Grund (lieber [`AlsAktion::aus_weil`]).
    pub fn aus(mut self, aus: bool) -> Self {
        self.knopf.aus = aus;
        self
    }
    /// Die Aktion als JSON-Element `knopf`.
    pub fn wert(&self) -> Value {
        let mut o = obj(self.knopf.wert());
        if let Some(s) = &self.symbol {
            setze(&mut o, "symbol", s.clone());
            if self.nur_symbol {
                setze(&mut o, "nur_symbol", true);
            }
        }
        if let Some(k) = &self.kuerzel {
            setze(&mut o, "kuerzel", k.clone());
        }
        if self.laedt {
            setze(&mut o, "laedt", true);
        }
        if let Some(g) = &self.grund {
            setze(&mut o, "grund", g.clone());
        }
        if let Some(g) = self.gewaehlt {
            setze(&mut o, "gewaehlt", g);
        }
        if !self.menue.is_empty() {
            setze(&mut o, "menue", aktionen(&self.menue));
        }
        Value::Object(o)
    }
}

/// Mehrere Aktionen als JSON-Liste.
pub fn aktionen(a: &[Aktion]) -> Vec<Value> {
    a.iter().map(Aktion::wert).collect()
}

/// Element `marke` mit Zeichen (Abzeichen, Badge).
pub fn abzeichen(text: impl Into<String>, ton: Ton, symbol: &str) -> Value {
    let mut v = crate::ansicht::marke(text, ton);
    if zeichen_gueltig(symbol) {
        v["symbol"] = symbol.into();
    }
    v
}

// ---------------------------------------------------------------- Layout

/// Senkrechte Ausrichtung der Spalten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ausrichtung {
    /// Oben buendig.
    Oben,
    /// Mittig.
    Mitte,
    /// Unten buendig.
    Unten,
}

impl Ausrichtung {
    fn name(self) -> &'static str {
        match self {
            Ausrichtung::Oben => "oben",
            Ausrichtung::Mitte => "mitte",
            Ausrichtung::Unten => "unten",
        }
    }
}

/// Element `spalten`: gleich breite Spalten nebeneinander, auf schmalen Schirmen untereinander.
pub fn spalten(kinder: Vec<Value>) -> Value {
    json!({ "art": "spalten", "kinder": kinder })
}

/// Element `spalten` mit Gewichten (1 bis 12), etwa `[(2, links), (1, rechts)]`.
pub fn spalten_gewichtet(teile: Vec<(u8, Value)>, ausrichtung: Ausrichtung) -> Value {
    let gewichte: Vec<u8> = teile.iter().map(|(g, _)| (*g).clamp(1, 12)).collect();
    let kinder: Vec<Value> = teile.into_iter().map(|(_, v)| v).collect();
    json!({ "art": "spalten", "kinder": kinder, "gewichte": gewichte, "ausrichtung": ausrichtung.name() })
}

/// Mindestbreite der Zellen eines [`raster`]s (Masse aus dem Design).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Breite {
    /// Viele kleine Kacheln.
    Schmal,
    /// Gewoehnlich.
    Mittel,
    /// Wenige breite Karten.
    Breit,
}

impl Breite {
    fn raster(self) -> &'static str {
        match self {
            Breite::Schmal => "schmal",
            Breite::Mittel => "mittel",
            Breite::Breit => "breit",
        }
    }
    fn dialog(self) -> &'static str {
        match self {
            Breite::Schmal => "schmal",
            Breite::Mittel => "normal",
            Breite::Breit => "breit",
        }
    }
}

/// Element `raster`: so viele Spalten, wie in die Breite passen.
pub fn raster(breite: Breite, kinder: Vec<Value>) -> Value {
    json!({ "art": "raster", "kinder": kinder, "breite": breite.raster() })
}

/// Richtung eines [`teiler`]s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Richtung {
    /// Nebeneinander, der Griff steht senkrecht.
    Waagrecht,
    /// Untereinander.
    Senkrecht,
}

/// Element `teiler`: zwei Bereiche, deren Grenze der Mensch zieht. `anteil` (0,1 bis 0,9) ist die Groesse des
/// ersten Bereichs; was der Mensch zieht, behaelt der Host, solange das Modul `anteil` nicht aendert.
pub fn teiler(id: impl Into<String>, richtung: Richtung, anteil: f64, erster: Value, zweiter: Value) -> Value {
    let r = if richtung == Richtung::Waagrecht { "waagrecht" } else { "senkrecht" };
    let a = if anteil.is_finite() { (anteil.clamp(0.1, 0.9) * 1000.0).round() / 1000.0 } else { 0.5 };
    json!({ "art": "teiler", "id": id.into(), "richtung": r, "anteil": a, "kinder": [erster, zweiter] })
}

/// Element `trenner`: eine Linie, optional mit Text.
pub fn trenner(text: impl Into<String>) -> Value {
    let t: String = text.into();
    if t.is_empty() {
        json!({ "art": "trenner" })
    } else {
        json!({ "art": "trenner", "text": t })
    }
}

/// Element `karte`: ein Kasten mit Kopf (Zeichen, Titel, Abzeichen, Aktionen) und Inhalt.
#[derive(Debug, Clone, Default)]
pub struct Karte {
    /// Wahlfrei; eindeutig ueber die ganze Ansicht.
    pub id: Option<String>,
    /// Ueberschrift.
    pub titel: String,
    /// Zweite Zeile.
    pub untertitel: String,
    /// Zeichen vor dem Titel.
    pub symbol: Option<String>,
    /// Elemente `marke`.
    pub abzeichen: Vec<Value>,
    /// Aktionen im Kopf.
    pub aktionen: Vec<Aktion>,
    /// Inhalt.
    pub kinder: Vec<Value>,
    /// Ton des Rands.
    pub ton: Option<Ton>,
}

/// Neue Karte mit Titel.
pub fn karte(titel: impl Into<String>) -> Karte {
    Karte { titel: titel.into(), ..Karte::default() }
}

impl Karte {
    /// Mit id.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
    /// Zweite Zeile.
    pub fn untertitel(mut self, t: impl Into<String>) -> Self {
        self.untertitel = t.into();
        self
    }
    /// Zeichen vor dem Titel.
    pub fn symbol(mut self, name: &str) -> Self {
        self.symbol = zeichen_gueltig(name).then(|| name.to_string());
        self
    }
    /// Ein Abzeichen (Element `marke`).
    pub fn abzeichen(mut self, marke: Value) -> Self {
        self.abzeichen.push(marke);
        self
    }
    /// Eine Aktion im Kopf.
    pub fn aktion(mut self, a: impl AlsAktion) -> Self {
        self.aktionen.push(a.aktion());
        self
    }
    /// Ein Element im Inhalt.
    pub fn kind(mut self, v: Value) -> Self {
        self.kinder.push(v);
        self
    }
    /// Ton des Rands.
    pub fn ton(mut self, t: Ton) -> Self {
        self.ton = Some(t);
        self
    }
    /// Die Karte als JSON-Element.
    pub fn wert(&self) -> Value {
        let mut o = obj(json!({ "art": "karte", "titel": self.titel, "kinder": self.kinder }));
        if let Some(id) = &self.id {
            setze(&mut o, "id", id.clone());
        }
        if !self.untertitel.is_empty() {
            setze(&mut o, "untertitel", self.untertitel.clone());
        }
        if let Some(s) = &self.symbol {
            setze(&mut o, "symbol", s.clone());
        }
        if !self.abzeichen.is_empty() {
            setze(&mut o, "abzeichen", self.abzeichen.clone());
        }
        if !self.aktionen.is_empty() {
            setze(&mut o, "aktionen", aktionen(&self.aktionen));
        }
        if let Some(t) = self.ton {
            setze(&mut o, "ton", t.name());
        }
        Value::Object(o)
    }
}

// ---------------------------------------------------------------- Daten: Tabelle und Liste

/// Wie viele Zeilen der Mensch waehlen kann.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auswahl {
    /// Keine.
    Keine,
    /// Hoechstens eine (Klick auf die Zeile).
    Eine,
    /// Beliebig viele (Kaestchen, „alle“ im Kopf).
    Viele,
}

impl Auswahl {
    fn name(self) -> &'static str {
        match self {
            Auswahl::Keine => "keine",
            Auswahl::Eine => "eine",
            Auswahl::Viele => "viele",
        }
    }
}

/// Richtung einer Sortierung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sortierung {
    /// Aufsteigend.
    Auf,
    /// Absteigend.
    Ab,
}

/// Eine Spalte einer [`Tabelle`].
#[derive(Debug, Clone)]
pub struct Spalte {
    id: String,
    titel: String,
    sortierbar: bool,
    ausrichtung: &'static str,
    breite: &'static str,
    hilfe: String,
}

/// Neue Spalte, links buendig, nicht sortierbar.
pub fn spalte(id: impl Into<String>, titel: impl Into<String>) -> Spalte {
    Spalte {
        id: id.into(),
        titel: titel.into(),
        sortierbar: false,
        ausrichtung: "links",
        breite: "normal",
        hilfe: String::new(),
    }
}

impl Spalte {
    /// Klick auf den Kopf sortiert (der Host sofort, das Modul bekommt `sortiert`).
    pub fn sortierbar(mut self) -> Self {
        self.sortierbar = true;
        self
    }
    /// Rechts buendig (Zahlen, Zeiten).
    pub fn rechts(mut self) -> Self {
        self.ausrichtung = "rechts";
        self
    }
    /// Mittig.
    pub fn mitte(mut self) -> Self {
        self.ausrichtung = "mitte";
        self
    }
    /// Schmal (etwa ein Zeichen) oder weit (langer Text).
    pub fn eng(mut self) -> Self {
        self.breite = "eng";
        self
    }
    /// Viel Platz.
    pub fn weit(mut self) -> Self {
        self.breite = "weit";
        self
    }
    /// Erklaerung am Spaltenkopf.
    pub fn hilfe(mut self, h: impl Into<String>) -> Self {
        self.hilfe = h.into();
        self
    }
    fn wert(&self) -> Value {
        let mut o = obj(json!({ "id": self.id, "titel": self.titel }));
        if self.sortierbar {
            setze(&mut o, "sortierbar", true);
        }
        if self.ausrichtung != "links" {
            setze(&mut o, "ausrichtung", self.ausrichtung);
        }
        if self.breite != "normal" {
            setze(&mut o, "breite", self.breite);
        }
        if !self.hilfe.is_empty() {
            setze(&mut o, "hilfe", self.hilfe.clone());
        }
        Value::Object(o)
    }
}

/// Eine Zelle: Text, optional Ton, Sortierwert, Zeichen, als Marke.
#[derive(Debug, Clone)]
pub struct Zelle(Map<String, Value>);

/// Neue Zelle mit Text.
pub fn zelle(text: impl Into<String>) -> Zelle {
    let mut o = Map::new();
    setze(&mut o, "text", text.into());
    Zelle(o)
}

impl Zelle {
    /// Ton.
    pub fn ton(mut self, t: Ton) -> Self {
        setze(&mut self.0, "ton", t.name());
        self
    }
    /// Sortiert nach dieser Zahl statt nach dem Text (etwa Sekunden hinter „1:20“).
    pub fn wert(mut self, zahl: f64) -> Self {
        if zahl.is_finite() {
            setze(&mut self.0, "wert", zahl);
        }
        self
    }
    /// Sortiert nach diesem Text.
    pub fn wert_text(mut self, t: impl Into<String>) -> Self {
        setze(&mut self.0, "wert", t.into());
        self
    }
    /// Zeichen vor dem Text.
    pub fn symbol(mut self, name: &str) -> Self {
        if zeichen_gueltig(name) {
            setze(&mut self.0, "symbol", name);
        }
        self
    }
    /// Als Marke (Etikett) zeigen.
    pub fn marke(mut self) -> Self {
        setze(&mut self.0, "marke", true);
        self
    }
}

/// Eine Zeile einer [`Tabelle`]. `id` ist nur in der Tabelle eindeutig.
#[derive(Debug, Clone)]
pub struct Zeile {
    id: String,
    zellen: Vec<Zelle>,
    aktionen: Vec<Aktion>,
    ton: Option<Ton>,
    aus: bool,
}

/// Neue Zeile.
pub fn zeile(id: impl Into<String>) -> Zeile {
    Zeile { id: id.into(), zellen: Vec::new(), aktionen: Vec::new(), ton: None, aus: false }
}

impl Zeile {
    /// Naechste Zelle.
    pub fn zelle(mut self, z: Zelle) -> Self {
        self.zellen.push(z);
        self
    }
    /// Naechste Zelle, nur Text.
    pub fn text(self, t: impl Into<String>) -> Self {
        self.zelle(zelle(t))
    }
    /// Aktion am Zeilenende. Ihre id muss in der ganzen Ansicht eindeutig sein (etwa `loeschen:<zeile>`).
    /// Mehr als drei: der Host zeigt die ersten und legt den Rest in ein Menue.
    pub fn aktion(mut self, a: impl AlsAktion) -> Self {
        self.aktionen.push(a.aktion());
        self
    }
    /// Ton der Zeile.
    pub fn ton(mut self, t: Ton) -> Self {
        self.ton = Some(t);
        self
    }
    /// Grau und nicht waehlbar.
    pub fn aus(mut self) -> Self {
        self.aus = true;
        self
    }
    fn wert(&self) -> Value {
        let zellen: Vec<Value> = self.zellen.iter().map(|z| Value::Object(z.0.clone())).collect();
        let mut o = obj(json!({ "id": self.id, "zellen": zellen }));
        if !self.aktionen.is_empty() {
            setze(&mut o, "aktionen", aktionen(&self.aktionen));
        }
        if let Some(t) = self.ton {
            setze(&mut o, "ton", t.name());
        }
        if self.aus {
            setze(&mut o, "aus", true);
        }
        Value::Object(o)
    }
}

/// Element `tabelle`: Spalten, Zeilen, Sortierung, Auswahl, Aktionen je Zeile und fuer die Auswahl.
/// Meldet `sortiert`, `auswahl` und mit [`Tabelle::oeffnen`] `zeile` (lesen mit [`Baukastenereignis::aus`]).
#[derive(Debug, Clone)]
pub struct Tabelle {
    id: String,
    spalten: Vec<Spalte>,
    zeilen: Vec<Zeile>,
    sortierung: Option<(String, Sortierung)>,
    auswahl: Auswahl,
    gewaehlt: Vec<String>,
    massen: Vec<Aktion>,
    leer: Option<Value>,
    oeffnen: bool,
    dicht: bool,
}

/// Neue, leere Tabelle.
pub fn tabelle(id: impl Into<String>) -> Tabelle {
    Tabelle {
        id: id.into(),
        spalten: Vec::new(),
        zeilen: Vec::new(),
        sortierung: None,
        auswahl: Auswahl::Keine,
        gewaehlt: Vec::new(),
        massen: Vec::new(),
        leer: None,
        oeffnen: false,
        dicht: false,
    }
}

impl Tabelle {
    /// Naechste Spalte.
    pub fn spalte(mut self, s: Spalte) -> Self {
        self.spalten.push(s);
        self
    }
    /// Naechste Zeile; sie braucht so viele Zellen wie Spalten.
    pub fn zeile(mut self, z: Zeile) -> Self {
        self.zeilen.push(z);
        self
    }
    /// Sortiert nach dieser Spalte.
    pub fn sortierung(mut self, spalte: impl Into<String>, r: Sortierung) -> Self {
        self.sortierung = Some((spalte.into(), r));
        self
    }
    /// Auswahl mit den gewaehlten Zeilen.
    pub fn auswahl(mut self, a: Auswahl, gewaehlt: &[&str]) -> Self {
        self.auswahl = a;
        self.gewaehlt = if a == Auswahl::Keine { Vec::new() } else { gewaehlt.iter().map(|x| x.to_string()).collect() };
        if a == Auswahl::Eine {
            self.gewaehlt.truncate(1);
        }
        self
    }
    /// Aktion fuer alle gewaehlten Zeilen (nur bei [`Auswahl::Viele`] zu sehen, sobald etwas gewaehlt ist).
    pub fn massenaktion(mut self, a: impl AlsAktion) -> Self {
        self.massen.push(a.aktion());
        self
    }
    /// Was ohne Zeilen statt der Tabelle steht (Element [`leer`]).
    pub fn leer(mut self, v: Value) -> Self {
        self.leer = Some(v);
        self
    }
    /// Doppelklick oder Eingabetaste auf eine Zeile meldet `zeile`.
    pub fn oeffnen(mut self) -> Self {
        self.oeffnen = true;
        self
    }
    /// Engere Zeilen.
    pub fn dicht(mut self) -> Self {
        self.dicht = true;
        self
    }
    /// Die Tabelle als JSON-Element.
    pub fn wert(&self) -> Value {
        let spalten: Vec<Value> = self.spalten.iter().map(Spalte::wert).collect();
        let zeilen: Vec<Value> = self.zeilen.iter().map(Zeile::wert).collect();
        let mut o = obj(json!({ "art": "tabelle", "id": self.id, "spalten": spalten, "zeilen": zeilen }));
        if let Some((s, r)) = &self.sortierung {
            setze(
                &mut o,
                "sortierung",
                json!({ "spalte": s, "richtung": if *r == Sortierung::Auf { "auf" } else { "ab" } }),
            );
        }
        if self.auswahl != Auswahl::Keine {
            setze(&mut o, "auswahl", self.auswahl.name());
            setze(&mut o, "gewaehlt", self.gewaehlt.clone());
        }
        if !self.massen.is_empty() {
            setze(&mut o, "massen", aktionen(&self.massen));
        }
        if let Some(l) = &self.leer {
            setze(&mut o, "leer", l.clone());
        }
        if self.oeffnen {
            setze(&mut o, "oeffnen", true);
        }
        if self.dicht {
            setze(&mut o, "dicht", true);
        }
        Value::Object(o)
    }
}

/// Ein Posten einer [`Liste`]. `id` ist nur in der Liste eindeutig.
#[derive(Debug, Clone)]
pub struct Posten(Map<String, Value>);

/// Neuer Posten mit Titel.
pub fn posten(id: impl Into<String>, titel: impl Into<String>) -> Posten {
    let mut o = Map::new();
    setze(&mut o, "id", id.into());
    setze(&mut o, "titel", titel.into());
    Posten(o)
}

impl Posten {
    /// Zweite Zeile.
    pub fn untertitel(mut self, t: impl Into<String>) -> Self {
        setze(&mut self.0, "untertitel", t.into());
        self
    }
    /// Zeichen vorn.
    pub fn symbol(mut self, name: &str) -> Self {
        if zeichen_gueltig(name) {
            setze(&mut self.0, "symbol", name);
        }
        self
    }
    /// Avatar vorn (Element [`avatar`]).
    pub fn avatar(mut self, a: Value) -> Self {
        setze(&mut self.0, "avatar", a);
        self
    }
    /// Ein Abzeichen (Element `marke`).
    pub fn abzeichen(mut self, m: Value) -> Self {
        let liste = self.0.entry("abzeichen").or_insert_with(|| Value::Array(Vec::new()));
        if let Value::Array(l) = liste {
            l.push(m);
        }
        self
    }
    /// Aktion am Ende (id eindeutig ueber die ganze Ansicht).
    pub fn aktion(mut self, a: impl AlsAktion) -> Self {
        let w = a.aktion().wert();
        let liste = self.0.entry("aktionen").or_insert_with(|| Value::Array(Vec::new()));
        if let Value::Array(l) = liste {
            l.push(w);
        }
        self
    }
    /// Ton.
    pub fn ton(mut self, t: Ton) -> Self {
        setze(&mut self.0, "ton", t.name());
        self
    }
    /// Grau und nicht bedienbar.
    pub fn aus(mut self) -> Self {
        setze(&mut self.0, "aus", true);
        self
    }
}

/// Element `liste`: Posten untereinander, mit Auswahl, Oeffnen und Umordnen (Ziehen, Alt+Pfeil).
/// Meldet `auswahl`, `zeile` und `geordnet`.
#[derive(Debug, Clone)]
pub struct Liste {
    id: String,
    posten: Vec<Posten>,
    auswahl: Auswahl,
    gewaehlt: Vec<String>,
    ordnen: bool,
    oeffnen: bool,
    leer: Option<Value>,
}

/// Neue, leere Liste.
pub fn liste(id: impl Into<String>) -> Liste {
    Liste {
        id: id.into(),
        posten: Vec::new(),
        auswahl: Auswahl::Keine,
        gewaehlt: Vec::new(),
        ordnen: false,
        oeffnen: false,
        leer: None,
    }
}

impl Liste {
    /// Naechster Posten.
    pub fn posten(mut self, p: Posten) -> Self {
        self.posten.push(p);
        self
    }
    /// Auswahl mit den gewaehlten Posten.
    pub fn auswahl(mut self, a: Auswahl, gewaehlt: &[&str]) -> Self {
        self.auswahl = a;
        self.gewaehlt = if a == Auswahl::Keine { Vec::new() } else { gewaehlt.iter().map(|x| x.to_string()).collect() };
        if a == Auswahl::Eine {
            self.gewaehlt.truncate(1);
        }
        self
    }
    /// Der Mensch darf umordnen; das Modul bekommt `geordnet` mit der neuen Reihenfolge.
    pub fn ordnen(mut self) -> Self {
        self.ordnen = true;
        self
    }
    /// Doppelklick oder Eingabetaste meldet `zeile`.
    pub fn oeffnen(mut self) -> Self {
        self.oeffnen = true;
        self
    }
    /// Was ohne Posten statt der Liste steht (Element [`leer`]).
    pub fn leer(mut self, v: Value) -> Self {
        self.leer = Some(v);
        self
    }
    /// Die Liste als JSON-Element.
    pub fn wert(&self) -> Value {
        let posten: Vec<Value> = self.posten.iter().map(|p| Value::Object(p.0.clone())).collect();
        let mut o = obj(json!({ "art": "liste", "id": self.id, "posten": posten }));
        if self.auswahl != Auswahl::Keine {
            setze(&mut o, "auswahl", self.auswahl.name());
            setze(&mut o, "gewaehlt", self.gewaehlt.clone());
        }
        if self.ordnen {
            setze(&mut o, "ordnen", true);
        }
        if self.oeffnen {
            setze(&mut o, "oeffnen", true);
        }
        if let Some(l) = &self.leer {
            setze(&mut o, "leer", l.clone());
        }
        Value::Object(o)
    }
}

// ---------------------------------------------------------------- Zustaende und Kleines

/// Element `leer`: was hier stuende, warum nichts da ist und der naechste Schritt.
pub fn leer(symbol: &str, titel: impl Into<String>, text: impl Into<String>, knopf: Option<Aktion>) -> Value {
    let mut o = obj(json!({ "art": "leer", "titel": titel.into() }));
    if zeichen_gueltig(symbol) {
        setze(&mut o, "symbol", symbol);
    }
    let t: String = text.into();
    if !t.is_empty() {
        setze(&mut o, "text", t);
    }
    if let Some(k) = knopf {
        setze(&mut o, "knopf", k.wert());
    }
    Value::Object(o)
}

/// Element `fortschritt`: ein Balken. `wert` 0 bis 1; `None` heisst: laeuft, Dauer unbekannt.
pub fn fortschritt(wert: Option<f64>, text: impl Into<String>, ton: Ton) -> Value {
    let mut o = obj(json!({ "art": "fortschritt", "text": text.into(), "ton": ton.name() }));
    if let Some(w) = wert.filter(|w| w.is_finite()) {
        setze(&mut o, "wert", (w.clamp(0.0, 1.0) * 1000.0).round() / 1000.0);
    }
    Value::Object(o)
}

/// Stand eines Schritts in [`schritte`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stand {
    /// Kommt noch.
    Offen,
    /// Laeuft gerade.
    Aktiv,
    /// Erledigt.
    Fertig,
    /// Fehlgeschlagen.
    Fehler,
}

impl Stand {
    fn name(self) -> &'static str {
        match self {
            Stand::Offen => "offen",
            Stand::Aktiv => "aktiv",
            Stand::Fertig => "fertig",
            Stand::Fehler => "fehler",
        }
    }
}

/// Element `schritte`: ein Ablauf in Schritten, etwa Quelle → Kandidaten → Export.
pub fn schritte(teile: &[(&str, Stand)]) -> Value {
    let s: Vec<Value> = teile.iter().map(|(t, st)| json!({ "text": t, "stand": st.name() })).collect();
    json!({ "art": "schritte", "schritte": s })
}

/// Element `avatar`: Bild oder Anfangsbuchstaben des Namens.
pub fn avatar(name: impl Into<String>, bild: Option<&str>) -> Value {
    let mut o = obj(json!({ "art": "avatar", "name": name.into() }));
    if let Some(b) = bild.filter(|b| crate::bild::quelle_gueltig(b)) {
        setze(&mut o, "bild", b);
    }
    Value::Object(o)
}

/// Element `knopfgruppe`: Knoepfe, die zusammengehoeren; `verbunden` zeichnet sie als eine Leiste (Segmente).
pub fn knopfgruppe(knoepfe: Vec<Aktion>, verbunden: bool) -> Value {
    json!({ "art": "knopfgruppe", "knoepfe": aktionen(&knoepfe), "verbunden": verbunden })
}

// ---------------------------------------------------------------- Rahmen: die ganze Oberflaeche

/// Kopfzeile: Titel, Unterzeile, Pfad (Breadcrumb), Abzeichen und Hauptaktionen.
#[derive(Debug, Clone, Default)]
pub struct Kopf {
    titel: String,
    untertitel: String,
    pfad: Vec<(Option<String>, String)>,
    aktionen: Vec<Aktion>,
    abzeichen: Vec<Value>,
}

/// Neue Kopfzeile.
pub fn kopf(titel: impl Into<String>) -> Kopf {
    Kopf { titel: titel.into(), ..Kopf::default() }
}

impl Kopf {
    /// Unterzeile.
    pub fn untertitel(mut self, t: impl Into<String>) -> Self {
        self.untertitel = t.into();
        self
    }
    /// Ein Glied des Pfads. Mit `id` ist es klickbar und meldet `knopf`; das letzte Glied ist die aktuelle Seite.
    pub fn pfad(mut self, id: Option<&str>, text: impl Into<String>) -> Self {
        self.pfad.push((id.map(str::to_string), text.into()));
        self
    }
    /// Hauptaktion rechts.
    pub fn aktion(mut self, a: impl AlsAktion) -> Self {
        self.aktionen.push(a.aktion());
        self
    }
    /// Abzeichen neben dem Titel.
    pub fn abzeichen(mut self, m: Value) -> Self {
        self.abzeichen.push(m);
        self
    }
    fn wert(&self) -> Value {
        let pfad: Vec<Value> = self
            .pfad
            .iter()
            .map(|(id, t)| match id {
                Some(id) => json!({ "id": id, "text": t }),
                None => json!({ "text": t }),
            })
            .collect();
        json!({ "titel": self.titel, "untertitel": self.untertitel, "pfad": pfad, "aktionen": aktionen(&self.aktionen),
                "abzeichen": self.abzeichen })
    }
}

/// Ein Punkt der [`Navigation`].
#[derive(Debug, Clone)]
pub struct Punkt(Map<String, Value>);

/// Neuer Punkt. Klick meldet `knopf` mit `id`, solange er nicht schon gewaehlt ist.
pub fn punkt(id: impl Into<String>, text: impl Into<String>) -> Punkt {
    let mut o = Map::new();
    setze(&mut o, "id", id.into());
    setze(&mut o, "text", text.into());
    Punkt(o)
}

impl Punkt {
    /// Zeichen davor.
    pub fn symbol(mut self, name: &str) -> Self {
        if zeichen_gueltig(name) {
            setze(&mut self.0, "symbol", name);
        }
        self
    }
    /// Zahl oder kurzes Wort dahinter, etwa `3` oder `neu`.
    pub fn zahl(mut self, z: impl Into<String>) -> Self {
        let z: String = z.into();
        if !z.is_empty() {
            setze(&mut self.0, "zahl", z);
        }
        self
    }
    /// Erklaerung beim Zeigen.
    pub fn hilfe(mut self, h: impl Into<String>) -> Self {
        setze(&mut self.0, "hilfe", h.into());
        self
    }
    /// Aus, mit Grund.
    pub fn aus_weil(mut self, grund: impl Into<String>) -> Self {
        setze(&mut self.0, "aus", true);
        setze(&mut self.0, "grund", grund.into());
        self
    }
}

/// Navigation: Reiter oben oder Seitenleiste links.
#[derive(Debug, Clone)]
pub struct Navigation {
    art: &'static str,
    gewaehlt: String,
    punkte: Vec<Punkt>,
}

impl Navigation {
    /// Reiter oben; `gewaehlt` ist die id des offenen Reiters.
    pub fn reiter(gewaehlt: impl Into<String>) -> Navigation {
        Navigation { art: "reiter", gewaehlt: gewaehlt.into(), punkte: Vec::new() }
    }
    /// Seitenleiste links (auf schmalen Schirmen oben).
    pub fn seitenleiste(gewaehlt: impl Into<String>) -> Navigation {
        Navigation { art: "seitenleiste", gewaehlt: gewaehlt.into(), punkte: Vec::new() }
    }
    /// Naechster Punkt.
    pub fn punkt(mut self, p: Punkt) -> Self {
        self.punkte.push(p);
        self
    }
    fn wert(&self) -> Value {
        let punkte: Vec<Value> = self.punkte.iter().map(|p| Value::Object(p.0.clone())).collect();
        json!({ "art": self.art, "gewaehlt": self.gewaehlt, "punkte": punkte })
    }
}

/// Eine Meldung (Toast). Der Host zeigt jede `id` einmal; sie verschwindet nach der Zeit aus dem Design,
/// ausser mit Ton `fehler`, mit Knopf oder mit [`Meldung::bleibt`]. Neue Meldung = neue `id`.
#[derive(Debug, Clone)]
pub struct Meldung(Map<String, Value>);

/// Neue Meldung.
pub fn meldung(id: impl Into<String>, text: impl Into<String>, ton: Ton) -> Meldung {
    let mut o = Map::new();
    setze(&mut o, "id", id.into());
    setze(&mut o, "text", text.into());
    setze(&mut o, "ton", ton.name());
    Meldung(o)
}

impl Meldung {
    /// Bleibt stehen, bis der Mensch sie schliesst.
    pub fn bleibt(mut self) -> Self {
        setze(&mut self.0, "bleibt", true);
        self
    }
    /// Mit einem Knopf (etwa „Rückgängig“); die Meldung bleibt dann stehen.
    pub fn knopf(mut self, a: impl AlsAktion) -> Self {
        setze(&mut self.0, "knopf", a.aktion().wert());
        self
    }
}

/// Dialog der Fassung 11: mit Ton, Schliessen (Esc, ×, Klick daneben melden `knopf` mit dieser id) und Breite.
#[derive(Debug, Clone)]
pub struct Dialog {
    titel: String,
    inhalt: Vec<Value>,
    knoepfe: Vec<Aktion>,
    gefahr: bool,
    schliessen: Option<String>,
    breite: Breite,
}

/// Neuer Dialog.
pub fn dialog(titel: impl Into<String>) -> Dialog {
    Dialog {
        titel: titel.into(),
        inhalt: Vec::new(),
        knoepfe: Vec::new(),
        gefahr: false,
        schliessen: None,
        breite: Breite::Mittel,
    }
}

impl Dialog {
    /// Ein Element im Inhalt.
    pub fn kind(mut self, v: Value) -> Self {
        self.inhalt.push(v);
        self
    }
    /// Ein Knopf unten. Der sichere Knopf (Stil normal) bekommt bei Gefahr zuerst den Fokus.
    pub fn knopf(mut self, a: impl AlsAktion) -> Self {
        self.knoepfe.push(a.aktion());
        self
    }
    /// Etwas Gefaehrliches wird bestaetigt (Warnzeichen, Vorleser: alertdialog).
    pub fn gefahr(mut self) -> Self {
        self.gefahr = true;
        self
    }
    /// Esc, × und Klick daneben melden `knopf` mit dieser id.
    pub fn schliessen(mut self, id: impl Into<String>) -> Self {
        self.schliessen = Some(id.into());
        self
    }
    /// Breite.
    pub fn breite(mut self, b: Breite) -> Self {
        self.breite = b;
        self
    }
    /// Der Dialog als JSON fuer [`Oberflaeche::dialog`].
    pub fn wert(&self) -> Value {
        let mut o = obj(json!({ "titel": self.titel, "inhalt": self.inhalt, "knoepfe": aktionen(&self.knoepfe) }));
        if self.gefahr {
            setze(&mut o, "ton", "gefahr");
        }
        if let Some(s) = &self.schliessen {
            setze(&mut o, "schliessen", s.clone());
        }
        if self.breite != Breite::Mittel {
            setze(&mut o, "breite", self.breite.dialog());
        }
        Value::Object(o)
    }
}

/// Die ganze Oberflaeche eines Moduls mit Rahmen. Baut eine [`Ansicht`] und legt Kopf, Navigation,
/// Werkzeugleiste, Meldungen und Dialog dazu.
#[derive(Debug, Clone, Default)]
pub struct Oberflaeche {
    /// Titel (Fenster, Vorleser); ohne [`Kopf`] steht er als Ueberschrift.
    pub titel: String,
    /// Kopfzeile.
    pub kopf: Option<Kopf>,
    /// Reiter oder Seitenleiste.
    pub navigation: Option<Navigation>,
    /// Werkzeugleiste ueber dem Inhalt.
    pub werkzeuge: Vec<Value>,
    /// Elemente der alten Kopfleiste (Suche, Auswahl); wie [`Ansicht::leiste`].
    pub leiste: Vec<Value>,
    /// Inhalt.
    pub inhalt: Vec<Value>,
    /// Meldungen.
    pub meldungen: Vec<Meldung>,
    /// Offener Dialog: [`Dialog::wert`] oder ein Dialog aus [`crate::ansicht::dialog`].
    pub dialog: Option<Value>,
}

impl Oberflaeche {
    /// Leere Oberflaeche mit Titel.
    pub fn neu(titel: impl Into<String>) -> Oberflaeche {
        Oberflaeche { titel: titel.into(), ..Oberflaeche::default() }
    }
    /// Eine bestehende [`Ansicht`] in den Rahmen: Titel, Leiste, Inhalt und Dialog bleiben, der Rest kommt dazu.
    pub fn aus_ansicht(a: Ansicht) -> Oberflaeche {
        Oberflaeche { titel: a.titel, leiste: a.leiste, inhalt: a.inhalt, dialog: a.dialog, ..Oberflaeche::default() }
    }
    /// Die Oberflaeche als JSON-Wert (Fassung mindestens [`FASSUNG_BAUKASTEN`]).
    pub fn wert(&self) -> Value {
        let a = Ansicht {
            titel: self.titel.clone(),
            leiste: self.leiste.clone(),
            inhalt: self.inhalt.clone(),
            dialog: None,
        };
        let mut v = a.wert();
        if let Some(k) = &self.kopf {
            v["kopf"] = k.wert();
        }
        if let Some(n) = &self.navigation {
            v["navigation"] = n.wert();
        }
        if !self.werkzeuge.is_empty() {
            v["werkzeuge"] = self.werkzeuge.clone().into();
        }
        if !self.meldungen.is_empty() {
            v["meldungen"] = self.meldungen.iter().map(|m| Value::Object(m.0.clone())).collect::<Vec<_>>().into();
        }
        v["dialog"] = self.dialog.clone().unwrap_or(Value::Null);
        let f = v["ansicht"].as_u64().unwrap_or(1) as u32;
        v["ansicht"] = f.max(FASSUNG_BAUKASTEN).max(fassung(&v)).into();
        crate::ansicht::geprueft(v)
    }
    /// Die Oberflaeche als JSON-Text.
    pub fn json(&self) -> String {
        self.wert().to_string()
    }
}

/// Kleinste Fassung, die alles Enthaltene kennt: [`FASSUNG_BAUKASTEN`] mit einer Art des Baukastens, einem Feld der
/// Fassung 11 an Knopf, Marke oder Dialog oder einem Rahmen an der Wurzel, sonst 1.
pub fn fassung(v: &Value) -> u32 {
    const KNOPF: [&str; 7] = ["symbol", "nur_symbol", "kuerzel", "laedt", "grund", "gewaehlt", "menue"];
    const WURZEL: [&str; 4] = ["kopf", "navigation", "werkzeuge", "meldungen"];
    const DIALOG: [&str; 3] = ["ton", "schliessen", "breite"];
    let eigen = match v {
        Value::Object(o) => {
            let art = o.get("art").and_then(Value::as_str);
            let neu = art.is_some_and(|a| ARTEN.contains(&a))
                || (art == Some("knopf") && KNOPF.iter().any(|k| o.contains_key(*k)))
                || (art == Some("marke") && o.contains_key("symbol"))
                || (o.contains_key("ansicht") && WURZEL.iter().any(|k| o.contains_key(*k)))
                || (o.contains_key("ansicht")
                    && o.get("dialog")
                        .and_then(Value::as_object)
                        .is_some_and(|d| DIALOG.iter().any(|k| d.contains_key(*k))));
            if neu {
                FASSUNG_BAUKASTEN
            } else {
                1
            }
        }
        _ => 1,
    };
    let kinder = match v {
        Value::Object(o) => o.values().map(fassung).max().unwrap_or(1),
        Value::Array(a) => a.iter().map(fassung).max().unwrap_or(1),
        _ => 1,
    };
    eigen.max(kinder)
}

/// Hilfe fuer das Makro: die Oberflaeche, wenn das Modul eine liefert, sonst seine Ansicht. Kein Teil der stabilen
/// Schnittstelle.
#[doc(hidden)]
pub fn __wert<M: crate::Modul>(modul: &M) -> Value {
    match modul.oberflaeche() {
        Some(o) => o.wert(),
        None => modul.ansicht().wert(),
    }
}

// ---------------------------------------------------------------- Ereignisse

/// Ereignisse des Baukastens. Sie kommen als [`crate::Ereignis::Anderes`]; Klicks auf Knoepfe, Reiter, Pfad und
/// Dialog-Schliessen kommen wie immer als [`crate::Ereignis::Knopf`].
#[derive(Debug, Clone, PartialEq)]
pub enum Baukastenereignis {
    /// Der Mensch hat nach einer Spalte sortiert. Der Host hat schon umsortiert; das Modul merkt es sich.
    Sortiert {
        /// id der Tabelle.
        id: String,
        /// id der Spalte.
        spalte: String,
        /// Richtung.
        richtung: Sortierung,
    },
    /// Die Auswahl einer Tabelle oder Liste hat sich geaendert: alle gewaehlten Zeilen.
    Auswahl {
        /// id der Tabelle oder Liste.
        id: String,
        /// Gewaehlte Zeilen in der Reihenfolge des Moduls.
        zeilen: Vec<String>,
    },
    /// Eine Zeile oder ein Posten soll aufgehen (Doppelklick, Eingabetaste).
    Zeile {
        /// id der Tabelle oder Liste.
        id: String,
        /// id der Zeile.
        zeile: String,
    },
    /// Neue Reihenfolge einer Liste nach Ziehen oder Alt+Pfeil.
    Geordnet {
        /// id der Liste.
        id: String,
        /// Alle Posten in der neuen Reihenfolge.
        reihenfolge: Vec<String>,
    },
}

impl Baukastenereignis {
    /// Liest ein Ereignis des Baukastens; `None` bei allem anderen.
    pub fn aus(e: &crate::Ereignis) -> Option<Baukastenereignis> {
        match e {
            crate::Ereignis::Anderes(v) => Baukastenereignis::aus_json(v),
            _ => None,
        }
    }

    /// Liest ein Ereignis des Baukastens aus dem JSON des Hosts.
    pub fn aus_json(v: &Value) -> Option<Baukastenereignis> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        let namen = |k: &str| -> Option<Vec<String>> {
            v.get(k)?.as_array()?.iter().map(|x| x.as_str().map(str::to_string)).collect()
        };
        let id = s("id")?;
        Some(match v.get("art")?.as_str()? {
            "sortiert" => Baukastenereignis::Sortiert {
                id,
                spalte: s("spalte")?,
                richtung: match v.get("richtung")?.as_str()? {
                    "auf" => Sortierung::Auf,
                    "ab" => Sortierung::Ab,
                    _ => return None,
                },
            },
            "auswahl" => Baukastenereignis::Auswahl { id, zeilen: namen("zeilen")? },
            "zeile" => Baukastenereignis::Zeile { id, zeile: s("zeile")? },
            "geordnet" => Baukastenereignis::Geordnet { id, reihenfolge: namen("reihenfolge")? },
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansicht::{knopf, marke, text};

    fn vertrag() -> Value {
        serde_json::from_str(crate::VERTRAG).unwrap()
    }

    #[test]
    fn zeichen_und_arten_wie_im_vertrag() {
        let v = vertrag();
        let symbole: Vec<&str> = v["symbole"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        assert_eq!(symbole, ZEICHEN);
        for a in ARTEN {
            assert_eq!(v["nurAbFassung"][a], json!(FASSUNG_BAUKASTEN), "{a}");
        }
        assert!(v["ansicht"].as_u64().unwrap() >= u64::from(FASSUNG_BAUKASTEN), "der Host kennt den Baukasten");
    }

    #[test]
    fn kuerzel_wie_das_muster() {
        for k in ["Strg+S", "Umschalt+N", "Strg+Umschalt+Z", "Entf", "F2", "F12", "Alt+1", "Leertaste"] {
            assert!(kuerzel_gueltig(k), "{k}");
        }
        for k in ["", "strg+s", "Strg+", "F0", "F13", "F01", "Strg+Alt+Umschalt+Strg+S", "Esc", "Strg+ß", "Meta+S"] {
            assert!(!kuerzel_gueltig(k), "{k}");
        }
    }

    #[test]
    fn knopf_wird_aktion_und_traegt_fassung_11() {
        let a = knopf("speichern", "Speichern").symbol("haken").kuerzel("Strg+S").haupt();
        let w = a.wert();
        assert_eq!(w["symbol"], "haken");
        assert_eq!(w["kuerzel"], "Strg+S");
        assert_eq!(w["stil"], "haupt");
        assert_eq!(fassung(&w), FASSUNG_BAUKASTEN);
        let unbekannt = knopf("x", "X").nur_symbol("rakete").kuerzel("Esc").wert();
        assert!(
            unbekannt.get("symbol").is_none()
                && unbekannt.get("nur_symbol").is_none()
                && unbekannt.get("kuerzel").is_none()
        );
        let aus = knopf("r", "Rendern").aus_weil("Erst eine Quelle wählen.").wert();
        assert_eq!(aus["aus"], true);
        assert_eq!(aus["grund"], "Erst eine Quelle wählen.");
        let m = knopf("m", "Mehr")
            .nur_symbol("mehr")
            .menue(vec![knopf("a", "A").menue(vec![knopf("b", "B").aktion()])])
            .wert();
        assert!(m["menue"][0].get("menue").is_none(), "kein Menue im Menue");
        assert_eq!(fassung(&knopf("x", "X").wert()), 1);
    }

    #[test]
    fn ansicht_mit_baukasten_traegt_fassung_11_und_ohne_bleibt_sie() {
        let mut a = Ansicht::neu("t");
        a.inhalt.push(text("x", Ton::Normal));
        assert_eq!(a.wert()["ansicht"], json!(1));
        a.inhalt.push(spalten(vec![text("a", Ton::Normal)]));
        assert_eq!(a.wert()["ansicht"], json!(FASSUNG_BAUKASTEN));
    }

    #[test]
    fn oberflaeche_mit_rahmen() {
        let mut o = Oberflaeche::neu("Projekte");
        o.kopf = Some(
            kopf("Talk")
                .pfad(Some("nav:start"), "Projekte")
                .pfad(None, "Talk")
                .aktion(knopf("export", "Export").symbol("export")),
        );
        o.navigation = Some(
            Navigation::reiter("r:clips")
                .punkt(punkt("r:projekt", "Projekt"))
                .punkt(punkt("r:clips", "Clips").zahl("3")),
        );
        o.meldungen.push(meldung("m1", "Gespeichert.", Ton::Ok));
        o.dialog = Some(dialog("Löschen?").gefahr().schliessen("d:zu").knopf(knopf("d:zu", "Abbrechen")).wert());
        o.inhalt.push(
            tabelle("t")
                .spalte(spalte("n", "Name").sortierbar())
                .spalte(spalte("d", "Dauer").rechts())
                .zeile(
                    zeile("a")
                        .text("A")
                        .zelle(zelle("0:40").wert(40.0))
                        .aktion(knopf("a:weg", "Weg").gefahr("Sicher?")),
                )
                .auswahl(Auswahl::Eine, &["a", "b"])
                .leer(leer("film", "Noch nichts", "", None))
                .wert(),
        );
        let v = o.wert();
        assert!(v["ansicht"].as_u64().unwrap() >= u64::from(FASSUNG_BAUKASTEN), "der Host kennt den Baukasten");
        assert_eq!(v["kopf"]["pfad"][1], json!({ "text": "Talk" }));
        assert_eq!(v["navigation"]["punkte"][1]["zahl"], "3");
        assert_eq!(v["dialog"]["ton"], "gefahr");
        assert_eq!(v["inhalt"][0]["gewaehlt"], json!(["a"]), "eine heisst eine");
        assert_eq!(v["inhalt"][0]["zeilen"][0]["zellen"][1]["wert"], json!(40.0));
    }

    #[test]
    fn bauer_beschneiden_auf_den_bereich() {
        assert_eq!(
            teiler("t", Richtung::Waagrecht, 1.4, text("a", Ton::Normal), text("b", Ton::Normal))["anteil"],
            json!(0.9)
        );
        assert_eq!(fortschritt(Some(2.0), "x", Ton::Info)["wert"], json!(1.0));
        assert!(fortschritt(None, "x", Ton::Info).get("wert").is_none());
        assert_eq!(
            spalten_gewichtet(vec![(0, text("a", Ton::Normal)), (40, text("b", Ton::Normal))], Ausrichtung::Oben)
                ["gewichte"],
            json!([1, 12])
        );
        assert!(avatar("A", Some("https://x")).get("bild").is_none());
        assert_eq!(abzeichen("neu", Ton::Info, "stern")["symbol"], "stern");
        assert!(abzeichen("neu", Ton::Info, "rakete").get("symbol").is_none());
        let _ = marke("x", Ton::Ok);
    }

    #[test]
    fn modul_mit_oberflaeche_liefert_den_rahmen() {
        struct M(bool);
        impl crate::Modul for M {
            fn ereignis(&mut self, _: crate::Ereignis) {}
            fn ansicht(&self) -> Ansicht {
                Ansicht::neu("einfach")
            }
            fn oberflaeche(&self) -> Option<Oberflaeche> {
                self.0.then(|| {
                    let mut o = Oberflaeche::aus_ansicht(Ansicht::neu("voll"));
                    o.meldungen.push(meldung("m", "Hallo", Ton::Info));
                    o
                })
            }
        }
        assert_eq!(__wert(&M(false))["ansicht"], json!(1));
        let v = __wert(&M(true));
        assert!(v["ansicht"].as_u64().unwrap() >= u64::from(FASSUNG_BAUKASTEN), "der Host kennt den Baukasten");
        assert_eq!(v["titel"], "voll");
        assert_eq!(v["meldungen"][0]["text"], "Hallo");
    }

    #[test]
    fn ereignisse_lesen() {
        let e = |v: Value| Baukastenereignis::aus_json(&v);
        assert_eq!(
            e(json!({"art":"sortiert","id":"t","spalte":"n","richtung":"ab"})),
            Some(Baukastenereignis::Sortiert { id: "t".into(), spalte: "n".into(), richtung: Sortierung::Ab })
        );
        assert_eq!(
            e(json!({"art":"auswahl","id":"t","zeilen":["a","b"]})),
            Some(Baukastenereignis::Auswahl { id: "t".into(), zeilen: vec!["a".into(), "b".into()] })
        );
        assert_eq!(
            e(json!({"art":"zeile","id":"t","zeile":"a"})),
            Some(Baukastenereignis::Zeile { id: "t".into(), zeile: "a".into() })
        );
        assert_eq!(
            e(json!({"art":"geordnet","id":"l","reihenfolge":["b","a"]})),
            Some(Baukastenereignis::Geordnet { id: "l".into(), reihenfolge: vec!["b".into(), "a".into()] })
        );
        assert_eq!(e(json!({"art":"sortiert","id":"t","spalte":"n","richtung":"quer"})), None);
        assert_eq!(e(json!({"art":"auswahl","id":"t","zeilen":[1]})), None);
        assert_eq!(e(json!({"art":"knopf","id":"t"})), None);
    }
}
