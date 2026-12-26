# JHMOD-SDK

Baukasten für JHMOD-Module: kleine WebAssembly-Programme, die in einem Modul-Host laufen, auf Ereignisse
antworten, Werkzeuge des Hosts rufen und eine strukturierte Ansicht liefern. Ein Modul hat kein eigenes
Netz und keine Dateien; was es darf, legt der Host fest.

| Teil | Ort |
|---|---|
| Crate `jhmod-modul` (Rust) | [`jhmod-modul/`](jhmod-modul/) |
| Vertrag, maschinenlesbar | [`jhmod-modul/vertrag.json`](jhmod-modul/vertrag.json) |
| ABI 3 bis 5: Exporte, Importe, Ereignisse, Grenzen | [`docs/ABI3.md`](docs/ABI3.md) |
| Ansicht v1 bis v13: Wortschatz, Widget | [`docs/ANSICHT.md`](docs/ANSICHT.md) |
| Eigene Web-Oberfläche (Ansicht 12), Vorlage | [`docs/OBERFLAECHE.md`](docs/OBERFLAECHE.md), [`oberflaeche/`](oberflaeche/) |
| Beispielmodul | [`beispiele/zaehler/`](beispiele/zaehler/) |
| Vorlage für ein neues Modul-Repo | [`vorlage/`](vorlage/) |
| Bauplan für Coding-Agenten (Claude Code, Codex, Gemini CLI) | [`vorlage/AGENTS.md`](vorlage/AGENTS.md), [`AGENTS.md`](AGENTS.md) |
| Werkzeuge des Hosts Jihad: Argumente, Rechte, Abweisungen | [`docs/WERKZEUGE.md`](docs/WERKZEUGE.md), [`jhmod-modul/werkzeuge.json`](jhmod-modul/werkzeuge.json) |
| Prüfstand: ein Modul ohne Host ausprobieren | [`werkzeuge/pruefstand.mjs`](werkzeuge/pruefstand.mjs) |
| Schnittstellen prüfen und vergleichen | [`werkzeuge/schnittstelle-cli.mjs`](werkzeuge/schnittstelle-cli.mjs) |
| Bild des Moduls prüfen, zeichnen und einsetzen | [`werkzeuge/symbol-einsetzen.mjs`](werkzeuge/symbol-einsetzen.mjs) |
| Paket packen (`.jhmod`) | [`werkzeuge/packen.mjs`](werkzeuge/packen.mjs) |
| Ausgewiesene Pakete: Workflow für Fassungen | [`paket-workflow/`](paket-workflow/) |
| Versionen und Zusage | [`VERSIONIERUNG.md`](VERSIONIERUNG.md), [`CHANGELOG.md`](CHANGELOG.md) |

## Ein neues Modul

```
cargo install cargo-generate
cargo generate --git https://github.com/Netdoc64/jhmod-sdk vorlage --name mein-modul -d beschreibung="Ein Satz, was es zeigt"
cd mein-modul
cargo test
cargo build --release --target wasm32-unknown-unknown
```

Dafür braucht dein Rust das Ziel `wasm32-unknown-unknown`. Mit `rustup` ergänzt du es einmal je Rechner:
`rustup target add wasm32-unknown-unknown`. Kam dein Rust ohne `rustup`, muss es das Ziel schon mitbringen.

Oder von Hand: eine `cdylib`-Crate mit der Abhängigkeit

```toml
jhmod-modul = { git = "https://github.com/Netdoc64/jhmod-sdk", version = "5" }
```

(noch nicht auf crates.io), ein Typ mit `Modul`, dazu `jhmod_modul!(Typ, Typ::neu())`.
Das Beispiel in der Crate-Doku und [`beispiele/zaehler`](beispiele/zaehler/src/lib.rs) zeigen alle Teile.

Ohne `abi = …` im Makro meldet das Modul ABI 5. Hosts im Umlauf laden zum Teil nur ABI 3 und 4; nimm darum
`jhmod_modul!(Typ, Typ::neu(), abi = 4)` wie die Vorlage, solange du ABI 5 nicht brauchst.

Ausgeliefert wird die `.wasm`-Datei. Die Übersetzung für die Laufzeit des Hosts geschieht bei der Installation.

## An Jihad anschließen

Jihad ist der Host dieses SDK. Ohne Jihad probierst du ein gebautes Modul auf dem Prüfstand aus (nur Node ab 20): er
schickt Ereignisse, beantwortet Werkzeugrufe so, wie Jihad sie beantworten oder abweisen würde, und prüft jede Ansicht.

```
node werkzeuge/pruefstand.mjs mein-modul/target/wasm32-unknown-unknown/release/mein_modul.wasm --knoepfe
```

Welche Werkzeuge Jihad anbietet und was jedes braucht, steht in [`docs/WERKZEUGE.md`](docs/WERKZEUGE.md). Wie das Modul
in Jihad kommt, was dabei nur ein Mensch tut (laden, freigeben, Rechte geben) und was der Prüfstand nicht nachbaut, steht
im Bauplan, Abschnitt „An Jihad anschließen“ in [`vorlage/AGENTS.md`](vorlage/AGENTS.md).

## Entwickeln am SDK

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release --target wasm32-unknown-unknown
node werkzeuge/wasm-pruefen.mjs target/wasm32-unknown-unknown/release/zaehler.wasm
node werkzeuge/pruefstand.mjs target/wasm32-unknown-unknown/release/zaehler.wasm --manifest beispiele/zaehler/jhmod.json --knoepfe
node werkzeuge/vorlage-pruefen.mjs
cargo publish --dry-run -p jhmod-modul
```

`wasm-pruefen.mjs` lädt ein gebautes Modul und prüft Exporte, Importe, `jhmod_abi()` und den Aufbau der Ansicht gegen
`vertrag.json`. `docs/WERKZEUGE.md` und `jhmod-modul/werkzeuge.json` erzeugt Jihad; hier nicht von Hand ändern. `vorlage-pruefen.mjs` erzeugt aus der Vorlage ein Modul und baut es gegen die Crate dieses Repos.
Eine gewollte Änderung der Beispielansicht schreibt `JHMOD_BEISPIEL_NEU=1 cargo test` neu.

Eine Änderung am Vertrag ist eine Änderung am Draht: sie braucht einen Eintrag im Changelog und die passende
Version (VERSIONIERUNG.md). Hosts prüfen sich gegen `vertrag.json`; weicht ein Host ab, fällt das dort auf.

## Lizenz

Wahlweise unter einer dieser Lizenzen:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT-Lizenz ([LICENSE-MIT](LICENSE-MIT))

Beiträge, die zur Aufnahme eingereicht werden, stehen ohne ausdrückliche andere Angabe unter beiden Lizenzen
(wie in der Apache-2.0-Lizenz beschrieben), ohne weitere Bedingungen.
