//! Bauer fuer die Art `werkbank` der Ansicht v6 (`docs/ANSICHT.md`): ein Graph, den der Mensch mit der
//! Maus bearbeitet. Links steht die Liste der Knotensorten, in der Mitte die Arbeitsflaeche, rechts der
//! Seitenteil mit beliebigen Elementen der Ansicht.
//!
//! Der Host zeichnet und haelt nur Lage und Vergroesserung der Flaeche. Was der Mensch tut, meldet er als
//! Ereignis `werkbank` mit einer [`Tat`]; das Modul aendert seinen Stand und gibt die neue Ansicht zurueck.
//! Formulare im Seitenteil melden jede fertige Eingabe sofort als [`crate::Ereignis::Formular`] mit leerem `knopf`.
//!
//! Ein Host, der Fassung 6 nicht kennt, weist die ganze Ansicht ab. Darum meldet ein Host mit Werkbank nach
//! `start` das Ereignis `schirm` mit der hoechsten Fassung, die er zeichnet. Ein Modul zeigt bis dahin einen
//! [`crate::graph`] und wechselt erst, wenn [`schirm`] mindestens [`FASSUNG`] nennt.
//!
//! Fassung 7 ergaenzt Nummern, Kennungen, Entwuerfe und das Feld „Beschreiben". Wer sie benutzt, braucht einen
//! Host mit [`FASSUNG_BESCHREIBEN`]; ohne diese Felder bleibt die Werkbank Fassung 6.

use serde_json::{json, Value};

/// Fassung der Ansicht, die dieses Modul einfuehrt.
pub const FASSUNG: u32 = 6;

/// Ab dieser Fassung gibt es `nummer`, `kennungen`, `entwurf`, `kennung` und `beschreiben`.
pub const FASSUNG_BESCHREIBEN: u32 = 7;

/// Die Arten, die erst ab [`FASSUNG`] gelten.
pub const ARTEN: [&str; 1] = ["werkbank"];

/// Zeichen eines Knotens; der Host zeichnet sie.
pub const SYMBOLE: [&str; 16] = [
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
];

/// Farben eines Knotens; den Farbton bestimmt das Design des Hosts.
pub const FARBEN: [&str; 6] = ["grau", "blau", "gruen", "gelb", "rot", "lila"];

/// Ein Knoten der Werkbank.
#[derive(Debug, Clone, Default)]
pub struct Knoten {
    /// Eindeutig in der Werkbank.
    pub id: String,
    /// Beschriftung.
    pub titel: String,
    /// Zweite Zeile, zum Beispiel die Sorte oder eine Adresse.
    pub untertitel: String,
    /// Eines aus [`SYMBOLE`]; leer = `frage`.
    pub symbol: String,
    /// Eine aus [`FARBEN`]; leer = `grau`.
    pub farbe: String,
    /// Lage, beschraenkt auf +-100000.
    pub x: i32,
    /// Lage, beschraenkt auf +-100000.
    pub y: i32,
    /// Namen der Eingaenge.
    pub eingaenge: Vec<String>,
    /// Namen der Ausgaenge.
    pub ausgaenge: Vec<String>,
    /// Zustand, zum Beispiel vom letzten Lauf: `ok` und `fehler` faerben den Rand, `aus` blendet ab.
    pub ton: Option<crate::ansicht::Ton>,
    /// Kurzes Zeichen an der Ecke, zum Beispiel „3" oder „Fehler".
    pub stand: String,
    /// Ab Fassung 7: Nummer des Schritts, zum Beispiel „2" oder „Z1.1". Nur Anzeige.
    pub nummer: String,
    /// Ab Fassung 7: Kennung je Ausgang, gleich lang wie `ausgaenge`; leerer Text = keine. Leere Liste = gar keine.
    pub kennungen: Vec<String>,
    /// Ab Fassung 7: ein Vorschlag, der noch nicht gilt. Der Host zeichnet ihn gestrichelt.
    pub entwurf: bool,
}

