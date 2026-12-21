# Werkzeuge des Hosts Jihad

Diese Datei erzeugt Jihad aus seinen eigenen Quellen; von Hand nicht ändern. Maschinenlesbar: [`jhmod-modul/werkzeuge.json`](../jhmod-modul/werkzeuge.json). Stand: SDK 5.4.0, ABI 5, 277 Werkzeuge.

Ein Werkzeug rufst du mit `werkzeug(name, &args)`. Es gilt erst, wenn es im Manifest unter `werkzeuge` steht und ein Mensch es in Jihad freigegeben hat; manche brauchen dazu eine Fähigkeit des Manifests (`faehigkeiten`) oder eine Fähigkeit des Connectors für den Zugang des Moduls. Beides gibt nur ein Mensch. Ausprobieren ohne Jihad: `node werkzeuge/pruefstand.mjs` (siehe `vorlage/AGENTS.md`, Abschnitt „An Jihad anschließen“).

## Wege

| Weg | Was gilt |
|---|---|
| `hauptfenster` | Das Modul laeuft im Browser von Jihad (Hauptfenster am PC). Ein Werkzeug muss in der Freigabe des Moduls stehen; kern_* beantwortet der Jihad-Kern, alles andere der Connector unter dem Zugang modul:<id>, der fuer jedes Werkzeug seine eigene Faehigkeit verlangt. |
| `laeufer` | Jihad fuehrt das Modul selbst aus: fuer die Ansicht am Handy und fuer Rufe auf die Werkzeuge, die es in bietet anbietet. Dort gibt es nur die Werkzeuge, die mit laeufer markiert sind, und kein Ereignis schirm. Netz (jhmod.http) gibt es dort wie im Browser nur an Adressen, die ein Mensch fuer das Modul freigegeben hat. |

## Abweisungen

Jede Abweisung kommt als `Antwort::Abgewiesen` mit `code`, `message` und `next`. Zeig `message` und `next` an; wiederhole nicht in einer Schleife. Der Satz kann im Wortlaut abweichen, der Code nicht.

| Code | Weg | Wann | Ausweg (`next`) |
|---|---|---|---|
| `werkzeug_nicht_im_modul` | hauptfenster | Das Werkzeug steht nicht in der Freigabe des Moduls (Manifest werkzeuge, von einem Menschen freigegeben). | Ins Manifest unter werkzeuge eintragen. Freigeben tut nur ein Mensch in Jihad (Bereich Module). |
| `jhmod.faehigkeit_fehlt` | hauptfenster | Das Werkzeug traegt die Vorsilbe einer Faehigkeit, die das Modul nicht hat (Manifest faehigkeiten und Freigabe). | Die Faehigkeit ins Manifest unter faehigkeiten schreiben. Geben tut sie nur ein Mensch bei der Freigabe. |
| `jhmod.connector_fehlt` | hauptfenster | Fuer das Hauptprofil ist kein Connector eingetragen. | Ein Mensch richtet in Jihad unter KI anschliessen den Connector fuer das Hauptprofil ein. |
| `connector_aus` | hauptfenster | Der Hauptschalter des Connectors ist aus. | Erneut versuchen hilft nicht. Ein Mensch schaltet ihn in Jihad ein. |
| `zugang_unbekannt` | hauptfenster | Der Zugang modul:<id> hat im Connector keinen eigenen Eintrag. Module bekommen nie die allgemeinen Freigaben; die Freigabe des Moduls gibt sie in derselben Windows-Frage mit. | Erneut versuchen hilft nicht. Am Modul steht der Knopf „Fehlendes freigeben …“: ein Klick, dann fragt Windows. |
| `zugang_gesperrt` | hauptfenster | Ein Mensch hat den Zugang dieses Moduls im Connector gesperrt. | Erneut versuchen hilft nicht. Nur ein Mensch hebt die Sperre auf, in Jihad unter „KI anschließen“. |
| `faehigkeit_gesperrt` | hauptfenster | Dem Zugang des Moduls fehlt eine Connector-Faehigkeit, die dieses Werkzeug braucht (Feld connector). | Erneut versuchen hilft nicht. Am Modul steht der Knopf „Fehlendes freigeben …“: ein Klick, dann fragt Windows. |
| `neustart_noetig` | hauptfenster | Die Freigabe kam, nachdem die Sitzung des Moduls begonnen hat. | Das Modul neu oeffnen. Geben wirkt erst in einer neuen Sitzung, Wegnehmen sofort. |
| `werkzeug_gesperrt` | hauptfenster | Diese Art des Rufs (etwa ein Wert in den Argumenten) ist im Connector ganz gesperrt. | Erneut versuchen hilft nicht. Ein anderes Werkzeug nehmen. |
| `werkzeug_unbekannt` | hauptfenster, laeufer | Den Namen kennt Jihad nicht (oder am Handy nicht). Auch ein Name, den das Manifest nennt, ist dann kein Werkzeug. | Nur Namen aus diesem Katalog rufen; am Handy nur die mit laeufer. |
| `externes_ziel` | hauptfenster | Das Portal des Rufs liegt nicht auf diesem Rechner, und externe Ziele sind nicht freigegeben. | Ein lokales Portal nehmen oder den Menschen bitten. |
| `werkzeug_fremd` | hauptfenster | modul_rufen nennt ein Werkzeug, das kein installiertes Modul anbietet oder das dieser Rufer nicht rufen darf. | modul_aktionen zeigt, was es gibt und was erlaubt ist. Erlauben tut ein Mensch in Jihad (Bereich Module). |
| `werkzeug_nicht_freigegeben` | laeufer | Am Handy oder bei einem Ruf auf bietet: das Werkzeug ist fuer dieses Modul nicht freigegeben, oder der Mensch hat die Rueckfrage abgelehnt. | Ein Mensch gibt Werkzeuge am PC frei (Module, Rechte). |
| `faehigkeit_fehlt` | hauptfenster, laeufer | Am Handy, bei einem Ruf auf bietet oder bei stimme_* im Hauptfenster: das Werkzeug braucht eine Faehigkeit, die das Modul nicht hat (in Manifest und Freigabe). | Ein Mensch gibt die Faehigkeit am PC frei (Module, Rechte). |
| `argumente_ungueltig` | laeufer | Die Argumente sind kein JSON-Objekt. | Ein Objekt uebergeben. |
| `werkzeug_fehler` | laeufer | Das Werkzeug ist mit einem Fehler ohne eigenen Code abgebrochen. | Spaeter noch einmal; bleibt es, dem Menschen zeigen. |
| `operation_timeout` | hauptfenster | Der Jihad-Kern hat nicht rechtzeitig geantwortet. | Nachsehen, ob es doch geklappt hat, bevor etwas wiederholt wird. |
| `invalid_arguments` | hauptfenster, laeufer | Die Argumente passen nicht zum Schema des Kern-Werkzeugs. | Die Argumente nach dem Feld eingabe dieses Katalogs bauen. |

