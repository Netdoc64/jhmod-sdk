# {{project-name}}

{{beschreibung}}

Ein JHMOD-Modul für ABI 4 (`abi` in `jhmod.json`, dieselbe Zahl wie in `src/lib.rs`), gebaut mit der Crate
`jhmod-modul` 5 aus dem [JHMOD-SDK](https://github.com/Netdoc64/jhmod-sdk).

## Mit einer KI bauen

Claude Code, Codex und Gemini CLI finden den Bauplan selbst: `AGENTS.md` (mit den Verweisen `CLAUDE.md` und
`GEMINI.md`). Sag deiner KI in diesem Ordner, was das Modul tun soll; sie baut und prüft es nach dem Plan.

## Bauen

```
rustup target add wasm32-unknown-unknown
cargo test
cargo build --release --target wasm32-unknown-unknown
```

Ergebnis: `target/wasm32-unknown-unknown/release/{{crate_name}}.wasm`. Diese Datei wird ausgeliefert; die
Übersetzung für den Host geschieht erst bei der Installation.

## Grenzen

Ein Modul hat kein eigenes Netz und keine Dateien. Daten holt es über `werkzeug(name, args)` oder `jhmod_modul::http`
(nur `https`), und nur über die Werkzeuge und Origins, die `jhmod.json` beantragt und ein Mensch am Host freigibt.
Mehr dazu in `AGENTS.md`. Rechen- und Speicherbudget, Rufe je Ereignis und die Größe der Ansicht sind
begrenzt; die Werte stehen im Vertrag des SDK (`vertrag.json`).