impl Knoten {
    /// Der Knoten als JSON. Was leer ist, fehlt: so passt auch ein grosser Graph in die Ansicht.
    pub fn wert(&self) -> Value {
        let mut v = ohne_leere(json!({
            "id": self.id, "titel": self.titel, "untertitel": self.untertitel,
            "symbol": self.symbol, "farbe": self.farbe, "x": self.x, "y": self.y,
            "eingaenge": self.eingaenge, "ausgaenge": self.ausgaenge,
            "ton": self.ton.map(crate::ansicht::Ton::name).unwrap_or_default(), "stand": self.stand,
            "nummer": self.nummer
        }));
        if !self.kennungen.is_empty() {
            v["kennungen"] = json!(self.kennungen);
        }
        if self.entwurf {
            v["entwurf"] = json!(true);
        }
        v
    }
}

/// Entfernt leere Texte; der Host setzt dafuer seine Vorgabe ein. Pflichtfelder bleiben.
fn ohne_leere(mut v: Value) -> Value {
    if let Some(o) = v.as_object_mut() {
        o.retain(|k, w| w.as_str() != Some("") || ["id", "titel"].contains(&k.as_str()));
    }
    v
}

/// Eine Kante vom Ausgang `aus` des Knotens `von` zum Eingang `ein` des Knotens `nach`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kante {
    /// Knoten, an dem sie beginnt.
    pub von: String,
    /// Sein Ausgang.
    pub aus: String,
    /// Knoten, an dem sie endet.
    pub nach: String,
    /// Sein Eingang.
    pub ein: String,
    /// Kurzer Text an der Kante, zum Beispiel die Menge des letzten Laufs.
    pub text: String,
    /// Ab Fassung 7: Kennung am Anfang der Kante, zum Beispiel „Z1".
    pub kennung: String,
    /// Ab Fassung 7: gehoert zu einem Vorschlag, der noch nicht gilt.
    pub entwurf: bool,
}

impl Kante {
    /// Die Kante als JSON; was leer ist, fehlt.
    pub fn wert(&self) -> Value {
        let mut v = ohne_leere(json!({
            "von": self.von, "aus": self.aus, "nach": self.nach, "ein": self.ein, "text": self.text,
            "kennung": self.kennung
        }));
        if self.entwurf {
            v["entwurf"] = json!(true);
        }
        v
    }
}

/// Eine Knotensorte der Liste links.
#[derive(Debug, Clone, Default)]
pub struct Sorte {
    /// Kommt als `typ` in [`Tat::Neu`] zurueck.
    pub id: String,
    /// Beschriftung.
    pub titel: String,
    /// Ueberschrift, unter der sie steht; gleiche Gruppen gehoeren hintereinander.
    pub gruppe: String,
    /// Eines aus [`SYMBOLE`]; leer = `frage`.
    pub symbol: String,
    /// Eine aus [`FARBEN`]; leer = `grau`.
    pub farbe: String,
    /// Erklaerung, auch fuer die Suche.
    pub hilfe: String,
}

/// Element `werkbank`.
#[derive(Debug, Clone, Default)]
pub struct Werkbank {
    /// Eindeutig ueber die ganze Ansicht. Der Host merkt sich je `id` die Lage der Flaeche: jeder Graph
    /// braucht darum seine eigene.
    pub id: String,
    /// Die Knoten (hoechstens `knotenMax`).
    pub knoten: Vec<Knoten>,
    /// Die Kanten (hoechstens `kantenMax`).
    pub kanten: Vec<Kante>,
    /// Der gewaehlte Knoten.
    pub gewaehlt: Option<String>,
    /// Die Knotensorten.
    pub palette: Vec<Sorte>,
    /// Ueberschrift des Seitenteils.
    pub seitentitel: String,
    /// Elemente des Seitenteils; leer = kein Seitenteil.
    pub seite: Vec<Value>,
    /// Ab Fassung 7: Beschriftung eines Textfelds ueber der Liste, in dem der Mensch in eigenen Worten sagt, was
    /// hier passieren soll ([`Tat::Beschreiben`]). Leer = kein Feld.
    pub beschreiben: String,
}

