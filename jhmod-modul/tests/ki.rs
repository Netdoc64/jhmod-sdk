// Die KI-Karte gegen die Prueffaelle in tests/ki-karten.json. Ein Host prueft
// dieselben Faelle und muss zu denselben Codes kommen.

use jhmod_modul::{ki, Value};
use std::collections::BTreeSet;

fn faelle() -> Value {
    serde_json::from_str(include_str!("ki-karten.json")).expect("ki-karten.json ist JSON")
}

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex")).collect()
}

/// Baut Manifest und Anleitung eines Falls (Vorschrift im hinweis von ki-karten.json).
fn bauen(grund: &Value, f: &Value) -> (Value, Option<Vec<u8>>) {
    let mut m = grund["manifest"].clone();
    if let Some(felder) = f.get("manifestFelder").and_then(Value::as_object) {
        for (k, v) in felder {
            m[k] = v.clone();
        }
    }
    if let Some(k) = f.get("ki") {
        if k.is_null() {
            m.as_object_mut().unwrap().remove("ki");
        } else {
            m["ki"] = k.clone();
        }
    }
    if let Some(felder) = f.get("kiFelder").and_then(Value::as_object) {
        for (k, v) in felder {
            m["ki"][k] = v.clone();
        }
    }
    if let Some(z) = f.get("wannZeichen").and_then(Value::as_str) {
        m["ki"]["wann"] = Value::from(z.repeat(f["wannAnzahl"].as_u64().unwrap() as usize));
    }
    for i in 1..=f.get("zusatzWerkzeuge").and_then(Value::as_u64).unwrap_or(0) {
        let n = Value::from(format!("probe_n{i:02}"));
        m["werkzeuge"].as_array_mut().unwrap().push(n.clone());
        m["ki"]["werkzeuge"].as_array_mut().unwrap().push(n);
    }
    if f.get("anleitung").is_some_and(Value::is_null) {
        return (m, None);
    }
    let mut a = grund["anleitung"].as_str().unwrap().to_string();
    for paar in f.get("ersetze").and_then(Value::as_array).into_iter().flatten() {
        a = a.replacen(paar[0].as_str().unwrap(), paar[1].as_str().unwrap(), 1);
    }
    if let Some(t) = f.get("anhang").and_then(Value::as_str) {
        a.push_str(t);
    }
    if let Some(n) = f.get("auffuellen").and_then(Value::as_u64) {
        a.push_str(&"a".repeat(n as usize));
    }
    if let Some(h) = f.get("anleitungHex").and_then(Value::as_str) {
        return (m, Some(hex(h)));
    }
    (m, Some(a.into_bytes()))
}

#[test]
fn faelle_wie_erwartet() {
    let alle = faelle();
    let mut fehler = Vec::new();
    for f in alle["faelle"].as_array().unwrap() {
        let (m, a) = bauen(&alle["grund"], f);
        let ist: BTreeSet<&str> = ki::pruefen(&m, a.as_deref()).iter().map(|b| b.code).collect();
        let soll: BTreeSet<&str> = f["erwartet"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
        if ist != soll {
            fehler.push(format!("{}: ist {ist:?}, soll {soll:?}", f["name"]));
        }
    }
    assert!(fehler.is_empty(), "{}", fehler.join("\n"));
}

#[test]
fn codes_stehen_im_vertrag() {
    let v: Value = serde_json::from_str(jhmod_modul::VERTRAG).unwrap();
    let codes = v["kiKarte"]["codes"].as_object().unwrap();
    let alle = faelle();
    for f in alle["faelle"].as_array().unwrap() {
        let (m, a) = bauen(&alle["grund"], f);
        for b in ki::pruefen(&m, a.as_deref()) {
            assert!(codes.contains_key(b.code), "{}: Code {} fehlt im Vertrag", f["name"], b.code);
            assert!(!b.text.is_empty());
        }
    }
}

#[test]
fn werkzeugname() {
    for n in ["probe_lesen", "a_b", "x1_y2_z3"] {
        assert!(ki::ist_werkzeugname(n), "{n}");
    }
    for n in ["probe", "Probe_lesen", "_probe", "probe_", "probe__lesen", "1_a", "probe-lesen", ""] {
        assert!(!ki::ist_werkzeugname(n), "{n}");
    }
}
