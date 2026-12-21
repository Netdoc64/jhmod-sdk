# Ansicht v1 bis v13

Ein Modul zeigt nichts selbst. Nach jedem Ereignis liefert es seine Ansicht als JSON mit festem Wortschatz; der
Host prüft sie und baut sie aus Text zusammen. Freies HTML, Skripte und Stile gibt es nicht; Bilder und Videos nur in
Fassung 3 und nur über Handles des Hosts. Wer mehr braucht, bringt ab Fassung 12 eine eigene, abgeschottete
Web-Oberfläche mit (siehe [OBERFLAECHE.md](OBERFLAECHE.md)). Die Bauer im
Modul [`jhmod_modul::ansicht`](../jhmod-modul/src/ansicht.rs) erzeugen genau diesen Wortschatz.

```json
{"ansicht":1,"titel":"...","leiste":[Element],"inhalt":[Element],"dialog":null|{"titel","inhalt":[Element],"knoepfe":[Knopf]}}
```

## Fassungen und ältere Hosts

Ein Host zeichnet alle Fassungen bis zu seiner höchsten. Nennt eine Ansicht eine höhere, **weist er die ganze Ansicht
ab** und zeigt statt des Moduls eine Fehlermeldung; er lässt nicht nur das unbekannte Element weg. Nicht jeder Host im
Umlauf ist neu: verlass dich ohne weitere Auskunft nur auf Fassung 1 bis 3.

| Du benutzt | Fassung | Was ein älterer Host tut | Was du tust |
|---|---|---|---|
| nur Grundarten | 1 | zeichnet sie | nichts, das ist der sichere Fall und der Stand der Vorlage |
| `graph`, Medien | 2, 3 | zeichnet sie | nichts |
| `rahmen`, `bild` | 4, 5 | kann abweisen | sag dem Menschen, dass das Modul einen neueren Host braucht |
| `werkbank` | 6, 7 | weist ab | erst nach dem Ereignis `schirm` mit `ansicht` ≥ 6 (bzw. 7) zeigen, vorher Fassung 1 oder 2 |
| `figur` | 8 | weist ab | erst nach dem Ereignis `schirm` mit `ansicht` ≥ 8 zeigen, vorher ohne Figur |
| `figur` mit `werte` | 9 | weist ab | erst nach `schirm` mit `ansicht` ≥ 9 nennen, vorher die Figur ohne `werte` |
| `video`/`buehne` mit `bild` | 10 | weist ab | erst nach `schirm` mit `ansicht` ≥ 10 nennen, vorher ohne `bild` |
| Baukasten (Rahmen, Layout, Tabelle, Liste, Zustände, Knopf-Felder) | 11 | weist ab | erst nach `schirm` mit `ansicht` ≥ 11 (`baukasten::host_kann`), vorher die einfache Ansicht |
| Wurzelfeld `widget` | 13 | fragt nie danach | nur als Antwort auf das Ereignis `widget`, siehe unten |

Das Ereignis `schirm` nennt die höchste Fassung des Hosts. Es kommt nach `start` und nur von Hosts, die mindestens
Fassung 6 zeichnen. Kommt es nicht, bleib bei der einfachen Ansicht: das Modul muss auch so nutzbar sein.

## Elemente

| `art` | Felder | Bauer | Hinweis |
|---|---|---|---|
| `text` | `text`, `ton` | `text()` | |
| `marke` | `text`, `ton`, optional `symbol` | `marke()`, `baukasten::abzeichen()` | kurzes Etikett; `symbol` **ab Fassung 11** |
| `hinweis` | `text`, `ton`, optional `knopf` | `hinweis()` | bei `ton: fehler` als Alarm vorgelesen |
| `knopf` | `id`, `text`, `stil` (`haupt`, `normal`, `gefahr`), `aus`, optional `hilfe`, `nachfrage`; ab Fassung 11 `symbol`, `nur_symbol`, `kuerzel`, `laedt`, `grund`, `gewaehlt`, `menue` | `knopf()`, `baukasten::AlsAktion` | `gefahr` verlangt `nachfrage` |
| `gruppe` | `id`, `titel`, `zu`, optional `info`, `knoepfe`, `kinder` | `gruppe()` | Klick auf den Titel meldet `knopf` mit der Gruppen-`id` |
| `kachel` | `id`, `titel`, optional `untertitel`, `marken`, `fakten` (`name`, `wert`), `knoepfe` | `Kachel` | `marken` nur Elemente `marke` |
| `suche` | `id`, `wert`, `platzhalter` | `suche()` | meldet `eingabe` nach 250 ms Ruhe |
| `auswahl` | `id`, `name`, `wert`, `optionen` (`wert`, `text`) | `auswahl()` | meldet `eingabe` |
| `schalter` | `id`, `text`, `wert` | `schalter()` | meldet `eingabe`. **Nie** für Rechte: Rechte stellt nur der Host ein |
| `formular` | `id`, `felder`, `knoepfe` | `formular()` | meldet `formular` mit allen Werten |
| `graph` | `id`, `knoten`, `kanten` | `graph()` | **ab Fassung 2**, siehe unten; Klick auf einen Knoten meldet `knopf` mit `<graph-id>:<knoten-id>` |
| `video`, `zeitleiste`, `buehne`, `textliste`, `bildwahl` | siehe Fassung 3 | `medien::*` | **ab Fassung 3**; `bild` an `video` und `buehne` **ab Fassung 10**, siehe unten |
| `rahmen` | `id`, `seite`, optional `titel` | `rahmen::rahmen()` | **ab Fassung 4**, siehe unten; kein Ereignis an das Modul |
| `bild` | `id`, `quelle`, optional `alt`, optional `klickbar` | `bild::bild()`, `bild::bild_klickbar()` | **ab Fassung 5**, siehe unten; `bildklick` nur mit `klickbar` |
| `werkbank` | siehe Fassung 6 | `werkbank::Werkbank` | **ab Fassung 6**; meldet `werkbank` |
| `figur` | `id`, `stimmung`, `alt`, optional `figur`, optional `werte`, optional `geste` | `figur::figur()` | **ab Fassung 8**, `werte` **ab Fassung 9**, siehe unten; der Host meldet `figurstand` |
| `spalten`, `raster`, `teiler`, `karte`, `trenner`, `tabelle`, `liste`, `leer`, `fortschritt`, `schritte`, `avatar`, `knopfgruppe` | siehe Fassung 11 | `baukasten::*` | **ab Fassung 11** |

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

