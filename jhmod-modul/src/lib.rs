//! # jhmod-modul
//!
//! SDK fuer JHMOD-Module, ABI 5.
//!
//! Ein Modul ist ein Typ mit [`Modul`]. Das Makro [`jhmod_modul!`] erzeugt die
//! Exporte, die der Modul-Host erwartet. Ein Modul hat keine Dateien und kein eigenes Netz:
//! Daten holt es mit [`werkzeug`], und der Host entscheidet, welche Werkzeuge es rufen darf. Was es behalten will, legt es mit
//! [`speicher`] ab. Ins Netz geht es nur mit [`http`], zu Origins, die ein Mensch im Freigabe-Eintrag eingetragen hat. Was es zeigen will, gibt es als
//! [`ansicht::Ansicht`] zurueck; den Wortschatz prueft der Host. Editoren fuer
//! Video bauen mit [`medien`] (Ansicht v3) und lesen deren Ereignisse mit
//! [`medien::Medienereignis::aus`]. Laufende Werte aus einer freigegebenen
//! Quelle des Hosts (etwa Hand-Punkte einer Kamera) liest es mit
//! [`strom::Strom::aus`]; was in der Seite seines eigenen Profils geschieht (Faehigkeit
//! `cdp_ereignisse`, ab Werk aus), liest es mit [`seite::Seite::aus`]. Zufall des Betriebssystems gibt [`zufall`] (Faehigkeit
//! `zufall`, ABI 5). Wann und wie eine KI das Modul nutzt, beschreibt
//! seine KI-Karte ([`ki`], [`jhmod_ki!`]); sie gibt keine Rechte. Ende-zu-Ende-Nachrichten zu einem anderen Rechner
//! schickt es mit [`kanal`]; die Schluessel haelt der Host, nie das Modul. Mit einem gewaehlten Denker des Hosts denkt es mit
//! [`denker`] (Faehigkeit `denken`, ab Werk aus). Was der Mensch ihm aus „Ueber mich“ einzeln zeigt, liest es mit
//! [`nutzerbild`] (Faehigkeit `nutzerbild`, ab Werk aus). Signierte Daten-Dateien vom Dienst (etwa Selektoren) holt es mit
//! `moduldaten` (Merkmal `moduldaten`, sonst nicht enthalten).
//!
//! Der Vertrag steht maschinenlesbar in [`VERTRAG`] (`vertrag.json`) und
//! beschrieben in `docs/ABI3.md` und `docs/ANSICHT.md` des Repos.
//!
//! ```
//! use jhmod_modul::ansicht::{knopf, text, Ansicht, Ton};
//! use jhmod_modul::{jhmod_modul, Ereignis, Modul};
//!
//! #[derive(Default)]
//! struct Zaehler(u32);
//!
//! impl Modul for Zaehler {
//!     fn ereignis(&mut self, e: Ereignis) {
//!         if let Ereignis::Knopf { id } = e {
//!             if id == "plus" {
//!                 self.0 += 1;
//!             }
//!         }
//!     }
//!     fn ansicht(&self) -> Ansicht {
//!         let mut a = Ansicht::neu("Zaehler");
//!         a.inhalt.push(text(format!("Stand: {}", self.0), Ton::Normal));
//!         a.leiste.push(knopf("plus", "+1").haupt().wert());
//!         a
//!     }
//! }
//!
//! jhmod_modul!(Zaehler, Zaehler::default());
//! ```
//!
//! Gebaut wird fuer `wasm32-unknown-unknown` als `cdylib`. Ausserhalb von
//! wasm32 (Tests) antwortet statt des Hosts ein Ersatz, siehe [`ersatz`].

#![deny(missing_docs)]

