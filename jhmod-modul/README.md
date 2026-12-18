# jhmod-modul

SDK für JHMOD-Module, ABI 5. Ein Modul ist ein WebAssembly-Kernmodul (`wasm32-unknown-unknown`, `cdylib`), das
Ereignisse des Hosts verarbeitet, über den Host Werkzeuge ruft und danach eine strukturierte Ansicht liefert.

```toml
[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
# Noch nicht auf crates.io; danach genuegt jhmod-modul = "5".
jhmod-modul = { git = "https://github.com/Netdoc64/jhmod-sdk", version = "5" }
```

```rust
use jhmod_modul::ansicht::{knopf, text, Ansicht, Ton};
use jhmod_modul::{jhmod_modul, Ereignis, Modul};

#[derive(Default)]
struct Zaehler(u32);

impl Modul for Zaehler {
    fn ereignis(&mut self, e: Ereignis) {
        if let Ereignis::Knopf { id } = e {
            if id == "plus" {
                self.0 += 1;
            }
        }
    }
    fn ansicht(&self) -> Ansicht {
        let mut a = Ansicht::neu("Zaehler");
        a.inhalt.push(text(format!("Stand: {}", self.0), Ton::Normal));
        a.leiste.push(knopf("plus", "+1").haupt().wert());
        a
    }
}

jhmod_modul!(Zaehler, Zaehler::default());
```

```
cargo build --release --target wasm32-unknown-unknown
```

In Tests (außerhalb von wasm32) beantwortet `ersatz::setzen` die Werkzeugrufe.

**Merkmale:** `moduldaten` schaltet `jhmod_modul::moduldaten` ein: signierte Daten-Dateien (etwa Selektoren für eine
fremde Seite) vom Dienst holen, prüfen und die letzte gültige Fassung behalten, mit eingebauter Fassung als Rückfall.
Eine strenge Form des Inhalts prüft das Modul selbst mit `Moduldaten::pruefer`, bevor etwas gilt.
Ohne das Merkmal kommt keine Kryptografie mit.

```toml
jhmod-modul = { git = "https://github.com/Netdoc64/jhmod-sdk", version = "5", features = ["moduldaten"] }
```

**Version:** Die Hauptversion ist die Modul-ABI; `jhmod-modul 5.y.z` baut nur Module für ABI 5. Der Vertrag
(Exporte, Ereignisse, Grenzen, Wortschatz der Ansicht) liegt als `vertrag.json` in der Crate und als
`jhmod_modul::VERTRAG` im Code.

## Lizenz

Wahlweise unter einer dieser Lizenzen:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT-Lizenz ([LICENSE-MIT](LICENSE-MIT))

Beiträge, die zur Aufnahme eingereicht werden, stehen ohne ausdrückliche andere Angabe unter beiden Lizenzen
(wie in der Apache-2.0-Lizenz beschrieben), ohne weitere Bedingungen.
