# Ansicht v1 und v2

Ein Modul zeigt nichts selbst. Nach jedem Ereignis liefert es seine Ansicht als JSON mit festem Wortschatz; der
Host prüft sie und baut sie aus Text zusammen. Freies HTML, Skripte, Stile oder Bilder gibt es nicht. Die Bauer im
Modul [`jhmod_modul::ansicht`](../jhmod-modul/src/ansicht.rs) erzeugen genau diesen Wortschatz.

```json
{"ansicht":1,"titel":"...","leiste":[Element],"inhalt":[Element],"dialog":null|{"titel","inhalt":[Element],"knoepfe":[Knopf]}}
```

## Elemente

| `art` | Felder | Bauer | Hinweis |
|---|---|---|---|
| `text` | `text`, `ton` | `text()` | |
| `marke` | `text`, `ton` | `marke()` | kurzes Etikett |
| `hinweis` | `text`, `ton`, optional `knopf` | `hinweis()` | bei `ton: fehler` als Alarm vorgelesen |
| `knopf` | `id`, `text`, `stil` (`haupt`, `normal`, `gefahr`), `aus`, optional `hilfe`, `nachfrage` | `knopf()` | `gefahr` verlangt `nachfrage` |
| `gruppe` | `id`, `titel`, `zu`, optional `info`, `knoepfe`, `kinder` | `gruppe()` | Klick auf den Titel meldet `knopf` mit der Gruppen-`id` |
| `kachel` | `id`, `titel`, optional `untertitel`, `marken`, `fakten` (`name`, `wert`), `knoepfe` | `Kachel` | `marken` nur Elemente `marke` |
| `suche` | `id`, `wert`, `platzhalter` | `suche()` | meldet `eingabe` nach 250 ms Ruhe |
| `auswahl` | `id`, `name`, `wert`, `optionen` (`wert`, `text`) | `auswahl()` | meldet `eingabe` |
| `schalter` | `id`, `text`, `wert` | `schalter()` | meldet `eingabe`. **Nie** für Rechte: Rechte stellt nur der Host ein |
| `formular` | `id`, `felder`, `knoepfe` | `formular()` | meldet `formular` mit allen Werten |
| `graph` | `id`, `knoten`, `kanten` | `graph()` | **nur Fassung 2**, siehe unten; Klick auf einen Knoten meldet `knopf` mit `<graph-id>:<knoten-id>` |

Feld eines Formulars (`feld()`): `id`, `name`, `typ` (`text`, `zahl`, `auswahl`, `schalter`, `bereich`), `wert`,
optional `optionen`, `hilfe`, `fehler`, `pflicht`. `wert` ist nur Text, Zahl, Ja/Nein oder leer.

`ton`: `normal`, `gedaempft`, `info`, `ok`, `warnung`, `fehler`, `aus`.

## Fassung 2: Graph

Ein Ablauf-Editor zeigt seinen Plan als Knoten und Kanten. `"ansicht": 2` erlaubt zusätzlich die Art `graph`; in
Fassung 1 ist `graph` eine unbekannte Art. Sonst gilt alles wie in Fassung 1.

```json
{"art":"graph","id":"ablauf",
 "knoten":[{"id":"n1","titel":"Start","x":0,"y":0,"eingaenge":[],"ausgaenge":["weiter"]}, ...],
 "kanten":[{"von":"n1","aus":"weiter","nach":"n2","ein":"ein"}]}
```

- Knoten: `id` (eindeutig im Graphen), `titel`, `x`, `y` (Zahlen, Betrag höchstens 100000), `eingaenge` und
  `ausgaenge` (Listen von Anschlussnamen, je Knoten ohne Doppelte). Bauer: `graph::knoten()` mit `.eingang()`, `.ausgang()`.
- Kante: vom Ausgang `aus` des Knotens `von` zum Eingang `ein` des Knotens `nach`. Der Host weist die ganze Ansicht
  ab, wenn ein Knoten oder Anschluss nicht existiert. Bauer: `Graph::kante()`.
- Grenzen: `grenzen.ansicht.knotenMax` Knoten und `kantenMax` Kanten je Graph.
- Die Ansicht trägt die Fassung selbst: `Ansicht::wert()` schreibt 2, sobald irgendwo ein Graph steht, sonst 1. Ein
  Modul ohne Graph läuft darum weiter auf jedem Host, der Fassung 1 kennt.

## Regeln

- IDs sind eindeutig über die ganze Ansicht (Felder nur im eigenen Formular).
- Kein unbekanntes Feld, keine unbekannte Art, keine unbekannten Werte für `ton`, `stil`, `typ`: der Host weist
  die ganze Ansicht ab und zeigt die Stelle.
- Grenzen aus `vertrag.json` unter `grenzen.ansicht`: Tiefe (`tiefeMax`), Zahl der Elemente (`elementeMax`),
  Textlänge (`textMax`), ID-Länge (`idMax`), Listenlänge (`listeMax`), Knoten (`knotenMax`) und Kanten (`kantenMax`) je Graph; dazu die Größe der ganzen Ansicht
  (`ansichtMaxBytes`).
- Ein Knopf mit Stil `gefahr` meldet sein Ereignis erst, nachdem der Mensch die `nachfrage` bejaht hat. Das Modul
  muss nicht selbst nachfragen.

[`jhmod-modul/tests/beispiel-ansicht.json`](../jhmod-modul/tests/beispiel-ansicht.json) benutzt jede Art und jeden
Feldtyp. Ein Host kann damit prüfen, dass er den Wortschatz dieses SDK annimmt.
