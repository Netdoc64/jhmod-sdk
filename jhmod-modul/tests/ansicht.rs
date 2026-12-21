// Die Bauer der Ansicht gegen den Vertrag (vertrag.json) und gegen eine feste
// Beispielansicht (tests/beispiel-ansicht.json). Die Beispielansicht benutzt
// jede Art; ein Host kann sie mit seiner eigenen Pruefung lesen und so zeigen,
// dass er den Wortschatz dieses SDK annimmt.
//
// Neu schreiben nach einer gewollten Aenderung:
//   JHMOD_BEISPIEL_NEU=1 cargo test -p jhmod-modul --test ansicht

use std::collections::BTreeSet;

use jhmod_modul::ansicht::*;
use jhmod_modul::baukasten::{self as bk, AlsAktion};
use jhmod_modul::bild::{self, bild};
use jhmod_modul::figur::{self, figur};
use jhmod_modul::graph::{self, graph, knoten};
use jhmod_modul::medien::{self, *};
use jhmod_modul::oberflaeche::{self, oberflaeche};
use jhmod_modul::rahmen::{self, rahmen};
use jhmod_modul::werkbank::{self, Tat};
use jhmod_modul::widget;
use jhmod_modul::{json, Ereignis, Value, VERTRAG};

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
    for e in medien_beispiel() {
        a.inhalt.push(e);
    }
    a.inhalt.push(rahmen("sb", "meine-seite", "Seite aus der Box"));
    a.inhalt.push(bild("kb", "data:image/jpeg;base64,/9j/4AAQSkZJRg==", "Kachelbild"));
    a.inhalt.push(werkbank_beispiel().wert());
    a.inhalt.push(
        figur("fig", "Gezeichnete Figur, die spricht")
            .werte(json!({
                "format": "jhmod-figur-werte",
                "fassung": 1,
                "id": "funke_rot",
                "titel": "Funke in Rot",
                "basiert_auf": "funke",
                "regler": { "gesicht_breite": 0.5 },
                "haare": "kurz",
                "farben": { "haare": "#a8482c" },
                "angaben": { "herkunft": "Im Modul angepasst.", "lizenz": "Nicht festgelegt", "alterseinstufung": "alle" }
            }))
            .stimmung("freudig")
            .geste("winken")
            .wert(),
    );
    a.inhalt.push(oberflaeche(
        "ui",
        "Eigene Oberflaeche",
        json!({ "stand": 3, "liste": ["a", "b"] }),
        vec![text("Stand: 3", Ton::Normal), knopf("ui:plus", "Plus").wert()],
    ));
    a.dialog = Some(dialog(
        "Bearbeiten",
        vec![formular("f1", &felder, &[knopf("speichern", "Speichern").haupt()])],
        &[knopf("schliessen", "Schliessen")],
    ));
    a
}

/// Eine Werkbank (Ansicht v7) mit zwei verbundenen Knoten, Liste und Seitenteil.
fn werkbank_beispiel() -> werkbank::Werkbank {
    let t = String::from;
    werkbank::Werkbank {
        id: t("wb"),
        knoten: vec![
            werkbank::Knoten {
                id: t("n1"),
                titel: t("Start"),
                symbol: t("blitz"),
                farbe: t("gelb"),
                ausgaenge: vec![t("weiter")],
                ton: Some(Ton::Ok),
                stand: t("1"),
                nummer: t("1"),
                kennungen: vec![t("Z1")],
                ..Default::default()
            },
            werkbank::Knoten {
                id: t("n2"),
                titel: t("Abfrage"),
                untertitel: t("beispiel.test"),
                x: 290,
                eingaenge: vec![t("ein")],
                entwurf: true,
                ..Default::default()
            },
        ],
        kanten: vec![werkbank::Kante {
            von: t("n1"),
            aus: t("weiter"),
            nach: t("n2"),
            ein: t("ein"),
            text: t("1"),
            kennung: t("Z1"),
            entwurf: true,
        }],
        gewaehlt: Some(t("n2")),
        palette: vec![werkbank::Sorte {
            id: t("http"),
            titel: t("HTTP"),
            gruppe: t("Netz"),
            symbol: t("welt"),
            farbe: t("blau"),
            hilfe: t("Ruft eine Adresse ab"),
        }],
        seitentitel: t("Abfrage"),
        seite: vec![formular("wbf", &[feld("pfad", "Pfad", Feldtyp::Text, json!("/"))], &[])],
        beschreiben: t("Was soll hier passieren?"),
    }
}

/// Die Elemente der Ansicht v3, wie ein Video-Editor sie zeigt.
fn medien_beispiel() -> Vec<Value> {
    vec![
        video("vid", "proxy.mp4", 0, 39500).position(12000).markierung(0, 39500).bild(bild_beispiel()).wert(),
        zeitleiste("zl", 39500)
            .position(12000)
            .wellenform("wellenform.png")
            .spur(spur("clip", "Clip").abschnitt(abschnitt("c3", 0, 39500, "Clip").ziehbar(true)))
            .spur(spur("woerter", "Woerter").abschnitt(abschnitt("w10422", 120, 510, "Mueller")))
            .spur(spur("ebenen", "Ebenen").abschnitt(abschnitt("e1", 0, 2500, "Sticker").ziehbar(true)))
            .wert(),
        buehne("bu", "proxy.mp4", "9:16")
            .position(12000)
            .kasten(kasten("rahmen", KastenArt::Rahmen, 0.42, 0.5, 0.316, 1.0).verschiebbar(true))
            .kasten(kasten("e1", KastenArt::Ebene, 0.5, 0.18, 0.35, 0.12).verschiebbar(true).vorschau("bib-0042.png"))
            .bild(bild_beispiel())
            .wert(),
        textliste("tl", &[eintrag(10422, 120, "Mueller").geaendert(true), eintrag(10423, 510, "sagt")]),
        bildwahl("bw", &[objekt("bib-0042", "Herz").vorschau("bib-0042.png"), objekt("bib-0043", "Stern")]),
    ]
}