pub mod angebot;
pub mod ansicht;
pub mod baukasten;
pub mod bild;
pub mod denker;
pub mod figur;
pub mod flow;
pub mod graph;
pub mod http;
pub mod kanal;
pub mod ki;
pub mod medien;
pub mod menue;
#[cfg(feature = "moduldaten")]
pub mod moduldaten;
pub mod nutzerbild;
pub mod oberflaeche;
pub mod profil;
pub mod rahmen;
pub mod schnittstelle;
pub mod seite;
pub mod speicher;
pub mod strom;
pub mod takt;
pub mod uhr;
pub mod werkbank;
pub mod widget;
pub mod ziel;
pub mod zufall;

pub use serde_json::{json, Map, Value};

/// Modul-ABI dieses SDK. Die Hauptversion der Crate ist dieselbe Zahl.
pub const ABI: i32 = 5;

/// Grundfassung der strukturierten Ansicht; mit einem [`graph::Graph`] erzeugt
/// [`ansicht::Ansicht`] Fassung [`graph::FASSUNG`], mit einem Element aus
/// [`medien`] Fassung [`medien::FASSUNG`], mit einem [`rahmen`] Fassung [`rahmen::FASSUNG`], mit einem [`bild`] Fassung [`bild::FASSUNG`],
/// mit einer [`werkbank`] Fassung [`werkbank::FASSUNG`] oder [`werkbank::FASSUNG_BESCHREIBEN`], mit einer [`figur`] Fassung
/// [`figur::FASSUNG`], mit einer [`oberflaeche`] Fassung [`oberflaeche::FASSUNG`].
pub const ANSICHT: u32 = 1;

/// Der Vertrag von ABI 5 (ABI 3 und 4 bleiben ladbar) und Ansicht v1 bis v12 als JSON: Exporte, Importe,
/// Ereignisse, Grenzen und Wortschatz der Ansicht. Hosts und Werkzeuge koennen
/// sich dagegen pruefen.
pub const VERTRAG: &str = include_str!("../vertrag.json");

/// Fehlercodes von `jhmod.rufen` (sonst ist der Wert die Antwortlaenge).
pub mod rufcode {
    /// Werkzeugname oder Argumente nicht lesbar: Bereich ausserhalb des
    /// Speichers oder Name laenger als `werkzeugNameMax`.
    pub const SPEICHER: i32 = -1;
    /// Mehr Werkzeugrufe in einem Ereignis als `rufeJeEreignis`.
    pub const ZU_VIELE: i32 = -2;
    /// Host ohne Antwort (Zeitgrenze, abgebrochen, Fehler im Host).
    pub const HOST: i32 = -3;
    /// Argumente groesser als `argsMaxBytes`.
    pub const ZU_GROSS: i32 = -4;
}

/// Groesste Antwort, die das SDK annimmt: der Grenzwert, bis zu dem ein Mensch `antwortMaxBytes`
/// freigeben kann. Die wirksame Grenze des Moduls kappt der Host vorher; ohne Freigabe
/// gilt die Vorgabe aus dem Vertrag.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub const ANTWORT_OBERGRENZE: usize = 16 << 20;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "jhmod")]
extern "C" {
    #[link_name = "rufen"]
    fn host_rufen(w_ptr: *const u8, w_len: i32, a_ptr: *const u8, a_len: i32) -> i32;
    #[link_name = "antwort"]
    fn host_antwort(ptr: *mut u8, cap: i32) -> i32;
}

/// Ausserhalb von wasm32 (Tests) antwortet statt des Hosts ein austauschbarer
/// Ersatz.
#[cfg(not(target_arch = "wasm32"))]
pub mod ersatz {
    use std::cell::RefCell;

    type Antworter = Box<dyn FnMut(&str, &serde_json::Value) -> serde_json::Value>;
    thread_local! {
        pub(crate) static ANTWORTER: RefCell<Option<Antworter>> = RefCell::new(None);
    }

