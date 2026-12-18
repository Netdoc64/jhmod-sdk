//! Schnittstellen eines Moduls: was es anderen Modulen, Abläufen und einer KI
//! anbietet, je Schnittstelle eine Datei `schnittstellen/<name>-<haupt>.json`.
//!
//! [`crate::jhmod_schnittstelle!`] legt eine Datei als Abschnitt (custom
//! section) `jhmod.schnittstellen` ins `.wasm`, damit sie unter demselben
//! Abdruck reist wie der Code. Form: `schnittstelle.schema.json`, Grenzen:
//! `vertrag.json` unter `schnittstellen`. Geprüft wird beim Packen
//! (`werkzeuge/schnittstelle-cli.mjs pruefen`), nicht zur Laufzeit. Die Datei
//! beschreibt nur; sie gibt keine Rechte.

/// Inhalt einer Datei und ein Nullbyte dahinter. Der Linker hängt mehrere
/// Dateien aneinander, das Nullbyte trennt sie.
#[doc(hidden)]
#[repr(C)]
pub struct MitEnde<const N: usize>(pub [u8; N], pub u8);

/// Legt eine Schnittstelle als Abschnitt `jhmod.schnittstellen` ins `.wasm`.
///
/// Ein Aufruf je Datei. Der Pfad ist relativ zur Datei, in der das Makro
/// steht. Ausserhalb von wasm32 erzeugt das Makro nichts.
///
/// ```ignore
/// jhmod_modul::jhmod_schnittstelle!("../schnittstellen/wetter-1.json");
/// ```
#[macro_export]
macro_rules! jhmod_schnittstelle {
    ($pfad:literal) => {
        #[cfg(target_arch = "wasm32")]
        const _: () = {
            #[link_section = "jhmod.schnittstellen"]
            #[used]
            static DATEI: $crate::schnittstelle::MitEnde<{ include_bytes!($pfad).len() }> =
                $crate::schnittstelle::MitEnde(*include_bytes!($pfad), 0);
        };
    };
}
