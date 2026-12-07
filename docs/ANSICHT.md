# Ansicht v1 bis v3

Ein Modul zeigt nichts selbst. Nach jedem Ereignis liefert es seine Ansicht als JSON mit festem Wortschatz; der
Host prüft sie und baut sie aus Text zusammen. Freies HTML, Skripte und Stile gibt es nicht; Bilder und Videos nur in
Fassung 3 und nur über Handles des Hosts. Die Bauer im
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
| `graph` | `id`, `knoten`, `kanten` | `graph()` | **ab Fassung 2**, siehe unten; Klick auf einen Knoten meldet `knopf` mit `<graph-id>:<knoten-id>` |
| `video`, `zeitleiste`, `buehne`, `textliste`, `bildwahl` | siehe Fassung 3 | `medien::*` | **ab Fassung 3** |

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

## Fassung 3: Medien

Ein Editor für Video zeigt Abspieler, Zeitleiste, Bildausschnitt, Wortliste und eine Bildauswahl. `"ansicht": 3`
erlaubt dazu die Arten unten; in Fassung 1 und 2 sind sie unbekannt. Sonst gilt alles wie in Fassung 2. Bauer:
[`jhmod_modul::medien`](../jhmod-modul/src/medien.rs).

Drei Regeln tragen alles:

- **Das Modul liefert Daten, der Host zeichnet.** Videobilder laufen nie durch das Modul.
- **Medien nur als Handle.** `medien`, `wellenform` und `vorschau` nennen einen Handle, den ein Werkzeug des Hosts
  ausgegeben hat, nie einen Pfad: Buchstaben, Ziffern, `.`, `_`, `-`, vorn kein Punkt, kein `..`, höchstens `idMax`
  Zeichen (`handleMuster` im Vertrag). Kennt der Host einen Handle nicht, zeigt er einen Platzhalter; die Ansicht
  bleibt gültig.
- **Zeiten in ganzen Millisekunden, Lagen als Anteile.** `*_ms` sind ganze Zahlen ab 0; `x`, `y`, `b`, `h` Zahlen
  von 0 bis 1.

```json
{"art":"video","id":"vid","medien":"proxy.mp4","position_ms":12000,"von_ms":0,"bis_ms":39500,
 "markierung":{"in_ms":0,"out_ms":39500}}

{"art":"zeitleiste","id":"zl","dauer_ms":39500,"position_ms":12000,"wellenform":"wellenform.png",
 "spuren":[{"id":"clip","titel":"Clip","abschnitte":[{"id":"c3","von_ms":0,"bis_ms":39500,"text":"Clip","ziehbar":true}]}]}

{"art":"buehne","id":"bu","medien":"proxy.mp4","position_ms":12000,"seitenverhaeltnis":"9:16",
 "kaesten":[{"id":"rahmen","art":"rahmen","x":0.42,"y":0.5,"b":0.316,"h":1.0,"verschiebbar":true},
            {"id":"e1","art":"ebene","x":0.5,"y":0.18,"b":0.35,"h":0.12,"verschiebbar":true,"vorschau":"herz.png"}]}

{"art":"textliste","id":"tl","eintraege":[{"id":"10422","von_ms":120,"text":"Müller","geaendert":true}]}

{"art":"bildwahl","id":"bw","objekte":[{"id":"bib-0042","text":"Herz","vorschau":"herz.png"}]}
```

| `art` | Felder | Bauer | Meldet |
|---|---|---|---|
| `video` | `id`, `medien`, `position_ms`, `von_ms` ≤ `bis_ms`, optional `markierung` (`in_ms` ≤ `out_ms`) | `video()` | `abspielkopf` beim Anhalten und Springen (nicht während des Abspielens), `markiert` |
| `zeitleiste` | `id`, `dauer_ms` (> 0), `position_ms`, `wellenform` (Handle oder `null`), `spuren` (`id`, `titel`, `abschnitte`: `id`, `von_ms` ≤ `bis_ms`, `text`, `ziehbar`) | `zeitleiste()`, `spur()`, `abschnitt()` | `abschnitt` (`gezogen`, `geteilt`) nur für ziehbare Abschnitte, `abspielkopf` beim Klick auf die Spur |
| `buehne` | `id`, `medien`, `position_ms`, `seitenverhaeltnis` (`B:H`, z. B. `9:16`), `kaesten` (`id`, `art`, `x`, `y`, `b`, `h`, `verschiebbar`, optional `vorschau`) | `buehne()`, `kasten()` | `kasten` nach Verschieben oder Skalieren |
| `textliste` | `id`, `eintraege` (`id` als Ziffernfolge, `von_ms`, `text`, `geaendert`) | `textliste()`, `eintrag()` | `wort` nach einer Änderung, `abspielkopf` beim Klick auf die Zeit |
| `bildwahl` | `id`, `objekte` (`id`, `text`, optional `vorschau`) | `bildwahl()`, `objekt()` | `gewaehlt` |