## Fassung 4: Rahmen

`"ansicht": 4` erlaubt die Art `rahmen`: eine Seite des Hosts, in einer Box mit Brücke gezeigt. In Fassung 1 bis 3 ist
sie unbekannt. Sonst gilt alles wie in Fassung 3.

```json
{"art":"rahmen","id":"sb","seite":"meine-seite","titel":"Seite aus der Box"}
```

- `seite` ist ein **Handle** des Hosts (gleiches Muster wie bei Medien), nie eine Adresse. Der Host löst ihn auf; kennt er
  ihn nicht, zeigt er einen Platzhalter.
- Die Box hat keinen eigenen Ursprung und keinen Referrer. Was die Seite über die Brücke darf (Funktionen, Mikrofon),
  entscheidet allein der Host; das Modul kann es weder erweitern noch abfragen.
- Nachrichten der Seite gehen an den Host, nicht an das Modul: es gibt kein Ereignis zu dieser Art.
- Ein Host zeigt nie zwei Fassungen desselben Rahmens: ein neu aufgebauter Rahmen lädt seine Seite neu; der Host
  setzt den Takt aus, solange ein Rahmen steht.
- Ein Kasten der Bühne mit `art` `rahmen` ist kein Rahmen im Sinn dieser Art.

`Ansicht::wert()` schreibt 4, sobald irgendwo ein Rahmen steht.

## Fassung 5: Bild

`"ansicht": 5` erlaubt die Art `bild`: ein eingebettetes Bild, etwa das Kachelbild eines Profils. In Fassung 1 bis 4
ist sie unbekannt. Sonst gilt alles wie in Fassung 4.

```json
{"art":"bild","id":"kb","quelle":"data:image/jpeg;base64,/9j/4AAQSkZJRg==","alt":"Kachelbild"}
```

- `quelle` ist eine `data:`-Adresse mit `image/jpeg`, `image/png` oder `image/webp` in Base64 (`bildQuelleMuster` im
  Vertrag), nie eine Web-Adresse: der Host lädt nichts nach, SVG gibt es nicht. Sie darf höchstens
  `grenzen.ansicht.bildMax` Zeichen lang sein (100000; die ganze Ansicht bleibt unter `ansichtMaxBytes`).
- `alt` beschreibt das Bild für Vorleser. Ohne `klickbar` meldet das Bild kein Ereignis; eine Aktion gehört
  an einen Knopf der Kachel.
- `klickbar: true` (Ja/Nein, sonst abgewiesen) macht das Bild anklickbar, etwa für eine Großansicht. Ein Klick meldet
  `{"art":"bildklick","id":"kb","x":0.25,"y":0.5}`: `x` und `y` sind Anteile des Bildes von 0 bis 1, links oben ist
  0/0 (Vertrag: `bildEreignisse`). Das Modul liest es mit `bild::Bildklick::aus()`; es kommt als `Ereignis::Anderes`.
  Tastatur gibt es für das Bild selbst nicht; Tasten gehören an Knöpfe der Ansicht.
- Der Host setzt `<img>` ohne Referrer und stilisiert es über den Design-Kern (`max-width` 100 %, Eckenradius); das
  Modul setzt keinen Stil.
- `bild::quelle_gueltig()` prüft eine Quelle vorab; `bild::jpeg_quelle()` setzt `data:image/jpeg;base64,` davor.
- `vorschau` von Kästen und Objekten (Fassung 3) bleibt ein Handle und ist kein Bild dieser Art.

`Ansicht::wert()` schreibt 5, sobald irgendwo ein Bild steht.

## Fassung 6: Werkbank

Ein Editor, in dem der Mensch einen Graph mit der Maus baut. `"ansicht": 6` erlaubt zusätzlich die Art `werkbank`.
Bauer: [`jhmod_modul::werkbank`](../jhmod-modul/src/werkbank.rs).

