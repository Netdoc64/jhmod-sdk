//! Bauer fuer die strukturierte Ansicht v1 (`docs/ANSICHT.md`); Fassung 2
//! steht in [`crate::graph`], Fassung 3 in [`crate::medien`], Fassung 4 in [`crate::rahmen`], Fassung 5 in [`crate::bild`],
//! Fassung 6 und 7 in [`crate::werkbank`], Fassung 12 in [`crate::oberflaeche`].
//!
//! Der Host prueft jede Ansicht gegen denselben Wortschatz (`vertrag.json`)
//! und setzt nur Text; was hier nicht steht, weist er ab. Freies HTML gibt es
//! nicht.

use serde_json::{json, Map, Value};

/// Die ganze Ansicht eines Moduls. Sie traegt Fassung 1, mit einem
/// [`crate::graph::Graph`] Fassung 2, mit einem Element aus [`crate::medien`]
/// Fassung 3, mit einem Rahmen Fassung 4: immer die kleinste, die alles Enthaltene kennt.
#[derive(Debug, Clone, Default)]
pub struct Ansicht {
    /// Ueberschrift.
    pub titel: String,
    /// Elemente der Kopfleiste (Suche, Auswahl, Knoepfe).
    pub leiste: Vec<Value>,
    /// Elemente des Inhalts.
    pub inhalt: Vec<Value>,
    /// Ein offener Dialog ueber dem Inhalt, siehe [`dialog`].
    pub dialog: Option<Value>,
}

impl Ansicht {
    /// Leere Ansicht mit Titel.
    pub fn neu(titel: impl Into<String>) -> Ansicht {
        Ansicht { titel: titel.into(), ..Ansicht::default() }
    }

    /// Die Ansicht als JSON-Wert.
    pub fn wert(&self) -> Value {
        let mut v = json!({
            "ansicht": crate::ANSICHT,
            "titel": self.titel,
            "leiste": self.leiste,
            "inhalt": self.inhalt,
            "dialog": self.dialog.clone().unwrap_or(Value::Null),
        });
        let f = crate::graph::fassung(&v)
            .max(crate::medien::fassung(&v))
            .max(crate::rahmen::fassung(&v))
            .max(crate::bild::fassung(&v))
            .max(crate::werkbank::fassung(&v))
            .max(crate::figur::fassung(&v))
            .max(crate::baukasten::fassung(&v))
            .max(crate::oberflaeche::fassung(&v))
            .max(crate::ANSICHT);
        v["ansicht"] = f.into();
        geprueft(v)
    }

    /// Die Ansicht als JSON-Text, so wie der Host sie liest.
    pub fn json(&self) -> String {
        self.wert().to_string()
    }
}

fn mit(mut v: Value, k: &str, w: Option<Value>) -> Value {
    if let (Some(w), Some(o)) = (w, v.as_object_mut()) {
        o.insert(k.into(), w);
    }
    v
}

/// Ton von Text, Marke und Hinweis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ton {
    /// Gewoehnlicher Text.
    Normal,
    /// Nebensache.
    Gedaempft,
    /// Information.
    Info,
    /// Erfolg, laeuft.
    Ok,
    /// Achtung.
    Warnung,
    /// Fehler; ein Hinweis mit diesem Ton wird als Alarm vorgelesen.
    Fehler,
    /// Abgeschaltet, nicht verfuegbar.
    Aus,
}

impl Ton {
    /// Alle Toene in der Reihenfolge des Vertrags.
    pub const ALLE: [Ton; 7] = [Ton::Normal, Ton::Gedaempft, Ton::Info, Ton::Ok, Ton::Warnung, Ton::Fehler, Ton::Aus];

    /// Name im JSON.
    pub fn name(self) -> &'static str {
        match self {
            Ton::Normal => "normal",
            Ton::Gedaempft => "gedaempft",
            Ton::Info => "info",
            Ton::Ok => "ok",
            Ton::Warnung => "warnung",
            Ton::Fehler => "fehler",
            Ton::Aus => "aus",
        }
    }
}

/// Element `text`: ein Absatz.
pub fn text(t: impl Into<String>, ton: Ton) -> Value {
    json!({ "art": "text", "text": t.into(), "ton": ton.name() })
}