    /// Setzt, was [`crate::werkzeug`] in Tests zurueckgibt: das JSON, das sonst
    /// der Host liefert (`{"ok":true,"ergebnis":...}` oder
    /// `{"ok":false,"code":...,"message":...,"next":...}`).
    pub fn setzen(f: impl FnMut(&str, &serde_json::Value) -> serde_json::Value + 'static) {
        ANTWORTER.with(|a| *a.borrow_mut() = Some(Box::new(f)));
    }

    /// Entfernt den Ersatz; danach liefert jeder Ruf [`crate::Antwort::Fehler`].
    pub fn entfernen() {
        ANTWORTER.with(|a| *a.borrow_mut() = None);
    }
}

/// Ergebnis eines Werkzeugrufs.
#[derive(Debug, Clone, PartialEq)]
pub enum Antwort {
    /// Das Werkzeug lief; `Value` ist sein Ergebnis.
    Ok(Value),
    /// Abgewiesen (vom Host oder vom Werkzeug), mit Grund und Ausweg.
    Abgewiesen {
        /// Maschinenlesbarer Grund, z. B. `werkzeug_nicht_im_modul`.
        code: String,
        /// Satz fuer Menschen.
        message: String,
        /// Was stattdessen zu tun ist, falls bekannt.
        next: Option<String>,
    },
    /// Kein Ergebnis: Grenze, Abbruch oder Fehler im Host.
    Fehler(String),
}

impl Antwort {
    /// Liest die Antwort des Hosts (`{"ok":...}`).
    pub fn aus_json(v: Value) -> Antwort {
        let text = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        match v.get("ok").and_then(Value::as_bool) {
            Some(true) => Antwort::Ok(v.get("ergebnis").cloned().unwrap_or(Value::Null)),
            Some(false) => Antwort::Abgewiesen {
                code: text("code").unwrap_or_else(|| "abgewiesen".into()),
                message: text("message").unwrap_or_default(),
                next: text("next"),
            },
            None => Antwort::Fehler("Antwort ohne ok".into()),
        }
    }

    /// Text fuer einen Fehlercode von `jhmod.rufen`.
    pub fn aus_rufcode(n: i32) -> Antwort {
        Antwort::Fehler(match n {
            rufcode::SPEICHER => "Werkzeugname oder Argumente nicht lesbar".into(),
            rufcode::ZU_VIELE => "zu viele Werkzeugrufe in einem Ereignis".into(),
            rufcode::HOST => "Host ohne Antwort".into(),
            rufcode::ZU_GROSS => "Argumente zu gross".into(),
            _ => format!("Host-Fehler {n}"),
        })
    }
}

/// Antwort des Ersatzes in Tests (nur ausserhalb von wasm32), fuer `http::senden`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn werkzeug_ersatz(name: &str, args: &Value) -> Antwort {
    match ersatz::ANTWORTER.with(|a| a.borrow_mut().as_mut().map(|f| f(name, args))) {
        Some(v) => Antwort::aus_json(v),
        None => Antwort::Fehler("kein Ersatz gesetzt".into()),
    }
}