| Teil | Felder | Bedeutung |
|---|---|---|
| `werkbank` | `id`, `knoten`, `kanten`, `gewaehlt`, `palette`, `seitentitel`, `seite` | `seite` sind beliebige Elemente; leer = kein Seitenteil |
| Knoten | `id`, `titel`, `untertitel`, `symbol`, `farbe`, `x`, `y`, `eingaenge`, `ausgaenge`, `ton`, `stand` | `ton` und `stand` zeigen den letzten Lauf |
| Kante | `von`, `aus`, `nach`, `ein`, `text` | `text` zum Beispiel die Menge |
| Sorte (`palette`) | `id`, `titel`, `gruppe`, `symbol`, `farbe`, `hilfe` | gleiche Gruppen hintereinander |

`symbol` und `farbe` sind Namen aus `werkbankSymbole` und `werkbankFarben` in `vertrag.json`. Formen und Farbtöne
gehören dem Host.

**Ereignisse.** Der Host ändert den Graph nie selbst. Er meldet `werkbank` mit `id` und `tat`, das Modul gibt die neue
Ansicht zurück. Lesen mit `werkbank::tat(&e)`:

| `tat` | Felder | Auslöser |
|---|---|---|
| `waehlen` | `knoten` (leer: keiner) | Klick |
| `verschieben` | `knoten`, `x`, `y` | Ziehen, Pfeiltasten |
| `neu` | `typ`, `x`, `y`, dazu `von`, `aus` und `nach`, `ein` | Sorte anklicken oder auf die Fläche ziehen; mit `von` hängt der Knoten an diesem Ausgang, mit `nach` kommt er in die Kante |
| `loeschen`, `kopieren` | `knoten` | Entf, Strg+D. Es gibt keine Nachfrage, darum gehört `zurueck` dazu |
| `verbinden`, `trennen` | `von`, `aus`, `nach`, `ein` | Ziehen vom Ausgang; × an der Kante |
| `zurueck`, `vor` | | Strg+Z, Strg+Y |

- Formulare in `seite` haben kein Speichern: jede fertige Eingabe kommt sofort als `formular` mit leerem `knopf`.
- Der Host merkt sich Lage und Vergrößerung je `id`. Gib jedem Graph seine eigene.
- Ein Host, der Fassung 6 nicht kennt, weist die ganze Ansicht ab. Zeig darum zuerst Fassung 2 (`graph`) und wechsle,
  wenn das Ereignis `schirm` (`ansicht`: höchste Fassung des Hosts, kommt nach `start`) mindestens 6 nennt. Das Handy
  sendet kein `schirm` und zeichnet keine Werkbank.

## Fassung 7: Nummern, Entwürfe, Beschreiben

Nur neue Felder der `werkbank`, keine neue Art. Wer keines benutzt, bleibt bei Fassung 6.

| Teil | Feld | Bedeutung |
|---|---|---|
| Knoten | `nummer` | Nummer des Schritts, zum Beispiel `2`, `Z1.1` oder `lose`. Nur Anzeige: angesprochen wird immer die `id` |
| Knoten | `kennungen` | je Ausgang ein Text (leer: keiner), so viele wie `ausgaenge`. Steht am freien Ausgang |
| Kante | `kennung` | Text am Anfang der Kante, zum Beispiel `Z1` |
| Knoten, Kante | `entwurf` | `true`: gilt noch nicht, der Host zeichnet gestrichelt |
| `werkbank` | `beschreiben` | Beschriftung eines Textfelds über der Knotenliste. Fehlt es, gibt es kein Feld |

Das Textfeld meldet die Tat `beschreiben` mit `text`, `x`, `y` und wie bei `neu` mit `von`, `aus`, `nach`, `ein`. Der Host
schickt den Text nur an das Modul. Nimm diese Felder erst, wenn `schirm` mindestens 7 nennt
(`werkbank::FASSUNG_BESCHREIBEN`).

## Fassung 8: Figur

`"ansicht": 8` erlaubt die Art `figur`: eine gezeichnete Figur, die spricht. In Fassung 1 bis 7 ist sie unbekannt.
Sonst gilt alles wie in Fassung 7.

```json
{"art":"figur","id":"fig","stimmung":"freudig","alt":"Gezeichnete Figur, die spricht"}
```

- **Das Modul sagt, welche Figur wo steht. Der Host zeichnet und bewegt sie.** Mundbild und Mimik laufen im Takt der
  Stimme direkt vom Host in seinen Zeichner, nie durch das Modul und nie durch die Ansicht. Ton spielt der Host. Ein
  Modul bekommt weder Ton noch Bild der Figur und kann sie nicht fernsteuern.
- `figur` ist ein Handle des Hosts auf eine Figurdatei (`handleMuster`, wie `medien` bei `video`), nie ein Pfad und nie
  eine Adresse. Ohne das Feld zeigt der Host seine mitgelieferte Figur.
- `stimmung` ist die Stimmung, in der die Figur ruht; `geste` eine Bewegung, die sie einmal ausführt, wenn sich der
  Wert ändert. Beides sind Namen aus der Liste des Hosts und müssen zu `figurNameMuster` passen
  (`^[a-z][a-z0-9_]{0,31}$`), sonst weist der Host die Ansicht ab. Einen Namen, den der Host nicht kennt, behandelt er
  als `neutral` bzw. lässt die Geste weg. Die Bauer `.stimmung()` und `.geste()` setzen Ungültiges selbst auf `neutral`
  bzw. lassen es weg.
