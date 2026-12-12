//! Zufall des Betriebssystems (ABI 5, Faehigkeit `zufall`). Fuer Kennungen,
//! Nonces und Schluesselmaterial, das das Modul selbst braucht. Ein Modul hat
//! kein eigenes Betriebssystem: der Host liefert die Bytes aus
//! `crypto::RandBytes` und schreibt sie nie in ein Protokoll. Ohne die
//! Faehigkeit im Manifest (`faehigkeiten: ["zufall"]`) *und* im Freigabe-Eintrag
//! (Haken des Menschen) bindet der Host den Import nicht: das Modul laedt dann
//! gar nicht erst. Eine Menge ueber `zufallMaxBytes` (Vertrag, 1024) je Aufruf
//! wird abgewiesen; fuer mehr ruft man [`fuellen`] mehrfach (jeder Aufruf zaehlt
//! als Ruf, `rufeJeEreignis`).
//!
//! ```
//! use jhmod_modul::zufall;
//!
//! let mut id = [0u8; 16];
//! zufall::fuellen(&mut id).unwrap();
//! assert_eq!(zufall::bytes(8).unwrap().len(), 8);
//! assert_eq!(zufall::bytes(zufall::MAX_BYTES + 1), Err(zufall::Fehler::ZuViel));
//! ```
//!
//! Ausserhalb von wasm32 (Tests) liefert [`fuellen`] Werte aus dem Zufall der
//! Standardbibliothek; das taugt nicht fuer Schluessel und dient nur Tests.

/// Laengste Menge je Aufruf in Bytes (`zufallMaxBytes` im Vertrag).
pub const MAX_BYTES: usize = 1024;

/// Fehlercodes von `jhmod.zufall` (zusaetzlich zu [`crate::rufcode`]).
pub mod code {
    /// Mehr Bytes verlangt als `zufallMaxBytes`.
    pub const ZU_VIEL: i32 = -4;
}

/// Warum der Zufall nicht kam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fehler {
    /// Mehr als [`MAX_BYTES`] in einem Aufruf.
    ZuViel,
    /// Bereich ausserhalb des Speichers des Moduls.
    Ungueltig,
    /// Mehr Rufe in einem Ereignis als `rufeJeEreignis`.
    ZuViele,
    /// Host ohne Antwort (Zeitgrenze, abgebrochen, Fehler im Host).
    Host,
    /// Der Host kennt `zufall` nicht (Modul fuer ABI 5 auf einem aelteren Host).
    Unbekannt(i32),
}

impl std::fmt::Display for Fehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fehler::ZuViel => f.write_str("mehr Zufall verlangt als zufallMaxBytes"),
            Fehler::Ungueltig => f.write_str("Bereich ungueltig"),
            Fehler::ZuViele => f.write_str("zu viele Rufe in einem Ereignis"),
            Fehler::Host => f.write_str("Host ohne Antwort"),
            Fehler::Unbekannt(n) => write!(f, "Zufall-Fehler {n}"),
        }
    }
}

impl std::error::Error for Fehler {}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "jhmod")]
extern "C" {
    fn zufall(ptr: *mut u8, len: i32) -> i32;
}

/// Fuellt `ziel` mit Zufall des Betriebssystems (hoechstens [`MAX_BYTES`]).
pub fn fuellen(ziel: &mut [u8]) -> Result<(), Fehler> {
    if ziel.len() > MAX_BYTES {
        return Err(Fehler::ZuViel);
    }
    if ziel.is_empty() {
        return Ok(());
    }
    #[cfg(target_arch = "wasm32")]
    {
        // SAFETY: Zeiger und Laenge gehoeren zu `ziel`; der Host schreibt hoechstens len Bytes.
        let n = unsafe { zufall(ziel.as_mut_ptr(), ziel.len() as i32) };
        match n {
            0 => Ok(()),
            crate::rufcode::SPEICHER => Err(Fehler::Ungueltig),
            crate::rufcode::ZU_VIELE => Err(Fehler::ZuViele),
            crate::rufcode::HOST => Err(Fehler::Host),
            code::ZU_VIEL => Err(Fehler::ZuViel),
            n => Err(Fehler::Unbekannt(n)),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};
        for stueck in ziel.chunks_mut(8) {
            let mut h = RandomState::new().build_hasher();
            h.write_usize(stueck.len());
            let w = h.finish().to_le_bytes();
            stueck.copy_from_slice(&w[..stueck.len()]);
        }
        Ok(())
    }
}

/// `n` Zufallsbytes (hoechstens [`MAX_BYTES`]).
pub fn bytes(n: usize) -> Result<Vec<u8>, Fehler> {
    let mut v = vec![0u8; n.min(MAX_BYTES + 1)];
    if n > MAX_BYTES {
        return Err(Fehler::ZuViel);
    }
    fuellen(&mut v)?;
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grenze_wie_im_vertrag() {
        let v: serde_json::Value = serde_json::from_str(crate::VERTRAG).unwrap();
        assert_eq!(v["grenzen"]["zufallMaxBytes"], serde_json::json!(MAX_BYTES));
        assert_eq!(v["rufcodes"]["zuGross"], serde_json::json!(code::ZU_VIEL));
        assert_eq!(v["importeNurAbAbi"]["zufall"], serde_json::json!(5));
        assert!(v["importe"]["jhmod"].as_array().unwrap().iter().any(|i| i == "zufall"));
    }

    #[test]
    fn menge_wird_geprueft() {
        assert_eq!(bytes(MAX_BYTES + 1), Err(Fehler::ZuViel));
        assert_eq!(fuellen(&mut vec![0u8; MAX_BYTES + 1]), Err(Fehler::ZuViel));
        assert_eq!(bytes(0).unwrap(), Vec::<u8>::new());
        assert_eq!(bytes(MAX_BYTES).unwrap().len(), MAX_BYTES);
    }

    #[test]
    fn zwei_aufrufe_geben_verschiedene_bytes() {
        assert_ne!(bytes(32).unwrap(), bytes(32).unwrap());
    }
}