## Fähigkeiten im Manifest

| Fähigkeit des Manifests | Ab ABI | Vorsilbe der Werkzeuge | Was sie erlaubt |
|---|---|---|---|
| `kanal` | 4 | `kern_kanal_` | Sicherer Kanal: Die Schlüssel hält der Jihad-Kern; das Modul sieht nur Klartext seiner eigenen Kanäle. |
| `zufall` | 5 | Import `jhmod.zufall` | Sicherer Zufall: Zufallszahlen vom Betriebssystem, etwa für Kennungen. |
| `cdp` | 5 | `cdp_` | Zugriff auf eigene Profile (CDP): Das Modul steuert die Seiten seiner eigenen Browserprofile, aber nur auf den Adressen, die es im Manifest unter cdp.origins nennt und die du freigibst, und nur mit einer festen Liste erlaubter Befehle. |
| `cdp_senden` | 5 | – | darf in deinem Namen senden: Das Modul darf über sein Profil Nachrichten in deinem Namen abschicken, ohne dass du jede einzelne bestätigst. |
| `cdp_ereignisse` | 5 | – | Ereignisse aus der Seite deines Profils: Das Modul bekommt Ereignisse aus der Seite seines eigenen Browserprofils gemeldet (etwa eine neu eingetroffene Nachricht), statt sie im Takt abzufragen. |
| `cdp_anzeige` | 5 | – | Hinweise in die Seite deines Profils setzen: Das Modul darf in die Seite seines eigenen Browserprofils Hinweise nur zur Anzeige setzen, etwa an einem Chat in WhatsApp, dass er an einen Menschen übergeben ist, und im offenen Chat ein Band mit Frage, Grund und Stand. |
| `denken` | 5 | – | Mit einem gewählten Denker denken: Das Modul darf Jihad bitten, mit einem Denker zu denken, den ein Mensch für das Modul gewählt hat: ein CLI-Denker auf deinem Rechner oder ein Modell über die API. |
| `nutzerbild` | 5 | `kern_nutzerbild_` | Einzelnes aus „Über mich“ lesen: Das Modul darf fragen, was du ihm aus „Über mich“ freigegeben hast. |
| `abschrift` | 5 | – | Gesprochenes in Text umschreiben: Das Modul darf Audiodaten, die es schon hat (etwa eine Sprachnachricht), von deinem Rechner in Text umschreiben lassen. |
| `stimme` | 5 | – | Mit deinen Stimmen sprechen: Das Modul darf Text vorlesen lassen und Sprachaufnahmen daraus machen. |
| `leitung_obs` | 5 | `kern_leitung_obs_` | OBS Studio auf diesem Rechner steuern: Das Modul sieht, was in OBS Studio läuft, und darf Szenen wechseln, Quellen zeigen, verbergen und bewegen, Ton stumm schalten und Aufnahmen starten und stoppen. |

Alle sind ab Werk aus. Das Manifest nennt sie, ein Mensch gibt sie bei der Freigabe.

## Fähigkeiten des Connectors

Ein Modul bekommt im Connector nur, was ein Mensch seinem Zugang `modul:<id>` gibt, und nur, was im Connector auch allgemein an ist. „Ab Werk“ sagt, ob es allgemein an ist.

| Fähigkeit des Connectors | Titel | Ab Werk |
|---|---|---|
| `lesen` | Lesen | an |
| `navigieren` | Navigieren | an |
| `bedienen` | Klicken und Tippen | an |
| `aufzeichnen` | Aufzeichnen | an |
| `abspielen` | Schreibend abspielen | an |
| `ablaufskripte` | Skripte | an |
| `seiten` | seiten | an |
| `zuhoeren` | Zuhören | an |
| `einstellungenLesen` | einstellungenLesen | an |
| `einstellungenAendern` | einstellungenAendern | an |
| `browserPfad` | Browser-Pfad setzen | an |
| `speicherOrt` | speicherOrt | aus |
| `vorlagenLesen` | Vorlagen des Generators lesen | an |
| `vorlagenAendern` | Vorlagen des Generators ändern | an |
| `profilStand` | profilStand | an |
| `cdpEreignisse` | Modul: Ereignisse aus der eigenen Seite empfangen (cdp_ereignisse) | aus |
| `einmalcode` | Einmal-Codes anfragen | aus |
| `cdpSenden` | Modul: Befehle an die eigene Seite senden (cdp_senden) | aus |
| `unterhaltungenLesen` | Unterhaltungen lesen | aus |
| `kiAnschluss` | KI-Anschluss sehen und Zugänge wegnehmen | an |
| `fern` | Fernzugriff sehen und Bediener wegnehmen | an |
| `lage` | Lage und Schalter dieses Rechners sehen und zurücknehmen | an |
| `fensterSteuern` | Fenster der Browser steuern | an |
| `modulAnfragen` | Modul-Anfragen stellen | an |
| `modulBauen` | Module bauen lassen | an |
| `modulStimme` | Modul: mit deinen Stimmen sprechen | an |
| `modulFlow` | Modul: Abläufe mit dem Flow-Optimierer | an |
| `stimmenAnbieter` | Externe Stimmen einrichten und Klang einstellen | an |
| `flotte` | Andere Rechner über SSH sehen und prüfen | an |
| `spiele` | Spiele und 3D-Welten starten und einlesen | an |
| `modulschluessel` | modulschluessel | aus |
| `kiSitzungen` | kiSitzungen | an |
| `jihadKern` | Jihad-Kern sehen und bewegen | an |
| `kopplung` | Handy-Kopplung, Führer-Modus und Tunnel sehen und bewegen | an |
| `charakterLesen` | Charaktere der Stimme lesen und ausprobieren | aus |
| `charakterEntwerfen` | Einen Charakter als Entwurf ablegen | aus |
| `figurSprechen` | Jihad etwas sagen lassen | an |
| `charakterVerwalten` | Charaktere der Stimme verwalten | aus |
| `starten` | Profile starten und stoppen | an |
| `profilAnsehen` | Profile ansehen | an |
| `profilAnlegen` | Profile anlegen | an |
| `profilDuplizieren` | Profile kopieren | an |
| `profilBearbeiten` | Profile bearbeiten | an |
| `profilLoeschen` | Profile löschen | aus |
| `bedarfLesen` | Bedarf: Stand lesen | an |
| `lizenzLesen` | Lizenz: Stand lesen | an |
| `kartenZeigen` | Karten im Gespräch | an |
| `elemente` | Sehen, was im Hauptfenster wo steht, und es bewegen | an |
| `designLesen` | Design: lesen | an |
| `designAendern` | Design: ändern | an |
| `holenLesen` | Downloader: lesen | an |
| `holenStarten` | Downloader: Videos holen | an |

