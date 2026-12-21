// Ansicht 13: das Widget gegen den Vertrag (vertrag.json), gegen seine Grenzen (widget.json) und gegen eine feste
// Beispieldatei (tests/beispiel-widget.json), die ein Host mit seiner eigenen Pruefung lesen kann.
//
// Neu schreiben nach einer gewollten Aenderung:
//   JHMOD_BEISPIEL_NEU=1 cargo test -p jhmod-modul --test widget

use jhmod_modul::ansicht::*;
use jhmod_modul::widget::{self, anfrage, Groesse, Widget};
use jhmod_modul::{angebot, json, Ereignis, Modul, Value, VERTRAG};

fn vertrag() -> Value {
    serde_json::from_str(VERTRAG).unwrap()
}

fn grenzen() -> Value {
    serde_json::from_str(widget::GRENZEN).unwrap()
}

fn beispiel() -> Widget {
    let mut k = Kachel { id: "clip-1".into(), titel: "Clip 1".into(), ..Kachel::default() };
    k.marken.push(marke("neu", Ton::Info));
    k.knoepfe.push(knopf("freigeben:clip-1", "Freigeben").haupt());
    Widget::neu(Groesse::Breit, "Zum Freigeben").mit(text("2 Clips warten", Ton::Normal)).mit(k.wert())
}

#[test]
fn beispiel_wie_gespeichert() {
    let pfad = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/beispiel-widget.json");
    let jetzt = serde_json::to_string_pretty(&beispiel().wert()).unwrap() + "\n";
    if std::env::var_os("JHMOD_BEISPIEL_NEU").is_some() {
        std::fs::write(pfad, &jetzt).unwrap();
    }
    let gespeichert = std::fs::read_to_string(pfad).unwrap().replace("\r\n", "\n");
    assert_eq!(jetzt, gespeichert, "Beispiel-Widget geaendert: JHMOD_BEISPIEL_NEU=1 setzen und Aenderung pruefen");
}

#[test]
fn fassung_wurzel_und_ereignis_wie_im_vertrag() {
    let v = vertrag();
    assert_eq!(v["widgetFassung"], json!(widget::FASSUNG));
    assert_eq!(v["ansicht"], json!(widget::FASSUNG), "Ansicht 13 ist die hoechste Fassung");
    let w = beispiel().wert();
    for k in w.as_object().unwrap().keys() {
        assert!(v["wurzel"].as_array().unwrap().contains(&json!(k)), "Wurzel.{k} nicht im Vertrag");
    }
    for k in w["widget"].as_object().unwrap().keys() {
        assert!(v["widget"].as_array().unwrap().contains(&json!(k)), "widget.{k} nicht im Vertrag");
    }
    assert_eq!(v["widgetEreignisse"]["widget"], json!(["art", "groesse"]));
}

#[test]
fn groessen_und_arten_wie_in_widget_json() {
    let g = grenzen();
    let namen: Vec<&str> = g["groessen"].as_object().unwrap().keys().map(String::as_str).collect();
    let mut sdk: Vec<&str> = Groesse::ALLE.iter().map(|x| x.name()).collect();
    sdk.sort();
    let mut daten = namen.clone();
    daten.sort();
    assert_eq!(sdk, daten);
    assert_eq!(g["fassung"], json!(widget::FASSUNG));
    for x in Groesse::ALLE {
        assert_eq!(Groesse::aus_name(x.name()), Some(x));
        assert!(x.elemente_max() > 0);
    }
    assert_eq!(Groesse::aus_name("9x9"), None);
    let arten = g["arten"].as_array().unwrap();
    for e in beispiel().wert()["inhalt"].as_array().unwrap() {
        assert!(arten.contains(&e["art"]), "Art {} gibt es im Widget nicht", e["art"]);
    }
}

#[test]
fn anfrage_liest_das_ereignis() {
    assert_eq!(anfrage(&Ereignis::aus_json(json!({ "art": "widget", "groesse": "2x2" }))), Some(Groesse::Gross));
    assert_eq!(anfrage(&Ereignis::aus_json(json!({ "art": "widget", "groesse": "5x5" }))), None);
    assert_eq!(anfrage(&Ereignis::aus_json(json!({ "art": "takt" }))), None);
}

struct MitWidget;
impl Modul for MitWidget {
    fn ereignis(&mut self, _e: Ereignis) {}
    fn ansicht(&self) -> Ansicht {
        Ansicht::neu("gross")
    }
    fn widget(&self, g: Groesse) -> Option<Widget> {
        Some(Widget::neu(g, "klein").mit(text("1", Ton::Normal)))
    }
}

struct OhneWidget;
impl Modul for OhneWidget {
    fn ereignis(&mut self, _e: Ereignis) {}
    fn ansicht(&self) -> Ansicht {
        Ansicht::neu("gross")
    }
}

#[test]
fn das_makro_antwortet_auf_widget_mit_dem_widget_sonst_mit_der_ansicht() {
    let antwort = |m: &mut dyn FnMut(Value) -> Vec<u8>, e: Value| -> Value { serde_json::from_slice(&m(e)).unwrap() };
    let mut mit = MitWidget;
    let mut f = |e: Value| angebot::__ereignis(&mut mit, e);
    let w = antwort(&mut f, json!({ "art": "widget", "groesse": "1x1" }));
    assert_eq!(w["widget"]["groesse"], json!("1x1"));
    assert_eq!(w["ansicht"], json!(13));
    let a = antwort(&mut f, json!({ "art": "takt" }));
    assert_eq!(a["titel"], json!("gross"));
    assert!(a.get("widget").is_none());
    let mut ohne = OhneWidget;
    let mut g = |e: Value| angebot::__ereignis(&mut ohne, e);
    assert_eq!(antwort(&mut g, json!({ "art": "widget", "groesse": "1x1" }))["titel"], json!("gross"));
}