impl Werkbank {
    /// Die Werkbank als JSON-Element.
    pub fn wert(&self) -> Value {
        let mut v = json!({
            "art": "werkbank", "id": self.id,
            "knoten": self.knoten.iter().map(Knoten::wert).collect::<Vec<_>>(),
            "kanten": self.kanten.iter().map(Kante::wert).collect::<Vec<_>>(),
            "gewaehlt": self.gewaehlt.clone().unwrap_or_default(),
            "palette": self.palette.iter().map(|s| ohne_leere(json!({
                "id": s.id, "titel": s.titel, "gruppe": s.gruppe, "hilfe": s.hilfe,
                "symbol": s.symbol, "farbe": s.farbe
            }))).collect::<Vec<_>>(),
            "seitentitel": self.seitentitel, "seite": self.seite
        });
        if !self.beschreiben.is_empty() {
            v["beschreiben"] = json!(self.beschreiben);
        }
        v
    }
}

/// Was der Mensch auf der Werkbank getan hat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tat<'a> {
    /// Knoten angeklickt; leer: Auswahl aufgehoben.
    Waehlen {
        /// Der Knoten.
        knoten: &'a str,
    },
    /// Knoten verschoben.
    Verschieben {
        /// Der Knoten.
        knoten: &'a str,
        /// Neue Lage.
        x: i32,
        /// Neue Lage.
        y: i32,
    },
    /// Neuer Knoten der Sorte `typ`.
    Neu {
        /// `id` der [`Sorte`].
        typ: &'a str,
        /// Gewuenschte Lage.
        x: i32,
        /// Gewuenschte Lage.
        y: i32,
        /// `(knoten, ausgang)`, an den er gehaengt wird.
        hinter: Option<(&'a str, &'a str)>,
        /// `(knoten, eingang)`: er kommt in die Kante, die von `hinter` hierher fuehrt.
        vor: Option<(&'a str, &'a str)>,
    },
    /// Knoten loeschen. Der Host fragt nicht nach: biete [`Tat::Zurueck`] an.
    Loeschen {
        /// Der Knoten.
        knoten: &'a str,
    },
    /// Knoten verdoppeln.
    Kopieren {
        /// Der Knoten.
        knoten: &'a str,
    },
    /// Kante gezogen.
    Verbinden {
        /// Knoten, an dem sie beginnt.
        von: &'a str,
        /// Sein Ausgang.
        aus: &'a str,
        /// Knoten, an dem sie endet.
        nach: &'a str,
        /// Sein Eingang.
        ein: &'a str,
    },
    /// Kante geloest.
    Trennen {
        /// Knoten, an dem sie beginnt.
        von: &'a str,
        /// Sein Ausgang.
        aus: &'a str,
        /// Knoten, an dem sie endet.
        nach: &'a str,
        /// Sein Eingang.
        ein: &'a str,
    },
    /// Ab Fassung 7: was hier passieren soll, in den Worten des Menschen.
    Beschreiben {
        /// Seine Worte.
        text: &'a str,
        /// Gewuenschte Lage.
        x: i32,
        /// Gewuenschte Lage.
        y: i32,
        /// `(knoten, ausgang)`, an den der Schritt kommen soll.
        hinter: Option<(&'a str, &'a str)>,
        /// `(knoten, eingang)`: er soll in die Kante, die von `hinter` hierher fuehrt.
        vor: Option<(&'a str, &'a str)>,
    },
    /// Rueckgaengig.
    Zurueck,
    /// Wiederholen.
    Vor,
}

/// Namen aller Taten, wie der Host sie meldet.
pub const TATEN: [&str; 10] =
    ["waehlen", "verschieben", "neu", "loeschen", "kopieren", "verbinden", "trennen", "zurueck", "vor", "beschreiben"];