## Werkzeuge

`*` hinter einem Argument: Pflicht. Wirkung in Klammern: das Werkzeug sagt es nicht selbst, es gilt vorsichtshalber „ändert“. Volle Beschreibung, Schemas und Antworten stehen in `werkzeuge.json`.

### Connector

| Werkzeug | Was es tut | Argumente | Wirkung | Braucht | Ab Werk | Im Hauptfenster | Am Handy |
|---|---|---|---|---|---|---|---|
| `abort_workflow` | Abort a run | `runId`* | ändert | – | an | ja | nein |
| `auf_stichwort_warten` | Wait until the person says their keyword | `sekunden` | ändert | `seiten` + `zuhoeren` | an | ja | nein |
| `bedarf_stand` | State of shared dependencies | `kennung` | liest | `bedarfLesen` | an | ja | ja |
| `bild_alle_ohne_fenster_aus` | Switch "all without window" off | – | ändert | `lage` | an | ja | ja |
| `bild_einstellungen_lesen` | Read the picture settings | – | liest | `einstellungenLesen` | an | ja | ja |
| `bild_ki_ohne_fenster_aus` | Switch "AI without window" off | – | ändert | `lage` | an | ja | ja |
| `bild_kontext_ohne_fenster_aus` | Switch "context without window" off | – | ändert | `lage` | an | ja | ja |
| `browser_batch` | Several browser calls in one | `runId`*, `actions`* | unumkehrbar | `lesen` | an | ja | nein |
| `browser_click` | Click an element | `runId`*, `target`*, `button`, `count`, `waits`, `report` | unumkehrbar | `bedienen` | an | ja | nein |
| `browser_close` | Close the live session | `runId`* | ändert | – | an | ja | nein |
| `browser_computer` | Mouse, keyboard, screenshot, wait | `runId`*, `action`*, `ref`, `coordinate`, `target`, `startRef`, `startTarget`, `startCoordinate`, `url`, `equals`, `contains`, `urlContains`, `urlMatches`, `title`, `titleContains`, `count`, `atLeast`, `attribute`, `state`, `text`, `gone`, `seconds`, `modifiers`, `direction`, `amount`, `repeat`, `region` | unumkehrbar | `lesen` oder `bedienen` | an | ja | nein |
| `browser_console` | Console messages | `runId`*, `onlyErrors`, `pattern`, `limit` | liest | `lesen` | an | ja | nein |
| `browser_dialog` | Answer a JavaScript dialog | `runId`*, `action`*, `text` | unumkehrbar | `lesen` oder `bedienen` | an | ja | nein |
| `browser_extract` | Read structured data | `runId`*, `fields`*, `each`, `limit`, `scroll` | liest | `lesen` | an | ja | nein |
| `browser_find` | Find elements | `runId`*, `query`* | liest | `lesen` | an | ja | nein |
| `browser_form_input` | Set a form value | `runId`*, `ref`, `target`, `waits`, `value`* | unumkehrbar | `bedienen` | an | ja | nein |
| `browser_get_text` | Get the page text | `runId`*, `maxChars` | liest | `lesen` | an | ja | nein |
| `browser_handover` | Hand the browser to a person (you stop) | `runId`*, `reason`* | ändert | `lesen` | an | ja | nein |
| `browser_navigate` | Navigate | `runId`*, `path`, `direction` | ändert | `lesen` oder `navigieren` | an | ja | nein |
| `browser_network` | Network requests | `runId`*, `urlPattern`, `limit` | liest | `lesen` | an | ja | nein |
| `browser_observe` | Look at the page, compactly | `runId`*, `mode`, `screenshot` | liest | `lesen` | an | ja | nein |
| `browser_open` | Open a live browser session | `portal`*, `goal`* | ändert | `lesen` | an | ja | nein |
| `browser_page_read` | Read named fields | `runId`*, `page`, `names` | liest | `lesen` | an | ja | nein |
| `browser_pages` | Which named page is this | `runId`* | liest | `lesen` | an | ja | nein |
| `browser_read_page` | Read the page as an accessibility tree | `runId`*, `filter`, `ref`, `depth`, `maxChars` | liest | `lesen` | an | ja | nein |
| `browser_resize` | Window size | `runId`*, `preset`, `width`, `height` | ändert | `lesen` | an | ja | nein |
| `browser_run` | Several steps with waits and checks in one call (saves tokens) | `runId`*, `report`, `steps`* | unumkehrbar | `lesen` | an | ja | nein |
| `browser_screenshot` | Screenshot | `runId`*, `ref`, `target`, `fullPage` | liest | `lesen` | an | ja | nein |
| `browser_status` | Live session status | `runId`* | liest | `lesen` | an | ja | nein |
| `browser_tabs` | Tabs of the session | `runId`*, `action`*, `tabId`, `path` | ändert | `lesen` oder `navigieren` | an | ja | nein |
| `browser_type` | Type into a field | `runId`*, `target`*, `text`*, `submit`, `append`, `waits`, `report` | unumkehrbar | `bedienen` | an | ja | nein |
| `bruecke_profil_starten` | Start a profile for a page | `id`* | (ändert) | `seiten` + `starten` | an | ja | ja |
| `bruecke_profil_stoppen` | Stop a profile for a page | `id`* | (ändert) | `seiten` + `starten` | an | ja | ja |
| `bruecke_profile_liste` | List profiles for a page | – | liest | `lesen` + `seiten` | an | ja | ja |
| `bruecke_zuhoeren_fehler` | Report that listening failed | `id`*, `grund` | (ändert) | `seiten` + `zuhoeren` | an | ja | ja |
| `bruecke_zuhoeren_text` | Hand in what was heard | `id`*, `text`* | (ändert) | `seiten` + `zuhoeren` | an | ja | ja |
| `cdp_ereignisse` | Receive events from the page of your module profile (new message, unread count, status) | `runId`*, `aktion`* | ändert | Fähigkeit `cdp`; `cdpEreignisse` | aus | ja | nein |
| `cdp_senden` | Send checked page commands (CDP) to the page of your module profile | `runId`*, `schritte`* | ändert | Fähigkeit `cdp`; `cdpSenden` | aus | ja | nein |
| `charakter_abspielen` | Play a sentence on a phone | `geraet`*, `text`* | (ändert) | `charakterVerwalten` | aus | ja | ja |
| `charakter_entwurf` | Put down a draft of a character | `id`*, `text`* | (ändert) | `charakterEntwerfen` | aus | ja | ja |
| `charakter_kopieren` | Copy a character | `von`*, `nach`*, `name` | (ändert) | `charakterVerwalten` | aus | ja | ja |
| `charakter_lesen` | Read one character | `id`* | liest | `charakterLesen` | aus | ja | ja |
| `charakter_liste` | List the characters of the voice | – | liest | `charakterLesen` | aus | ja | ja |
| `charakter_loeschen` | Delete an own character | `id`* | unumkehrbar | `charakterVerwalten` | aus | ja | ja |
| `charakter_umbenennen` | Give a character a new id | `id`*, `nach`* | (ändert) | `charakterVerwalten` | aus | ja | ja |
| `charakter_vorlage` | Read the shipped template of a character | `id`* | liest | `charakterLesen` | aus | ja | ja |
| `charakter_waehlen` | Choose the character of a phone or the default | `geraet`, `charakter` | (ändert) | `charakterVerwalten` | aus | ja | ja |
| `charakter_zuruecksetzen` | Reset a template to its shipped text | `id`* | unumkehrbar | `charakterVerwalten` | aus | ja | ja |
| `connector_status` | Stand des Connectors | – | liest | – | an | ja | nein |
| `design_anwenden` | Apply a design | `design`* | (ändert) | `designAendern` | an | ja | ja |
| `design_entwurf_speichern` | Save a design draft | `design`* | (ändert) | `designAendern` | an | ja | nein |
| `design_lesen` | Read the design | `oberflaeche` | liest | `designLesen` | an | ja | ja |
| `design_paket_export` | Export a style package | `design`*, `id`*, `fassung`*, `titel`, `beschreibung` | (ändert) | `designAendern` | an | ja | nein |
| `design_verlauf` | List earlier designs | – | liest | `designLesen` | an | ja | nein |
| `design_vorlagen` | List design templates | – | liest | `designLesen` | an | ja | nein |
| `design_wiederherstellen` | Restore an earlier design | `stand`* | (ändert) | `designAendern` | an | ja | nein |
| `eingabe_lesen` | Read the values the person entered (never secrets) | `name`, `schema` | liest | `seiten` | an | ja | nein |
| `einmalcode_eintragen` | Ask for a one-time code (TOTP) to be entered into the focused field | `runId`*, `eintrag`* | ändert | `bedienen` + `einmalcode` | aus | ja | nein |
| `einmalcode_liste` | List the one-time code entries (TOTP) by name | – | liest | `einmalcode` | aus | ja | ja |
| `einrichtung_stand` | Read what is left to set up | – | liest | `lage` | an | ja | ja |
| `einstellung_browser` | Set the browser path | `path`* | (ändert) | `browserPfad` | an | ja | ja |
| `einstellung_browser_installation` | Use the browser of the installation | – | (ändert) | `einstellungenAendern` | an | ja | ja |
| `einstellung_finden` | Find where something is set | `text`* | liest | `kartenZeigen` | an | ja | ja |
| `einstellung_speicher` | Set the store folder | `path`* | (ändert) | `speicherOrt` | aus | ja | ja |
| `elemente_halt` | Stop movements in the main window | `element` | (ändert) | `elemente` | an | ja | ja |
| `elemente_liste` | Where things are in the main window | `art` | liest | `elemente` | an | ja | ja |
| `elemente_obs_regie` | Make sources in OBS move | `schritte`* | (ändert) | `elemente` | an | ja | nein |
| `elemente_regie` | Make things in the main window move | `schritte`* | (ändert) | `elemente` | an | ja | ja |
| `fenster_aktion` | Minimize, maximize, restore, raise or ask to close a window | `id`*, `aktion`* | ändert | `fensterSteuern` | an | ja | ja |
| `fenster_liste` | fenster_liste | – | liest | `fensterSteuern` | an | ja | ja |
| `fenster_setzen` | Move and resize a browser window | `id`*, `x`*, `y`*, `breite`*, `hoehe`* | ändert | `fensterSteuern` | an | ja | ja |
| `fern_autostart_aus` | Switch remote autostart off | – | ändert | `fern` | an | ja | ja |
| `fern_bediener_entfernen` | Remove a remote operator | `name`* | unumkehrbar | `fern` | an | ja | ja |
| `fern_stand` | Read how remote access stands | – | liest | `fern` | an | ja | ja |
| `fern_verbinden` | Connect the remote agent | – | ändert | `fern` | an | ja | ja |
| `figur_liste` | List the stored figure files | – | liest | `seiten` + `zuhoeren` | an | ja | ja |
| `figur_sprechen` | Let Jihad say a text aloud | `text`*, `stimmung`, `geste` | (ändert) | `figurSprechen` | an | ja | ja |
| `finish_workflow` | Save the recording | `runId`* | ändert | `aufzeichnen` | an | ja | nein |
| `flotte_bitten` | Ask a person to add a computer (only a request) | `name`, `adresse`, `benutzer`, `port`, `antwort` | ändert | `flotte` | an | ja | ja |
| `flotte_einladen` | Write the invitation for a new computer | `kopieren` | ändert | `flotte` | an | ja | ja |
| `flotte_entfernen` | Remove a computer from the list | `id`* | unumkehrbar | `flotte` | an | ja | ja |
| `flotte_pruefen` | Check one computer now | `id`* | ändert | `flotte` | an | ja | ja |
| `flotte_stand` | List the other computers Jihad knows | – | liest | `flotte` | an | ja | ja |
| `flow_lesen` | Read the values of a flow | `ablauf`, `instanz` | liest | `modulFlow` | an | ja | ja |
| `flow_melden` | Report measurements of a flow | `ablauf`, `instanz`, `messungen` | ändert | `modulFlow` | an | ja | ja |
| `fuehrer_klasse_handy` | Let the phone answer for one kind of trigger | `klasse`* | ändert | `kopplung` | an | ja | ja |
| `fuehrer_klasse_windows` | Let Windows answer for one kind of trigger | `klasse`* | ändert | `kopplung` | an | ja | ja |
| `fuehrer_modus_an` | Turn the guide mode on | `id`* | ändert | `kopplung` | an | ja | ja |
| `fuehrer_modus_aus` | Turn the guide mode off | – | ändert | `kopplung` | an | ja | ja |
| `fuehrer_stand` | Read the state of the guide mode | – | liest | `kopplung` | an | ja | ja |
| `fueller_probe` | Try a sentence on the characters | `text`*, `geraet` | liest | `charakterLesen` | aus | ja | ja |
| `get_workflow` | Read a workflow | `workflowId`*, `version` | liest | `lesen` | an | ja | nein |
| `get_workflow_run` | Read a run | `runId`* | liest | `lesen` | an | ja | nein |
| `holen_abbrechen` | Cancel a download run | `lauf`* | unumkehrbar | `holenStarten` | an | ja | nein |
| `holen_bereit` | Is the downloader ready | – | liest | `holenLesen` | an | ja | nein |
| `holen_grenzen` | Downloader limits | – | liest | `holenLesen` | an | ja | nein |
| `holen_lauf_stand` | State of a download run | `lauf`* | liest | `holenLesen` | an | ja | nein |
| `holen_liste` | List download runs | – | liest | `holenLesen` | an | ja | nein |
| `holen_liste_quelle` | List a channel or playlist | `url`*, `max` | liest | `holenStarten` | an | ja | nein |
| `holen_pruefen` | Check a video address | `url`* | liest | `holenStarten` | an | ja | nein |
| `holen_starten` | Download a video or its audio | `url`*, `art`, `qualitaet`, `probe` | ändert | `holenStarten` | an | ja | nein |
| `jhmod_dauer_widerrufen` | Revoke a standing permission of a module | `modul`*, `zugang`* | unumkehrbar | `lage` | an | ja | ja |
| `jhmod_entkoppeln` | Unlink a key from a module | `modul`*, `handle`* | unumkehrbar | `lage` | an | ja | ja |
| `jhmod_hauptprofil_entfernen` | Remove the main profile mark | – | unumkehrbar | `lage` | an | ja | ja |
| `jhmod_schluessel_erneuern` | Renew the key value of a Jihad module | `modul`*, `handle`*, `wert`* | ändert | `modulschluessel` | aus | ja | ja |
| `jhmod_stand` | Read the state of the Jihad modules | – | liest | `lage` | an | ja | ja |
| `jhmod_zuruecknehmen` | Take the rights of a module back | `modul`* | unumkehrbar | `lage` | an | ja | ja |
| `kachelbild_setzen` | Set the tile picture | `art`*, `id` | (ändert) | `einstellungenAendern` | an | ja | ja |
| `karte_zeigen` | Show settings as a card in the chat | `pfade`* | liest | `kartenZeigen` | an | ja | ja |
| `karten_liste` | List settings by path | `bereich` | liest | `kartenZeigen` | an | ja | ja |
| `karten_setzen` | Set settings by path | `werte`* | (ändert) | `designAendern` + `kartenZeigen` + `seiten` + `zuhoeren` | an | ja | ja |
| `kern_austragen` | kern_austragen | – | unumkehrbar | `jihadKern` | an | ja | ja |
| `kern_denker_stand` | Read who thinks in the core | – | liest | `einstellungenLesen` | an | ja | ja |
| `kern_denker_waehlen` | Choose who thinks in the core | `denker`*, `modell` | (ändert) | `einstellungenAendern` | an | ja | ja |
| `kern_geheim_entfernen` | Remove a secret of the core | `name`* | unumkehrbar | `jihadKern` | an | ja | ja |
| `kern_geheim_stand` | List the secrets of the core by name | – | liest | `jihadKern` | an | ja | ja |
| `kern_oauth_stand` | List the OAuth connections of the core | – | liest | `jihadKern` | an | ja | ja |
| `kern_oauth_trennen` | Disconnect a service from the core | `dienst`* | unumkehrbar | `jihadKern` | an | ja | ja |
| `kern_sagen` | Say something to the Jihad core | `text`* | ändert | `jihadKern` | an | ja | ja |
| `kern_stand` | Read the state of the Jihad core | – | liest | `jihadKern` | an | ja | ja |
| `kern_starten` | Start the Jihad core | – | ändert | `jihadKern` | an | ja | ja |
| `ki_ausschnitte` | Create the entries for AI programs | – | ändert | `kiAnschluss` | an | ja | ja |
| `ki_browser_beenden` | End the browser of a portal | `portal`* | unumkehrbar | `kiAnschluss` | an | ja | ja |
| `ki_browser_einstellen` | Take over the browser setting | – | ändert | `kiAnschluss` | an | ja | ja |
| `ki_einrichten` | Prepare the AI connection | – | ändert | `kiAnschluss` | an | ja | ja |
| `ki_eintrag_entfernen` | Remove the entry from an AI program | `programm`* | unumkehrbar | `kiAnschluss` | an | ja | ja |
| `ki_eintrag_vorschau` | Preview the entry in an AI program | `programm`* | liest | `kiAnschluss` | an | ja | ja |
| `ki_karten_liste` | Read the AI cards | – | liest | `einstellungenLesen` | an | ja | ja |
| `ki_karten_neu` | Write the AI cards anew | – | (ändert) | `einstellungenAendern` | an | ja | ja |
| `ki_profil_adresse_weg` | Take an address away from a profile | `profil`*, `adresse`* | unumkehrbar | `kiAnschluss` | an | ja | ja |
| `ki_profil_zuruecknehmen` | Take rights of a profile back from an access | `profil`*, `zugang`*, `faehigkeiten` | unumkehrbar | `kiAnschluss` | an | ja | ja |
| `ki_schutz_einstellen` | Set up the protection of the connection | – | ändert | `kiAnschluss` | an | ja | ja |
| `ki_sitzung_stoppen` | ki_sitzung_stoppen | `profile`* | ändert | – | an | ja | ja |
| `ki_sitzung_uebernehmen` | Take over a profile from an AI session | `id`* | (ändert) | `kiSitzungen` | an | ja | ja |
| `ki_sitzungen_protokoll` | Read the log of an AI session | `run`* | liest | `kiSitzungen` | an | ja | ja |
| `ki_sitzungen_stand` | List the AI sessions | – | liest | `kiSitzungen` | an | ja | ja |
| `ki_stand` | Read how the AI connection stands | – | liest | `kiAnschluss` | an | ja | ja |
| `ki_verbindung_pruefen` | Test the connection of an access | `zugang`* | ändert | `kiAnschluss` | an | ja | ja |
| `kopplung_abbrechen` | Cancel a running pairing | – | unumkehrbar | `kopplung` | an | ja | ja |
| `kopplung_entfernen` | Remove a paired phone | `id`, `alle` | unumkehrbar | `kopplung` | an | ja | ja |
| `kopplung_ki_abbrechen` | Cancel a running AI pairing | – | unumkehrbar | `kopplung` | an | ja | ja |
| `kopplung_ki_entfernen` | Remove a paired AI program | `id`, `alle` | unumkehrbar | `kopplung` | an | ja | ja |
| `kopplung_ki_stand` | Read the state of AI pairing | – | liest | `kopplung` | an | ja | ja |
| `kopplung_look_setzen` | Set the look of the pairing | `text`* | ändert | `kopplung` | an | ja | ja |
| `kopplung_look_stand` | Read the look of the pairing | – | liest | `kopplung` | an | ja | ja |
| `kopplung_look_vorlage` | Read the template of the pairing look | – | liest | `kopplung` | an | ja | ja |
| `kopplung_look_zuruecksetzen` | Reset the look of the pairing | – | ändert | `kopplung` | an | ja | ja |
| `kopplung_stand` | Read the state of phone pairing | – | liest | `kopplung` | an | ja | ja |
| `lauscher_aus` | Switch the keyword listener off | – | (ändert) | `seiten` + `zuhoeren` | an | ja | ja |
| `lauscher_einstellen` | Set keyword, sensitivity and duration | `stichwort`, `stufe`, `dauerMinuten` | (ändert) | `seiten` + `zuhoeren` | an | ja | ja |
| `lauscher_stand` | Read the keyword listener state | – | liest | `seiten` + `zuhoeren` | an | ja | ja |
| `list_portals` | List portals | – | liest | `lesen` | an | ja | nein |
| `list_workflow_runs` | List runs | – | liest | `lesen` | an | ja | nein |
| `list_workflows` | List workflows | – | liest | `lesen` | an | ja | ja |
| `lizenz_stand` | License state of this computer | – | liest | `lizenzLesen` | an | ja | ja |
| `mikrofon_aus` | Switch the microphone off | – | (ändert) | `seiten` + `zuhoeren` | an | ja | ja |
| `mikrofon_stand` | Read the microphone state | – | liest | `seiten` + `zuhoeren` | an | ja | ja |
| `modul_anfrage_stellen` | Ask a person to enable a module | `modul`*, `grund` | ändert | `modulAnfragen` | an | ja | ja |
| `modul_anfrage_zurueckziehen` | Withdraw a module request | `anfrage`* | ändert | `modulAnfragen` | an | ja | ja |
| `modul_anfragen_lesen` | Read module requests and standing permissions | – | liest | `modulAnfragen` | an | ja | ja |
| `modul_auskunft` | Explain the Jihad modules to a person | `modul` | liest | `lage` | an | ja | ja |
| `modul_bauen_bitten` | Ask a person to start building a new module (only a request) | `name`*, `wunsch`*, `ki`*, `neu_weil`, `weiter` | ändert | `modulBauen` | an | ja | ja |
| `modul_bauen_stand` | Read what building a module needs and what is waiting | – | liest | `modulBauen` | an | ja | ja |
| `modul_einrichtung_entwuerfe` | List the setup drafts and their state | – | liest | `modulAnfragen` | an | ja | ja |
| `modul_einrichtung_entwurf` | Put a setup draft for a module before a person | `modul`*, `grund` | ändert | `modulAnfragen` | an | ja | ja |
| `modul_einrichtung_stand` | What a module still needs before it can work | `modul`* | liest | `modulAnfragen` | an | ja | ja |
| `modul_einrichtung_zurueckziehen` | Withdraw a setup draft | `entwurf`* | ändert | `modulAnfragen` | an | ja | ja |
| `modul_schnittstellen` | What do installed modules offer other modules? | `modul`, `werkzeug` | liest | `modulBauen` | an | ja | ja |
| `modul_suchen` | Does a module for this already exist? | `wunsch`* | liest | `modulBauen` | an | ja | ja |
| `nachricht_abhaken` | Tick off a message | `id`* | ändert | `seiten` | an | ja | ja |
| `nachricht_anzeigen` | nachricht_anzeigen | `text`*, `von` | ändert | `seiten` | an | ja | nein |
| `nachrichten_liste` | List messages to the person | – | liest | `seiten` | an | ja | ja |
| `observe_workflow` | Look at the recorded page | `runId`* | liest | `lesen` | an | ja | nein |
| `profil_anlegen` | profil_anlegen | `eingabe`* | ändert | `profilAnlegen` | an | ja | ja |
| `profil_bedienen_aus` | Switch operating of a profile off | `id`* | ändert | `lage` | an | ja | ja |
| `profil_bildkanal_aus` | Switch the picture channel of a profile off | `id`* | ändert | `lage` | an | ja | ja |
| `profil_duplizieren` | profil_duplizieren | `profile`* | ändert | `profilDuplizieren` | an | ja | ja |
| `profil_erzeugen` | profil_erzeugen | `aktion`*, `art`, `anzahl`, `region`, `klasse`, `betriebsart`, `startwert`, `bausteine` | ändert | `profilAnlegen` | an | ja | ja |
| `profil_felder` | profil_felder | – | liest | `profilAnsehen` | an | ja | ja |
| `profil_kacheln` | Profiles as tiles | – | liest | `profilStand` | an | ja | ja |
| `profil_lesen` | profil_lesen | `profile`* | liest | `profilAnsehen` | an | ja | ja |
| `profil_loeschen` | profil_loeschen | `profile`*, `bestaetigt`* | unumkehrbar | `profilLoeschen` | aus | ja | ja |
| `profil_mensch_fertig` | A person is no longer needed at a profile (Antwort beschrieben) | `profile`* | ändert | `profilAnsehen` | an | ja | nein |
| `profil_mensch_holen` | Ask a person to come to a running profile (CAPTCHA, login) (Antwort beschrieben) | `profile`*, `anlass`* | ändert | `profilAnsehen` | an | ja | nein |
| `profil_nach_vorn` | Bring the window of a running profile to the front | `profile`* | ändert | `profilAnsehen` | an | ja | ja |
| `profil_ohne_fenster_aus` | Switch "without window" of a profile off | `id`* | ändert | `lage` | an | ja | ja |
| `profil_pruefen` | Check a profile form input without saving | `profile`, `eingabe`* | liest | `profilAnsehen` | an | ja | ja |
| `profil_speichern` | profil_speichern | `profile`*, `eingabe`* | unumkehrbar | `profilBearbeiten` | an | ja | ja |
| `profil_starten` | profil_starten | `profile`* | ändert | `starten` | an | ja | ja |
| `profil_stoppen` | profil_stoppen | `profile`* | ändert | `starten` | an | ja | ja |
| `profile_close` | Close a profile session | `runId`* | ändert | – | an | ja | nein |
| `profile_list` | Browser profiles you may use | – | liest | `lesen` | an | ja | nein |
| `profile_open` | profile_open | `profile`*, `goal`* | ändert | `lesen` | an | ja | nein |
| `profile_stand` | profile_stand | – | liest | `profilStand` | an | ja | ja |
| `propose_workflow_repair` | Propose a repair | `runId`*, `replacement`* | ändert | `aufzeichnen` | an | ja | nein |
| `proxy_pruefen` | Check the proxy of a profile (never shows it) | `profile`*, `proxy` | liest | `profilAnsehen` | an | ja | ja |
| `record_workflow_step` | Do and record one step (acts on the portal) | `runId`*, `step`*, `operationId` | unumkehrbar | `aufzeichnen` + `lesen` oder `aufzeichnen` + `navigieren` oder `aufzeichnen` + `bedienen` | an | ja | nein |
| `recording_start` | Fordert eine Aufnahme an, in der ein MENSCH eine Seite selbst bedient | `portal`*, `goal`*, `startPath` | (ändert) | `aufzeichnen` | an | ja | nein |
| `recording_stop` | Beendet eine Aufnahme und liefert die erkannten Schritte, Eingaben und Hinweise | `recordingId`* | (ändert) | – | an | ja | nein |
| `replay_workflow` | Replay a workflow (acts on the portal) | `workflowId`*, `version`, `inputs` | unumkehrbar | `abspielen` + `bedienen` + `navigieren` | an | ja | nein |
| `seite_beschreibung` | seite_beschreibung | – | liest | `seiten` | an | ja | nein |
| `seite_loeschen` | Delete a page | `name`* | unumkehrbar | `seiten` | an | ja | ja |
| `seite_oeffnen` | Get the address of a page | `name`* | liest | `seiten` | an | ja | ja |
| `seite_referenz_anlegen` | Create the reference pages | – | ändert | `seiten` | an | ja | ja |
| `seite_schreiben` | Write or replace a page (stays in the box) | `name`*, `html`*, `titel`*, `beschreibung`, `faehigkeiten`, `eingaben` | ändert | `seiten` | an | ja | nein |
| `seiten_liste` | List the pages (reads only) | – | liest | `seiten` | an | ja | ja |
| `situation_lesen` | situation_lesen | – | liest | `lage` | an | ja | ja |
| `skript_abbrechen` | Cancel a script run | `laufId`* | ändert | – | an | ja | nein |
| `skript_ansehen` | Read a script | `name`*, `version`, `portal` | liest | `lesen` | an | ja | nein |
| `skript_entwurf` | Draft a script version | `name`*, `portal`*, `beschreibung`*, `code`*, `pfade`, `faehigkeiten`, `eingaben`, `ausgaben`, `grenzen` | ändert | `ablaufskripte` | an | ja | nein |
| `skript_liste` | List scripts | – | liest | `lesen` | an | ja | nein |
| `skript_probelauf` | Rehearse a script | `name`*, `version`, `portal`*, `eingabe`, `warteSekunden` | ändert | `ablaufskripte` + `lesen` + `navigieren` | an | ja | nein |
| `skript_pruefen` | Check a script | `name`*, `version` | ändert | `ablaufskripte` | an | ja | nein |
| `skript_schnittstelle` | How to write a script | – | liest | `lesen` | an | ja | nein |
| `skript_start` | Start an approved script (acts on the portal) | `name`*, `portal`*, `eingabe`, `warteSekunden` | unumkehrbar | `ablaufskripte` + `lesen` + `navigieren` | an | ja | nein |
| `skript_status` | Read a script run | `laufId`*, `warteSekunden` | liest | `lesen` | an | ja | nein |
| `spiel_anlegen` | Create a new world from a template | `titel`*, `vorlage` | ändert | `spiele` | an | ja | ja |
| `spiel_bearbeiten` | Ask a person to let their AI work on a world (only a request) | `id`*, `wunsch`*, `ki`* | ändert | `spiele` | an | ja | ja |
| `spiel_einlesen` | Ask the person to pick a world to import | `art` | ändert | `spiele` | an | ja | ja |
| `spiel_halten` | Close a running world | `id`* | ändert | `spiele` | an | ja | ja |
| `spiel_lesen` | Check one world again | `id`* | liest | `spiele` | an | ja | ja |
| `spiel_liste` | List the games and 3D worlds on this PC | – | liest | `spiele` | an | ja | ja |
| `spiel_starten` | Open a world in its own window | `id`*, `einstieg` | ändert | `spiele` | an | ja | ja |
| `sprachausgabe_einstellen` | Set speech output on the PC | `an`, `stimme`, `lautstaerke`, `figur`, `extern` | (ändert) | `seiten` + `zuhoeren` | an | ja | ja |
| `sprachausgabe_stand` | Read the speech output state | – | liest | `seiten` + `zuhoeren` | an | ja | ja |
| `start_workflow` | Start a recording | `portal`*, `goal`*, `inputs` | ändert | `aufzeichnen` | an | ja | nein |
| `stimme_anbieter_aendern` | Change a provider | `id`*, `felder`, `regler`, `platz` | ändert | `stimmenAnbieter` | an | ja | ja |
| `stimme_anbieter_entwurf` | File a new provider as a draft (does not speak yet) | `anbieter`* | ändert | `stimmenAnbieter` | an | ja | ja |
| `stimme_anbieter_probe` | Try an approved voice (costs characters) | `id`*, `stimme`, `text`, `hoeren` | ändert | `stimmenAnbieter` | an | ja | ja |
| `stimme_anbieter_pruefen` | Check a provider record without saving | `id`, `anbieter` | liest | `stimmenAnbieter` | an | ja | ja |
| `stimme_anbieter_stand` | List external voice providers | – | liest | `stimmenAnbieter` | an | ja | ja |
| `stimme_anbieter_stimmen` | Fetch the voices of the account | `id`* | liest | `stimmenAnbieter` | an | ja | ja |
| `stimme_klang_aendern` | Change a sound profile | `profil`, `standard`, `zuordnen` | ändert | `stimmenAnbieter` | an | ja | ja |
| `stimme_klang_stand` | Read the sound profiles | – | liest | `stimmenAnbieter` | an | ja | ja |
| `test_workflow_repair` | Test a repair (acts on the test portal) | `repairId`* | unumkehrbar | `abspielen` + `bedienen` + `navigieren` | an | ja | nein |
| `tunnel_anhalten` | Stop the phone tunnel | – | unumkehrbar | `kopplung` | an | ja | ja |
| `tunnel_entfernen` | Remove the phone tunnel | – | unumkehrbar | `kopplung` | an | ja | ja |
| `tunnel_stand` | Read the state of the phone tunnel | – | liest | `kopplung` | an | ja | ja |
| `unterhaltung_lesen` | Read one conversation | `sitzung`*, `bis` | liest | `unterhaltungenLesen` | aus | ja | ja |
| `unterhaltungen_liste` | List the conversations with Jihad | – | liest | `unterhaltungenLesen` | aus | ja | ja |
| `variable_entfernen` | Remove a variable | `name`* | unumkehrbar | `seiten` | an | ja | ja |
| `variable_setzen` | Set a variable a page asks for | `seite`*, `name`*, `wert`* | ändert | `seiten` | an | ja | ja |
| `variablen_lesen` | List variables | – | liest | `seiten` | an | ja | ja |
| `vorlage_entfernen` | Remove a template entry | `collection`*, `id`* | (ändert) | `vorlagenAendern` | an | ja | ja |
| `vorlage_speichern` | Save a template entry | `collection`*, `entry`* | (ändert) | `vorlagenAendern` | an | ja | ja |
| `vorlagen_export` | Export the templates | `all` | (ändert) | `vorlagenLesen` | an | ja | ja |
| `vorlagen_generator` | Choices of the profile generator | – | liest | `vorlagenLesen` | an | ja | ja |
| `vorlagen_import` | Import templates | `text`* | (ändert) | `vorlagenAendern` | an | ja | ja |
| `vorlagen_lesen` | Read the templates | – | liest | `vorlagenLesen` | an | ja | ja |
| `vorlagen_stimmen` | Measure the voices of this Windows | – | (ändert) | `vorlagenAendern` | an | ja | ja |
| `workflow_execute` | Spielt einen Ablauf ab, ohne Modellaufruf. waiting_approval oder waiting_human: bitte den Menschen mit gate.forThePerson und rufe danach mit runId erneut auf. deviation: sieh dir repair an. unknown_outcome: nicht wied… | `workflowId`, `version`, `inputs`, `runId`, `oneByOne` | (ändert) | `abspielen` + `bedienen` + `navigieren` | an | ja | nein |
| `workflow_repair` | Zeigt den Änderungsvorschlag zu einem abgewichenen Lauf | `runId`*, `candidate` | (ändert) | `aufzeichnen` | an | ja | nein |
| `workflow_save` | Speichert eine beendete Aufnahme als Ablauf | `recordingId`*, `goal`, `intents`, `inputNames` | (ändert) | `aufzeichnen` | an | ja | nein |
| `workflow_search` | Sucht bekannte Abläufe ohne Modellaufruf | `query`, `portal` | (ändert) | `lesen` | an | ja | nein |
| `workflow_validate` | Prüft Aufbau, Wirkungsstufen, Geheimnisfreiheit und Portalbindung eines Ablaufs oder einer Aufnahme | `workflowId`, `version`, `recordingId` | (ändert) | `lesen` | an | ja | nein |
| `zeitfenster_lesen` | Read the time window | – | liest | `einstellungenLesen` | an | ja | ja |
| `zuhoeren` | Listen for a few seconds (only when the person switched the microphone on) | `sekunden`* | ändert | `seiten` + `zuhoeren` | an | ja | nein |
| `zuhoeren_auftrag` | Read the open listening job | – | liest | `seiten` + `zuhoeren` | an | ja | ja |