- `alt` beschreibt die Figur für Vorleser und steht, wenn der Host sie nicht zeichnen kann.
- Höchstens eine `figur` je Ansicht. Der Host zeichnet eine Figur je Fenster.
- Der Host meldet `{"art":"figurstand","id":"fig","zustand":"bereit"}` (Vertrag: `figurEreignisse`, `figurZustaende`),
  bei `ersatz` und `fehler` mit einem kurzen `grund`. Das Modul liest es mit `figur::Figurstand::aus()`; es kommt als
  `Ereignis::Anderes`.

| `zustand` | Bedeutung |
|---|---|
| `laedt` | die Figur wird geladen |
| `bereit` | die Figur steht und kann sprechen |
| `ersatz` | der Rechner kann sie nicht zeichnen; der Host zeigt ein Ersatzbild, Stimme und Antwort laufen weiter |
| `aus` | der Mensch hat die Figur ausgeschaltet; der Host zeichnet nichts und startet nichts |
| `fehler` | die Figurdatei ist nicht ladbar |

Ob die Figur an ist, entscheidet der Mensch am Host. Ein Modul schaltet sie weder ein noch aus, und das Element gibt
kein Recht: sprechen lässt die Figur nur der Host selbst oder ein Werkzeug, das ein Mensch freigegeben hat.

`Ansicht::wert()` schreibt 8, sobald irgendwo eine Figur steht.

## Fassung 9: angepasste Figur

`"ansicht": 9` erlaubt an der `figur` das Feld `werte`: eine **angepasste Figur**, also Werte auf der mitgelieferten
Figur des Hosts (Gesichtsform, Haare, Kleidung, Farben, Körperbau). In Fassung 8 ist das Feld unbekannt, und der Host
weist die Ansicht ab. Sonst gilt alles wie in Fassung 8.

```json
{"art":"figur","id":"fig","stimmung":"neutral","alt":"Meine Figur",
 "werte":{"format":"jhmod-figur-werte","fassung":1,"id":"meine","titel":"Meine Figur","basiert_auf":"funke",
          "regler":{"gesicht_breite":0.5},"haare":"kurz","farben":{"haare":"#a8482c"},
          "angaben":{"herkunft":"Im Modul angepasst.","lizenz":"Nicht festgelegt","alterseinstufung":"alle"}}}
```

- `werte` ist ein JSON-Objekt, als Text höchstens `figurWerteMaxBytes` Bytes. Es ist **Daten**: der
  Host führt nichts daraus aus und lädt nichts nach.
- Die Form der Werte legt das Figurformat fest, nicht dieser Vertrag: Format `jhmod-figur-werte`, beschrieben und mit
  Prüfer im offenen Repo des Moduls `jhmod-figur` (`format/FIGUR.md`). Der Host prüft die Werte
  mit seinem eigenen Prüfer. Nimmt er sie nicht an, zeichnet er die Figur nicht und meldet `figurstand` mit
  `fehler` und dem Grund; die übrige Ansicht bleibt.
- `werte` und `figur` (Handle auf eine Figurdatei) schließen sich aus; stehen beide da, weist der Host die Ansicht ab.
- Ändern sich die Werte, baut der Host die Figur neu auf. Schick sie darum nicht bei jedem Ereignis anders.

`Ansicht::wert()` schreibt 9, sobald eine Figur `werte` trägt (`figur::FASSUNG_WERTE`). Der Bauer `.werte()` lässt weg,
was kein Objekt ist oder die Grenze überschreitet.

## Fassung 10: Aussehen des Bilds

`"ansicht": 10` erlaubt an `video` und `buehne` das Feld `bild`: wie der Host das Bild **sofort** zeigt, etwa die Farbe
und die Effekte eines Videoschnitts, ohne dass ein Werkzeug erst rechnet. In Fassung 9 ist das Feld unbekannt, und der
Host weist die Ansicht ab. Sonst gilt alles wie in Fassung 9. Bauer: `medien::bild()`, dann `Video::bild()` oder
`Buehne::bild()`.

```json
{"art":"video","id":"vid","medien":"proxy.mp4","position_ms":12000,"von_ms":0,"bis_ms":39500,
 "bild":{"helligkeit":0.05,"kontrast":1.2,"saettigung":1.3,"farbtemperatur":5600,"unschaerfe":0.004,
         "graustufen":0.25,"vignette":0.4,"spiegeln":true,
         "ausschnitt":[{"t_ms":0,"x":0.42,"y":0.5,"b":0.316,"h":1},{"t_ms":30000,"x":0.6,"y":0.5,"b":0.2,"h":0.632}]}}
```

