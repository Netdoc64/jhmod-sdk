//! Modul `kanal`: Argumente und Antworten der Werkzeuge `kern_kanal_*`.

use jhmod_modul::{ersatz, json, kanal, Value};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn rufe_und_antworten() {
    let gesehen: Rc<RefCell<Vec<(String, Value)>>> = Rc::default();
    let g = gesehen.clone();
    ersatz::setzen(move |name, args| {
        g.borrow_mut().push((name.to_string(), args.clone()));
        let e = match name {
            "kern_kanal_ich" => json!({ "kennung": "abc", "postfach": "abc" }),
            "kern_kanal_einladung" => json!({ "einladung": "einladung-xyz" }),
            "kern_kanal_oeffnen" => json!({ "kanal": "k1", "sicherheitsnummer": "12345 67890" }),
            "kern_kanal_senden" => json!({ "nr": 3 }),
            "kern_kanal_empfangen" => json!({
                "nachrichten": [{ "kanal": "k1", "nr": 7, "text": "Salam" }],
                "neu": [{ "kanal": "k2", "sicherheitsnummer": "1" }] }),
            "kern_kanal_liste" => {
                json!({ "kanaele": [{ "kanal": "k1", "name": "Bob", "sicherheitsnummer": "1", "geprueft": true }] })
            }
            "kern_kanal_pruefen" | "kern_kanal_schliessen" => json!({}),
            _ => return json!({ "ok": false, "code": "unknown_tool", "message": name }),
        };
        json!({ "ok": true, "ergebnis": e })
    });
    assert_eq!(kanal::ich().unwrap(), "abc");
    assert_eq!(kanal::einladung().unwrap(), "einladung-xyz");
    let o = kanal::oeffnen("einladung-xyz", Some("Bob")).unwrap();
    assert_eq!(o.kanal, "k1");
    assert_eq!(kanal::senden("k1", "hi").unwrap(), 3);
    let e = kanal::empfangen().unwrap();
    assert_eq!(e.nachrichten[0].text, "Salam");
    assert_eq!(e.nachrichten[0].nr, 7);
    assert_eq!(e.neu[0].kanal, "k2");
    assert!(kanal::liste().unwrap()[0].geprueft);
    kanal::pruefen("k1", true).unwrap();
    kanal::schliessen("k1").unwrap();
    let g = gesehen.borrow();
    assert_eq!(g[2].1, json!({ "einladung": "einladung-xyz", "name": "Bob" }));
    assert_eq!(g[3].1, json!({ "kanal": "k1", "text": "hi" }));
    assert!(g.iter().all(|(n, _)| kanal::WERKZEUGE.contains(&n.as_str())));
    ersatz::entfernen();
}

#[test]
fn abweisung_kommt_mit_ausweg() {
    ersatz::setzen(
        |_, _| json!({ "ok": false, "code": "kern_kanal_relais_fehlt", "message": "Kein Relais.", "next": "Ein Mensch traegt es ein." }),
    );
    match kanal::senden("k1", "x") {
        Err(kanal::Fehler::Abgewiesen { code, next, .. }) => {
            assert_eq!(code, "kern_kanal_relais_fehlt");
            assert!(next.is_some());
        }
        a => panic!("{a:?}"),
    }
    ersatz::entfernen();
}