/// Element `marke`: ein kurzes Etikett, z. B. ein Zustand.
pub fn marke(t: impl Into<String>, ton: Ton) -> Value {
    json!({ "art": "marke", "text": t.into(), "ton": ton.name() })
}

/// Stil eines Knopfs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stil {
    /// Hauptaktion.
    Haupt,
    /// Gewoehnlich.
    Normal,
    /// Gefaehrlich: der Host fragt mit `nachfrage`, bevor das Ereignis kommt.
    Gefahr,
}

impl Stil {
    /// Alle Stile in der Reihenfolge des Vertrags.
    pub const ALLE: [Stil; 3] = [Stil::Haupt, Stil::Normal, Stil::Gefahr];

    /// Name im JSON.
    pub fn name(self) -> &'static str {
        match self {
            Stil::Haupt => "haupt",
            Stil::Normal => "normal",
            Stil::Gefahr => "gefahr",
        }
    }
}

/// Element `knopf`. Klick meldet [`crate::Ereignis::Knopf`] mit `id`.
#[derive(Debug, Clone)]
pub struct Knopf {
    /// Eindeutig ueber die ganze Ansicht.
    pub id: String,
    /// Beschriftung, nicht leer.
    pub text: String,
    /// Stil.
    pub stil: Stil,
    /// Abgeschaltet.
    pub aus: bool,
    /// Erklaerung beim Zeigen.
    pub hilfe: Option<String>,
    /// Frage vor dem Ereignis; Pflicht bei [`Stil::Gefahr`].
    pub nachfrage: Option<String>,
}

/// Neuer Knopf mit Stil `normal`.
pub fn knopf(id: impl Into<String>, text: impl Into<String>) -> Knopf {
    Knopf { id: id.into(), text: text.into(), stil: Stil::Normal, aus: false, hilfe: None, nachfrage: None }
}

impl Knopf {
    /// Als Hauptaktion zeigen.
    pub fn haupt(mut self) -> Self {
        self.stil = Stil::Haupt;
        self
    }
    /// Gefaehrlich: der Host fragt mit `nachfrage`, bevor das Ereignis kommt.
    pub fn gefahr(mut self, nachfrage: impl Into<String>) -> Self {
        self.stil = Stil::Gefahr;
        self.nachfrage = Some(nachfrage.into());
        self
    }
    /// Abschalten.
    pub fn aus(mut self, aus: bool) -> Self {
        self.aus = aus;
        self
    }
    /// Erklaerung beim Zeigen.
    pub fn hilfe(mut self, h: impl Into<String>) -> Self {
        self.hilfe = Some(h.into());
        self
    }
    /// Der Knopf als JSON-Element.
    pub fn wert(&self) -> Value {
        let v = json!({ "art": "knopf", "id": self.id, "text": self.text, "stil": self.stil.name(), "aus": self.aus });
        let v = mit(v, "hilfe", self.hilfe.clone().map(Value::from));
        mit(v, "nachfrage", self.nachfrage.clone().map(Value::from))
    }
}

/// Mehrere Knoepfe als JSON-Liste.
pub fn knoepfe(k: &[Knopf]) -> Vec<Value> {
    k.iter().map(Knopf::wert).collect()
}

/// Element `gruppe`: aufklappbarer Abschnitt. Klick auf den Titel meldet
/// [`crate::Ereignis::Knopf`] mit der `id` der Gruppe; auf- und zuklappen
/// entscheidet das Modul (`zu`). Wer `zu` nicht selbst fuehrt, nimmt [`Klappen`]:
/// sonst tut der Titel nichts.
pub fn gruppe(
    id: impl Into<String>,
    titel: impl Into<String>,
    zu: bool,
    info: Option<String>,
    knoepfe_: &[Knopf],
    kinder: Vec<Value>,
) -> Value {
    let v = json!({ "art": "gruppe", "id": id.into(), "titel": titel.into(), "zu": zu,
                    "knoepfe": knoepfe(knoepfe_), "kinder": kinder });
    mit(v, "info", info.map(Value::from))
}

