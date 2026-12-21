# Eigene Oberfläche (Ansicht 12)

Ein Modul kann neben seiner Ansicht eine eigene Web-Oberfläche mitbringen: HTML, CSS und JavaScript im Ordner `ui/`
neben `jhmod.json`. Der Host zeigt sie dort, wo das Element `oberflaeche` in der Ansicht steht. Die Ansicht bleibt
die Quelle: das Modul hält den Zustand, die Oberfläche zeichnet ihn und meldet, was der Mensch tut.

Nimm sie nur, wenn der Wortschatz der Ansicht nicht reicht. Die Ansicht läuft überall, die Oberfläche nur am PC.

## Aufbau

```
mein-modul/
  jhmod.json        "oberflaeche": { "einstieg": "index.html", "titel": "Mein Modul" }
  src/lib.rs
  ui/
    index.html
    app.js
    stil.css
    jhmod-ui.js     die Brücke, unverändert aus oberflaeche/ des SDK
```

Die Vorlage liegt in [`oberflaeche/`](../oberflaeche/); kopiere sie als `ui/`. Das Beispiel
[`beispiele/zaehler`](../beispiele/zaehler/) zeigt seine Liste so.

## Was die Oberfläche darf

| Darf | Darf nicht |
|---|---|
| Dateien aus `ui/` laden (Skripte als `type="module"`, Stile, Bilder, Schriften) | Netz, auch nicht zu den `origins` des Moduls; nichts von außen laden |
| Ereignisse an das Modul schicken: `knopf`, `eingabe`, `formular`, eigene Meldungen | Inline-Skripte, `eval`, Formulare, die irgendwohin schicken |
| Werkzeuge des Hosts rufen, mit genau den Rechten des Moduls | Fenster öffnen, wegnavigieren, Downloads, Dialoge |
| einen Satz in die Statuszeile des Hosts schreiben | Kamera, Mikrofon, Ort, Zwischenablage lesen |
| ihre Höhe wünschen | den Host, andere Module oder Profile erreichen |

Der Host zeigt die Oberfläche auf einem eigenen Ursprung je Modul und in einem eigenen Prozess, ohne JIT. Er prüft
jede Nachricht. Wer zu viele ungültige schickt, wird gesperrt, bis der Mensch neu lädt. Hält der Host alle Module
an, endet auch jede Oberfläche. Antwortet sie nicht mehr oder stürzt sie ab, sieht der Mensch das an ihrer Stelle, mit
einem Knopf zum Neuladen; das Modul läuft weiter.

## Die Brücke

`jhmod-ui.js` spricht das Protokoll aus dem Vertrag (`vertrag.json`, `oberflaeche.bruecke`). In `app.js`:

```js
import { verbinden } from './jhmod-ui.js';

const ui = verbinden({
  bereit: (daten, info) => zeichnen(daten),   // einmal, mit `daten` aus der Ansicht
  daten: (daten) => zeichnen(daten),          // jede neue Ansicht, ohne Neuladen
  ende: (grund) => {},                        // der Host beendet die Oberfläche
});

ui.knopf('plus:1');                           // wie ein Knopf der Ansicht
ui.eingabe('suche', 'text');                  // wie eine Eingabe
ui.formular('anlegen', { name: 'A' });        // wie ein Formular
ui.melden('umbenennen', { nr: 1, name: 'B' }); // eigene Meldung, im Modul oberflaeche::Meldung
const ergebnis = await ui.werkzeug('beispiel_stand', {}); // wirft {code, message, next} bei Abweisung
ui.anzeige('Gespeichert');                    // Satz in der Statuszeile
```

Die Brücke antwortet selbst auf den Puls des Hosts, meldet die Höhe des Inhalts und meldet unerwartete Fehler nur mit
Teil und Art, nie mit Inhalt. Farben des Hosts setzt sie als CSS-Variablen `--jd-*` an `:root` (`--jd-thema-*` immer, `--jd-tokens-*` nur, wo das
Design sie setzt) und `color-scheme` aus `--jd-thema-modus`. Für fehlende Werte nimm Ersatzfarben mit `light-dark()`,
wie `oberflaeche/stil.css`.

| Nachricht | Richtung | Felder |
|---|---|---|
| `hallo` | an den Host | – |
| `ereignis` | an den Host | `ereignis` (`knopf`, `eingabe`, `formular`, `oberflaeche`) |
| `werkzeug` | an den Host | `nr`, `name`, `args` |
| `anzeige` | an den Host | `text` |
| `puls` | an den Host | `n` (Antwort auf den Puls) |
| `hoehe` | an den Host | `hoehe` (Pixel) |
| `fehler` | an den Host | `teil`, `fehlerart` (nur Namen) |
| `bereit` | an die Oberfläche | `modul`, `titel`, `daten` |
| `daten` | an die Oberfläche | `daten` |
| `design` | an die Oberfläche | `variablen` (`--jd-*`) |
| `antwort` | an die Oberfläche | `nr`, `ok`, `ergebnis` oder `code`, `message`, `next` |
| `puls` | an die Oberfläche | `n` |
| `ende` | an die Oberfläche | `grund` |

Jede Nachricht trägt `protokoll` (`"jhmod-ui"`) und `fassung` (`1`). Grenzen (Größe, Takt, offene Werkzeuge, Puls)
stehen in `oberflaeche.bruecke.grenzen`.

## Im Modul

```rust
use jhmod_modul::oberflaeche::{self, oberflaeche, Meldung};
use jhmod_modul::werkbank::schirm;

// in ereignis():
if let Some(f) = schirm(&e) { self.schirm = f; }
if let Some(m) = Meldung::aus(&e) { /* m.name, m.daten */ }

// in ansicht():
let liste = gruppe("liste", "Einträge", false, None, &[], kacheln);
if self.schirm >= oberflaeche::FASSUNG {
    a.inhalt.push(oberflaeche("ui", "Einträge", json!({ "eintraege": daten }), vec![liste]));
} else {
    a.inhalt.push(liste);
}
```

`ersatz` zeigt der Host am Handy, in einem Host ohne Oberflächen und nach einer Sperre. Knöpfe mit Stil `gefahr`
darin fragt der Host auch dann nach, wenn die Oberfläche sie schickt.

## Packen

`werkzeuge/packen.mjs` legt die Dateien unter `ui/` als Abschnitt `jhmod.ui` ins `.wasm`. Damit stehen sie unter
demselben Abdruck und derselben Signatur wie der Code. Gleiche Dateien ergeben dasselbe Paket. Vorher prüfen:

```
node werkzeuge/oberflaeche.mjs <ordner des moduls>
```

| Grenze | Vertrag |
|---|---|
| Dateien | `oberflaeche.dateienMax` |
| Bytes je Datei | `oberflaeche.dateiMaxBytes` |
| Bytes zusammen | `oberflaeche.gesamtMaxBytes` |
| Pfade | `oberflaeche.pfadMuster`: klein, `a-z0-9-_`, Punkt nur zwischen Zeichen, bis 8 Ordner |
| Endungen | `oberflaeche.endungen`: nur diese, mit genau diesem MIME-Typ |

Passt die Oberfläche nicht, bleibt das Modul installierbar und zeigt den Ersatz.