| Feld | Bereich | Neutral | Bedeutung |
|---|---|---|---|
| `helligkeit` | −1 bis 1 | 0 | wird zum Bild addiert |
| `kontrast` | 0 bis 3 | 1 | Faktor um das mittlere Grau, nur auf die Helligkeit |
| `saettigung` | 0 bis 3 | 1 | Faktor der Farbanteile; 0 ist grau |
| `farbtemperatur` | 1000 bis 40000 | 6500 | Kelvin, weniger ist wärmer; die Helligkeit bleibt |
| `unschaerfe` | 0 bis 0,1 | 0 | Stärke (Sigma) als Anteil der gezeigten Bildbreite |
| `graustufen`, `negativ`, `vignette` | 0 bis 1 | 0 | Anteil |
| `spiegeln` | Ja/Nein | nein | waagrecht, **nur am Video** |
| `ausschnitt` | 1 bis `listeMax` Schlüssel | ganzes Bild | **nur am Video**: `t_ms` (Zeit des Mediums, streng steigend), Mittelpunkt `x`/`y`, Größe `b`/`h` (Anteile des Mediums, größer 0); dazwischen linear, davor der erste, danach der letzte |

- Nur diese Zahlen, nie eine Stilangabe als Text. Ein Wert außerhalb des Bereichs, ein unbekanntes Feld oder `spiegeln`
  und `ausschnitt` an der Bühne weisen die Ansicht ab (`medienBild`, `medienBildBereiche`, `medienBildNurVideo`,
  `ausschnitt` im Vertrag). Der Bauer beschneidet auf den Bereich und lässt an der Bühne weg, was dort nicht gilt.
- Reihenfolge im Host: Ausschnitt, Farbe (Helligkeit, Kontrast, Sättigung, dann Farbtemperatur), Unschärfe,
  Graustufen, Negativ, Spiegeln, zuletzt die Vignette.
- Es ist eine **Vorschau**: der Host nähert an, was er schnell zeichnen kann. Wer das genaue Ergebnis braucht, rechnet
  es mit einem eigenen Werkzeug und zeigt es als zweites `video`.
- Die Kästen einer Bühne gelten weiter im ganzen, ungespiegelten Medium.
- Ein leeres Bild ändert nichts: der Bauer lässt das Feld dann weg, und die Ansicht bleibt Fassung 3.

`Ansicht::wert()` schreibt 10, sobald ein `video` oder eine `buehne` `bild` trägt (`medien::FASSUNG_BILD`).

## Fassung 11: Baukasten

`"ansicht": 11` macht aus einem Modul eine Oberfläche wie eine Web-Anwendung: Rahmen mit Kopf, Navigation,
Werkzeugleiste und Meldungen; Layout; Tabellen und Listen mit Sortieren, Auswahl und Aktionen; Zustände; Knöpfe mit
Zeichen, Kürzel, Grund und Menü. Das Modul nennt nur, **was wo steht**. Aussehen (Farben, Rundung, Abstände, Dichte,
Schrift, hell und dunkel) kommt aus dem Design des Hosts (Fläche `modul-ansicht`), schmale Schirme, Tastatur, Fokus und
Vorleser macht der Host. In Fassung 10 ist alles hier Unbekannte ein Grund, die ganze Ansicht abzuweisen. Bauer:
[`jhmod_modul::baukasten`](../jhmod-modul/src/baukasten.rs), die ganze Oberfläche mit `baukasten::Oberflaeche`, die das
Modul aus `Modul::oberflaeche()` liefert (`Some` gilt statt `Modul::ansicht()`).

```json
{"ansicht":11,"titel":"Schnitt",
 "kopf":{"titel":"Talk","untertitel":"3 Clips","pfad":[{"id":"nav:start","text":"Projekte"},{"text":"Talk"}],
         "aktionen":[{"art":"knopf","id":"export","text":"Export","stil":"haupt","symbol":"export","kuerzel":"Strg+E"}]},
 "navigation":{"art":"reiter","gewaehlt":"r:clips","punkte":[{"id":"r:projekt","text":"Projekt"},{"id":"r:clips","text":"Clips","zahl":"3"}]},
 "werkzeuge":[{"art":"knopfgruppe","verbunden":true,"knoepfe":[...]}],
 "inhalt":[{"art":"tabelle","id":"clips","spalten":[...],"zeilen":[...],"auswahl":"viele","gewaehlt":[],"massen":[...]}],
 "meldungen":[{"id":"m7","text":"Gespeichert.","ton":"ok"}],
 "dialog":null}
```

**Rahmen** (Felder der Wurzel, alle wahlfrei):

| Feld | Inhalt | Verhalten im Host |
|---|---|---|
| `kopf` | `titel`, `untertitel`, `pfad` (`id`, `text`), `aktionen` (Knöpfe), `abzeichen` (Marken) | Pfad als Brotkrumen; ein Glied mit `id` meldet `knopf`, das letzte ist die aktuelle Seite |
| `navigation` | `art` (`reiter`, `seitenleiste`), `gewaehlt`, `punkte` (`id`, `text`, `symbol`, `zahl`, `aus`, `grund`, `hilfe`) | Klick auf einen anderen Punkt meldet `knopf` mit seiner `id`; Pfeiltasten wandern, `gewaehlt` muss ein Punkt sein |
| `werkzeuge` | Elemente | Werkzeugleiste über dem Inhalt |
| `meldungen` | `id`, `text`, `ton`, `knopf`, `bleibt` | jede `id` erscheint einmal und verschwindet nach der Zeit aus dem Design; `fehler`, mit Knopf oder `bleibt` bleibt sie, bis der Mensch schließt. Neue Meldung = neue `id` |
| `dialog` | dazu `ton` (`normal`, `gefahr`), `schliessen` (id), `breite` (`schmal`, `normal`, `breit`) | Esc, × und Klick daneben melden `knopf` mit `schliessen`; Fokus bleibt im Dialog und geht danach zurück |