/// Element `kachel`: eine Karte mit Marken, Fakten und Knoepfen.
#[derive(Debug, Clone, Default)]
pub struct Kachel {
    /// Eindeutig ueber die ganze Ansicht.
    pub id: String,
    /// Ueberschrift.
    pub titel: String,
    /// Zweite Zeile.
    pub untertitel: Option<String>,
    /// Nur Elemente `marke` (siehe [`marke`]).
    pub marken: Vec<Value>,
    /// Name-Wert-Paare.
    pub fakten: Vec<(String, String)>,
    /// Knoepfe der Kachel.
    pub knoepfe: Vec<Knopf>,
}

impl Kachel {
    /// Die Kachel als JSON-Element.
    pub fn wert(&self) -> Value {
        let fakten: Vec<Value> = self.fakten.iter().map(|(n, w)| json!({ "name": n, "wert": w })).collect();
        let v = json!({ "art": "kachel", "id": self.id, "titel": self.titel, "marken": self.marken,
                        "fakten": fakten, "knoepfe": knoepfe(&self.knoepfe) });
        mit(v, "untertitel", self.untertitel.clone().map(Value::from))
    }
}

/// Element `suche`: meldet [`crate::Ereignis::Eingabe`] nach 250 ms Ruhe.
pub fn suche(id: impl Into<String>, wert: impl Into<String>, platzhalter: impl Into<String>) -> Value {
    json!({ "art": "suche", "id": id.into(), "wert": wert.into(), "platzhalter": platzhalter.into() })
}

/// Element `auswahl`: Liste `(wert, text)`; meldet [`crate::Ereignis::Eingabe`].
pub fn auswahl(
    id: impl Into<String>,
    name: impl Into<String>,
    wert: impl Into<String>,
    optionen: &[(&str, &str)],
) -> Value {
    let optionen: Vec<Value> = optionen.iter().map(|(w, t)| json!({ "wert": w, "text": t })).collect();
    json!({ "art": "auswahl", "id": id.into(), "name": name.into(), "wert": wert.into(), "optionen": optionen })
}

/// Element `schalter`: Ja/Nein; meldet [`crate::Ereignis::Eingabe`] mit
/// `true`/`false`. Nie fuer Rechte: Rechte stellt nur der Host ein.
pub fn schalter(id: impl Into<String>, text: impl Into<String>, wert: bool) -> Value {
    json!({ "art": "schalter", "id": id.into(), "text": text.into(), "wert": wert })
}

/// Element `hinweis`: eine Meldung, optional mit einem Knopf.
pub fn hinweis(t: impl Into<String>, ton: Ton, knopf_: Option<&Knopf>) -> Value {
    let v = json!({ "art": "hinweis", "text": t.into(), "ton": ton.name() });
    mit(v, "knopf", knopf_.map(Knopf::wert))
}

/// Typ eines Formularfelds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feldtyp {
    /// Eine Zeile Text.
    Text,
    /// Eine Zahl.
    Zahl,
    /// Auswahl aus `optionen`.
    Auswahl,
    /// Ja/Nein.
    Schalter,
    /// Mehrzeiliger Text.
    Bereich,
}

impl Feldtyp {
    /// Alle Feldtypen in der Reihenfolge des Vertrags.
    pub const ALLE: [Feldtyp; 5] =
        [Feldtyp::Text, Feldtyp::Zahl, Feldtyp::Auswahl, Feldtyp::Schalter, Feldtyp::Bereich];

    /// Name im JSON.
    pub fn name(self) -> &'static str {
        match self {
            Feldtyp::Text => "text",
            Feldtyp::Zahl => "zahl",
            Feldtyp::Auswahl => "auswahl",
            Feldtyp::Schalter => "schalter",
            Feldtyp::Bereich => "bereich",
        }
    }
}

/// Ein Feld eines [`formular`]s. `id` ist nur im eigenen Formular eindeutig.
#[derive(Debug, Clone)]
pub struct Feld {
    /// Schluessel in [`crate::Ereignis::Formular`]`::werte`.
    pub id: String,
    /// Beschriftung.
    pub name: String,
    /// Typ.
    pub typ: Feldtyp,
    /// Startwert: nur Text, Zahl, Ja/Nein oder `null`.
    pub wert: Value,
    /// `(wert, text)` fuer [`Feldtyp::Auswahl`].
    pub optionen: Vec<(String, String)>,
    /// Erklaerung unter dem Feld.
    pub hilfe: Option<String>,
    /// Fehlermeldung unter dem Feld.
    pub fehler: Option<String>,
    /// Pflichtfeld (wird markiert, nicht vom Host geprueft).
    pub pflicht: bool,
}

