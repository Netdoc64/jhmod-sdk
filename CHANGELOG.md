# Changelog

Alle Änderungen an `jhmod-modul` und am Vertrag (`vertrag.json`). Format nach
[Keep a Changelog](https://keepachangelog.com/de/1.1.0/), Versionen nach [VERSIONIERUNG.md](VERSIONIERUNG.md)
(Hauptversion = Modul-ABI).

## [Unveröffentlicht]

### Neu

- Datenströme: Ereignis `strom` mit `quelle`, `v` und `daten` für laufende Werte aus einer freigegebenen Quelle des
  Hosts (z. B. Hand-Punkte einer Kamera), auch ohne offene Ansicht, neuester Wert ersetzt einen unverarbeiteten.
  Modul `strom` mit `Strom::aus()` und `Strom::aus_json()`; der Wert bleibt `Ereignis::Anderes`, damit kein `match`
  bricht. `vertrag.json`: `stromEreignisse`. Ein Host, der `strom` nicht sendet, bleibt vertragstreu.
- `wasm-pruefen.mjs` schickt zusätzlich ein `strom`-Ereignis einer unbekannten Quelle; das Modul muss es ohne Falle
  überstehen.

- `vertrag.json`: `http.codes` um `jhmod.http_schluessel_unbekannt`, `jhmod.http_schluessel_fehlt`,
  `jhmod.http_schluessel_gebunden` und `jhmod.http_schluessel_ablage` (Laufzeit-Schlüssel, einmal am PC gekoppelt).
  Keine Grenze und keine Signatur geändert.

## [4.1.0] – noch nicht veröffentlicht

Ansicht v3 „Medien“ für Editoren, die mit Video arbeiten. Ein Modul, das sie benutzt, läuft erst auf einem Host, der
Ansicht 3 kennt; ein Modul ohne diese Arten schreibt weiter Fassung 1 oder 2 und läuft überall wie bisher.

### Neu

- Modul `medien` mit den Bauern `video()`, `zeitleiste()` (`spur()`, `abschnitt()`), `buehne()` (`kasten()`,
  `KastenArt`), `textliste()` (`eintrag()`), `bildwahl()` (`objekt()`), `fassung()`, `handle_gueltig()` und
  `ARTEN`. Medien nennt ein Modul nur über Handles des Hosts, nie über Pfade.
- `medien::Medienereignis` mit `aus()` und `aus_json()`: liest die Ereignisse `abspielkopf`, `markiert`,
  `abschnitt` (`gezogen`, `geteilt`), `kasten`, `wort` und `gewaehlt` aus `Ereignis::Anderes`.
- `vertrag.json`: `ansicht` ist 3; `elemente` um `video`, `zeitleiste`, `buehne`, `textliste`, `bildwahl`;
  `nurAbFassung` für diese Arten 3; neue Listen `markierung`, `spur`, `abschnitt`, `kasten`, `kastenArten`,
  `eintrag`, `objekt`, `medienEreignisse`, `abschnittAktionen` und die Muster `handleMuster`, `eintragMuster`,
  `seitenverhaeltnisMuster`. Keine Grenze geändert.
- Beispielansicht benutzt alle fünf neuen Arten (Fassung 3). `docs/ANSICHT.md` beschreibt Fassung 3.

### Geändert

- `Ansicht::wert()` schreibt die kleinste Fassung, die alles Enthaltene kennt: 3 mit einem Medien-Element, 2 mit
  einem Graph, sonst 1.
- Die Ereignisse der Fassung 3 bleiben `Ereignis::Anderes`, damit `match` über `Ereignis` in bestehenden Modulen
  nicht bricht.

## [4.0.0] – noch nicht veröffentlicht

ABI 4. Ein ABI-4-Host lädt auch ABI-3-Module; ein ABI-3-Host lädt kein ABI-4-Modul.

### Neu

- Netz: Modul `http` mit `Anfrage` (`get`, `post`, `put`, `loeschen`, `kopfzeile`, `schluessel`), `senden()`,
  `HttpAntwort` und `Fehler`. Import `jhmod.http`; nur zu Origins aus dem Freigabe-Eintrag, über den Netzweg des
  Profils. Schlüssel nur als Handle. `vertrag.json`: `importe`, `importeNurAbAbi`, `http` und die Grenzen
  `httpJeEreignis` (8), `httpAntwortMaxBytes` (524288), `httpZeitSekunden` (20).
- Speicher je Modul: Modul `speicher` mit `lesen()`, `schreiben()`, `loeschen()` und `Fehler`. Textwerte unter
  Schlüsseln, die über Neustarts bleiben; jedes Modul hat seinen eigenen Speicher. Importe `jhmod.speicher_lesen`
  und `jhmod.speicher_schreiben`, beschrieben in `docs/ABI3.md`.
- `vertrag.json`: `abi` ist 4, `unterstuetzt` [3, 4], `importe` und `importeNurAbAbi` um die Speicher-Importe,
  `speicherCodes` (`nichtGefunden` -5, `voll` -6), `speicherSchluesselMaxBytes` (128) und die Grenze
  `grenzen.speicherJeModulBytes` (4194304).
- Ansicht v2: Art `graph` (Knoten mit Ein- und Ausgängen, Kanten) für Ablauf-Editoren. Modul `graph` mit
  `graph()`, `knoten()`, `Graph::kante()`, `fassung()`; Beschreibung in `docs/ANSICHT.md`.
- `vertrag.json`: `ansicht` ist 2 (höchste Fassung), `ansichtGrundfassung` 1, `elemente.graph`, `knoten`,
  `kante`, `nurAbFassung` und die Grenzen `grenzen.ansicht.knotenMax` (200) und `kantenMax` (600).
- Beispielansicht benutzt `graph`.
- Lange Jobs: Ereignisse `Ereignis::Zeitplan` (Ausloeser ohne offene Ansicht, Klasse `lang`, Zeitplan aus dem
  Freigabe-Eintrag) und `Ereignis::Halt` (geordnet anhalten, Ablage sichern). `vertrag.json`: `ereignisse.zeitplan`,
  `ereignisse.halt` und die Grenzen `jobLangMaxStunden` (24) und `zeitplanMinSekunden` (60).

### Geändert

- `ABI` ist 4; `jhmod_abi()` der Module liefert 4. Die Rust-Schnittstelle von ABI 3 bleibt unverändert.
- `Ansicht::wert()` schreibt Fassung 2 nur, wenn die Ansicht einen Graph enthält. Ein Modul mit Graph läuft erst auf
  einem Host, der Ansicht 2 kennt.

## [3.0.0] – noch nicht veröffentlicht

Erste öffentliche Fassung. ABI 3, Ansicht v1. Lizenz: MIT OR Apache-2.0.

### Neu

- `Modul`, `Ereignis`, `werkzeug()`, `Antwort` und das Makro `jhmod_modul!` für ABI 3.
- Bauer der Ansicht v1 in `ansicht`: `text`, `marke`, `hinweis`, `knopf`, `gruppe`, `Kachel`, `suche`, `auswahl`,
  `schalter`, `formular` mit `feld`, `dialog`.
- `VERTRAG`: der Vertrag als JSON (Exporte, Importe, Rufcodes, Ereignisse, Grenzen, Wortschatz).
- `rufcode` und `Antwort::aus_rufcode` für die Fehlercodes von `jhmod.rufen`.
- `ersatz::setzen` / `ersatz::entfernen`: Werkzeugantworten in Tests ohne Host.
- `Ton::ALLE`, `Stil::ALLE`, `Feldtyp::ALLE` und deren `name()`.
- Beispielmodul `beispiele/zaehler`, Vorlage für neue Modul-Repos (`vorlage/`, cargo-generate).