**Elemente der Fassung 11:**

| `art` | Felder | Hinweis |
|---|---|---|
| `spalten` | `kinder`, `gewichte` (je 1 bis 12), `ausrichtung` (`oben`, `mitte`, `unten`) | nebeneinander, schmal untereinander |
| `raster` | `kinder`, `breite` (`schmal`, `mittel`, `breit`) | so viele Spalten, wie passen |
| `teiler` | `id`, `richtung` (`waagrecht`, `senkrecht`), `anteil` (0,1 bis 0,9), `kinder` (genau zwei) | der Mensch zieht die Grenze (Maus, Pfeiltasten); der Host behält sie, bis `anteil` sich ändert |
| `karte` | optional `id`, `titel`, `untertitel`, `symbol`, `abzeichen`, `aktionen`, `kinder`, `ton` | Kasten mit Kopf |
| `trenner` | optional `text` | Linie |
| `tabelle` | `id`, `spalten` (`id`, `titel`, `sortierbar`, `ausrichtung`, `breite`, `hilfe`), `zeilen` (`id`, `zellen`, `aktionen`, `ton`, `aus`), `sortierung` (`spalte`, `richtung` `auf`/`ab`), `auswahl` (`keine`, `eine`, `viele`), `gewaehlt`, `massen`, `leer`, `oeffnen`, `dicht` | Zelle: `text`, `ton`, `wert` (Zahl oder Text zum Sortieren), `symbol`, `marke`. So viele Zellen wie Spalten. Mehr Aktionen, als das Design je Zeile zeigt, gehen in „Mehr“ |
| `liste` | `id`, `posten` (`id`, `titel`, `untertitel`, `symbol`, `avatar`, `abzeichen`, `aktionen`, `ton`, `aus`), `auswahl`, `gewaehlt`, `ordnen`, `oeffnen`, `leer` | mit `ordnen` umsortieren per Ziehen oder Alt+Pfeil |
| `leer` | `titel`, optional `symbol`, `text`, `knopf` | was hier stünde, warum nichts da ist, der nächste Schritt |
| `fortschritt` | optional `id`, `wert` (0 bis 1, ohne: unbestimmt), `text`, `ton` | Balken |
| `schritte` | optional `id`, `schritte` (`text`, `stand` `offen`/`aktiv`/`fertig`/`fehler`, `hilfe`) | Ablauf in Schritten |
| `avatar` | `name`, optional `bild` (wie `bild.quelle`), `ton`, `groesse` (`klein`, `normal`, `gross`) | ohne Bild die Anfangsbuchstaben |
| `knopfgruppe` | `knoepfe`, `verbunden` | zusammengehörige Knöpfe, verbunden als Segmente |

**Knopf ab Fassung 11:** `symbol` (Zeichen), `nur_symbol` (nur mit `symbol`; der Text wird Tipp und Name für Vorleser),
`kuerzel` (Muster `kuerzelMuster`, etwa `Strg+S`, `Umschalt+N`, `Entf`, `F2`; jedes höchstens einmal je Ansicht; in
Eingabefeldern nur mit Strg oder Alt), `laedt` (Kreisel, gesperrt), `grund` (warum `aus`; erscheint bei Maus, Fokus und
Antippen, ein Klick zeigt ihn statt nichts zu tun), `gewaehlt` (Umschalter), `menue` (Knöpfe, ohne Menü darin; der
Knopf klappt es auf und meldet selbst nichts). Jeder Knopf mit `hilfe` oder `grund` hat einen Tipp; der Host zeigt ihn
nach der Verzögerung aus dem Design, beim Fokus und bei langem Antippen. Die Zeichen stehen im Vertrag unter `symbole`.

**Ereignisse** (`baukastenEreignisse`, in der Crate `baukasten::Baukastenereignis::aus(&e)`):

| Ereignis | Felder | Wann |
|---|---|---|
| `sortiert` | `id`, `spalte`, `richtung` | Klick auf einen sortierbaren Spaltenkopf; der Host sortiert sofort selbst |
| `auswahl` | `id`, `zeilen` | Auswahl einer Tabelle oder Liste geändert: alle gewählten |
| `zeile` | `id`, `zeile` | Doppelklick oder Eingabe auf eine Zeile, nur mit `oeffnen` |
| `geordnet` | `id`, `reihenfolge` | neue Reihenfolge einer Liste mit `ordnen` |

- ids von Spalten, Zeilen und Posten gelten nur in ihrem Element; ids von Aktionen, Punkten, Pfadgliedern und Meldungen
  in der ganzen Ansicht (etwa `loeschen:<zeile>`).
- Sortierung und Auswahl merkt sich das Modul und gibt sie in der nächsten Ansicht zurück. Was der Host schon
  sortiert hat, bleibt bis dahin stehen.