/// Neues Feld ohne Optionen, Hilfe und Fehler.
pub fn feld(id: impl Into<String>, name: impl Into<String>, typ: Feldtyp, wert: Value) -> Feld {
    Feld {
        id: id.into(),
        name: name.into(),
        typ,
        wert,
        optionen: Vec::new(),
        hilfe: None,
        fehler: None,
        pflicht: false,
    }
}

impl Feld {
    /// Das Feld als JSON.
    pub fn wert(&self) -> Value {
        let mut o = Map::new();
        o.insert("id".into(), self.id.clone().into());
        o.insert("name".into(), self.name.clone().into());
        o.insert("typ".into(), self.typ.name().into());
        o.insert("wert".into(), self.wert.clone());
        o.insert("pflicht".into(), self.pflicht.into());
        if !self.optionen.is_empty() {
            let opt: Vec<Value> = self.optionen.iter().map(|(w, t)| json!({ "wert": w, "text": t })).collect();
            o.insert("optionen".into(), opt.into());
        }
        if let Some(h) = &self.hilfe {
            o.insert("hilfe".into(), h.clone().into());
        }
        if let Some(f) = &self.fehler {
            o.insert("fehler".into(), f.clone().into());
        }
        Value::Object(o)
    }
}

/// Element `formular`: meldet [`crate::Ereignis::Formular`] mit allen Werten.
pub fn formular(id: impl Into<String>, felder: &[Feld], knoepfe_: &[Knopf]) -> Value {
    let felder: Vec<Value> = felder.iter().map(Feld::wert).collect();
    json!({ "art": "formular", "id": id.into(), "felder": felder, "knoepfe": knoepfe(knoepfe_) })
}

/// Dialog fuer [`Ansicht::dialog`].
pub fn dialog(titel: impl Into<String>, inhalt: Vec<Value>, knoepfe_: &[Knopf]) -> Value {
    json!({ "titel": titel.into(), "inhalt": inhalt, "knoepfe": knoepfe(knoepfe_) })
}

/// Bricht in Tests bei einer doppelten `id` ab; im wasm kommt die Ansicht unveraendert zurueck. Die Pruefung steht
/// hier am Dateiende und nicht in `wert`: jede Zeile davor verschiebt die Zeilennummern, die Rust in die .wasm
/// schreibt. Dann hat jedes Modul einen neuen Abdruck, und ein Mensch muss jedes auf jedem PC neu freigeben.
#[inline(always)]
pub(crate) fn geprueft(v: Value) -> Value {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(id) = doppelte_id(&v) {
        panic!("id doppelt: {id}. Das Hauptfenster weist die ganze Ansicht ab, auch bei zwei Formularen mit gleichem Knopf.");
    }
    v
}