/// Liest `werkbank` aus dem JSON des Hosts; `(id der Werkbank, Tat)`. `None` bei jeder anderen Art und bei
/// unvollstaendigen Angaben.
pub fn tat_aus_json(v: &Value) -> Option<(&str, Tat<'_>)> {
    let t = |k: &str| v.get(k).and_then(Value::as_str);
    let zahl = |k: &str| v.get(k).and_then(Value::as_f64).filter(|x| x.abs() <= 100_000.0).map(|x| x.round() as i32);
    if t("art")? != "werkbank" {
        return None;
    }
    let knoten = t("knoten");
    let (hinter, vor) = (t("von").zip(t("aus")), t("nach").zip(t("ein")));
    let tat = match t("tat")? {
        "waehlen" => Tat::Waehlen { knoten: knoten? },
        "verschieben" => Tat::Verschieben { knoten: knoten?, x: zahl("x")?, y: zahl("y")? },
        "neu" => Tat::Neu { typ: t("typ")?, x: zahl("x")?, y: zahl("y")?, hinter, vor },
        "beschreiben" => Tat::Beschreiben { text: t("text")?, x: zahl("x")?, y: zahl("y")?, hinter, vor },
        "loeschen" => Tat::Loeschen { knoten: knoten? },
        "kopieren" => Tat::Kopieren { knoten: knoten? },
        "verbinden" => Tat::Verbinden { von: t("von")?, aus: t("aus")?, nach: t("nach")?, ein: t("ein")? },
        "trennen" => Tat::Trennen { von: t("von")?, aus: t("aus")?, nach: t("nach")?, ein: t("ein")? },
        "zurueck" => Tat::Zurueck,
        "vor" => Tat::Vor,
        _ => return None,
    };
    Some((t("id")?, tat))
}

/// Liest `werkbank` aus einem [`crate::Ereignis`].
pub fn tat(e: &crate::Ereignis) -> Option<(&str, Tat<'_>)> {
    match e {
        crate::Ereignis::Anderes(v) => tat_aus_json(v),
        _ => None,
    }
}

/// Liest `schirm`: die hoechste Fassung der Ansicht, die der Host zeichnet.
pub fn schirm(e: &crate::Ereignis) -> Option<u32> {
    match e {
        crate::Ereignis::Anderes(v) if v.get("art").and_then(Value::as_str) == Some("schirm") => {
            v.get("ansicht").and_then(Value::as_u64).and_then(|f| u32::try_from(f).ok())
        }
        _ => None,
    }
}

/// Kleinste Fassung, die alles Enthaltene kennt: [`FASSUNG`] mit einer Werkbank, [`FASSUNG_BESCHREIBEN`], wenn sie
/// eines der Felder aus Fassung 7 traegt, sonst 1.
pub fn fassung(v: &Value) -> u32 {
    // Nur Felder der Werkbank selbst zaehlen: ein Formularfeld im Seitenteil darf „nummer" heissen.
    fn neu(w: &Value) -> bool {
        let hat = |liste: &str, felder: &[&str]| {
            w[liste].as_array().is_some_and(|l| l.iter().any(|x| felder.iter().any(|f| x.get(f).is_some())))
        };
        w.get("beschreiben").is_some()
            || hat("knoten", &["nummer", "kennungen", "entwurf"])
            || hat("kanten", &["kennung", "entwurf"])
    }
    match v {
        Value::Object(o) if o.get("art").and_then(Value::as_str).is_some_and(|a| ARTEN.contains(&a)) => {
            if neu(v) {
                FASSUNG_BESCHREIBEN
            } else {
                FASSUNG
            }
        }
        Value::Object(o) => o.values().map(fassung).max().unwrap_or(1),
        Value::Array(a) => a.iter().map(fassung).max().unwrap_or(1),
        _ => 1,
    }
}
