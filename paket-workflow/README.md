# Ausgewiesene Pakete

Ein Host-Betreiber kann Updates eines Moduls ohne eigenes Zutun herausgeben, wenn feststeht, **aus welchem Commit** ein Paket gebaut
ist. Das bescheinigt GitHub: ein gemeinsamer Workflow baut das Modul und holt ein OIDC-Token, in dem Repo, Commit, Workflow-Stand und
der SHA-256 des Pakets stehen. Kein Geheimnis liegt im Repo des Moduls.

| Datei | Gehört nach | Was |
|---|---|---|
| `modul-paket.yml` | `.github/workflows/` in diesem Repo | der gemeinsame Workflow: bauen, packen, ausweisen |
| `vorlage-eigen.yml` | im eigenen Projekt des Betreibers: `.github/workflows/paket.yml` | wie `vorlage-paket.yml`, dazu der Zugang zur KI |
| `vorlage-paket.yml` | `vorlage/.github/workflows/paket.yml` | ruft ihn bei einem Tag `v1.2.3` auf |

Alle sind hier nur abgelegt und laufen noch nicht. So schaltet sie der Betreiber dieses Repos scharf, in dieser Reihenfolge, weil
jeder Stand den vorigen mit vollem Commit nennt:

1. `werkzeuge/packen.mjs`, `werkzeuge/fassung-pruefen.mjs` und `werkzeuge/pruefung/` liegen auf `main`. Diesen Commit in `modul-paket.yml` statt `SDK_STAND_EINTRAGEN` eintragen.
2. `modul-paket.yml` nach `.github/workflows/` legen und mergen. Den Merge-Commit in `vorlage-paket.yml` und `vorlage-eigen.yml` statt
   `WORKFLOW_STAND_EINTRAGEN` eintragen und dem Host-Betreiber nennen: er gibt genau diesen Stand frei.
3. `vorlage-paket.yml` als `paket.yml` in die Vorlage legen.

Jede spätere Änderung am Workflow ist ein neuer Stand und braucht Schritt 2 und 3 noch einmal. Ein alter Stand gilt weiter, bis der
Betreiber ihn aus seiner Liste nimmt.

Im Modul-Repo braucht es die Variable `JHMOD_DIENST` (Settings → Secrets and variables → Actions → Variables) mit der Adresse, die der
Betreiber nennt. Das Repo muss öffentlich sein, `Cargo.lock` eingecheckt.

## Eigene Projekte des Betreibers

Trägt der Betreiber ein Repo bei seinem Dienst als eigenes Projekt ein, darf es privat sein, und der Workflow tut mehr:

| Job | Was | Darf sich ausweisen | Sieht den Zugang zur KI |
|---|---|---|---|
| `ausweisen` | weist das Paket aus und reicht es ein | ja | nein |
| `pruefen` | `werkzeuge/fassung-pruefen.mjs`: eine KI liest den Unterschied zur letzten freigegebenen Fassung. Sie hat kein Werkzeug, nichts aus dem Repo wird ausgeführt | nein | ja |
| `beurteilen` | meldet das Urteil, von GitHub unterschrieben | ja | nein |

Der geänderte Code geht dabei an den Anbieter der KI. Fehlt das Secret `CLAUDE_CODE_OAUTH_TOKEN` oder kommt kein klares Urteil, wartet die Fassung
auf den Betreiber. Was ohne KI sofort an ihn geht, steht in `werkzeuge/pruefung/fassung.json` und `eigene.json`. Für alle anderen Repos fallen
`pruefen` und `beurteilen` weg.

**Grenze:** Der Job `bauen` führt den Code des Moduls aus und könnte ein anderes Paket ablegen. Der Ausweis sagt darum nur „aus diesem
Commit, mit diesem Workflow“. Ob der Code gut ist, sagt er nicht: dafür muss jemand die Änderung lesen.