Kästen: `x`/`y` ist der Mittelpunkt, `b`/`h` Breite und Höhe. Art `rahmen` ist der Bildausschnitt in Anteilen des
Mediums (höchstens einer je Bühne); Art `ebene` liegt in Anteilen des Rahmens, also des Ausgabebilds, ohne Rahmen in
Anteilen des Mediums. IDs von Spuren, Abschnitten (je Spur), Kästen, Einträgen und Objekten sind nur im eigenen
Element eindeutig; jedes zählt als Element gegen `elementeMax`, jede Liste höchstens `listeMax`.

### Ereignisse der Fassung 3

```json
{"art":"abspielkopf","id":"vid","position_ms":12500}
{"art":"markiert","id":"vid","in_ms":800,"out_ms":38000}
{"art":"abschnitt","id":"zl","spur":"clip","abschnitt":"c3","aktion":"gezogen","von_ms":800,"bis_ms":38000}
{"art":"abschnitt","id":"zl","spur":"ebenen","abschnitt":"e1","aktion":"geteilt","bei_ms":1200}
{"art":"kasten","id":"bu","kasten":"rahmen","x":0.40,"y":0.5,"b":0.316,"h":1.0}
{"art":"wort","id":"tl","index":10422,"text":"Müller"}
{"art":"gewaehlt","id":"bw","objekt":"bib-0042"}
```

`id` ist immer die des Elements. Im SDK kommen sie als `Ereignis::Anderes`, damit die Schnittstelle von 4.0 nicht
bricht; `medien::Medienereignis::aus(&ereignis)` liest sie typisiert und gibt `None` bei allem anderen. Ein Ereignis
ändert nichts von selbst: das Modul entscheidet, welchen eigenen Befehl es daraus macht, und liefert danach die neue
Ansicht. Der Host meldet Zeiten auf ganze ms gerundet und Lagen auf 0 bis 1 beschnitten.

Bedienung im Host (Maus und Tastatur): Abschnitte ziehen (Mitte verschiebt, Ränder ändern Anfang oder Ende),
Doppelklick teilt an der Stelle; mit Fokus verschieben Pfeiltasten um 100 ms (mit Umschalt 1 s) und `T` teilt am
Abspielkopf. Kästen ziehen, unten rechts skalieren; mit Fokus verschieben Pfeiltasten um 1 % (mit Umschalt 10 %),
`+`/`-` skalieren.

Wie bei Fassung 2 trägt die Ansicht die Fassung selbst: `Ansicht::wert()` schreibt 3, sobald irgendwo eine dieser
Arten steht.

## Regeln

- IDs sind eindeutig über die ganze Ansicht (Felder nur im eigenen Formular).
- Kein unbekanntes Feld, keine unbekannte Art, keine unbekannten Werte für `ton`, `stil`, `typ`: der Host weist
  die ganze Ansicht ab und zeigt die Stelle.
- Grenzen aus `vertrag.json` unter `grenzen.ansicht`: Tiefe (`tiefeMax`), Zahl der Elemente (`elementeMax`),
  Textlänge (`textMax`), ID- und Handle-Länge (`idMax`), Listenlänge (`listeMax`), Knoten (`knotenMax`) und Kanten (`kantenMax`) je Graph; dazu die Größe der ganzen Ansicht
  (`ansichtMaxBytes`).
- Ein Knopf mit Stil `gefahr` meldet sein Ereignis erst, nachdem der Mensch die `nachfrage` bejaht hat. Das Modul
  muss nicht selbst nachfragen.

[`jhmod-modul/tests/beispiel-ansicht.json`](../jhmod-modul/tests/beispiel-ansicht.json) benutzt jede Art und jeden
Feldtyp. Ein Host kann damit prüfen, dass er den Wortschatz dieses SDK annimmt.
