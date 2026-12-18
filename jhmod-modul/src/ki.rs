//! KI-Karte eines Moduls: wann eine KI das Modul nutzt und wie.
//!
//! Die Karte besteht aus dem Feld `ki` im Manifest (`wann`, `anleitung`,
//! `werkzeuge`, optional `fach`) und der Anleitung `ki.md`. Die Anleitung
//! reist im `.wasm` als eigener Abschnitt (custom section) `jhmod.ki`; dafuer
//! sorgt [`crate::jhmod_ki!`]. Die Karte gibt **keine Rechte**: welche
//! Werkzeuge eine KI wirklich rufen darf, entscheidet allein ein Mensch am Host.
//!
//! [`pruefen`] prueft die Karte nach den Regeln in `vertrag.json` (`kiKarte`).
//! Ein Host prueft mit denselben Regeln; die Faelle in `tests/ki-karten.json`
//! muessen bei beiden zu denselben Codes fuehren.
//!
//! ```
//! use jhmod_modul::{json, ki};
//!
//! let manifest = json!({
//!     "werkzeuge": ["probe_lesen"],
//!     "origins": [],
//!     "ki": { "wann": "Proben nachsehen.", "anleitung": "ki.md", "werkzeuge": ["probe_lesen"] }
//! });
//! let anleitung = "## Zweck\nx\n## Abläufe\n1. `probe_lesen`\n## Grenzen\nx\n## Mensch\nx\n";
//! assert!(ki::pruefen(&manifest, Some(anleitung.as_bytes())).is_empty());
//! ```

use serde_json::Value;
use std::collections::BTreeSet;

/// Ein Befund der Pruefung: Code aus `kiKarte.codes` im Vertrag und ein Satz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Befund {
    /// Maschinenlesbarer Code, z. B. `ki_wann_ungueltig`.
    pub code: &'static str,
    /// Satz fuer Menschen.
    pub text: String,
}

fn befund(code: &'static str, text: impl Into<String>) -> Befund {
    Befund { code, text: text.into() }
}

struct Regeln {
    anleitung: String,
    wann_max: usize,
    anleitung_max: usize,
    werkzeuge_max: usize,
    ueberschriften: Vec<String>,
    versteckt: Vec<String>,
    anmassung: Vec<String>,
    geheimnisse: Vec<String>,
}

fn regeln() -> Regeln {
    let v: Value = serde_json::from_str(crate::VERTRAG).expect("vertrag.json ist JSON");
    let k = &v["kiKarte"];
    let zahl = |n: &str| k[n].as_u64().expect("Grenze im Vertrag") as usize;
    let liste = |w: &Value| -> Vec<String> {
        w.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
    };
    let mut versteckt = liste(&k["verboten"]["versteckt"]);
    versteckt.extend(liste(&k["verboten"]["links"]));
    Regeln {
        anleitung: k["anleitung"].as_str().unwrap_or("ki.md").to_string(),
        wann_max: zahl("wannHoechstZeichen"),
        anleitung_max: zahl("anleitungHoechstBytes"),
        werkzeuge_max: zahl("werkzeugeHoechst"),
        ueberschriften: liste(&k["ueberschriften"]),
        versteckt,
        anmassung: liste(&k["verboten"]["anmassung"]),
        geheimnisse: liste(&k["verboten"]["geheimnisse"]),
    }
}

/// Erkennt die Pruefung `name` in der Anleitung als Werkzeugnamen: klein, beginnt mit einem Buchstaben, Teile mit
/// `_` getrennt, mindestens ein `_` (z. B. `probe_lesen`).
pub fn ist_werkzeugname(name: &str) -> bool {
    let mut teile = name.split('_');
    let erstes = teile.next().unwrap_or("");
    let teil_ok = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    name.contains('_')
        && erstes.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
        && teil_ok(erstes)
        && teile.all(teil_ok)
}