/// Ruft ein Werkzeug des Hosts. Blockiert, bis der Host antwortet.
pub fn werkzeug(name: &str, args: &Value) -> Antwort {
    let args = args.to_string();
    #[cfg(target_arch = "wasm32")]
    {
        // SAFETY: Zeiger und Laengen gehoeren zu den lokalen Strings.
        let n = unsafe { host_rufen(name.as_ptr(), name.len() as i32, args.as_ptr(), args.len() as i32) };
        if n < 0 {
            return Antwort::aus_rufcode(n);
        }
        let n = (n as usize).min(ANTWORT_OBERGRENZE);
        let mut puffer = vec![0u8; n];
        // SAFETY: puffer hat n beschreibbare Bytes.
        let k = unsafe { host_antwort(puffer.as_mut_ptr(), n as i32) };
        if k < 0 {
            return Antwort::Fehler("Antwort nicht lesbar".into());
        }
        puffer.truncate(k as usize);
        match serde_json::from_slice::<Value>(&puffer) {
            Ok(v) => Antwort::aus_json(v),
            Err(_) => Antwort::Fehler("Antwort ist kein JSON".into()),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let args: Value = serde_json::from_str(&args).unwrap_or(Value::Null);
        let v = ersatz::ANTWORTER.with(|a| a.borrow_mut().as_mut().map(|f| f(name, &args)));
        match v {
            Some(v) => Antwort::aus_json(v),
            None => Antwort::Fehler("kein Ersatz gesetzt".into()),
        }
    }
}

/// Ein Ereignis des Hosts.
#[derive(Debug, Clone, PartialEq)]
pub enum Ereignis {
    /// Erstes Ereignis nach dem Laden.
    Start,
    /// Regelmaessig (`taktSekunden`), solange die Ansicht sichtbar ist.
    Takt,
    /// Der Zeitplan des Moduls (Freigabe-Eintrag, Klasse `lang`) loest aus, auch
    /// ohne offene Ansicht. Kurz halten: der naechste Ausloeser kommt erst, wenn
    /// dieses Ereignis fertig ist.
    Zeitplan,
    /// Der Host haelt das Modul an (Ende der Laufzeit, Beenden, Abbruch). Ablage
    /// sichern; danach kommt kein Ereignis mehr (R8).
    Halt,
    /// Ein Knopf der Ansicht (bei Stil `gefahr` erst nach der Nachfrage des
    /// Hosts) oder der Titel einer Gruppe.
    Knopf {
        /// `id` des Knopfs oder der Gruppe.
        id: String,
    },
    /// Suche, Auswahl oder Schalter hat einen neuen Wert.
    Eingabe {
        /// `id` des Elements.
        id: String,
        /// Neuer Wert: Text bei Suche und Auswahl, Ja/Nein beim Schalter.
        wert: Value,
    },
    /// Ein Formular wurde mit einem seiner Knoepfe abgeschickt.
    Formular {
        /// `id` des Formulars.
        id: String,
        /// `id` des Knopfs.
        knopf: String,
        /// Alle Felder: `id` des Felds -> Wert.
        werte: Map<String, Value>,
    },
    /// Unbekannte Art (neuerer Host): ignorieren.
    Anderes(Value),
}

impl Ereignis {
    /// Liest ein Ereignis aus dem JSON des Hosts.
    pub fn aus_json(v: Value) -> Ereignis {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
        match v.get("art").and_then(Value::as_str) {
            Some("start") => Ereignis::Start,
            Some("takt") => Ereignis::Takt,
            Some("zeitplan") => Ereignis::Zeitplan,
            Some("halt") => Ereignis::Halt,
            Some("knopf") => Ereignis::Knopf { id: s("id") },
            Some("eingabe") => Ereignis::Eingabe { id: s("id"), wert: v.get("wert").cloned().unwrap_or(Value::Null) },
            Some("formular") => Ereignis::Formular {
                id: s("id"),
                knopf: s("knopf"),
                werte: v.get("werte").and_then(Value::as_object).cloned().unwrap_or_default(),
            },
            _ => Ereignis::Anderes(v),
        }
    }
}

/// Was ein Modul tut: Ereignis verarbeiten, Ansicht liefern.
pub trait Modul {
    /// Verarbeitet ein Ereignis. Darf [`werkzeug`] rufen.
    fn ereignis(&mut self, e: Ereignis);
    /// Die Ansicht nach dem Ereignis.
    fn ansicht(&self) -> ansicht::Ansicht;
    /// Ansicht 11: die ganze Oberflaeche mit Rahmen (Kopf, Navigation, Werkzeuge, Meldungen). `Some` gilt statt
    /// [`Modul::ansicht`]; nur liefern, wenn [`baukasten::host_kann`] fuer die Fassung aus `schirm` ja sagt.
    fn oberflaeche(&self) -> Option<baukasten::Oberflaeche> {
        None
    }
    /// Die kleine Ansicht fuer den Desktop des Hosts (Ansicht 13), nach dem Ereignis `widget` in der verlangten Groesse.
    /// Nur fuer Module mit Manifest-Feld `widget`; ohne Antwort (`None`) zeigt der Host einen Satz statt des Widgets.
    fn widget(&self, groesse: widget::Groesse) -> Option<widget::Widget> {
        let _ = groesse;
        None
    }
}

/// Erzeugt die Exporte: `jhmod_modul!(MeinModul, MeinModul::neu())` meldet ABI 5,
/// `jhmod_modul!(MeinModul, MeinModul::neu(), abi = 4)` meldet ABI 4.
///
/// Die gemeldete ABI muss dem Feld `abi` im `jhmod.json` entsprechen, sonst weist die
/// Paketpruefung das Paket ab (`abi_passt_nicht`). Ein Modul, das nichts aus ABI 5 braucht
/// (`zufall`, Strom-Quelle `kanal`), meldet besser `abi = 4`: dann laedt es auch auf
/// Browsern ohne ABI 5.
///
/// Der zweite Ausdruck legt das Modul beim ersten Ereignis an. Ausserhalb von
/// wasm32 erzeugt das Makro nichts, damit Tests auf dem Rechner laufen.
#[macro_export]
macro_rules! jhmod_modul {
    ($typ:ty, $neu:expr) => {
        $crate::jhmod_modul!($typ, $neu, abi = $crate::ABI);
    };
    ($typ:ty, $neu:expr, abi = $abi:expr) => {
        const _: () =
            assert!($abi >= 3 && $abi <= $crate::ABI, "jhmod_modul!: abi muss zwischen 3 und der ABI des SDK liegen");
        #[cfg(target_arch = "wasm32")]
        mod __jhmod_exporte {
            use super::*;
            use core::cell::UnsafeCell;

            struct Einzeln<T>(UnsafeCell<T>);
            // SAFETY: wasm32-unknown-unknown ohne Threads; der Host ruft nur
            // nacheinander.
            unsafe impl<T> Sync for Einzeln<T> {}

            static MODUL: Einzeln<Option<$typ>> = Einzeln(UnsafeCell::new(None));
            static PUFFER: Einzeln<Vec<u8>> = Einzeln(UnsafeCell::new(Vec::new()));
            static ANSICHT: Einzeln<Vec<u8>> = Einzeln(UnsafeCell::new(Vec::new()));

            #[no_mangle]
            pub extern "C" fn jhmod_abi() -> i32 {
                $abi
            }

            #[no_mangle]
            pub extern "C" fn jhmod_puffer(len: i32) -> i32 {
                // SAFETY: siehe Einzeln.
                let p = unsafe { &mut *PUFFER.0.get() };
                *p = vec![0u8; len.max(0) as usize];
                p.as_mut_ptr() as i32
            }

            #[no_mangle]
            pub extern "C" fn jhmod_ereignis(ptr: i32, len: i32) -> i32 {
                // SAFETY: siehe Einzeln; ptr/len stammen aus jhmod_puffer.
                let (puffer, modul, ansicht) =
                    unsafe { (&*PUFFER.0.get(), &mut *MODUL.0.get(), &mut *ANSICHT.0.get()) };
                if ptr != puffer.as_ptr() as i32 || len as usize != puffer.len() {
                    return 1;
                }
                let Some(wert) = $crate::__json_aus_bytes(puffer) else { return 2 };
                let m = modul.get_or_insert_with(|| $neu);
                *ansicht = $crate::angebot::__ereignis(m, wert);
                0
            }

            #[no_mangle]
            pub extern "C" fn jhmod_ansicht_ptr() -> i32 {
                // SAFETY: siehe Einzeln.
                unsafe { (&*ANSICHT.0.get()).as_ptr() as i32 }
            }

            #[no_mangle]
            pub extern "C" fn jhmod_ansicht_len() -> i32 {
                // SAFETY: siehe Einzeln.
                unsafe { (&*ANSICHT.0.get()).len() as i32 }
            }
        }
    };
}

/// Hilfe fuer das Makro: JSON aus Bytes. Kein Teil der stabilen Schnittstelle.
#[doc(hidden)]
pub fn __json_aus_bytes(b: &[u8]) -> Option<Value> {
    serde_json::from_slice(b).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertrag() -> Value {
        serde_json::from_str(VERTRAG).expect("vertrag.json ist JSON")
    }

    #[test]
    fn abi_und_ansicht_wie_im_vertrag() {
        let v = vertrag();
        assert_eq!(v["abi"], json!(ABI));
        assert_eq!(v["ansichtGrundfassung"], json!(ANSICHT));
        assert_eq!(v["ansicht"], json!(widget::FASSUNG));
        assert_eq!(ansicht::Ansicht::neu("t").wert()["ansicht"], json!(ANSICHT));
    }

    #[test]
    fn hauptversion_ist_abi() {
        let haupt: i32 = env!("CARGO_PKG_VERSION_MAJOR").parse().unwrap();
        assert_eq!(haupt, ABI, "Crate-Hauptversion und ABI muessen gleich sein (VERSIONIERUNG.md)");
    }

    #[test]
    fn rufcodes_wie_im_vertrag() {
        let v = vertrag();
        assert_eq!(v["rufcodes"]["speicher"], json!(rufcode::SPEICHER));
        assert_eq!(v["rufcodes"]["zuViele"], json!(rufcode::ZU_VIELE));
        assert_eq!(v["rufcodes"]["host"], json!(rufcode::HOST));
        assert_eq!(v["rufcodes"]["zuGross"], json!(rufcode::ZU_GROSS));
    }

    #[test]
    fn jede_ereignisart_wird_erkannt() {
        let v = vertrag();
        for art in v["ereignisse"].as_object().unwrap().keys() {
            let e = Ereignis::aus_json(json!({ "art": art, "id": "x", "knopf": "k", "werte": {}, "wert": 1 }));
            assert!(!matches!(e, Ereignis::Anderes(_)), "Ereignisart {art} fehlt im SDK");
        }
        assert!(matches!(Ereignis::aus_json(json!({ "art": "neu" })), Ereignis::Anderes(_)));
    }

    #[test]
    fn formular_ereignis() {
        let e = Ereignis::aus_json(json!({ "art": "formular", "id": "f", "knopf": "ok", "werte": { "name": "A" } }));
        let Ereignis::Formular { id, knopf, werte } = e else { panic!() };
        assert_eq!((id.as_str(), knopf.as_str()), ("f", "ok"));
        assert_eq!(werte["name"], json!("A"));
    }

    #[test]
    fn antworten_lesen() {
        assert_eq!(Antwort::aus_json(json!({ "ok": true, "ergebnis": 5 })), Antwort::Ok(json!(5)));
        assert_eq!(
            Antwort::aus_json(json!({ "ok": false, "code": "c", "message": "m", "next": "n" })),
            Antwort::Abgewiesen { code: "c".into(), message: "m".into(), next: Some("n".into()) }
        );
        assert!(matches!(Antwort::aus_json(json!({})), Antwort::Fehler(_)));
        assert!(matches!(Antwort::aus_rufcode(rufcode::ZU_VIELE), Antwort::Fehler(t) if t.contains("zu viele")));
    }

    #[test]
    fn ersatz_antwortet() {
        ersatz::setzen(|name, args| json!({ "ok": true, "ergebnis": { "name": name, "args": args } }));
        let a = werkzeug("w", &json!({ "x": 1 }));
        assert_eq!(a, Antwort::Ok(json!({ "name": "w", "args": { "x": 1 } })));
        ersatz::entfernen();
        assert!(matches!(werkzeug("w", &json!({})), Antwort::Fehler(_)));
    }
}