- Für Meldungen nimmst du `meldungen` statt gestapelter `hinweis`, für Gefährliches einen Dialog mit `ton: gefahr` oder
  `stil: gefahr` mit `nachfrage`, für leere Tabellen und Listen `leer` mit dem nächsten Schritt.
- `Ansicht::wert()` und `Oberflaeche::wert()` schreiben 11, sobald etwas davon vorkommt (`baukasten::fassung`).

## Fassung 12: eigene Oberfläche

`"ansicht": 12` erlaubt die Art `oberflaeche`: die eigene Web-Oberfläche des Moduls aus seinem Ordner `ui/`
(HTML, CSS, JavaScript). Der Host zeigt sie auf einem eigenen Ursprung, ohne Netz und ohne Zugriff auf irgendetwas
außerhalb; sie spricht nur über die Brücke mit dem Host. Wie man sie baut und was sie darf: [OBERFLAECHE.md](OBERFLAECHE.md).

```json
{"art":"oberflaeche","id":"ui","titel":"Zähler","daten":{"eintraege":[{"nr":1,"name":"Erster","stand":2}]},
 "ersatz":[{"art":"gruppe","id":"liste","titel":"Einträge","zu":false,"knoepfe":[],"inhalt":[]}]}
```

| Feld | Pflicht | Bedeutung |
|---|---|---|
| `id` | ja | Kennung wie bei jedem Element |
| `titel` | nein | Name der Oberfläche für Vorleser; leer heißt: der Titel aus `jhmod.json` (`oberflaeche.titel`) |
| `daten` | nein | ein beliebiger JSON-Wert; der Host reicht ihn unverändert an die Oberfläche (`bereit`, `daten`). Ändert sich zwischen zwei Ansichten nur `daten`, lädt die Oberfläche nicht neu |
| `ersatz` | nein | gewöhnliche Elemente (keine zweite `oberflaeche`). Der Host zeigt sie, wo die Oberfläche nicht laufen kann: am Handy, in einem Host ohne Oberflächen, nach einer Sperre |

- Höchstens eine `oberflaeche` je Ansicht. Die ganze Ansicht samt `daten` bleibt unter `ansichtMaxBytes`.
- Knöpfe mit Stil `gefahr`, die im `ersatz` oder sonst in der Ansicht stehen, fragt der Host auch dann nach, wenn die
  Oberfläche sie schickt. Gefährliches gehört also als Knopf in die Ansicht, nicht nur in die Oberfläche.
- Erst nennen, wenn `schirm` mindestens 12 meldet (`oberflaeche::FASSUNG`); vorher dieselbe Ansicht ohne die Oberfläche.
- Bauer: `oberflaeche::oberflaeche(id, titel, daten, ersatz)`. Meldungen der Oberfläche: `oberflaeche::Meldung::aus(&e)`.

## Fassung 13: Widget

Ein Widget ist eine kleine Ansicht des Moduls auf dem Desktop des Hosts, in fester Größe. Das Modul erklärt es im Manifest:

```json
"widget": { "groessen": ["1x1", "2x1"], "vorgabe": "2x1" }
```

Der Host startet dafür eine **eigene Sitzung** neben der großen Ansicht, nur solange der Desktop offen ist, und sendet das
Ereignis `widget` mit der Größe (`{"art":"widget","groesse":"2x1"}`): beim Zeigen und danach alle `taktSekunden`
(`jhmod-modul/widget.json`). Ein `takt` kommt in dieser Sitzung nicht. Das Modul antwortet mit einer Ansicht mit
Wurzelfeld `widget`:

```json
{"ansicht":13,"widget":{"groesse":"2x1"},"titel":"Zum Freigeben","inhalt":[{"art":"text","text":"2 Clips warten","ton":"normal"}]}
```

- Größen und ihre Grenzen stehen nur in `jhmod-modul/widget.json`: `1x1`, `2x1`, `2x2` (Spalten x Zeilen), je Größe
  `elementeMax`; dazu `arten` (heute `text`, `marke`, `hinweis`, `knopf`, `kachel`, `bild`), `tiefeMax` und
  `textMax`. Kein `leiste`, kein `dialog`. `werkzeuge/widget.mjs` prüft Manifest-Feld und Antwort.
- Gleicher Wortschatz wie die Ansicht, gleich geprüft, gleich gebaut (nur Text, `createElement`). Knöpfe melden dieselben
  Ereignisse wie in der großen Ansicht (`knopf` mit der `id`); danach fragt der Host gleich wieder nach dem Widget.
  Ein Klick auf das Widget selbst öffnet beim Host die große Ansicht.
- Bei `widget` nur lesen und zeigen, was schon da ist: das Ereignis kommt oft. Wer dabei rechnen müsste, zeigt den letzten
  Stand und einen Knopf.
- Die Widget-Sitzung ist eine **zweite Instanz** des Moduls mit demselben Speicher (`jhmod.speicher`). Sie liest den
  Stand bei jeder Anfrage neu und schreibt nichts, was die große Sitzung auch schreibt: sonst überschreibt ein alter Stand
  einen neuen. Sie startet keine Läufe und sendet nichts; das tun große Sitzung und Zeitplan. Auf Knöpfe und
  andere Ereignisse antwortet sie darum am besten gar nicht.
