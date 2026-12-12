//! Speicher je Modul (ABI 4): Textwerte unter Schluesseln, die ueber Neustarts
//! bleiben. Jedes Modul hat seinen eigenen Speicher; kein anderes Modul sieht
//! ihn. Die Gesamtgroesse (Schluessel plus Werte) ist auf
//! `speicherJeModulBytes` begrenzt, ein Schluessel auf
//! `speicherSchluesselMaxBytes` Bytes (beides im Vertrag).
//!
//! ```
//! use jhmod_modul::speicher;
//!
//! speicher::schreiben("zaehler", "41").unwrap();
//! assert_eq!(speicher::lesen("zaehler").unwrap().as_deref(), Some("41"));
//! speicher::loeschen("zaehler").unwrap();
//! assert_eq!(speicher::lesen("zaehler").unwrap(), None);
//! ```
//!
//! Ausserhalb von wasm32 (Tests) liegt der Speicher im Arbeitsspeicher des
//! Threads und hat dieselben Grenzen; [`ersatz_leeren`] setzt ihn zurueck.

/// Fehlercodes der Speicher-Importe (zusaetzlich zu [`crate::rufcode`]).
pub mod code {
    /// Schluessel nicht vorhanden (nur beim Lesen).
    pub const NICHT_GEFUNDEN: i32 = -5;
    /// Der Speicher waere groesser als `speicherJeModulBytes`.
    pub const VOLL: i32 = -6;
}

/// Hoechste Laenge eines Schluessels in Bytes.
pub const SCHLUESSEL_MAX: usize = 128;

/// Gesamtgroesse des Speichers (Schluessel plus Werte) in Bytes, wie sie ohne Freigabe gilt
/// (`speicherJeModulBytes` im Vertrag).
pub const GROESSE_MAX: usize = 4_194_304;

/// Groesster Speicher, den ein Mensch einem Modul freigeben kann (dynamische Grenzen).
/// Das SDK weist erst darueber ab; die wirksame Grenze des Moduls prueft der Host (`Voll`).
pub const GROESSE_OBERGRENZE: usize = 268_435_456;

/// Warum ein Zugriff nicht ging.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fehler {
    /// Schluessel leer, zu lang oder kein UTF-8, oder Bereich nicht lesbar.
    Ungueltig,
    /// Der Speicher waere groesser als `speicherJeModulBytes`.
    Voll,
    /// Der Wert ist groesser als der Speicher erlaubt.
    ZuGross,
    /// Host ohne Antwort (Zeitgrenze, abgebrochen, Fehler beim Sichern).
    Host,
    /// Mehr Rufe in einem Ereignis als `rufeJeEreignis`.
    ZuViele,
    /// Der Host kennt den Speicher nicht (Modul fuer ABI 3 oder aelterer Host).
    Unbekannt(i32),
}

impl Fehler {
    // Nur die wasm32-Zweige lesen Rufcodes des Hosts.
    #[cfg(target_arch = "wasm32")]
    fn aus_code(n: i32) -> Fehler {
        match n {
            crate::rufcode::SPEICHER => Fehler::Ungueltig,
            crate::rufcode::ZU_VIELE => Fehler::ZuViele,
            crate::rufcode::HOST => Fehler::Host,
            crate::rufcode::ZU_GROSS => Fehler::ZuGross,
            code::VOLL => Fehler::Voll,
            n => Fehler::Unbekannt(n),
        }
    }
}

impl std::fmt::Display for Fehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fehler::Ungueltig => f.write_str("Schluessel ungueltig"),
            Fehler::Voll => f.write_str("Speicher voll"),
            Fehler::ZuGross => f.write_str("Wert zu gross"),
            Fehler::Host => f.write_str("Host ohne Antwort"),
            Fehler::ZuViele => f.write_str("zu viele Rufe in einem Ereignis"),
            Fehler::Unbekannt(n) => write!(f, "Speicher-Fehler {n}"),
        }
    }
}

impl std::error::Error for Fehler {}

fn schluessel_pruefen(schluessel: &str) -> Result<(), Fehler> {
    if schluessel.is_empty() || schluessel.len() > SCHLUESSEL_MAX {
        return Err(Fehler::Ungueltig);
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "jhmod")]
extern "C" {
    fn speicher_lesen(k_ptr: *const u8, k_len: i32, ziel: *mut u8, cap: i32) -> i32;
    fn speicher_schreiben(k_ptr: *const u8, k_len: i32, v_ptr: *const u8, v_len: i32) -> i32;
}

