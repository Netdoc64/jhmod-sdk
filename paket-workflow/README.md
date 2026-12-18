# Ausgewiesene Pakete

Ein Host-Betreiber kann Updates eines Moduls ohne eigenes Zutun herausgeben, wenn feststeht, **aus welchem Commit** ein Paket gebaut
ist. Das bescheinigt GitHub: ein gemeinsamer Workflow baut das Modul und holt ein OIDC-Token, in dem Repo, Commit, Workflow-Stand und
der SHA-256 des Pakets stehen. Kein Geheimnis liegt im Repo des Moduls.

| Datei | Gehört nach | Was |
|---|---|---|
| `modul-paket.yml` | `.github/workflows/` in diesem Repo | der gemeinsame Workflow: bauen, packen, ausweisen |
| `vorlage-paket.yml` | `vorlage/.github/workflows/paket.yml` | ruft ihn bei einem Tag `v1.2.3` auf |

Beide sind hier nur abgelegt und laufen noch nicht. So schaltet sie der Betreiber dieses Repos scharf, in dieser Reihenfolge, weil
jeder Stand den vorigen mit vollem Commit nennt:

1. `werkzeuge/packen.mjs` liegt auf `main`. Diesen Commit in `modul-paket.yml` statt `SDK_STAND_EINTRAGEN` eintragen.
2. `modul-paket.yml` nach `.github/workflows/` legen und mergen. Den Merge-Commit in `vorlage-paket.yml` statt `WORKFLOW_STAND_EINTRAGEN`
   eintragen und dem Host-Betreiber nennen: er gibt genau diesen Stand frei.
3. `vorlage-paket.yml` als `paket.yml` in die Vorlage legen.

Jede spätere Änderung am Workflow ist ein neuer Stand und braucht Schritt 2 und 3 noch einmal. Ein alter Stand gilt weiter, bis der
Betreiber ihn aus seiner Liste nimmt.

Im Modul-Repo braucht es die Variable `JHMOD_DIENST` (Settings → Secrets and variables → Actions → Variables) mit der Adresse, die der
Betreiber nennt. Das Repo muss öffentlich sein, `Cargo.lock` eingecheckt.

**Grenze:** Der Job `bauen` führt den Code des Moduls aus und könnte ein anderes Paket ablegen. Der Ausweis sagt darum nur „aus diesem
Commit, mit diesem Workflow“. Ob der Code gut ist, sagt er nicht: dafür muss jemand die Änderung lesen.
