# {{project-name}}

{{beschreibung}}

Ein JHMOD-Modul für ABI 4, gebaut mit [`jhmod-modul`](https://crates.io/crates/jhmod-modul).

## Bauen

```
rustup target add wasm32-unknown-unknown
cargo test
cargo build --release --target wasm32-unknown-unknown
```

Ergebnis: `target/wasm32-unknown-unknown/release/{{crate_name}}.wasm`. Diese Datei wird ausgeliefert; die
Übersetzung für den Host geschieht erst bei der Installation.

## Grenzen

Ein Modul hat weder Netz noch Dateien. Daten holt es nur über `werkzeug(name, args)`, und nur die Werkzeuge,
die der Host ihm freigibt. Rechen- und Speicherbudget, Rufe je Ereignis und die Größe der Ansicht sind
begrenzt; die Werte stehen im Vertrag des SDK (`vertrag.json`).
