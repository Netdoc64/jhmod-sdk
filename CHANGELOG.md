# Changelog

Alle Änderungen an `jhmod-modul` und am Vertrag (`vertrag.json`). Format nach
[Keep a Changelog](https://keepachangelog.com/de/1.1.0/), Versionen nach [VERSIONIERUNG.md](VERSIONIERUNG.md)
(Hauptversion = Modul-ABI).

## [Unveröffentlicht]

Nebenversion (5.5.0). Das Merkmal `moduldaten` ändert nichts am Draht; ohne es bleibt die Crate wie bisher.

### Neu

- Jedes Modul bekommt ein eigenes Bild. `werkzeuge/symbol-einsetzen.mjs` prüft eine Bilddatei oder zeichnet selbst eines und trägt es als
  `symbol` in `jhmod.json` ein; `bild-pflicht.json` nennt, was zum Veröffentlichen nötig ist. Die Vorlage bringt einen
  Platzhalter mit. Nichts am Draht: Module ohne Bild laufen weiter.
- Rechtsklick-Menü des Moduls: Manifest-Feld `menue` (Einträge `id`, `text`, wahlweise `symbol`, `kuerzel`, `aus`,
  `eintraege` oder `trenner`), Ereignis `menue` (`eintrag`, `element`), in Rust `menue::wahl`. Grenzen nur in
  `jhmod-modul/menue.json`, Prüfung in `werkzeuge/menue.mjs`. Kein neues Recht: ein Klick geht nur an das Modul selbst.
- Ansicht 13, Widget: eine kleine Ansicht des Moduls auf dem Desktop des Hosts in fester Größe (`1x1`, `2x1`, `2x2`).
  Manifest-Feld `widget` (`groessen`, `vorgabe`), Ereignis `widget` (`groesse`), Antwort mit Wurzelfeld `widget`.
  Grenzen nur in `jhmod-modul/widget.json` (Arten, Elemente je Größe, Tiefe, Textlänge, Takt); `werkzeuge/widget.mjs`
  prüft Feld und Antwort, `werkzeuge/packen.mjs` weist ein ungültiges Feld ab (`widget_ungueltig`). Rust: Modul
  `widget` (`Groesse`, `Widget`, `anfrage`, `FASSUNG`, `GRENZEN`) und die Methode `Modul::widget` mit Vorgabe `None`
  (bestehende Module bauen weiter). Vertrag: `ansicht` 13, `wurzel` mit `widget`, `widget`, `widgetFassung`,
  `widgetEreignisse`; Beispiel `tests/beispiel-widget.json`. **Älterer Host:** kennt das Feld nicht und weist das Paket
  ab; erst nennen, wenn Jihad die Werkzeuge mit diesem Feld hat.
- Manifest-Feld `symbol`: das Symbol des Moduls in Leiste, Desktop, Modulliste und am Handy. Ein Name aus dem festen
  Symbolsatz (`jhmod-modul/symbol.json`, `satz`, z. B. `"film"`) oder ein quadratisches Bild als
  `data:image/png` oder `data:image/webp` in Base64 (Grenzen unter `bild`: höchstens `bytes_max` Bytes, Kante
  `kante_min` bis `kante_max` Pixel). Nie SVG, HTML oder eine Adresse. `werkzeuge/symbol.mjs` (`symbolPruefen`)
  prüft es; `werkzeuge/packen.mjs` weist ein ungültiges ab (`symbol_ungueltig`). **Älterer Host:** kennt das Feld
  nicht und weist das Paket ab; erst nennen, wenn Jihad die Werkzeuge mit diesem Feld hat.
- Ansicht 11: **Baukasten** – Oberflächen wie eine Web-Anwendung. Rahmen an der Wurzel (`kopf` mit Pfad und
  Hauptaktionen, `navigation` als Reiter oder Seitenleiste, `werkzeuge`, `meldungen`, die von selbst verschwinden),
  Dialog mit `ton`, `schliessen`, `breite`; neue Arten `spalten`, `raster`, `teiler`, `karte`, `trenner`, `tabelle`
  (Sortieren, Auswahl, Aktionen je Zeile und für die Auswahl), `liste` (Auswahl, Öffnen, Umordnen), `leer`,
  `fortschritt`, `schritte`, `avatar`, `knopfgruppe`; am Knopf `symbol`, `nur_symbol`, `kuerzel`, `laedt`, `grund`,
  `gewaehlt`, `menue`, an der Marke `symbol`. Neue Ereignisse `sortiert`, `auswahl`, `zeile`, `geordnet`. Modul
  `jhmod_modul::baukasten` mit `Oberflaeche` (geliefert aus der neuen Trait-Methode `Modul::oberflaeche()`, Vorgabe
  `None`; `Oberflaeche::aus_ansicht`), `Kopf`, `Navigation`, `Meldung`, `Dialog`, `Tabelle`, `Liste`, `Karte`,
  `Aktion` (über `AlsAktion` an jedem `Knopf`), `Baukastenereignis`, `FASSUNG_BAUKASTEN`, `ZEICHEN`, `host_kann`,
  `kuerzel_gueltig`, `fassung`. `Ansicht::wert()` schreibt 11, sobald etwas davon vorkommt. **Älterer Host:** erst
  nach `schirm` mit `ansicht` ≥ 11. Vertrag: `ansicht` 11, `wurzel`, `dialog`, `elemente`, `nurAbFassung`,
  `nurAbFassungFelder`, `idWahlfrei`, `kopf`, `pfadGlied`, `navigation`, `navigationArten`, `navigationPunkt`,
  `meldung`, `tabellenSpalte`, `tabellenZeile`, `zelle`, `sortierung`, `listenPosten`, `schritt`, `baukastenWahl`,
  `baukastenBereiche`, `kuerzelMuster`, `symbole`, `baukastenEreignisse`. `werkzeuge/wasm-pruefen.mjs` prüft alles
  davon. Jihad zeichnet es ab der nächsten Fassung des Browsers und setzt es am Handy in bekannte Arten um.
- Ansicht 12: eigene Web-Oberfläche. Ein Modul bringt im Ordner `ui/` HTML, CSS und JavaScript mit und zeigt sie mit
  dem Element `oberflaeche` (`id`, `titel`, `daten`, `ersatz`); Bauer `oberflaeche::oberflaeche()`, Meldungen der
  Oberfläche als `oberflaeche::Meldung` (Ereignis `oberflaeche` mit `name` und `daten`), `oberflaeche::FASSUNG`.
  Manifest-Feld `oberflaeche` (`einstieg`, `titel`). `werkzeuge/packen.mjs` legt `ui/` als Abschnitt `jhmod.ui` ins
  `.wasm`, `werkzeuge/oberflaeche.mjs` prüft vorher. Brücke `oberflaeche/jhmod-ui.js` und Vorlage in `oberflaeche/`,
  Beschreibung in `docs/OBERFLAECHE.md`, der Zähler zeigt seine Liste so. Vertrag: `ansicht` 12,
  `elemente.oberflaeche`, `nurAbFassung.oberflaeche`, `oberflaecheEreignisse`, `oberflaeche` (Paket und Brücke).
  **Älterer Host:** erst nach `schirm` mit `ansicht` ≥ 12 nennen. Jihad zeigt die Oberfläche ab der nächsten Fassung
  des Browsers; bis dahin und am Handy den Ersatz.
- `flow`: Werte eines Ablaufs beim Flow-Optimierer des Hosts lesen und Messungen melden (Host-Werkzeuge `flow_lesen`,
  `flow_melden`). `Ablauf::neu(name, instanz)`, `frisch(frisch_ms, ruhe_ms)`, `holen(jetzt_ms)`, `melden(jetzt_ms, &[..])`
  (nur Zahlen und ja/nein, die Fassung setzt der Helfer), `wert_mindestens`, `wert_zwischen`, `messen()`, `auffrischen(jetzt_ms)`
  (fragt sofort und nennt die Uhr des Hosts, fuer Dauern innerhalb eines Ereignisses). Ohne Antwort des Hosts gelten die
  eigenen Datendateien.
- Ereignis `ziel` (`vertrag.json` `zielEreignisse`, `zielGeraete`): ein Host, der die Ansicht nicht am PC zeigt, nennt
  gleich nach `start` das Gerät (`geraet`, heute `handy`) und ob der Weg dorthin Ende-zu-Ende verschlüsselt ist
  (`endeZuEnde`). Leser `ziel::ziel(&e) -> Option<Ziel>`, `Ziel::inhalte()`: nur bei ausdrücklichem `true`. Ohne `ziel`
  ändert sich nichts; ein älterer Host schickt es nie. Jihad schickt es im Modul-Läufer des Handys.
- `profil::Sitzung::mit_start(adresse)`: die Startadresse einer Sitzung (eine Origin aus `cdp.origins`). Der Host
  öffnet das Fenster leer (`about:blank`); dort geht nur `Page.navigate`, alles andere weist er mit `cdp_seite_leer` ab
  (`profil::SEITE_LEER`). Mit Startadresse führt diese Abweisung einmal dorthin (warten, bis die Seite geladen ist),
  dann wird der Ruf wiederholt. `sitzung_cdp_origin_verlassen` öffnet die Sitzung einmal
  neu wie die anderen Codes einer verlorenen Sitzung. Ohne Startadresse bleibt alles wie bisher.
- `profil::Sitzung::senden` ohne Schritte sorgt nur für Profil und Sitzung und schickt kein `cdp_senden` mehr (der Host
  wies `schritte: []` mit `cdp_schritt_ungueltig` ab).
- `ansicht::Klappen`: Auf- und Zuklappen aller Gruppen an einer Stelle. `knopf(&ansicht, id)` vor dem eigenen
  Knopf-Verteiler klappt eine Gruppe um, deren Titel geklickt wurde, `anwenden(&mut ansicht)` am Ende der Ansicht
  setzt `zu`, `vergessen(id)` stellt die Vorgabe der Seite wieder her. Ohne das tut der Titel einer Gruppe mit festem `zu` nichts, oder er landet als unbekannter Knopf beim
  Modul.
- Ansicht 10: Feld `bild` an `video` und `buehne` – wie der Host das Bild sofort zeigt, ohne dass ein Werkzeug rechnet.
  Zahlen in festen Bereichen (`helligkeit`, `kontrast`, `saettigung`, `farbtemperatur`, `unschaerfe`, `graustufen`,
  `negativ`, `vignette`), dazu am Video `spiegeln` und ein `ausschnitt` mit Schlüsseln (`t_ms`, `x`, `y`, `b`, `h`).
  Bauer `medien::bild()`, `Video::bild()`, `Buehne::bild()`, `medien::FASSUNG_BILD`, `medien::BILD_BEREICHE`; neues
  öffentliches Feld `bild` an `Video` und `Buehne`. **Älterer Host:** erst nach `schirm` mit `ansicht` ≥ 10 nennen.
  Vertrag: `ansicht` 10, `elemente.video`/`elemente.buehne`, `nurAbFassungFelder`, `medienBild`, `medienBildBereiche`,
  `medienBildNurVideo`, `ausschnitt`. `werkzeuge/wasm-pruefen.mjs` prüft das Feld. Jihad nimmt es ab der nächsten
  Fassung des Browsers an.
- Ortszeit: Der Host setzt neben `zeitMs` auch `versatzMin` (Ortszeit minus UTC in Minuten, mit Sommerzeit; `vertrag.json` `ereignisUhr.versatz`). `uhr::versatz_min()`, `uhr::versatz_bekannt()`, `uhr::ort_ms()`, `uhr::ort() -> Option<Ortszeit>` und `uhr::zerlegen(ms)`. Ein Host ohne Versatz liefert `None`, dann gilt UTC. Jihad liefert ihn im Modul-Läufer und im Browser ab der nächsten Fassung.
- `takt`: Arbeit über den Tag verteilen. `Regeln` aus einer Datendatei (`seitenJeTag`, `abstandSekunden`, `zufallSekunden`, `stundeVon`/`stundeBis` in Ortszeit, `pauseNachSeiten`, `pauseMinuten`, `nachHaltFaktor`, `wiederAnlaufMinuten`), `Takt` im Speicher des Moduls mit `bereit`/`bereit_jetzt`, `gezaehlt`, `halten`, `weiter`, `Warten::satz()`, `uhr_kurz()` und `streuung()`. Aus dem Modul ranking herausgelöst.
- `werkzeuge/schnittstelle-cli.mjs beispiele <ordner> <antworten.json> [--schreiben]`: setzt die Beispiele der Schnittstellen aus echten Antworten eines Tests; geschrieben wird nur, wenn danach alles passt.
- Merkmal `moduldaten` mit dem Modul `jhmod_modul::moduldaten`: Daten-Dateien, die sich oft ändern (etwa Selektoren
  für eine fremde Seite), signiert vom Dienst holen. `Moduldaten::neu(modul, name, eingebaut_json, schluessel_json)`,
  `laden()` (im Ereignis `Start`, aus dem Speicher des Moduls), `abrufen(dienst)` über `http` von
  `<dienst>/v1/moduldaten/<modul>/<name>`, `annehmen(umschlag)`, `aktuell()` (neueste gültige Fassung, sonst die
  eingebaute), `folge()`, `meldung()`. Angenommen wird nur, was mit einem Ed25519-Schlüssel aus der Schlüsseldatei
  über `"jhmod-moduldaten\n" + modul + "\n" + name + "\n" + roh` unterschrieben ist, zu Modul und Namen passt, nicht
  abgelaufen und neuer ist; jede Abweisung trägt einen Code. `pruefer(fn)` gibt eine eigene Prüfung des Inhalts mit
  (über die eingebaute Fassung und vor jeder Annahme; ihr Code wird die Meldung), etwa die strenge Form der Selektoren
  des Moduls whatsapp. Die Origin des Dienstes muss im Manifest unter `origins`
  stehen. Zieht `ed25519-dalek` und `sha2` (ohne Standardmerkmale) nur mit dem Merkmal nach:
  `jhmod-modul = { …, features = ["moduldaten"] }`. Geprüft mit `cargo test --all-features`.
- `profil_mensch_holen` { `profile`, `anlass` } und `profil_mensch_fertig` { `profile` }: ein Modul holt einen Menschen an sein laufendes Profil (CAPTCHA, Anmeldung), mit Fenster und ohne Fenster. Antwort `{ art: "fenster" | "ansicht", satz }`; Jihad zeigt das Profil unter „Modul wartet auf dich“, bis das Modul `profil_mensch_fertig` ruft. Connector-Fähigkeit `profilAnsehen` wie `profil_nach_vorn`, nur im Hauptfenster.
- `profile_list`: je laufendem Profil `ohneFenster`, dazu `laeuft` und `wartetAufMensch`.

## [5.4.0] – 2026-12-18

Nach einer Probe mit einem fremden Agenten, der nur dieses SDK kannte:

- Prüfstand: Werkzeuge, die es nur im Modul-Läufer gibt (`wo` ohne `hauptfenster`, etwa `stimme_*`), weist er ohne `--handy` mit `werkzeug_unbekannt` ab, wie das Hauptfenster.
- Prüfstand: `--knoepfe` schickt Formulare mit Beispielwerten ab, statt ihre Knöpfe einzeln zu drücken.
- Katalog: Grenzen von `stimme_sprechen` und `stimme_datei` und die Bedeutung von `gesendet`.
- Bauplan: welche ABI bei Werkzeugen ab ABI 5, wo ein Werkzeug geht (`wo`), wie der Ladeordner entsteht, Abweisungen vor der Freigabe je Weg, Kennung höchstens 32 Zeichen zum lokalen Laden.

### Neu (Werkzeuge und Doku, kein Draht)

- `docs/WERKZEUGE.md` und `jhmod-modul/werkzeuge.json`: Katalog der Werkzeuge, die der Host Jihad einem Modul anbietet, mit Argumenten, Wirkung (liest, ändert, unumkehrbar), nötiger Fähigkeit des Manifests und des Connectors, ab Werk an oder aus, ab welcher ABI, ob am Handy, Abweisungscodes mit Ausweg und, wo Jihad sie beschreibt, der Antwort. Jihad erzeugt ihn aus seinen eigenen Quellen.
- `werkzeuge/pruefstand.mjs`: ein gebautes Modul ohne Host ausprobieren (nur Node ab 20). Schickt Ereignisse, beantwortet Werkzeugrufe wie Jihad (`werkzeug_nicht_im_modul`, `jhmod.faehigkeit_fehlt`, `werkzeug_unbekannt`, sonst Antwortdatei oder Beispiel aus dem Katalog), Speicher im Arbeitsspeicher, Netz nur aus der Antwortdatei, `--handy`, `--ohne-freigabe`, `--ohne-connector`, `--json`.
- Bauplan (`vorlage/AGENTS.md`): Abschnitt „An Jihad anschließen“ mit allen Schritten von Prüfstand bis Weitergeben und dem, was nur ein Mensch tut.

### Geändert (Werkzeuge)

- `werkzeuge/wasm-pruefen.mjs` prüft jetzt auch den Aufbau jeder Ansicht gegen den Vertrag (Arten und ihre Felder, Töne, Stile, Feldtypen, eindeutige ids, `gefahr` mit `nachfrage`, Grenzen der Ansicht) und, mit Manifest, ob ein Import zur ABI passt. Ein Modul, das hier neu durchfällt, hätte der Host schon vorher abgewiesen. Die Prüfungen sind als Bibliothek nutzbar (`modulPruefen`, `ansichtPruefen`, `ereignisSchicken`).

### Behoben

- `ki::pruefen` lässt in `ki.werkzeuge` jetzt auch Werkzeuge aus `bietet` zu, wie der Host es schon tat. Bisher meldete der Test eines Moduls mit eigenen Werkzeugen fälschlich `ki_werkzeuge_ungueltig`.
- `Ansicht::wert` und `Ansicht::json` brechen in den Tests eines Moduls ab, wenn eine `id` zweimal vorkommt (auch derselbe Knopf in zwei Formularen). Das Hauptfenster weist so eine Ansicht ganz ab, und bisher fiel das erst dort auf. Im wasm ändert sich nichts.

### Geändert

- `denker`: Gesprächseinträge der Rolle `werkzeug` tragen jetzt `args` (die Argumente des Rufs, Objekt, sonst `{}`); neu `Denkruf::werkzeug_ergebnis_mit_args`, `denken_mit` nutzt es. Nur Ergänzung: ein Host, der das Feld nicht kennt, ignoriert es.
- KI-Karte: `kiKarte.werkzeugeHoechst` von 24 auf 40 (nur gelockert). Ein Modul mit mehr als 24 Werkzeugen in `ki.werkzeuge` braucht einen Host mit dieser Grenze; ältere Hosts lehnen es mit `ki_werkzeuge_ungueltig` ab.

### Neu

- Handy-Ansicht: das Handy zeichnet auch `marke`, `hinweis`, `suche`, `auswahl` und `schalter` und schickt dafür `eingabe`. Neues wahlfreies Feld `fernbedienung.auffrischen`: die offene Ansicht am Handy lädt sich selbst neu. Nur Ergänzung; ein älterer Host lehnt ein Manifest mit dem neuen Feld oder den neuen Arten ab.
- `nutzerbild`: ein Modul liest, was der Mensch ihm aus „Über mich“ einzeln freigegeben hat (Fähigkeit `nutzerbild`, ab ABI 5, ab Werk aus). `nutzerbild::lesen` (Kategorie, Art, Text, `oeffentlich`), `nutzerbild::gewichten` (eine grobe Stufe 0 bis 3 für mehrere Merkmale zusammen). Neues Manifest-Feld `nutzerbild` mit `kategorien` und `zweck`; ein älterer Host lehnt es ab.
- `voraussetzungen` im Manifest: was der PC haben muss (`mindestens`, `empfohlen`), getrennt von `bedarf` (was das Modul verbraucht). Nur Ergänzung; ein älterer Host lehnt ein Manifest mit diesem Feld ab. `werkzeuge/packen.mjs` verlangt ab jetzt `bedarf`; schon gepackte Module laufen weiter.
- `denker`: ein Modul lässt den Host mit einem gewählten Denker denken (Fähigkeit `denken`, ab Werk aus). `denker::liste` (nur Kennung, Titel, Art), `denker::denken`, `denker::denken_mit` mit Rundendeckel, Werkzeugfehler als Ergebnis; Ersatz für Tests über `ersatz::setzen`. `vertrag.json` unter `denker` (Werkzeugnamen, Rollen, Grenzen). Kein neuer Import, nur Ergänzung; der Host muss die Fähigkeit kennen, sonst weist er die Rufe ab.
- `seite::Seite::aus`: Ereignisse aus der Seite des eigenen Profils (Art `seite` mit `profil`, `sorte`, `daten`, Fähigkeit `cdp_ereignisse`, ab Werk aus). Kommt als `Ereignis::Anderes`; `vertrag.json` unter `seitenEreignisse` und `seitenGrenzen` (`datenMaxBytes` 16384). Nur Ergänzung.
- `profil::Sitzung::fuer(konto)`: mehrere Profile eines Moduls getrennt halten (eine Instanz je Konto). Ablage `jhmod.profil.<konto>`, dazu `jhmod.profil-von.<profil>` als Besitzer-Eintrag; ein Profil gehört höchstens einem Konto, `senden` nimmt nie ein Profil, das ein anderes Konto hält. `Sitzung::neu()` bleibt das Vorgabe-Konto (Ablage `jhmod.profil`, unverändert). Nur Ergänzung. Wie viele Profile ein Modul anlegen darf, bleibt `profile.hoechstens` im Manifest.
- Schnittstellen: Ein Modul beschreibt die Werkzeuge aus `bietet` in `schnittstellen/<name>-<haupt>.json` (Form: `jhmod-modul/schnittstelle.schema.json`, Regeln: `vertrag.json` unter `schnittstellen`), und `jhmod_schnittstelle!` legt die Datei in den Abschnitt `jhmod.schnittstellen`. `werkzeuge/schnittstelle-cli.mjs` prüft, erzeugt `bietet` und vergleicht zwei Fassungen; `werkzeuge/packen.mjs` packt nichts, dessen Beschreibung nicht zum Manifest passt. Nur Ergänzung: ohne Beschreibung läuft alles wie bisher, ein älterer Host übergeht den Abschnitt.
- Abhängigkeiten: `braucht_module` im Manifest nennt die Schnittstellen anderer Module, auf denen ein Modul aufbaut (Name, kleinster Stand, Pflicht oder wahlweise, jedes gerufene Werkzeug). Der Host installiert Pflichten mit, weist nicht genannte Rufe ab, und `modul_aktionen` meldet je Abhängigkeit einen Zustand. Nur Ergänzung; ein älterer Host lehnt ein Manifest mit diesem Feld ab.
- Uhr des Hosts: Der Host setzt `zeitMs` (Millisekunden seit 1970) in jedes Ereignis, `uhr::jetzt_ms() -> Option<i64>` liest es (`vertrag.json` unter `ereignisUhr`). Nur Ergänzung; ein Host ohne Uhr liefert `None`, ältere Module sind nicht betroffen.
- `werkzeuge/packen.mjs`: packt `jhmod.json` und `.wasm` als `.jhmod`, gleiche Eingaben ergeben dieselbe Datei.
- `paket-workflow/`: gemeinsamer Workflow, der eine Fassung baut und sie mit einem OIDC-Token von GitHub ausweist, dazu der Aufruf für
  die Vorlage. Noch nicht scharf. Der Bauplan sagt, wie ein Agent eine Fassung ausgibt, sobald es den Workflow im Repo gibt.
## [5.3.0] – 2026-12-13

Nur Ergänzungen: ein Modul, das mit 5.2.0 gebaut ist, läuft und baut unverändert weiter. ABI 5 bleibt.

**Braucht einen neueren Host:** Ansicht v9 (Feld `werte` der Figur). Ein Modul, das es nicht benutzt, läuft auf denselben
Hosts wie mit 5.2.0.

### Neu

- Ansicht v9: Feld `werte` an der Art `figur`, eine angepasste Figur (Werte auf der mitgelieferten Figur des Hosts:
  Gesichtsform, Haare, Kleidung, Farben, Körperbau). `figur::Figur::werte()`, `figur::FASSUNG_WERTE`,
  `figur::WERTE_MAX_BYTES`. Die Werte sind Daten; der Host prüft sie mit seinem eigenen Prüfer und meldet `figurstand`
  mit `fehler`, wenn er sie nicht annimmt. `werte` und `figur` (Figurdatei) schließen sich aus. **Braucht einen neueren
  Host:** erst nach `schirm` mit `ansicht` ≥ 9 nennen. Vertrag: `elemente.figur`, `nurAbFassungFelder.figur`,
  `figurWerteMaxBytes`.

### Geändert

- Bauplan: Der Test für `schirm` nennt auch Fassung 8 und 9 (`figur`). Nur Text.

## [5.2.0] – 2026-12-13

Nur Ergänzungen: ein Modul, das mit 5.1.0 gebaut ist, läuft und baut unverändert weiter. ABI 5 bleibt.

**Braucht einen neueren Host:** Ansicht v8 (Art `figur`). Ein Modul, das sie nicht benutzt, läuft auf denselben Hosts wie
mit 5.1.0.

### Neu

- Ansicht v8: Art `figur`, eine gezeichnete Figur, die spricht. Modul `figur` mit `figur()`, `.datei()`, `.stimmung()`,
  `.geste()` und dem Ereignis `figurstand` (`Figurstand::aus`). Das Modul nennt nur Figur, Stimmung und Geste; der Host
  zeichnet und bewegt sie. **Braucht einen neueren Host:** erst nach `schirm` mit `ansicht` ≥ 8 zeigen. Vertrag:
  `elemente.figur`, `figurEreignisse`, `figurZustaende`, `figurNameMuster`, `figurNeutral`.
- Bauplan: Abschnitt „Erweitern statt doppeln“. Vor einem neuen Modul prüft der Agent, ob es die Aufgabe schon gibt, und
  erweitert oder setzt auf; jedes Modul bietet seine Kernfunktion in `bietet` an, mit stabilen Kennungen und Datendateien.
  `bauplan-pruefen.mjs` verlangt den Abschnitt. Kein neuer Draht, keine neue Version nötig.
- Vorlage: `jhmod-ruleset.json` (PR-Pflicht, CI `modul` muss grün sein) und `jhmod-ruleset-pruefnetz.json` (Check `jhmod/pruefnetz` nur von
  der GitHub-App des Prüfnetzes). Der Bauplan sagt, wie ein Agent das Repo anlegt, Auto-Merge setzt, im PR-Text vermerkt, welche KI
  geschrieben hat, und wann er den Menschen um die App bittet.
- Modul `profil`: `profil::Sitzung` hält das eigene Browserprofil eines Moduls und dessen Sitzung (Manifest `cdp`, `profile`).
  `senden()` legt das Profil bei Bedarf an, öffnet die Sitzung, hängt ihre Kennung an jeden Ruf und öffnet sie einmal neu, wenn
  der Host sie nicht mehr kennt. Solange kein Mensch dem Modul das Profil gegeben hat, antwortet es mit
  `profil_wartet_auf_freigabe`. Nur eine Ergänzung; kein neuer Import, keine neue Grenze.

## [5.1.0] – 2026-12-12

Nur Ergänzungen: ein Modul, das mit 5.0.0 gebaut ist, läuft und baut unverändert weiter. ABI 5 bleibt.

**Braucht einen neueren Host:** Ansicht v6 und v7 (ab dem Host, der `schirm` sendet) sowie `bietet` mit eigener Antwort.
Ein Modul, das beides nicht benutzt, läuft auf denselben Hosts wie mit 5.0.0.

### Neu

- Antworten auf angebotene Werkzeuge (`bietet`): Modul `angebot` mit `antworten()`, `argumente()` und `rufer()`. Antwortet das
  Modul, steht in der Ansicht dieses einen Ereignisses zusätzlich `antwort` (`werkzeug`, `wert`), und der Host gibt dem Rufer
  nur diesen Wert. Das Ereignis `eingabe` nennt mit `rufer` das rufende Modul. Kein Zwang: ohne `antworten()` bleibt alles gleich.
- Ansicht v6: Art `werkbank` (Modul `werkbank`), ein Graph zum Bearbeiten mit der Maus, mit Knotenliste und Seitenteil.
  Ereignis `werkbank` mit neun Taten; Ereignis `schirm` nennt nach `start` die höchste Fassung, die der Host zeichnet.
  `vertrag.json`: `ansicht` 6, `werkbankEreignisse`, `werkbankTaten`, `werkbankKnoten`, `werkbankKante`, `werkbankSorte`,
  `werkbankSymbole`, `werkbankFarben`. Keine neue Grenze, kein neuer Import.
- Ansicht v7: die `werkbank` zeigt Nummern an Knoten (`nummer`), Kennungen an Ausgängen und Kanten (`kennungen`, `kennung`),
  Vorschläge gestrichelt (`entwurf`) und auf Wunsch ein Textfeld über der Knotenliste (`beschreiben`), das die zehnte Tat
  `beschreiben` mit `text` meldet. `fassung()` nennt 7 nur, wenn eines dieser Felder benutzt wird; alles andere bleibt 6.
  `vertrag.json`: `ansicht` 7, `nurAbFassungFelder`.
- Bauplan und `docs/ANSICHT.md` sagen, was ein älterer Host mit einer neueren Fassung macht und wie ein Modul damit umgeht.

### Behoben

- Bauplan und README setzen kein `rustup` mehr voraus: erst prüfen, ob das Ziel `wasm32-unknown-unknown` da ist, dann
  ergänzen. Ein Rust aus einem eigenen Paket hat kein `rustup`; der erste Schritt scheiterte dort.
- `werkzeuge/wasm-pruefen.mjs` kennt die Felder, die erst ab Fassung 7 gelten, und schickt auch `schirm`.

## [5.0.0] – 2026-12-12

ABI 5. Der Host nimmt ABI 3, 4 und 5 an; ein Modul für ABI 4 läuft unverändert weiter. Bezug über das Repo des SDK, nicht
über crates.io.

### Neu (Crate, Vorlage, Bauplan)

- `jhmod_modul!(T, neu, abi = 4)`: das Modul meldet die angegebene ABI (3 bis zur ABI des SDK). Ohne Angabe meldet es
  die ABI des SDK (5). Die gemeldete ABI muss dem `abi` im `jhmod.json` entsprechen; Vorlage und Beispiel melden 4.
- Bauplan für Coding-Agenten: `vorlage/AGENTS.md` (mit `CLAUDE.md` und `GEMINI.md` als Verweis) führt Claude Code,
  Codex und Gemini CLI vom Wunsch des Nutzers zum geprüften `.wasm`; `AGENTS.md` im SDK für Arbeit am SDK selbst.
  `werkzeuge/bauplan-pruefen.mjs` vergleicht die Tabellen des Bauplans mit `vertrag.json` und läuft in
  `vorlage-pruefen.mjs` mit.

### Geändert

- Antworten werden bis `ANTWORT_OBERGRENZE` (16 MiB) angenommen, Speicherwerte bis `speicher::GROESSE_OBERGRENZE`
  (256 MiB): das sind die Grenzwerte, bis zu denen ein Mensch Grenzen freigeben kann. Bisher kappte das SDK fest bei
  1 MiB bzw. 4 MiB, eine freigegebene größere Grenze wirkte nicht. Die wirksame Grenze prüft weiter der Host.
- `werkzeuge/wasm-pruefen.mjs` nimmt jede ABI aus `abiAkzeptiert` an und gibt einem Modul mit `zufall`-Import einen
  Ersatz (-3).

### Behoben

- Vorlage: `jhmod-modul` kommt aus dem Repo des SDK (`git` mit `version = "5"`) statt aus crates.io, wo die Crate noch
  nicht liegt; ein frisch erzeugtes Modul ließ sich sonst nicht bauen. `bauplan-pruefen.mjs` prüft die Quelle.
- Vorlage: `src/lib.rs` besteht `cargo fmt --check`, das README nennt die ABI des Manifests und das Netz über
  `http`. `vorlage-pruefen.mjs` führt jetzt auch `fmt` und `clippy` aus wie die CI der Vorlage.
- Der dokumentierte Befehl `cargo generate` gibt die Beschreibung mit (`-d beschreibung=…`); ohne Terminal brach er ab.
- Seit 5.0.0 meldete jedes Modul ABI 5, auch mit `abi: 4` im Manifest; die Paketprüfung wies es mit `abi_passt_nicht` ab.

### Neu (ABI 5)

- Import `jhmod.zufall(ptr, len) -> rc`: Zufall des Betriebssystems, nur mit der Fähigkeit `zufall` (Manifest und
  Freigabe-Eintrag). Modul `zufall` mit `fuellen()` und `bytes()`. `vertrag.json`: `abi` 5, `unterstuetzt` und
  `abiAkzeptiert` `[3, 4, 5]`, `importe.jhmod` um `zufall`, `importeNurAbAbi.zufall` 5, Abschnitt `zufall` mit den Codes,
  Grenze `grenzen.zufallMaxBytes` 1024 (Nebenversion der Grenzen: neu, keine bestehende geändert).
- Dynamische Grenzen: ein Modul fordert im Manifest `grenzen` an, der Mensch gibt sie im Freigabe-Eintrag
  frei; der Host rechnet je Modul. Keine Änderung am Draht, das SDK sieht nur die Wirkung.
- Datenstrom-Quelle `kanal` (`daten.neu`) für Module mit der Fähigkeit `kanal`.
- Hauptversion 5 = ABI 5: `jhmod-modul = "5"` in Vorlage, Beispiel und im Modul-Arbeitsbereich.

### Neu (älter)

- Sicherer Kanal: Modul `kanal` mit `ich()`, `einladung()`, `oeffnen()`, `senden()`, `empfangen()`, `liste()`,
  `pruefen()` und `schliessen()` über die Host-Werkzeuge `kern_kanal_*` (Liste `kanal::WERKZEUGE`). Der Host hält alle
  Schlüssel; das Modul sieht Klartext, Kanal-Kennungen und Sicherheitsnummern. Läuft unter ABI 4, kein Import neu,
  keine Grenze und kein Vertragsfeld geändert.
- Beispiel `zaehler` hat eine Handy-Ansicht: `jhmod.json` mit `fernbedienung` (`text`, `knopf`, `gruppe`, `kachel`,
  `formular`); das `knopf`-Ereignis vom Handy zählt wie am PC. Keine Änderung an Vertrag oder ABI.
- KI-Karte: Feld `ki` im Manifest (`wann`, `anleitung`, `werkzeuge`, `fach`) und Anleitung `ki.md`, die mit
  `jhmod_ki!("../ki.md")` als Abschnitt `jhmod.ki` ins `.wasm` kommt. Modul `ki` mit `pruefen()`, `pruefen_json()`,
  `ist_werkzeugname()` und `ueberschriften()`. `vertrag.json`: `kiKarte` mit Grenzen (`wannHoechstZeichen` 160,
  `anleitungHoechstBytes` 8192, `werkzeugeHoechst` 24), Abschnitten, Prüflisten und Codes. Prüffälle in
  `tests/ki-karten.json`, die ein Host ebenso prüft. Die Vorlage legt `jhmod.json` mit Karte und `ki.md` an.
  Die Karte gibt keine Rechte; ein Modul ohne Karte bleibt gültig.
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
- Ansicht v4 „Rahmen“: Modul `rahmen` mit `rahmen()`, `fassung()`, `ARTEN`; die Art `rahmen` (`id`, `seite` als Handle,
  `titel`) zeigt eine Seite des Hosts in einer Box mit Brücke. `vertrag.json`: `ansicht` ist 4, `elemente.rahmen`,
  `nurAbFassung.rahmen` 4. Kein Ereignis zu dieser Art, keine Grenze geändert. Beispielansicht und `docs/ANSICHT.md`
  nehmen sie auf.
- Ansicht v5 „Bild“: Modul `bild` mit `bild()`, `quelle_gueltig()`, `jpeg_quelle()`, `fassung()`, `ARTEN`; die Art `bild`
  (`id`, `quelle` als `data:`-Bild jpeg/png/webp in Base64, `alt`) zeigt ein eingebettetes Bild, etwa ein Kachelbild.
  `vertrag.json`: `ansicht` ist 5, `elemente.bild`, `nurAbFassung.bild` 5, `bildQuelleMuster`, neue Grenze
  `grenzen.ansicht.bildMax` (100000; auch in `jhmod-grenzen.json` des Hosts). Kein Ereignis zu dieser Art.
  Beispielansicht und `docs/ANSICHT.md` nehmen sie auf.
- Bild anklickbar (Fassung 5, ohne neue Fassung): optionales Feld `klickbar` am Bild, `bild::bild_klickbar()`, Ereignis
  `bildklick` (`id`, `x`, `y` als Anteile 0..1) in `vertrag.json` unter `bildEreignisse`, `bild::Bildklick` liest es.

### Geändert

- `Ansicht::wert()` schreibt die kleinste Fassung, die alles Enthaltene kennt: 5 mit einem Bild, 4 mit einem Rahmen, 3 mit einem Medien-Element, 2 mit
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