- Rust: `impl Modul` mit `fn widget(&self, groesse: widget::Groesse) -> Option<widget::Widget>`; der Bauer
  `widget::Widget::neu(groesse, titel).mit(element)`. Ohne die Methode (Vorgabe `None`) bekommt der Host die große
  Ansicht und zeigt statt des Widgets einen Satz.
- Ein älterer Host kennt das Manifest-Feld nicht und weist das Paket ab (siehe Bauplan); einer, der das Feld kennt, aber
  Fassung 13 nicht zeichnet, sendet `widget` nie. Das Modul muss ohne Widget voll nutzbar sein.

## Handy (Fernbedienung)

Ein Modul erklärt im Manifest mit `fernbedienung: {"arten": [...], "auffrischen": true}`, dass es eine Handy-Ansicht hat. Ohne das Feld
bleibt das Modul für das Handy unsichtbar; auf dem PC ändert sich nichts.

- Das Handy zeichnet nativ nur diese Arten: `text`, `knopf`, `gruppe`, `kachel`, `formular`, `graph`, `bild`, `marke`,
  `hinweis`, `suche`, `auswahl`, `schalter`.
  `arten` nennt die Teilmenge, die das Modul auf dem Handy nutzt; sie ist eine Teilmenge dieses Wortschatzes.
  `text`, `marke` und `hinweis` zeigt es immer, damit keine Warnung still fehlt.
- Nur am PC gibt es `video`, `zeitleiste`, `buehne`, `textliste`, `bildwahl`, `rahmen`, `werkbank`, `figur`. Das Handy lässt sie
  weg und nennt sie in einem Satz am Ende. Kein freies HTML, keine WebView, keine Skript-Brücke.
- Den Baukasten (Fassung 11) setzt der Host für das Handy um: `tabelle` und `liste` werden Kacheln (erste Zelle Titel,
  die übrigen Fakten), `karte` eine Gruppe, `leer` ein Hinweis mit Knopf, `fortschritt`, `schritte` und `trenner` Text;
  `spalten`, `raster`, `teiler` und `knopfgruppe` lösen sich in ihre Kinder auf, `avatar` fällt weg. Navigation und
  Hauptaktionen kommen in die Leiste, Meldungen als Hinweise nach oben; ein Menü wird zu einzelnen Knöpfen, `grund` zur
  Hilfe. `arten` im Manifest nennt dafür die Arten, die am Handy ankommen (etwa `kachel`, `gruppe`).
- Statt einer `oberflaeche` zeigt das Handy ihren `ersatz` und dazu den Satz „Eigene Oberfläche: öffnet am PC.“
- Passt eine Ansicht nicht auf das Handy (etwa 12 KB), fällt hinten weg, was zu viel ist, mit einem Satz dazu. Das Wichtige
  gehört nach vorn.
- Kein Knopf trägt die Modul-ID als `id`: am Handy heißt das „Ansicht öffnen“ und kommt nicht als `knopf` an.
- `auffrischen: true` (wahlfrei): solange die Ansicht am Handy offen ist, bekommt das Modul alle paar Sekunden ein `takt` und
  soll dabei nur neu laden, was es zeigt. Dabei gehen nur Werkzeuge der Klasse `liest`. Wer bei `takt` arbeitet (Läufe
  auswerten, Zeitpläne), lässt das Feld weg. Ein älterer Host lehnt ein Manifest mit `auffrischen` oder den Arten `marke`,
  `hinweis`, `suche`, `auswahl`, `schalter` ab.
- Ereignisse wie am PC: `knopf` (mit der `id`; bei `graph` `<graph-id>:<knoten-id>`), `eingabe` (bei `suche`, `auswahl`,
  `schalter`) und `formular` mit allen
  Werten und dem gedrückten Knopf (`formular_knopf`). Das Handy schickt sie als Kanal-Art `modul_knopf`; der Host leitet sie an das Modul und liefert die
  neue Ansicht zurück.
- Ein Knopf mit Stil `gefahr` verlangt `nachfrage`, auch auf dem Handy; der Mensch bejaht sie dort, bevor das
  Ereignis geht.
- **Inhalte nur über einen sicheren Weg:** Gleich nach `start` (und wenn es sich ändert) schickt der Host am Handy das
  Ereignis `{"art":"ziel","geraet":"handy","endeZuEnde":false}` (Leser `ziel::ziel(&e)`). `endeZuEnde` sagt, ob niemand
  zwischen Host und Handy (Tunnel, Relais) mitlesen kann. Solange es nicht `true` ist, zeigt das Modul dort keine Inhalte
  von Unterhaltungen (Namen, Nachrichten, Fragen von Kunden) und nimmt keine an, sondern nur Stand, Zähler und was zu
  tun ist. Am PC kommt kein `ziel`; ein älterer Host schickt es nie.
- Das Feld gibt keine Rechte. Ob das Handy ein Modul bedienen darf, entscheidet allein ein Mensch am Host;
  Werkzeuge, die etwas weitergeben, laufen dort über die Bestätigung.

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