### Modul-Läufer

| Werkzeug | Was es tut | Argumente | Wirkung | Braucht | Ab Werk | Im Hauptfenster | Am Handy |
|---|---|---|---|---|---|---|---|
| `abschrift_audio` | Gesprochenes in Text umschreiben (Antwort beschrieben) | `id`, `teil`, `format`, `sprache`, `ende` | liest | Fähigkeit `abschrift` | aus | nein | ja |
| `stimme_datei` | Sprachaufnahme aus Text machen (Antwort beschrieben) | `text`*, `anbieter`, `stimme`, `extern`, `ersatz` | ändert | Fähigkeit `stimme`; `modulStimme` | aus | ja | ja |
| `stimme_liste` | Stimmen, mit denen das Modul sprechen kann (Antwort beschrieben) | – | liest | Fähigkeit `stimme`; `modulStimme` | aus | ja | ja |
| `stimme_sprechen` | Text vorlesen (Antwort beschrieben) | `text`*, `anbieter`, `stimme`, `extern`, `ersatz` | ändert | Fähigkeit `stimme`; `modulStimme` | aus | ja | ja |
| `stimme_teil` | Stueck einer Sprachaufnahme holen (Antwort beschrieben) | `id`*, `teil` | liest | Fähigkeit `stimme`; `modulStimme` | aus | ja | ja |

