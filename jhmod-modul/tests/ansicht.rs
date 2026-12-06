// Die Bauer der Ansicht gegen den Vertrag (vertrag.json) und gegen eine feste
// Beispielansicht (tests/beispiel-ansicht.json). Die Beispielansicht benutzt
// jede Art; ein Host kann sie mit seiner eigenen Pruefung lesen und so zeigen,
// dass er den Wortschatz dieses SDK annimmt.
//
// Neu schreiben nach einer gewollten Aenderung:
//   JHMOD_BEISPIEL_NEU=1 cargo test -p jhmod-modul --test ansicht

use std::collections::BTreeSet;

use jhmod_modul::ansicht::*;
use jhmod_modul::graph::{self, graph, knoten};
use jhmod_modul::{json, Value, VERTRAG};

fn vertrag() -> Value {
    serde_json::from_str(VERTRAG).unwrap()
}

fn namen(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn beispiel() -> Ansicht {
    let mut a = Ansicht::neu("Beispiel");
    a.leiste.push(suche("suche", "", "filtern"));
    a.leiste.push(auswahl("filter", "Zeige", "alle", &[("alle", "Alle"), ("offen", "Offen")]));
    a.leiste.push(knopf("neu", "Neu").haupt().hilfe("Legt einen Eintrag an").wert());
    a.inhalt.push(hinweis("Gespeichert", Ton::Ok, Some(&knopf("rueckgaengig", "Rueckgaengig"))));
    a.inhalt.push(text("Ein Absatz", Ton::Gedaempft));
    a.inhalt.push(schalter("nur-offene", "Nur offene", true));
    let kachel = Kachel {
        id: "k1".into(),
        titel: "Eintrag".into(),
        untertitel: Some("zweite Zeile".into()),
        marken: vec![marke("offen", Ton::Warnung)],
        fakten: vec![("Groesse".into(), "3".into())],
        knoepfe: vec![knopf("k1:weg", "Loeschen").gefahr("Wirklich loeschen?"), knopf("k1:aus", "Aus").aus(true)],
    };
    a.inhalt.push(gruppe(
        "g1",
        "Gruppe",
        false,
        Some("1 Eintrag".into()),
        &[knopf("g1:alle", "Alle")],
        vec![kachel.wert()],
    ));
    let mut name = feld("name", "Name", Feldtyp::Text, json!("A"));
    name.pflicht = true;
    name.hilfe = Some("Wie der Eintrag heisst".into());
    let mut art = feld("art", "Art", Feldtyp::Auswahl, json!("x"));
    art.optionen = vec![("x".into(), "X".into()), ("y".into(), "Y".into())];
    let mut menge = feld("menge", "Menge", Feldtyp::Zahl, json!(3));
    menge.fehler = Some("zu klein".into());
    let felder = [
        name,
        art,
        menge,
        feld("an", "An", Feldtyp::Schalter, json!(false)),
        feld("notiz", "Notiz", Feldtyp::Bereich, Value::Null),
    ];
    a.inhalt.push(
        graph("ablauf")
            .knoten(knoten("n1", "Start", 0, 0).ausgang("weiter"))
            .knoten(knoten("n2", "Schritt", 200, 0).eingang("ein").ausgang("ok").ausgang("fehler"))
            .kante("n1", "weiter", "n2", "ein")
            .wert(),
    );
    a.dialog = Some(dialog(
        "Bearbeiten",
        vec![formular("f1", &felder, &[knopf("speichern", "Speichern").haupt()])],
        &[knopf("schliessen", "Schliessen")],
    ));
    a
}

/// Sammelt alle Elemente (mit `art`) und Felder einer Ansicht.
fn sammeln(v: &Value, elemente: &mut Vec<Value>, felder: &mut Vec<Value>) {
    match v {
        Value::Object(o) => {
            if o.contains_key("art") {
                elemente.push(v.clone());
            }
            if let Some(Value::Array(fs)) = o.get("felder") {
                felder.extend(fs.iter().cloned());
            }
            for w in o.values() {
                sammeln(w, elemente, felder);
            }
        }
        Value::Array(a) => a.iter().for_each(|w| sammeln(w, elemente, felder)),
        _ => {}
    }
}

#[test]
fn beispiel_wie_gespeichert() {
    let pfad = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/beispiel-ansicht.json");
    let jetzt = serde_json::to_string_pretty(&beispiel().wert()).unwrap() + "\n";
    if std::env::var_os("JHMOD_BEISPIEL_NEU").is_some() {
        std::fs::write(pfad, &jetzt).unwrap();
    }
    let gespeichert = std::fs::read_to_string(pfad).unwrap().replace("\r\n", "\n");
    assert_eq!(jetzt, gespeichert, "Beispielansicht geaendert: JHMOD_BEISPIEL_NEU=1 setzen und Aenderung pruefen");
}

#[test]
fn jede_art_im_beispiel_und_nur_bekannte_felder() {
    let v = vertrag();
    let mut elemente = Vec::new();
    let mut felder = Vec::new();
    let a = beispiel().wert();
    sammeln(&a, &mut elemente, &mut felder);

    let erlaubt = v["elemente"].as_object().unwrap();
    let mut gesehen = BTreeSet::new();
    for e in &elemente {
        let art = e["art"].as_str().unwrap();
        let felder_der_art = namen(erlaubt.get(art).unwrap_or_else(|| panic!("Art {art} nicht im Vertrag")));
        for k in e.as_object().unwrap().keys() {
            assert!(felder_der_art.contains(k), "{art}.{k} nicht im Vertrag");
        }
        gesehen.insert(art.to_string());
    }
    let alle: BTreeSet<String> = erlaubt.keys().cloned().collect();
    assert_eq!(gesehen, alle, "das Beispiel muss jede Art benutzen");

    let feld_erlaubt = namen(&v["feld"]);
    let mut typen = BTreeSet::new();
    for f in &felder {
        for k in f.as_object().unwrap().keys() {
            assert!(feld_erlaubt.contains(k), "Feld.{k} nicht im Vertrag");
        }
        typen.insert(f["typ"].as_str().unwrap().to_string());
    }
    assert_eq!(typen, namen(&v["feldtypen"]).into_iter().collect(), "das Beispiel muss jeden Feldtyp benutzen");

    for k in a.as_object().unwrap().keys() {
        assert!(namen(&v["wurzel"]).contains(k), "Wurzel.{k} nicht im Vertrag");
    }
    for k in a["dialog"].as_object().unwrap().keys() {
        assert!(namen(&v["dialog"]).contains(k), "Dialog.{k} nicht im Vertrag");
    }
}

#[test]
fn toene_stile_feldtypen_wie_im_vertrag() {
    let v = vertrag();
    assert_eq!(Ton::ALLE.map(Ton::name).to_vec(), namen(&v["toene"]));
    assert_eq!(Stil::ALLE.map(Stil::name).to_vec(), namen(&v["stile"]));
    assert_eq!(Feldtyp::ALLE.map(Feldtyp::name).to_vec(), namen(&v["feldtypen"]));
}

#[test]
fn gefahr_hat_nachfrage() {
    let k = knopf("x", "X").gefahr("Sicher?").wert();
    assert_eq!(k["stil"], json!("gefahr"));
    assert_eq!(k["nachfrage"], json!("Sicher?"));
    assert!(knopf("y", "Y").wert().get("nachfrage").is_none());
}

#[test]
fn graph_felder_wie_im_vertrag_und_fassung() {
    let v = vertrag();
    let g = graph("g")
        .knoten(knoten("a", "A", 1, 2).ausgang("ok"))
        .knoten(knoten("b", "B", 3, 4).eingang("ein"))
        .kante("a", "ok", "b", "ein")
        .wert();
    for k in g.as_object().unwrap().keys() {
        assert!(namen(&v["elemente"]["graph"]).contains(k), "graph.{k} nicht im Vertrag");
    }
    for k in g["knoten"][0].as_object().unwrap().keys() {
        assert!(namen(&v["knoten"]).contains(k), "Knoten.{k} nicht im Vertrag");
    }
    for k in g["kanten"][0].as_object().unwrap().keys() {
        assert!(namen(&v["kante"]).contains(k), "Kante.{k} nicht im Vertrag");
    }
    // Ohne Graph bleibt es Fassung 1 (laeuft auf jedem Host), mit Graph wird es 2.
    assert_eq!(Ansicht::neu("t").wert()["ansicht"], json!(v["ansichtGrundfassung"]));
    let mut a = Ansicht::neu("t");
    a.inhalt.push(g);
    assert_eq!(a.wert()["ansicht"], json!(graph::FASSUNG));
    assert_eq!(a.wert()["ansicht"], v["ansicht"]);
    let mut b = Ansicht::neu("t");
    b.dialog = Some(dialog("d", vec![graph("h").wert()], &[]));
    assert_eq!(b.wert()["ansicht"], json!(graph::FASSUNG), "auch im Dialog");
}