/// Liest den Wert zu `schluessel`; `None`, wenn es ihn nicht gibt.
pub fn lesen(schluessel: &str) -> Result<Option<String>, Fehler> {
    schluessel_pruefen(schluessel)?;
    #[cfg(target_arch = "wasm32")]
    {
        let mut cap = 4096usize;
        loop {
            let mut puffer = vec![0u8; cap];
            // SAFETY: Zeiger und Laengen gehoeren zu lokalen Puffern.
            let n = unsafe {
                speicher_lesen(schluessel.as_ptr(), schluessel.len() as i32, puffer.as_mut_ptr(), cap as i32)
            };
            match n {
                code::NICHT_GEFUNDEN => return Ok(None),
                crate::rufcode::ZU_GROSS if cap < GROESSE_OBERGRENZE => cap = (cap * 4).min(GROESSE_OBERGRENZE),
                n if n < 0 => return Err(Fehler::aus_code(n)),
                n => {
                    puffer.truncate(n as usize);
                    return String::from_utf8(puffer).map(Some).map_err(|_| Fehler::Ungueltig);
                }
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Ok(ersatz::ABLAGE.with(|a| a.borrow().get(schluessel).cloned()))
    }
}

/// Schreibt `wert` unter `schluessel` und sichert den Speicher.
pub fn schreiben(schluessel: &str, wert: &str) -> Result<(), Fehler> {
    schluessel_pruefen(schluessel)?;
    if wert.len() > GROESSE_OBERGRENZE {
        return Err(Fehler::ZuGross);
    }
    ablegen(schluessel, Some(wert))
}

/// Loescht `schluessel`; kein Fehler, wenn es ihn nicht gab.
pub fn loeschen(schluessel: &str) -> Result<(), Fehler> {
    schluessel_pruefen(schluessel)?;
    ablegen(schluessel, None)
}

fn ablegen(schluessel: &str, wert: Option<&str>) -> Result<(), Fehler> {
    #[cfg(target_arch = "wasm32")]
    {
        let (ptr, len) = wert.map_or((core::ptr::null(), -1), |w| (w.as_ptr(), w.len() as i32));
        // SAFETY: Zeiger und Laengen gehoeren zu den lokalen Strings; Laenge
        // -1 heisst loeschen.
        let n = unsafe { speicher_schreiben(schluessel.as_ptr(), schluessel.len() as i32, ptr, len) };
        if n < 0 {
            Err(Fehler::aus_code(n))
        } else {
            Ok(())
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        ersatz::ABLAGE.with(|a| {
            let mut neu = a.borrow().clone();
            match wert {
                Some(w) => neu.insert(schluessel.to_string(), w.to_string()),
                None => neu.remove(schluessel),
            };
            let belegt: usize = neu.iter().map(|(k, v)| k.len() + v.len()).sum();
            if belegt > GROESSE_MAX {
                return Err(Fehler::Voll);
            }
            *a.borrow_mut() = neu;
            Ok(())
        })
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod ersatz {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    thread_local! {
        pub(super) static ABLAGE: RefCell<BTreeMap<String, String>> = const { RefCell::new(BTreeMap::new()) };
    }
}

/// Leert den Speicher des Ersatzes in Tests (nur ausserhalb von wasm32).
#[cfg(not(target_arch = "wasm32"))]
pub fn ersatz_leeren() {
    ersatz::ABLAGE.with(|a| a.borrow_mut().clear());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schreiben_lesen_loeschen() {
        ersatz_leeren();
        assert_eq!(lesen("a").unwrap(), None);
        schreiben("a", "eins").unwrap();
        schreiben("a", "zwei").unwrap();
        assert_eq!(lesen("a").unwrap().as_deref(), Some("zwei"));
        loeschen("a").unwrap();
        loeschen("a").unwrap();
        assert_eq!(lesen("a").unwrap(), None);
    }

    #[test]
    fn schluessel_wird_geprueft() {
        assert_eq!(lesen(""), Err(Fehler::Ungueltig));
        assert_eq!(schreiben(&"k".repeat(SCHLUESSEL_MAX + 1), "x"), Err(Fehler::Ungueltig));
        assert!(schreiben(&"k".repeat(SCHLUESSEL_MAX), "x").is_ok());
        ersatz_leeren();
    }

    #[test]
    fn grenze_gilt_fuer_schluessel_plus_werte() {
        ersatz_leeren();
        schreiben("a", &"x".repeat(GROESSE_MAX - 1)).unwrap();
        assert_eq!(schreiben("b", "y"), Err(Fehler::Voll));
        // Ueber der Vorgabe entscheidet der Host (hier der Ersatz mit der Vorgabe): Voll, nicht ZuGross.
        assert_eq!(schreiben("a", &"x".repeat(GROESSE_MAX + 1)), Err(Fehler::Voll));
        schreiben("a", "kurz").unwrap();
        schreiben("b", "y").unwrap();
        ersatz_leeren();
    }

    #[test]
    fn grenze_wie_im_vertrag() {
        let v: serde_json::Value = serde_json::from_str(crate::VERTRAG).unwrap();
        assert_eq!(v["grenzen"]["speicherJeModulBytes"], serde_json::json!(GROESSE_MAX));
        assert_eq!(v["speicherSchluesselMaxBytes"], serde_json::json!(SCHLUESSEL_MAX));
        assert_eq!(v["speicherCodes"]["nichtGefunden"], serde_json::json!(code::NICHT_GEFUNDEN));
        assert_eq!(v["speicherCodes"]["voll"], serde_json::json!(code::VOLL));
    }
}