### Jihad-Kern

| Werkzeug | Was es tut | Argumente | Wirkung | Braucht | Ab Werk | Im Hauptfenster | Am Handy |
|---|---|---|---|---|---|---|---|
| `kern_kanal_einladung` | Neue signierte Einladung; die Gegenstelle oeffnet damit einen Kanal | – | (ändert) | Fähigkeit `kanal` | aus | ja | nein |
| `kern_kanal_empfangen` | Neue Nachrichten und neu geoeffnete Kanaele abholen | – | (ändert) | Fähigkeit `kanal` | aus | ja | nein |
| `kern_kanal_ich` | Eigene Kanal-Kennung dieses Moduls (oeffentlicher Schluessel, base64url) und Postfach | – | (ändert) | Fähigkeit `kanal` | aus | ja | nein |
| `kern_kanal_liste` | Offene Kanaele mit Name, Sicherheitsnummer und Pruefstand | – | (ändert) | Fähigkeit `kanal` | aus | ja | nein |
| `kern_kanal_oeffnen` | Kanal zu einer Einladung oeffnen (Ende-zu-Ende, post-quanten) | `einladung`*, `name` | (ändert) | Fähigkeit `kanal` | aus | ja | nein |
| `kern_kanal_pruefen` | Merkt, ob der Mensch die Sicherheitsnummer mit der Gegenstelle verglichen hat | `kanal`*, `geprueft`* | (ändert) | Fähigkeit `kanal` | aus | ja | nein |
| `kern_kanal_schliessen` | Kanal schliessen und seine Schluessel loeschen | `kanal`* | (ändert) | Fähigkeit `kanal` | aus | ja | nein |
| `kern_kanal_senden` | Text verschluesselt ueber den Kanal senden | `kanal`*, `text`* | (ändert) | Fähigkeit `kanal` | aus | ja | nein |
| `kern_nutzerbild_gewichten` | Wie gut mehrere Merkmale zusammen zu dem passen, was der Mensch diesem Modul freigegeben hat: eine Stufe von 0 bis 3, ohne Text und ohne Grund | `merkmale`* | (ändert) | Fähigkeit `nutzerbild` | aus | ja | nein |
| `kern_nutzerbild_lesen` | Was der Mensch diesem Modul aus „Ueber mich“ freigegeben hat: je Eintrag Kategorie, Art, Text und ob das Modul ihn anderen zeigen darf | – | (ändert) | Fähigkeit `nutzerbild` | aus | ja | nein |

### Jihad-Kern (Leitung)

| Werkzeug | Was es tut | Argumente | Wirkung | Braucht | Ab Werk | Im Hauptfenster | Am Handy |
|---|---|---|---|---|---|---|---|
| `kern_leitung_obs_senden` | Erlaubte Befehle an OBS Studio, in Reihenfolge; beim ersten Fehler ist Schluss | `schritte`*, `bildgenau` | (ändert) | Fähigkeit `leitung_obs` | aus | ja | ja |
| `kern_leitung_obs_stand` | Stand von OBS Studio: verbunden oder nicht, und was dort gerade laeuft | – | (ändert) | Fähigkeit `leitung_obs` | aus | ja | ja |

### Connector (nur Module)

| Werkzeug | Was es tut | Argumente | Wirkung | Braucht | Ab Werk | Im Hauptfenster | Am Handy |
|---|---|---|---|---|---|---|---|
| `modul_aktionen` | Aktionen anderer Module (Antwort beschrieben) | – | liest | – | an | ja | nein |
| `modul_rufen` | Aktion eines anderen Moduls | `modul`*, `werkzeug`*, `args` | ändert | – | an | ja | nein |