/// Ein Bild (Ansicht v10) mit jedem Feld des Vertrags.
fn bild_beispiel() -> Bild {
    medien::bild()
        .helligkeit(0.05)
        .kontrast(1.2)
        .saettigung(1.3)
        .farbtemperatur(5600.0)
        .unschaerfe(0.004)
        .graustufen(0.25)
        .negativ(0.0)
        .vignette(0.4)
        .spiegeln(true)
        .ausschnitt(0, 0.42, 0.5, 0.316, 1.0)
        .ausschnitt(30000, 0.6, 0.5, 0.2, 0.632)
}

/// Sammelt alle Elemente (mit `art`) und Felder einer Ansicht. Kaesten tragen
/// eine eigene `art` (rahmen, ebene) und sind keine Elemente, die Navigation
/// (reiter, seitenleiste) ebenso.
fn sammeln(v: &Value, elemente: &mut Vec<Value>, felder: &mut Vec<Value>) {
    match v {
        Value::Object(o) => {
            if o.contains_key("art") {
                elemente.push(v.clone());
            }
            if let Some(Value::Array(fs)) = o.get("felder") {
                felder.extend(fs.iter().cloned());
            }
            for (k, w) in o {
                if k != "kaesten" && k != "navigation" {
                    sammeln(w, elemente, felder);
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|w| sammeln(w, elemente, felder)),
        _ => {}
    }
}

/// Die Beispielansicht mit dem Rahmen der Fassung 11 (Kopf, Navigation, Werkzeuge, Meldungen, Dialog-Felder).
fn beispiel_wert() -> Value {
    let mut a = beispiel();
    for e in baukasten_beispiel() {
        a.inhalt.push(e);
    }
    let mut o = bk::Oberflaeche::neu("Beispiel");
    o.kopf = Some(
        bk::kopf("Beispiel")
            .untertitel("Alles, was der Baukasten kann")
            .pfad(Some("pfad:start"), "Start")
            .pfad(None, "Beispiel")
            .abzeichen(bk::abzeichen("neu", Ton::Info, "stern"))
            .aktion(knopf("teilen", "Teilen").nur_symbol("teilen").kuerzel("Strg+T")),
    );
    o.navigation = Some(
        bk::Navigation::reiter("reiter:start")
            .punkt(bk::punkt("reiter:start", "Start").symbol("haus"))
            .punkt(bk::punkt("reiter:mehr", "Mehr").zahl("3").hilfe("Weitere Teile"))
            .punkt(bk::punkt("reiter:zu", "Gesperrt").aus_weil("Erst anmelden")),
    );
    o.werkzeuge.push(bk::knopfgruppe(
        vec![
            knopf("ansicht:liste", "Liste").nur_symbol("liste").gewaehlt(true),
            knopf("ansicht:raster", "Raster").nur_symbol("raster").gewaehlt(false),
        ],
        true,
    ));
    o.meldungen.push(bk::meldung("m1", "Gespeichert.", Ton::Ok));
    o.meldungen.push(
        bk::meldung("m2", "Export fehlgeschlagen.", Ton::Fehler)
            .bleibt()
            .knopf(knopf("m2:nochmal", "Nochmal").symbol("aktualisieren")),
    );
    let rahmen = o.wert();
    let mut v = a.wert();
    for k in ["kopf", "navigation", "werkzeuge", "meldungen"] {
        v[k] = rahmen[k].clone();
    }
    v["dialog"]["ton"] = json!("gefahr");
    v["dialog"]["schliessen"] = json!("schliessen");
    v["dialog"]["breite"] = json!("breit");
    v
}

/// Jede Art des Baukastens (Ansicht v11).
fn baukasten_beispiel() -> Vec<Value> {
    let tabelle = bk::tabelle("clips")
        .spalte(bk::spalte("name", "Name").sortierbar().weit().hilfe("Titel des Clips"))
        .spalte(bk::spalte("dauer", "Dauer").sortierbar().rechts())
        .spalte(bk::spalte("stand", "Stand").mitte().eng())
        .zeile(
            bk::zeile("c1")
                .zelle(bk::zelle("Erster Clip").symbol("film"))
                .zelle(bk::zelle("0:42").wert(42.0))
                .zelle(bk::zelle("fertig").ton(Ton::Ok).marke())
                .aktion(knopf("c1:oeffnen", "Öffnen").nur_symbol("stift"))
                .aktion(knopf("c1:weg", "Löschen").nur_symbol("loeschen").gefahr("Clip löschen?")),
        )
        .zeile(
            bk::zeile("c2").text("Zweiter").zelle(bk::zelle("1:10").wert(70.0)).text("offen").ton(Ton::Warnung).aus(),
        )
        .sortierung("dauer", bk::Sortierung::Ab)
        .auswahl(bk::Auswahl::Viele, &["c1"])
        .massenaktion(knopf("clips:export", "Exportieren").symbol("export"))
        .leer(bk::leer("film", "Noch keine Clips", "Erst Kandidaten wählen.", None))
        .oeffnen()
        .dicht();
    let liste = bk::liste("quellen")
        .posten(
            bk::posten("q1", "Talk")
                .untertitel("1:02:00")
                .avatar(bk::avatar("Anna Berg", None))
                .abzeichen(marke("neu", Ton::Info))
                .aktion(knopf("q1:weg", "Entfernen").nur_symbol("schliessen"))
                .ton(Ton::Ok),
        )
        .posten(bk::posten("q2", "Podcast").symbol("mikrofon").aus())
        .auswahl(bk::Auswahl::Eine, &["q1"])
        .ordnen()
        .oeffnen()
        .leer(bk::leer(
            "ordner",
            "Keine Quellen",
            "",
            Some(knopf("q:neu", "Quelle hinzufügen").symbol("plus").haupt()),
        ));
    let karte = bk::karte("Projekt")
        .id("karte1")
        .untertitel("3 Clips")
        .symbol("ordner")
        .abzeichen(marke("aktiv", Ton::Ok))
        .aktion(knopf("karte1:mehr", "Mehr").nur_symbol("mehr").menue(vec![
            knopf("karte1:umbenennen", "Umbenennen").symbol("stift").aktion(),
            knopf("karte1:weg", "Löschen").gefahr("Projekt löschen?").aktion(),
        ]))
        .kind(bk::fortschritt(Some(0.4), "Rendern 40 %", Ton::Info))
        .kind(bk::fortschritt(None, "Lädt", Ton::Normal))
        .ton(Ton::Info);
    vec![
        bk::spalten_gewichtet(vec![(2, tabelle.wert()), (1, karte.wert())], bk::Ausrichtung::Oben),
        bk::raster(bk::Breite::Mittel, vec![bk::avatar("Ben", None), text("Kachel", Ton::Normal)]),
        bk::teiler(
            "teil",
            bk::Richtung::Waagrecht,
            0.3,
            liste.wert(),
            bk::schritte(&[
                ("Quelle", bk::Stand::Fertig),
                ("Kandidaten", bk::Stand::Aktiv),
                ("Export", bk::Stand::Offen),
                ("Upload", bk::Stand::Fehler),
            ]),
        ),
        bk::trenner("Mehr"),
        bk::leer(
            "suche",
            "Nichts gefunden",
            "Anderen Suchbegriff versuchen.",
            Some(knopf("suche:leeren", "Suche leeren").laedt(false)),
        ),
        bk::knopfgruppe(
            vec![
                knopf("speichern2", "Speichern").haupt().symbol("haken").kuerzel("Strg+S").laedt(true),
                knopf("rendern", "Rendern").aus_weil("Erst einen Clip wählen."),
            ],
            false,
        ),
    ]
}

#[test]
fn beispiel_wie_gespeichert() {
    let pfad = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/beispiel-ansicht.json");
    let jetzt = serde_json::to_string_pretty(&beispiel_wert()).unwrap() + "\n";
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
    let a = beispiel_wert();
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
    assert_eq!(v["nurAbFassung"]["graph"], json!(graph::FASSUNG));
    let mut b = Ansicht::neu("t");
    b.dialog = Some(dialog("d", vec![graph("h").wert()], &[]));
    assert_eq!(b.wert()["ansicht"], json!(graph::FASSUNG), "auch im Dialog");
}

#[test]
fn werkbank_wie_im_vertrag() {
    let v = vertrag();
    let w = werkbank_beispiel().wert();
    w["knoten"].as_array().unwrap().iter().for_each(|k| nur_vertrag(k, "werkbankKnoten"));
    w["kanten"].as_array().unwrap().iter().for_each(|k| nur_vertrag(k, "werkbankKante"));
    w["palette"].as_array().unwrap().iter().for_each(|k| nur_vertrag(k, "werkbankSorte"));
    assert!(w["knoten"][1].get("symbol").is_none(), "ohne Angabe gilt die Vorgabe des Hosts");
    assert_eq!(werkbank::SYMBOLE.to_vec(), namen(&v["werkbankSymbole"]));
    assert_eq!(werkbank::FARBEN.to_vec(), namen(&v["werkbankFarben"]));
    assert_eq!(werkbank::TATEN.to_vec(), namen(&v["werkbankTaten"]));
    assert_eq!(v["nurAbFassung"]["werkbank"], json!(werkbank::FASSUNG));
    assert_eq!(v["nurAbFassungFelder"]["werkbank"]["beschreiben"], json!(werkbank::FASSUNG_BESCHREIBEN));
    let fassung = |w: Value| {
        let mut a = Ansicht::neu("t");
        a.inhalt.push(w);
        a.wert()["ansicht"].clone()
    };
    assert_eq!(fassung(w), json!(7));
    // Ohne die neuen Felder zeichnet sie auch ein Host, der nur 6 kennt.
    let mut alt = werkbank_beispiel();
    alt.beschreiben.clear();
    alt.knoten
        .iter_mut()
        .for_each(|k| *k = werkbank::Knoten { nummer: String::new(), kennungen: vec![], entwurf: false, ..k.clone() });
    alt.kanten.iter_mut().for_each(|k| *k = werkbank::Kante { kennung: String::new(), entwurf: false, ..k.clone() });
    alt.seite = vec![formular("f", &[feld("nummer", "Nummer", Feldtyp::Text, json!("1"))], &[])];
    assert_eq!(fassung(alt.wert()), json!(6));
    // Jedes neue Feld fuer sich verlangt 7.
    for feld in ["nummer", "entwurf"] {
        let mut w = alt.wert();
        w["knoten"][0][feld] = json!("x");
        assert_eq!(fassung(w), json!(7), "{feld}");
    }
    let mut w = alt.wert();
    w["kanten"][0]["kennung"] = json!("Z1");
    assert_eq!(fassung(w), json!(7));
}

#[test]
fn werkbank_ereignisse_lesen() {
    let e = |v: Value| Ereignis::aus_json(v);
    // Jede Tat des Vertrags wird gelesen, wenn alle Felder da sind.
    for tat in namen(&vertrag()["werkbankTaten"]) {
        let v = e(json!({ "art": "werkbank", "id": "wb", "tat": tat, "knoten": "n1", "typ": "http", "x": 1.4, "y": -2,
            "von": "n1", "aus": "weiter", "nach": "n2", "ein": "ein", "text": "Nur grosse" }));
        assert_eq!(werkbank::tat(&v).map(|x| x.0), Some("wb"), "{tat}");
    }
    let v = e(json!({ "art": "werkbank", "id": "wb", "tat": "neu", "typ": "http", "x": 10.6, "y": 0 }));
    assert_eq!(werkbank::tat(&v), Some(("wb", Tat::Neu { typ: "http", x: 11, y: 0, hinter: None, vor: None })));
    for kaputt in [
        json!({ "art": "werkbank", "id": "wb", "tat": "neu", "typ": "http", "x": 1e9, "y": 0 }),
        json!({ "art": "werkbank", "id": "wb", "tat": "unbekannt" }),
        json!({ "art": "werkbank", "id": "wb", "tat": "beschreiben", "x": 1, "y": 1 }),
        json!({ "art": "werkbank", "id": "wb", "tat": "verbinden", "von": "n1" }),
        json!({ "art": "bildklick", "id": "wb", "tat": "vor" }),
    ] {
        assert_eq!(werkbank::tat(&e(kaputt.clone())), None, "{kaputt}");
    }
    assert_eq!(werkbank::schirm(&e(json!({ "art": "schirm", "ansicht": 6 }))), Some(6));
    assert_eq!(werkbank::schirm(&Ereignis::Start), None);
}

/// Prueft die Schluessel eines Objekts gegen eine Liste des Vertrags.
fn nur_vertrag(o: &Value, liste: &str) {
    let v = vertrag();
    let erlaubt = namen(&v[liste]);
    for k in o.as_object().unwrap().keys() {
        assert!(erlaubt.contains(k), "{liste}.{k} nicht im Vertrag");
    }
}

#[test]
fn medien_felder_wie_im_vertrag() {
    let v = vertrag();
    let e = medien_beispiel();
    let arten: Vec<&str> = e.iter().map(|x| x["art"].as_str().unwrap()).collect();
    assert_eq!(arten, medien::ARTEN.to_vec());
    for art in medien::ARTEN {
        assert_eq!(v["nurAbFassung"][art], json!(medien::FASSUNG), "{art} gilt ab Fassung 3");
    }
    nur_vertrag(&e[0]["markierung"], "markierung");
    for s in e[1]["spuren"].as_array().unwrap() {
        nur_vertrag(s, "spur");
        for a in s["abschnitte"].as_array().unwrap() {
            nur_vertrag(a, "abschnitt");
        }
    }
    for k in e[2]["kaesten"].as_array().unwrap() {
        nur_vertrag(k, "kasten");
        assert!(namen(&v["kastenArten"]).contains(&k["art"].as_str().unwrap().to_string()));
    }
    for x in e[3]["eintraege"].as_array().unwrap() {
        nur_vertrag(x, "eintrag");
        assert!(x["id"].as_str().unwrap().bytes().all(|b| b.is_ascii_digit()), "Eintrag-id ist eine Zahl als Text");
    }
    for o in e[4]["objekte"].as_array().unwrap() {
        nur_vertrag(o, "objekt");
    }
    assert_eq!(KastenArt::ALLE.map(KastenArt::name).to_vec(), namen(&v["kastenArten"]));
    // Ohne Wellenform steht null, nicht nichts.
    assert_eq!(zeitleiste("z", 1).wert()["wellenform"], Value::Null);
    assert!(video("v", "a.mp4", 0, 1).wert().get("markierung").is_none());
}

#[test]
fn medien_fassung_drei_nur_mit_medien() {
    let mut a = Ansicht::neu("t");
    a.inhalt.push(text("x", Ton::Normal));
    assert_eq!(a.wert()["ansicht"], json!(1));
    a.inhalt.push(graph("g").wert());
    assert_eq!(a.wert()["ansicht"], json!(2));
    a.inhalt.push(textliste("tl", &[]));
    assert_eq!(a.wert()["ansicht"], json!(medien::FASSUNG));
    assert_eq!(a.wert()["ansicht"], json!(3), "Medien: Fassung 3");
    a.inhalt.push(rahmen("sb", "meine-seite", "Seite"));
    assert_eq!(a.wert()["ansicht"], json!(rahmen::FASSUNG));
    assert_eq!(a.wert()["ansicht"], json!(4), "Rahmen: Fassung 4");
    a.inhalt.push(bild("kb", "data:image/png;base64,iVBORw0KGgo=", "Bild"));
    assert_eq!(a.wert()["ansicht"], json!(bild::FASSUNG));
    assert_eq!(a.wert()["ansicht"], json!(5), "Bild: Fassung 5");
    let mut b = Ansicht::neu("t");
    b.inhalt.push(gruppe("g", "G", false, None, &[], vec![bildwahl("bw", &[])]));
    assert_eq!(b.wert()["ansicht"], json!(medien::FASSUNG), "auch in einer Gruppe");
    // Ein Kasten mit art rahmen allein hebt die Fassung nicht.
    assert_eq!(medien::fassung(&json!({ "art": "rahmen" })), 1);
}

#[test]
fn medien_bild_wie_im_vertrag() {
    let v = vertrag();
    let e = medien_beispiel();
    let felder = namen(&v["medienBild"]);
    let b = &e[0]["bild"];
    let gesetzt: Vec<String> = b.as_object().unwrap().keys().cloned().collect();
    assert_eq!(gesetzt.len(), felder.len(), "das Beispiel setzt jedes Feld");
    for k in &gesetzt {
        assert!(felder.contains(k), "bild.{k} nicht im Vertrag");
    }
    for a in b["ausschnitt"].as_array().unwrap() {
        nur_vertrag(a, "ausschnitt");
    }
    // Bereiche wie im Vertrag; jedes Zahlenfeld steht dort, und dazu die beiden Felder nur fuer das Video.
    let bereiche = v["medienBildBereiche"].as_object().unwrap();
    assert_eq!(bereiche.len(), medien::BILD_BEREICHE.len());
    for (n, min, max) in medien::BILD_BEREICHE {
        let b: Vec<f64> = bereiche[n].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        assert_eq!(b, [min, max], "{n}");
    }
    let nur_video = namen(&v["medienBildNurVideo"]);
    assert_eq!(bereiche.len() + nur_video.len(), felder.len());
    // An der Buehne fallen Ausschnitt und Spiegeln weg.
    let bu = e[2]["bild"].as_object().unwrap();
    assert!(nur_video.iter().all(|k| !bu.contains_key(k)));
    assert_eq!(bu.len(), bereiche.len());
    for art in ["video", "buehne"] {
        assert!(namen(&v["elemente"][art]).contains(&"bild".to_string()));
        assert_eq!(v["nurAbFassungFelder"][art]["bild"], json!(medien::FASSUNG_BILD));
    }
}

#[test]
fn medien_bild_beschnitten_und_fassung_zehn() {
    // Werte ausserhalb des Bereichs werden beschnitten, keine Zahl aendert nichts, unbekannte Namen auch nicht.
    let b = medien::bild().helligkeit(5.0).kontrast(-1.0).unschaerfe(f64::NAN).setzen("css", 1.0);
    assert_eq!(b.zahl("helligkeit"), Some(1.0));
    assert_eq!(b.zahl("kontrast"), Some(0.0));
    assert_eq!(b.zahl("unschaerfe"), None);
    assert_eq!(b.wert(), json!({ "helligkeit": 1.0, "kontrast": 0.0 }));
    // Schluessel nach der Zeit, gleiche Zeit ersetzt, Groesse nie 0.
    let a = medien::bild()
        .ausschnitt(500, 2.0, 0.5, 0.0, 1.0)
        .ausschnitt(0, 0.5, 0.5, 0.3, 1.0)
        .ausschnitt(500, 0.4, 0.5, 0.3, 1.0);
    assert_eq!(a.ausschnitte().iter().map(|k| k.t_ms).collect::<Vec<_>>(), [0, 500]);
    assert_eq!(a.ausschnitte()[1].x, 0.4);
    assert!(medien::bild().ausschnitt(0, 0.5, 0.5, 0.0, -3.0).ausschnitte()[0].b > 0.0);
    // Ohne Bild bleibt es Fassung 3, ein leeres Bild laesst das Feld weg.
    let fassung = |e: Value| {
        let mut x = Ansicht::neu("t");
        x.inhalt.push(e);
        x.wert()["ansicht"].clone()
    };
    assert_eq!(fassung(video("v", "a.mp4", 0, 1).wert()), json!(medien::FASSUNG));
    let leer = video("v", "a.mp4", 0, 1).bild(medien::bild()).wert();
    assert!(leer.get("bild").is_none());
    assert_eq!(fassung(leer), json!(medien::FASSUNG));
    assert_eq!(
        fassung(video("v", "a.mp4", 0, 1).bild(medien::bild().spiegeln(true)).wert()),
        json!(medien::FASSUNG_BILD)
    );
    // An der Buehne gibt es nur Farbe und Effekte: nur Spiegeln laesst das Feld weg.
    let bu = buehne("b", "a.mp4", "9:16").bild(medien::bild().spiegeln(true).ausschnitt(0, 0.5, 0.5, 0.3, 1.0)).wert();
    assert!(bu.get("bild").is_none());
    assert_eq!(fassung(bu), json!(medien::FASSUNG));
    let mut g = Ansicht::neu("t");
    g.inhalt.push(gruppe(
        "g",
        "G",
        false,
        None,
        &[],
        vec![buehne("b", "a.mp4", "9:16").bild(medien::bild().vignette(0.5)).wert()],
    ));
    assert_eq!(g.wert()["ansicht"], json!(medien::FASSUNG_BILD), "auch in einer Gruppe");
}

#[test]
fn handles() {
    for h in ["proxy.mp4", "p1_wellenform-2.png", "a"] {
        assert!(handle_gueltig(h), "{h}");
    }
    for h in ["", ".x", "a/b", "a\\b", "a..b", "c:x", "a b", "ü"] {
        assert!(!handle_gueltig(h), "{h}");
    }
}

#[test]
fn jedes_medienereignis_wird_gelesen() {
    let v = vertrag();
    let beispiele = [
        json!({"art":"abspielkopf","id":"vid","position_ms":12500}),
        json!({"art":"markiert","id":"vid","in_ms":800,"out_ms":38000}),
        json!({"art":"abschnitt","id":"zl","spur":"clip","abschnitt":"c3","aktion":"gezogen","von_ms":800,"bis_ms":38000}),
        json!({"art":"abschnitt","id":"zl","spur":"ebenen","abschnitt":"e1","aktion":"geteilt","bei_ms":1200}),
        json!({"art":"kasten","id":"bu","kasten":"rahmen","x":0.40,"y":0.5,"b":0.316,"h":1.0}),
        json!({"art":"wort","id":"tl","index":10422,"text":"Mueller"}),
        json!({"art":"gewaehlt","id":"bw","objekt":"bib-0042"}),
    ];
    let mut arten = BTreeSet::new();
    for b in &beispiele {
        let art = b["art"].as_str().unwrap();
        let felder = namen(&v["medienEreignisse"][art]);
        for k in b.as_object().unwrap().keys() {
            assert!(felder.contains(k), "{art}.{k} nicht im Vertrag");
        }
        if let Some(a) = b.get("aktion") {
            assert!(namen(&v["abschnittAktionen"]).contains(&a.as_str().unwrap().to_string()));
        }
        // Der Host schickt es als Anderes; das SDK liest es typisiert.
        let e = Ereignis::aus_json(b.clone());
        assert!(matches!(e, Ereignis::Anderes(_)), "{art} bleibt Anderes (Rust-Schnittstelle bricht nicht)");
        assert!(Medienereignis::aus(&e).is_some(), "{art} nicht gelesen");
        arten.insert(art.to_string());
    }
    let alle: BTreeSet<String> = v["medienEreignisse"].as_object().unwrap().keys().cloned().collect();
    assert_eq!(arten, alle, "jede Ereignisart der Ansicht v3 hat ein Beispiel");

    assert_eq!(
        Medienereignis::aus_json(&beispiele[3]),
        Some(Medienereignis::Abschnitt {
            id: "zl".into(),
            spur: "ebenen".into(),
            abschnitt: "e1".into(),
            aktion: Aktion::Geteilt { bei_ms: 1200 },
        })
    );
    assert_eq!(
        Medienereignis::aus_json(&beispiele[5]),
        Some(Medienereignis::Wort { id: "tl".into(), index: 10422, text: "Mueller".into() })
    );
}

#[test]
fn kaputte_medienereignisse_sind_none() {
    for b in [
        json!({"art":"abspielkopf","id":"vid","position_ms":-1}),
        json!({"art":"abspielkopf","id":"vid","position_ms":1.5}),
        json!({"art":"abspielkopf","position_ms":1}),
        json!({"art":"abschnitt","id":"zl","spur":"clip","abschnitt":"c3","aktion":"geschoben","bei_ms":1}),
        json!({"art":"kasten","id":"bu","kasten":"rahmen","x":1.2,"y":0.5,"b":0.3,"h":1.0}),
        json!({"art":"wort","id":"tl","index":"10422","text":"x"}),
        json!({"art":"knopf","id":"x"}),
    ] {
        assert_eq!(Medienereignis::aus_json(&b), None, "{b}");
    }
    assert_eq!(Medienereignis::aus(&Ereignis::Takt), None);
}

#[test]
fn rahmen_felder_wie_im_vertrag_und_fassung_vier() {
    let v = vertrag();
    let e = rahmen("sb", "meine-seite", "Seite aus der Box");
    let erlaubt = namen(&v["elemente"]["rahmen"]);
    for k in e.as_object().unwrap().keys() {
        assert!(erlaubt.contains(k), "rahmen.{k} nicht im Vertrag");
    }
    assert_eq!(v["nurAbFassung"]["rahmen"], json!(rahmen::FASSUNG), "rahmen gilt ab Fassung 4");
    assert_eq!(rahmen::ARTEN.to_vec(), vec!["rahmen"]);
    assert!(medien::handle_gueltig(e["seite"].as_str().unwrap()));
    let mut a = Ansicht::neu("t");
    a.inhalt.push(gruppe("g", "G", false, None, &[], vec![e]));
    assert_eq!(a.wert()["ansicht"], json!(rahmen::FASSUNG), "auch in einer Gruppe");
    // Ein Kasten der Buehne mit art rahmen ist kein Rahmen: er traegt kein Feld seite.
    let mut b = Ansicht::neu("t");
    b.inhalt.push(buehne("bu", "m.mp4", "9:16").kasten(kasten("rahmen", KastenArt::Rahmen, 0.4, 0.5, 0.3, 1.0)).wert());
    assert_eq!(b.wert()["ansicht"], json!(medien::FASSUNG));
}

#[test]
fn bild_felder_wie_im_vertrag_und_fassung_fuenf() {
    let v = vertrag();
    let e = bild("kb", "data:image/jpeg;base64,/9j/4AAQSkZJRg==", "Kachelbild");
    let erlaubt = namen(&v["elemente"]["bild"]);
    for k in e.as_object().unwrap().keys() {
        assert!(erlaubt.contains(k), "bild.{k} nicht im Vertrag");
    }
    assert_eq!(v["nurAbFassung"]["bild"], json!(bild::FASSUNG), "bild gilt ab Fassung 5");
    assert_eq!(bild::ARTEN.to_vec(), vec!["bild"]);
    assert!(v["grenzen"]["ansicht"]["bildMax"].as_u64().unwrap() < v["grenzen"]["ansichtMaxBytes"].as_u64().unwrap());
    let mut a = Ansicht::neu("t");
    a.inhalt.push(gruppe("g", "G", false, None, &[], vec![e]));
    assert_eq!(a.wert()["ansicht"], json!(bild::FASSUNG), "auch in einer Gruppe");
    // Ein Kasten oder Objekt mit vorschau (Fassung 3) ist kein Bild.
    let mut b = Ansicht::neu("t");
    b.inhalt.push(bildwahl("bw", &[]));
    assert_eq!(b.wert()["ansicht"], json!(medien::FASSUNG));
}

#[test]
fn bild_quellen_nur_data_bilder() {
    for ok in ["data:image/jpeg;base64,/9j/4AAQ", "data:image/png;base64,iVBOR==", "data:image/webp;base64,UklGRg="] {
        assert!(bild::quelle_gueltig(ok), "{ok}");
    }
    for schlecht in [
        "",
        "http://x/y.jpg",
        "https://x/y.png",
        "data:image/svg+xml;base64,PHN2Zz4=",
        "data:text/html;base64,PGI+",
        "data:image/jpeg,abc",
        "data:image/jpeg;base64,",
        "data:image/jpeg;base64,ab cd",
        "data:image/jpeg;base64,a=b",
        "data:image/jpeg;base64,abc===",
        "javascript:alert(1)",
    ] {
        assert!(!bild::quelle_gueltig(schlecht), "{schlecht}");
    }
    assert!(bild::quelle_gueltig(&bild::jpeg_quelle("/9j/4AAQ")));
    // Das Muster im Vertrag nimmt dieselben Quellen.
    assert!(vertrag()["bildQuelleMuster"].as_str().unwrap().contains("jpeg|png|webp"));
}

#[test]
fn bildklick_wie_im_vertrag() {
    let v = vertrag();
    let k = bild::bild_klickbar("kb", "data:image/jpeg;base64,/9j/4AAQSkZJRg==", "Kachelbild");
    assert_eq!(k["klickbar"], json!(true));
    let erlaubt = namen(&v["elemente"]["bild"]);
    for f in k.as_object().unwrap().keys() {
        assert!(erlaubt.contains(f), "bild.{f} nicht im Vertrag");
    }
    // Ein Bild ohne klickbar traegt das Feld nicht; die Fassung bleibt 5.
    assert!(bild("kb", "data:image/jpeg;base64,/9j/4AAQSkZJRg==", "")["klickbar"].is_null());
    let mut a = Ansicht::neu("t");
    a.inhalt.push(k);
    assert_eq!(a.wert()["ansicht"], json!(bild::FASSUNG));

    let e = json!({"art":"bildklick","id":"kb","x":0.25,"y":0.5});
    let felder = namen(&v["bildEreignisse"]["bildklick"]);
    for f in e.as_object().unwrap().keys() {
        assert!(felder.contains(f), "bildklick.{f} nicht im Vertrag");
    }
    let ev = Ereignis::aus_json(e);
    assert!(matches!(ev, Ereignis::Anderes(_)), "bildklick bleibt Anderes");
    assert_eq!(bild::Bildklick::aus(&ev), Some(bild::Bildklick { id: "kb", x: 0.25, y: 0.5 }));
    for schlecht in [
        json!({"art":"bildklick","id":"kb","x":1.5,"y":0.5}),
        json!({"art":"bildklick","id":"kb","x":0.5}),
        json!({"art":"knopf","id":"kb"}),
    ] {
        assert_eq!(bild::Bildklick::aus_json(&schlecht), None, "{schlecht}");
    }
}

#[test]
fn figur_felder_wie_im_vertrag_und_fassung_acht() {
    let v = vertrag();
    let erlaubt = namen(&v["elemente"]["figur"]);
    let voll = figur("fig", "Figur").datei("eigene-figur.vrm").stimmung("freudig").geste("winken").wert();
    let angepasst = figur("fig", "Figur").werte(json!({ "format": "jhmod-figur-werte", "fassung": 1 })).wert();
    let mut gesetzt: Vec<&String> =
        voll.as_object().unwrap().keys().chain(angepasst.as_object().unwrap().keys()).collect();
    gesetzt.sort();
    gesetzt.dedup();
    for k in &gesetzt {
        assert!(erlaubt.contains(k), "figur.{k} nicht im Vertrag");
    }
    assert_eq!(gesetzt.len(), erlaubt.len(), "der Bauer kann jedes Feld des Vertrags setzen");
    assert_eq!(v["nurAbFassung"]["figur"], json!(figur::FASSUNG), "figur gilt ab Fassung 8");
    assert!(v["ansicht"].as_u64() >= Some(u64::from(figur::FASSUNG_WERTE)));
    assert_eq!(figur::ARTEN.to_vec(), vec!["figur"]);
    assert_eq!(v["figurNameMuster"], json!(figur::NAME_MUSTER));
    assert_eq!(v["figurNeutral"], json!(figur::NEUTRAL));
    // Ohne Angaben: die Figur des Hosts, neutral, ohne Geste und ohne Datei.
    let schlicht = figur("fig", "Figur").wert();
    assert_eq!(schlicht, json!({ "art": "figur", "id": "fig", "stimmung": "neutral", "alt": "Figur" }));
    let mut a = Ansicht::neu("t");
    a.inhalt.push(gruppe("g", "G", false, None, &[], vec![schlicht]));
    assert_eq!(a.wert()["ansicht"], json!(figur::FASSUNG), "auch in einer Gruppe");
    // Eine Ansicht ohne Figur bleibt, wo sie war.
    let mut b = Ansicht::neu("t");
    b.inhalt.push(bild("kb", "data:image/png;base64,iVBORw0KGgo=", "Bild"));
    assert_eq!(b.wert()["ansicht"], json!(bild::FASSUNG));
}

#[test]
fn figur_werte_erst_ab_fassung_neun_und_nur_als_kleines_objekt() {
    let v = vertrag();
    assert_eq!(v["nurAbFassungFelder"]["figur"]["werte"], json!(figur::FASSUNG_WERTE));
    assert_eq!(v["figurWerteMaxBytes"], json!(figur::WERTE_MAX_BYTES));
    let werte = json!({ "format": "jhmod-figur-werte", "fassung": 1, "regler": { "gesicht_breite": 0.5 } });
    let e = figur("fig", "Figur").werte(werte.clone()).wert();
    assert_eq!(e["werte"], werte);
    let mut a = Ansicht::neu("t");
    a.inhalt.push(gruppe("g", "G", false, None, &[], vec![e]));
    assert_eq!(a.wert()["ansicht"], json!(figur::FASSUNG_WERTE), "mit werte Fassung 9, auch in einer Gruppe");
    let mut ohne = Ansicht::neu("t");
    ohne.inhalt.push(figur("fig", "Figur").wert());
    assert_eq!(ohne.wert()["ansicht"], json!(figur::FASSUNG), "ohne werte bleibt die Figur Fassung 8");
    // Kein Objekt oder zu gross: faellt weg, die Figur bleibt die des Hosts.
    for schlecht in
        [json!("funke"), json!([1, 2]), json!(7), Value::Null, json!({ "x": "y".repeat(figur::WERTE_MAX_BYTES) })]
    {
        assert!(figur("fig", "Figur").werte(schlecht).wert().get("werte").is_none());
    }
    // Werte und Figurdatei schliessen sich aus: das zuletzt Genannte gilt.
    let datei = figur("fig", "Figur").werte(werte.clone()).datei("eigene-figur.vrm").wert();
    assert!(datei.get("werte").is_none() && datei["figur"] == json!("eigene-figur.vrm"));
    let angepasst = figur("fig", "Figur").datei("eigene-figur.vrm").werte(werte).wert();
    assert!(angepasst.get("figur").is_none() && angepasst["werte"].is_object());
}

#[test]
fn figur_namen_nur_in_der_form_des_vertrags() {
    for ok in ["neutral", "freudig", "a", "ueberrascht_2", &"a".repeat(32)] {
        assert!(figur::name_gueltig(ok), "{ok}");
    }
    for schlecht in ["", "Freudig", "2fach", "sehr froh", "froh-lich", "fröhlich", "a\"b", &"a".repeat(33)] {
        assert!(!figur::name_gueltig(schlecht), "{schlecht}");
    }
    // Ungueltiges wird neutral bzw. faellt weg, statt die Ansicht ungueltig zu machen.
    let e = figur("fig", "Figur").stimmung("SEHR FROH").geste("<script>").wert();
    assert_eq!(e["stimmung"], json!("neutral"));
    assert!(e["geste"].is_null());
}

#[test]
fn figurstand_wie_im_vertrag() {
    let v = vertrag();
    let felder = namen(&v["figurEreignisse"]["figurstand"]);
    let e = json!({"art":"figurstand","id":"fig","zustand":"ersatz","grund":"kein WebGPU"});
    for f in e.as_object().unwrap().keys() {
        assert!(felder.contains(f), "figurstand.{f} nicht im Vertrag");
    }
    let ev = Ereignis::aus_json(e);
    assert!(matches!(ev, Ereignis::Anderes(_)), "figurstand bleibt Anderes");
    assert_eq!(
        figur::Figurstand::aus(&ev),
        Some(figur::Figurstand { id: "fig", zustand: figur::Zustand::Ersatz, grund: "kein WebGPU" })
    );
    // Jeder Zustand des Vertrags ist lesbar, und das SDK kennt keinen weiteren.
    let zustaende = namen(&v["figurZustaende"]);
    for z in &zustaende {
        let e = json!({"art":"figurstand","id":"fig","zustand":z});
        let gelesen = figur::Figurstand::aus_json(&e).unwrap_or_else(|| panic!("{z}"));
        assert_eq!(gelesen.zustand.name(), z);
        assert_eq!(gelesen.grund, "");
    }
    assert_eq!(zustaende.len(), 5);
    for schlecht in [
        json!({"art":"figurstand","id":"fig","zustand":"tanzt"}),
        json!({"art":"figurstand","zustand":"bereit"}),
        json!({"art":"bildklick","id":"fig","zustand":"bereit"}),
    ] {
        assert_eq!(figur::Figurstand::aus_json(&schlecht), None, "{schlecht}");
    }
}

#[test]
fn oberflaeche_ab_fassung_12() {
    let v = vertrag();
    assert_eq!(v["nurAbFassung"]["oberflaeche"], json!(oberflaeche::FASSUNG), "oberflaeche gilt ab Fassung 12");
    const { assert!(oberflaeche::FASSUNG < widget::FASSUNG, "Widget (13) kam nach der Web-Oberflaeche (12)") };
    assert_eq!(v["ansicht"], json!(widget::FASSUNG), "hoechste Fassung ist die des Widgets; eine neue hebt beides mit");
    assert_eq!(namen(&v["elemente"]["oberflaeche"]), vec!["art", "id", "titel", "daten", "ersatz"]);
    assert_eq!(namen(&v["oberflaecheEreignisse"]["oberflaeche"]), vec!["art", "name", "daten"]);
    assert_eq!(v["oberflaeche"]["abschnitt"], json!(oberflaeche::ABSCHNITT));

    let mut a = Ansicht::neu("O");
    a.inhalt.push(text("ohne", Ton::Normal));
    assert_eq!(a.wert()["ansicht"], json!(1));
    a.inhalt.push(gruppe("g", "G", false, None, &[], vec![oberflaeche("ui", "UI", json!(null), vec![])]));
    assert_eq!(a.wert()["ansicht"], json!(oberflaeche::FASSUNG), "auch in einer Gruppe");
}

#[test]
fn oberflaeche_meldung_lesen() {
    let ev = Ereignis::aus_json(json!({ "art": "oberflaeche", "name": "gewaehlt", "daten": { "zeile": 2 } }));
    let m = oberflaeche::Meldung::aus(&ev).unwrap();
    assert_eq!(m.name, "gewaehlt");
    assert_eq!(m.daten["zeile"], json!(2));
    let ohne = Ereignis::aus_json(json!({ "art": "oberflaeche", "name": "leer" }));
    assert_eq!(oberflaeche::Meldung::aus(&ohne).unwrap().daten, &Value::Null);
    for schlecht in [
        json!({ "art": "knopf", "id": "x" }),
        json!({ "art": "oberflaeche" }),
        json!({ "art": "oberflaeche", "name": 3 }),
    ] {
        assert_eq!(oberflaeche::Meldung::aus_json(&schlecht), None, "{schlecht}");
    }
}

#[test]
fn klappen_klappt_gruppen_auch_in_tiefe_und_dialog() {
    use jhmod_modul::ansicht::Klappen;
    let bauen = |k: &Klappen| {
        let mut a = Ansicht::neu("K");
        let innen = gruppe("innen", "Innen", true, None, &[], vec![]);
        a.inhalt.push(gruppe("aussen", "Aussen", false, None, &[], vec![innen]));
        a.dialog = Some(dialog("D", vec![gruppe("im-dialog", "Im Dialog", false, None, &[], vec![])], &[]));
        k.anwenden(&mut a);
        a
    };
    let mut k = Klappen::default();
    for (id, vorgabe) in [("aussen", false), ("innen", true), ("im-dialog", false)] {
        assert_eq!(Klappen::zu(&bauen(&k), id), Some(vorgabe), "{id}");
        assert!(k.knopf(&bauen(&k), id), "{id}");
        assert_eq!(Klappen::zu(&bauen(&k), id), Some(!vorgabe), "{id}");
        assert!(k.knopf(&bauen(&k), id));
        assert_eq!(Klappen::zu(&bauen(&k), id), Some(vorgabe), "{id} zurück");
    }
    assert!(k.knopf(&bauen(&k), "innen"));
    k.vergessen("innen");
    assert_eq!(Klappen::zu(&bauen(&k), "innen"), Some(true), "vergessen: wieder die Vorgabe");
    assert!(!k.knopf(&bauen(&k), "kein-titel"));
    assert_eq!(Klappen::zu(&bauen(&k), "kein-titel"), None);
}