/// Erste `id`, die in der Ansicht zweimal steht. Felder zaehlen nicht (nur im eigenen Formular eindeutig), ebenso
/// wenig die Knoten eines Graphen. Laeuft nur in Tests, nicht im wasm: dort prueft das Hauptfenster selbst.
#[cfg(not(target_arch = "wasm32"))]
fn doppelte_id(ansicht: &Value) -> Option<String> {
    fn gehen(v: &Value, gesehen: &mut std::collections::BTreeSet<String>) -> Option<String> {
        if let Value::Array(liste) = v {
            return liste.iter().find_map(|w| gehen(w, gesehen));
        }
        if v.get("art").is_some() {
            if let Some(id) = v.get("id").and_then(Value::as_str) {
                if !gesehen.insert(id.to_string()) {
                    return Some(id.to_string());
                }
            }
        }
        [
            "leiste",
            "inhalt",
            "kinder",
            "knoepfe",
            "dialog",
            "aktionen",
            "menue",
            "massen",
            "zeilen",
            "posten",
            "werkzeuge",
            "kopf",
            "knopf",
            "leer",
            "avatar",
            "abzeichen",
        ]
        .iter()
        .find_map(|k| v.get(*k).and_then(|w| gehen(w, gesehen)))
    }
    gehen(ansicht, &mut std::collections::BTreeSet::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zwei_formulare(erster: &str, zweiter: &str) -> Ansicht {
        let f = [feld("pfad", "Pfad", Feldtyp::Text, json!(""))];
        let mut a = Ansicht::neu("Probe");
        a.inhalt.push(formular("a", &f, &[knopf(erster, "Los")]));
        a.inhalt.push(formular("b", &f, &[knopf(zweiter, "Los")]));
        a
    }

    #[test]
    fn gleiche_felder_in_zwei_formularen_sind_erlaubt() {
        zwei_formulare("a_los", "b_los").wert();
    }

    #[test]
    #[should_panic(expected = "id doppelt: los")]
    fn gleicher_knopf_in_zwei_formularen_faellt_im_test_auf() {
        zwei_formulare("los", "los").wert();
    }
}

/// Auf- und Zuklappen aller Gruppen an einer Stelle: `zu` an `gruppe` ist dann nur
/// die Vorgabe, bis der Mensch den Titel klickt. Lebt im Modul (etwa ein Feld
/// `klappen`), nicht im Speicher.
///
/// ```
/// use jhmod_modul::ansicht::{gruppe, Ansicht, Klappen};
/// fn bauen(k: &Klappen) -> Ansicht {
///     let mut a = Ansicht::neu("Liste");
///     a.inhalt.push(gruppe("eintraege", "Eintraege", false, None, &[], vec![]));
///     k.anwenden(&mut a);
///     a
/// }
/// let mut k = Klappen::default();
/// // Im Ereignis `Knopf { id }`, vor allem anderen:
/// assert!(k.knopf(&bauen(&k), "eintraege"));
/// assert_eq!(Klappen::zu(&bauen(&k), "eintraege"), Some(true));
/// assert!(!k.knopf(&bauen(&k), "speichern")); // kein Gruppentitel: das Modul antwortet selbst
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Klappen {
    zu: std::collections::BTreeMap<String, bool>,
}

impl Klappen {
    /// Ist `id` der Titel einer Gruppe der gezeigten Ansicht `a`, klappt sie um und
    /// sagt `true`; sonst `false`, dann gehoert der Knopf dem Modul.
    pub fn knopf(&mut self, a: &Ansicht, id: &str) -> bool {
        match Klappen::zu(a, id) {
            Some(zu) => {
                self.zu.insert(id.to_owned(), !zu);
                true
            }
            None => false,
        }
    }

    /// Die Gruppe `id` gilt wieder so, wie die Seite sie baut (etwa beim Wechsel zu einem anderen Eintrag).
    pub fn vergessen(&mut self, id: &str) {
        self.zu.remove(id);
    }

    /// Setzt `zu` jeder Gruppe in Inhalt und Dialog, die der Mensch umgeklappt hat.
    pub fn anwenden(&self, a: &mut Ansicht) {
        if self.zu.is_empty() {
            return;
        }
        for e in a.inhalt.iter_mut().chain(a.dialog.iter_mut()) {
            self.setzen(e);
        }
    }

    /// Ob die Gruppe `id` in `a` gerade zu ist; `None`, wenn `a` keine solche Gruppe hat.
    pub fn zu(a: &Ansicht, id: &str) -> Option<bool> {
        a.inhalt.iter().chain(a.dialog.iter()).find_map(|v| gruppe_suchen(v, id))
    }

    fn setzen(&self, v: &mut Value) {
        match v {
            Value::Object(o) => {
                if o.get("art").and_then(Value::as_str) == Some("gruppe") {
                    if let Some(zu) = o.get("id").and_then(Value::as_str).and_then(|id| self.zu.get(id)) {
                        o.insert("zu".into(), Value::Bool(*zu));
                    }
                }
                o.values_mut().for_each(|x| self.setzen(x));
            }
            Value::Array(a) => a.iter_mut().for_each(|x| self.setzen(x)),
            _ => {}
        }
    }
}

fn gruppe_suchen(v: &Value, id: &str) -> Option<bool> {
    match v {
        Value::Object(o) => {
            if o.get("art").and_then(Value::as_str) == Some("gruppe") && o.get("id").and_then(Value::as_str) == Some(id)
            {
                return Some(o.get("zu").and_then(Value::as_bool).unwrap_or(false));
            }
            o.values().find_map(|x| gruppe_suchen(x, id))
        }
        Value::Array(a) => a.iter().find_map(|x| gruppe_suchen(x, id)),
        _ => None,
    }
}
