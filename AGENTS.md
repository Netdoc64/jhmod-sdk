# Hinweise für Coding-Agenten im JHMOD-SDK

Zwei Fälle:

- **Du sollst ein neues Modul bauen.** Dann arbeitest du nicht hier, sondern in einem eigenen Ordner, erzeugt aus
  der Vorlage. Der Bauplan dafür steht in [`vorlage/AGENTS.md`](vorlage/AGENTS.md); er reist mit jedem erzeugten
  Modul mit.

  ```
  cargo install cargo-generate
  cargo generate --git https://github.com/Netdoc64/jhmod-sdk vorlage --name mein-modul -d beschreibung="Ein Satz, was es zeigt"
  ```

  `-d beschreibung=…` mitgeben: ohne fragt cargo-generate nach und bricht ohne Terminal mit „not a terminal“ ab.

  Ohne cargo-generate: den Ordner `vorlage/` kopieren und die Platzhalter in doppelten geschweiften Klammern von Hand
  ersetzen (`project-name` durch den Namen, `crate_name` durch den Namen mit `_` statt `-`, `beschreibung` durch einen
  Satz). Für ein Modul neben dem SDK (wie `beispiele/zaehler`) gilt derselbe Bauplan; die Abhängigkeit ist dann
  `jhmod-modul = { path = "../../jhmod-modul", version = "5" }`.

- **Du sollst am SDK selbst arbeiten** (Crate, Vertrag, Doku, Vorlage, Werkzeuge). Dann gilt der Rest dieser Datei.

## Aufbau

| Teil | Ort |
|---|---|
| Crate `jhmod-modul` | `jhmod-modul/src/` |
| Vertrag, maschinenlesbar | `jhmod-modul/vertrag.json` |
| Beschreibung des Vertrags | `docs/ABI3.md`, `docs/ANSICHT.md` |
| Beispielmodul | `beispiele/zaehler/` |
| Vorlage mit Bauplan für Agenten | `vorlage/` (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `ki.md`) |
| Prüfwerkzeuge | `werkzeuge/wasm-pruefen.mjs`, `werkzeuge/vorlage-pruefen.mjs`, `werkzeuge/bauplan-pruefen.mjs` |
| Bild eines Moduls setzen | `werkzeuge/symbol-einsetzen.mjs` |
| Prüfstand (Modul ohne Host ausprobieren) | `werkzeuge/pruefstand.mjs` |
| Werkzeuge des Hosts Jihad | `docs/WERKZEUGE.md`, `jhmod-modul/werkzeuge.json` (erzeugt von Jihad, nicht von Hand ändern) |

## Regeln

- **Der Vertrag ist die Quelle.** Jede Zahl und jeder Name, die ein Host oder ein Modul braucht, steht in
  `vertrag.json`. Doku, Bauplan und Crate folgen ihm. Eine Änderung am Vertrag ist eine Änderung am Draht: Eintrag in
  `CHANGELOG.md` und passende Version nach `VERSIONIERUNG.md`.
- **Der Bauplan folgt dem Vertrag.** Ändert sich ein Export, Import, Ereignis, Element, eine Wertliste oder Grenze,
  passe die Tabellen in `vorlage/AGENTS.md` an. `werkzeuge/bauplan-pruefen.mjs` vergleicht sie mit `vertrag.json` und
  schlägt sonst fehl.
- **Erweitern statt doppeln.** Module bauen aufeinander auf; für eine Aufgabe gibt es ein Grundmodul und Aufsätze,
  keine Doppelgänger. Der Abschnitt „Erweitern statt doppeln“ in `vorlage/AGENTS.md` sagt jedem Coding-Agenten, wie.
  `bauplan-pruefen.mjs` verlangt den Abschnitt und seine Regeln; wer das SDK ändert, hält Angebote (`bietet`) und
  Antworten so, dass ein Aufsatz nicht bricht.
- **Platzhalter der Vorlage.** In `vorlage/` sind doppelte geschweifte Klammern Platzhalter von cargo-generate. Nur
  `project-name`, `crate_name` und `beschreibung` benutzen; alles andere lässt `vorlage-pruefen.mjs` scheitern.
- **Öffentliches Repo.** Jihad darf als Host genannt werden, mit dem, was ein Modul von ihm sieht: Werkzeuge,
  Abweisungen, Bereiche der Oberfläche. Nicht hierher gehören Pfade und Dateinamen aus dem Repo von Jihad, Interna
  seiner Engine, Rechnernamen, Geheimnisse und Adressen außer der des SDK selbst. Einen Kanal von Jihad nennst du
  öffentlich nur `closed-stock`. Den Werkzeugkatalog ändert nur sein Erzeuger in Jihad; jede Hand-Änderung fällt dort auf.
- Unbekannte Ereignisse bleiben `Ereignis::Anderes`; neue Ereignisarten brechen kein bestehendes `match`.

## Prüfen

Die Schritte der CI (`.github/workflows/ci.yml`), dazu die Bauplan-Prüfung einzeln:

```
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown -- -D warnings
cargo test
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release --target wasm32-unknown-unknown
node werkzeuge/wasm-pruefen.mjs target/wasm32-unknown-unknown/release/zaehler.wasm
node werkzeuge/pruefstand.mjs target/wasm32-unknown-unknown/release/zaehler.wasm --manifest beispiele/zaehler/jhmod.json --knoepfe
node werkzeuge/bauplan-pruefen.mjs
node werkzeuge/vorlage-pruefen.mjs
cargo publish --dry-run -p jhmod-modul
```

`vorlage-pruefen.mjs` ruft `bauplan-pruefen.mjs` selbst auf; einzeln läuft die Bauplan-Prüfung ohne Rust in unter einer
Sekunde.