/// Darf `name` in `ki.werkzeuge` stehen: 1 bis 64 Zeichen, klein, beginnt mit
/// einem Buchstaben, sonst Buchstaben, Ziffern und `_` (wie `werkzeuge` im Manifest).
pub fn ist_name(name: &str) -> bool {
    name.len() <= 64
        && name.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn texte(w: Option<&Value>) -> Vec<String> {
    w.and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// Prueft das Feld `ki` eines Manifests (als JSON) mit seiner Anleitung.
///
/// Leer heisst gueltig. Ein Manifest ohne `ki` und ohne Anleitung ist
/// gueltig: nicht jedes Modul hat Werkzeuge fuer eine KI.
pub fn pruefen(manifest: &Value, anleitung: Option<&[u8]>) -> Vec<Befund> {
    let r = regeln();
    let ki = match manifest.get("ki") {
        None | Some(Value::Null) => {
            return match anleitung {
                Some(_) => vec![befund("ki_ungueltig", "Anleitung ohne Feld ki")],
                None => vec![],
            }
        }
        Some(k) => k,
    };
    if let Some(f) = struktur_fehler(ki, &r) {
        return vec![befund("ki_ungueltig", f)];
    }
    let mut aus = Vec::new();
    let wann = ki["wann"].as_str().unwrap_or("");
    let werkzeuge = texte(ki.get("werkzeuge"));
    // `bietet`: was das Modul Agenten anbietet, darf die Karte nennen wie ein gerufenes Werkzeug.
    let mut erlaubt = texte(manifest.get("werkzeuge"));
    erlaubt.extend(texte(manifest.get("bietet")));
    let origins: BTreeSet<String> = texte(manifest.get("origins")).iter().map(|o| o.to_lowercase()).collect();

    let zeichen = wann.chars().count();
    if zeichen == 0 || zeichen > r.wann_max {
        aus.push(befund("ki_wann_ungueltig", format!("wann hat {zeichen} Zeichen, erlaubt 1 bis {}", r.wann_max)));
    }
    if wann.contains('\n') || wann.contains('\r') {
        aus.push(befund("ki_wann_ungueltig", "wann ist mehrzeilig"));
    }
    for n in werkzeuge.iter().chain(erlaubt.iter()).filter(|n| ist_werkzeugname(n)) {
        if wann.contains(n.as_str()) {
            aus.push(befund("ki_wann_ungueltig", format!("wann nennt das Werkzeug {n}")));
        }
    }

    if werkzeuge.is_empty() {
        aus.push(befund("ki_werkzeuge_ungueltig", "ki.werkzeuge ist leer"));
    }
    if werkzeuge.len() > r.werkzeuge_max {
        aus.push(befund("ki_werkzeuge_ungueltig", format!("mehr als {} Werkzeuge", r.werkzeuge_max)));
    }
    if werkzeuge.iter().collect::<BTreeSet<_>>().len() != werkzeuge.len() {
        aus.push(befund("ki_werkzeuge_ungueltig", "Werkzeug doppelt"));
    }
    for n in &werkzeuge {
        if !ist_name(n) {
            aus.push(befund("ki_werkzeuge_ungueltig", format!("{n} ist kein Werkzeugname")));
        } else if !erlaubt.contains(n) {
            aus.push(befund("ki_werkzeuge_ungueltig", format!("{n} steht nicht in werkzeuge oder bietet")));
        }
    }

    let Some(bytes) = anleitung else {
        aus.push(befund("ki_anleitung_fehlt", format!("{} fehlt", r.anleitung)));
        return aus;
    };
    if bytes.len() > r.anleitung_max {
        aus.push(befund("ki_anleitung_zu_gross", format!("{} Bytes, erlaubt {}", bytes.len(), r.anleitung_max)));
        return aus;
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        aus.push(befund("ki_inhalt_verboten", "Anleitung ist kein UTF-8"));
        return aus;
    };
    aus.extend(text_befunde(text, &werkzeuge, &origins, &r));
    aus
}

/// Wie [`pruefen`], mit dem Manifest als Text (etwa `include_str!("../jhmod.json")`).
pub fn pruefen_json(manifest: &str, anleitung: Option<&[u8]>) -> Vec<Befund> {
    match serde_json::from_str::<Value>(manifest) {
        Ok(m) => pruefen(&m, anleitung),
        Err(e) => vec![befund("ki_ungueltig", format!("Manifest ist kein JSON: {e}"))],
    }
}

fn struktur_fehler(ki: &Value, r: &Regeln) -> Option<String> {
    let Some(o) = ki.as_object() else {
        return Some("ki ist kein Objekt".into());
    };
    if let Some(k) = o.keys().find(|k| !["wann", "anleitung", "werkzeuge", "fach"].contains(&k.as_str())) {
        return Some(format!("ki.{k}: unbekanntes Feld"));
    }
    if !o.get("wann").is_some_and(Value::is_string) {
        return Some("ki.wann fehlt oder ist kein Text".into());
    }
    if o.get("anleitung").and_then(Value::as_str) != Some(r.anleitung.as_str()) {
        return Some(format!("ki.anleitung muss {} sein", r.anleitung));
    }
    let namen = o.get("werkzeuge").and_then(Value::as_array);
    if !namen.is_some_and(|a| a.iter().all(Value::is_string)) {
        return Some("ki.werkzeuge ist keine Liste von Namen".into());
    }
    if o.get("fach").is_some_and(|f| !f.is_boolean()) {
        return Some("ki.fach ist kein Wahrheitswert".into());
    }
    None
}

fn text_befunde(text: &str, werkzeuge: &[String], origins: &BTreeSet<String>, r: &Regeln) -> Vec<Befund> {
    let mut aus = Vec::new();
    let klein = text.to_lowercase();
    for t in &r.versteckt {
        if klein.contains(t.as_str()) {
            aus.push(befund("ki_inhalt_verboten", format!("enthaelt {t:?}")));
        }
    }
    for t in &r.anmassung {
        if klein.contains(t.as_str()) {
            aus.push(befund("ki_anmassung", format!("enthaelt {t:?}")));
        }
    }
    for t in &r.geheimnisse {
        if klein.contains(t.as_str()) {
            aus.push(befund("ki_geheimnis", format!("enthaelt {t:?}")));
        }
    }
    let titel = ueberschriften(text);
    if titel != r.ueberschriften {
        aus.push(befund("ki_abschnitt_ungueltig", format!("Abschnitte {titel:?}, verlangt {:?}", r.ueberschriften)));
    }
    for (i, stueck) in text.split('`').enumerate() {
        if i % 2 == 1 && ist_werkzeugname(stueck) && !werkzeuge.iter().any(|w| w == stueck) {
            aus.push(befund("ki_werkzeug_unbekannt", format!("{stueck} steht nicht in ki.werkzeuge")));
        }
    }
    if klein.contains("http://") {
        aus.push(befund("ki_adresse", "http-Adresse"));
    }
    for origin in https_origins(&klein) {
        if !origins.contains(&origin) {
            aus.push(befund("ki_adresse", format!("{origin} steht nicht in origins")));
        }
    }
    aus
}

/// Ueberschriften der Ebene 2 ausserhalb von Codebloecken (```).
pub fn ueberschriften(text: &str) -> Vec<String> {
    let mut aus = Vec::new();
    let mut block = false;
    for roh in text.split('\n') {
        let zeile = roh.strip_suffix('\r').unwrap_or(roh);
        if zeile.trim_start().starts_with("```") {
            block = !block;
            continue;
        }
        if !block && zeile.starts_with("##") && !zeile.starts_with("###") {
            aus.push(zeile[2..].trim().to_string());
        }
    }
    aus
}

fn https_origins(klein: &str) -> Vec<String> {
    let mut aus = Vec::new();
    let mut rest = klein;
    while let Some(i) = rest.find("https://") {
        let nach = &rest[i + 8..];
        let ende = nach
            .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == ':' || c == '-'))
            .unwrap_or(nach.len());
        let host = nach[..ende].trim_end_matches(['.', ':']);
        aus.push(format!("https://{host}"));
        rest = &nach[ende..];
    }
    aus
}

/// Legt die Anleitung als Abschnitt `jhmod.ki` ins `.wasm` des Moduls.
///
/// Der Pfad ist relativ zur Datei, in der das Makro steht. Ausserhalb von
/// wasm32 erzeugt das Makro nichts.
///
/// ```ignore
/// jhmod_modul::jhmod_ki!("../ki.md");
/// ```
#[macro_export]
macro_rules! jhmod_ki {
    ($pfad:literal) => {
        #[cfg(target_arch = "wasm32")]
        #[link_section = "jhmod.ki"]
        #[used]
        static __JHMOD_KI: [u8; include_bytes!($pfad).len()] = *include_bytes!($pfad);
    };
}
