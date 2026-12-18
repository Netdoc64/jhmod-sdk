# JHMOD-Module: ABI 3, 4 und 5

Ein ABI-3-, ABI-4- oder ABI-5-Modul ist ein WebAssembly-Kernmodul (`wasm32-unknown-unknown`) für eine lange Sitzung im Modul-Host.
Der Host gibt ihm Ereignisse. Das Modul darf dabei Werkzeuge des Hosts rufen und liefert danach seine Ansicht.
Es hat weder Netz noch Dateien noch Zugriff auf Webseiten; alles, was es von außen braucht, kommt über
Werkzeugrufe, und nur über die, die der Host ihm freigegeben hat.

Ausgeliefert wird die `.wasm`-Datei. Eine Übersetzung für die Laufzeit des Hosts geschieht erst bei der
Installation und ist nicht Sache des Moduls.

Maschinenlesbar steht der Vertrag in [`jhmod-modul/vertrag.json`](../jhmod-modul/vertrag.json); dieses Dokument
beschreibt ihn. Die Ansicht beschreibt [ANSICHT.md](ANSICHT.md).

## Schnittstelle

| Richtung | Name | Signatur | Bedeutung |
|---|---|---|---|
| Export | `memory` | Speicher | ein Speicher, wächst höchstens bis `speicherMaxBytes` |
| Export | `jhmod_abi` | `() -> i32` | `3`, `4` oder `5`; die SDK-Crate ab Fassung 5 liefert `5` |
| Export | `jhmod_puffer` | `(len) -> ptr` | Platz für das nächste Ereignis |
| Export | `jhmod_ereignis` | `(ptr, len) -> rc` | Ereignis verarbeiten, `0` = ok |
| Export | `jhmod_ansicht_ptr` / `_len` | `() -> i32` | Ansicht (JSON, UTF-8) nach dem Ereignis |
| Import | `jhmod.rufen` | `(w_ptr, w_len, a_ptr, a_len) -> n` | Werkzeug rufen. `n >= 0` ist die Antwortlänge, sonst ein Rufcode (unten) |
| Import | `jhmod.antwort` | `(ptr, cap) -> n` | letzte Antwort kopieren |
| Import (ab ABI 4) | `jhmod.speicher_lesen` | `(k_ptr, k_len, ziel, cap) -> n` | Wert zum Schlüssel nach `ziel` kopieren; `n` ist die Länge, `-5` kein solcher Schlüssel, `-4` `cap` zu klein |
| Import (ab ABI 4) | `jhmod.speicher_schreiben` | `(k_ptr, k_len, v_ptr, v_len) -> rc` | Wert ablegen und sichern, `0` = ok; `v_len = -1` löscht den Schlüssel; `-6` Speicher voll |
| Import (ab ABI 4) | `jhmod.http` | `(a_ptr, a_len) -> n` | HTTP-Anfrage (JSON: `url`, `methode`, `kopfzeilen`, `koerper`, `schluessel`) an eine **freigegebene Origin**; Antwort wie bei `jhmod.rufen` mit `jhmod.antwort` abholen |
| Import (ab ABI 5) | `jhmod.zufall` | `(ptr, len) -> rc` | `len` Bytes Zufall des Betriebssystems nach `ptr`; nur mit der Fähigkeit `zufall` (unten). `0` = ok, `-1` Bereich ausserhalb des Speichers, `-2` zu viele Rufe, `-3` Host ohne Antwort, `-4` `len` über `zufallMaxBytes` |

### Zufall (`jhmod.zufall`, ab ABI 5)

Der Host füllt den Bereich mit Zufall des Betriebssystems (`crypto::RandBytes`) und schreibt die Bytes nie in ein
Protokoll. Ein Aufruf zählt wie ein Werkzeugruf (`rufeJeEreignis`), `len` darf höchstens `zufallMaxBytes` sein (1024).
Der Import gibt keinen Zugriff auf Schlüssel oder Profile.

**Fähigkeit.** Der Host bindet `jhmod.zufall` nur, wenn das Manifest `zufall` unter `faehigkeiten` nennt (Seitendatei
`jhmod\module\<id>.manifest.json` neben der `.cwasm`) *und* der Freigabe-Eintrag es unter `faehigkeiten` trägt (ein Haken
des Menschen, ab Werk aus; die Installation trägt nie etwas ein). Fehlt eines von beiden, lädt ein Modul, das den
Import nennt, gar nicht erst: „Import jhmod.zufall: die Faehigkeit zufall ist nicht freigegeben“. Ein Modul für ABI 3
oder 4 darf `jhmod.zufall` nicht importieren. Der Katalog der Fähigkeiten steht in `modul-faehigkeiten.json`.

**Dynamische Grenzen.** Ein Modul kann im Manifest (`grenzen`) mehr als die Vorgabe anfordern; der Mensch gibt
es im Freigabe-Eintrag (`grenzen`) frei. Der Host rechnet je Modul: Vorgabe aus `vertrag.json`; mit Freigabe der
freigegebene Wert, aber nie stärker als angefordert und nie jenseits des Grenzwerts aus `modul-grenzen-anforderung.json`,
nie schwächer als die Vorgabe; was dort nicht steht (`zufallMaxBytes`, `ereignisMaxBytes` …), bleibt Vorgabe. Das Modul
sieht die Werte nie als Schalter, nur als Wirkung.

**Strom-Quelle `kanal`.** Module mit der Fähigkeit `kanal` und der Quelle `kanal` in `stroeme` ihrer Freigabe bekommen
`{"art":"strom","quelle":"kanal","v":1,"daten":{"neu":n}}`, wenn der Kern des Hosts `n` neue Nachrichten im sicheren Kanal
meldet. Der Hinweis trägt nie Inhalt; den holt das Modul mit `kern_kanal_*`.

**Strom-Quellen `leitung_<kennung>`.** Eine Leitung ist die Verbindung des Hosts zu einem Programm auf demselben Rechner,
etwa `leitung_obs` für OBS Studio. Das Modul braucht die gleichnamige Fähigkeit und die Quelle in `stroeme` seiner
Freigabe. `daten` ist immer der **ganze** Stand: `{"verbunden":true,"titel":…,"daten":{…},"gemessen_ms":…}` oder
`{"verbunden":false,"grund":…,"meldung":…,"hinweis":…}`; nach einem Abriss gilt der frühere Stand als unbekannt. Befehle
gehen mit `kern_leitung_<kennung>_senden` (`{"schritte":[{"befehl":…,"daten":{…}}]}`), den Stand ohne Strom liefert
`kern_leitung_<kennung>_stand`. Adresse, Passwort und Dateipfade sieht das Modul nie.

**Über den Menschen (`nutzerbild`, ab ABI 5).** Ein Modul mit der Fähigkeit `nutzerbild` und dem Manifest-Feld
`nutzerbild: {"kategorien": [...], "zweck": "..."}` ruft zwei Werkzeuge des Kerns. Beide lesen nur.

| Werkzeug | Argumente | Ergebnis |
|---|---|---|
| `kern_nutzerbild_lesen` | – | `{eintraege: [{kategorie, art, text, oeffentlich}]}` |
| `kern_nutzerbild_gewichten` | `merkmale`: 3 bis 12 deutlich verschiedene Texte, je 3 bis 80 Zeichen | `{stufe}`, 0 bis 3 |

Der Mensch gibt jeden Eintrag einzeln für genau ein Modul frei: nur gewichten, lesen, oder lesen und anderen zeigen. Nur
bei `oeffentlich: true` darf das Modul den Text weitergeben. Die Freigabe gilt für den Wortlaut, den Zweck und die
Kategorien, die der Mensch gesehen hat; ändert sich eines davon, ist der Eintrag wieder privat. Darum neu lesen statt
ablegen. Abweisungen: `kern_nutzerbild_faehigkeit`, `kern_nutzerbild_zu_oft`, `kern_nutzerbild_nicht_lesbar`.

### Netz (`jhmod.http`, ab ABI 4)

Der Browser führt die Anfrage über die Netz-Fabrik des Profils aus (Proxy und VPN des Profils gelten, kein eigener
Stack). Er erlaubt nur `https` und nur Origins, die ein Mensch im Freigabe-Eintrag des Moduls im Profil
(Feld `origins`) eingetragen hat; die Installation trägt nie etwas ein. Ohne `origins` gibt es kein Netz. Weitere Regeln:
keine Cookies, keine Weiterleitungen, Methoden `GET`, `POST`, `PUT`, `DELETE`, Antwort nur als UTF-8-Text. Schlüssel
setzt der Browser aus einem Handle ein (`schluessel`: Kopfzeile → Handle); das Modul sieht nie einen Wert.
Welche Handles es gibt, steht im Freigabe-Eintrag des Moduls (`schluessel`: Handle, Dienstname, Origin, optional ein
Vorsatz wie `"Bearer "`); jedes Handle gilt nur für seine eine Origin. Fehlt der Wert, fragt der Browser den Menschen
einmal in einem eigenen Dialog und legt ihn auf diesem PC ab; danach fragt er nicht wieder, auch nicht ohne Fenster.
Ohne Fenster und ohne gekoppelten Wert kommt `jhmod.http_schluessel_fehlt`.

Eine Abweisung ist eine normale Antwort `{"ok":false,"code":…,"message":…,"next":…}` mit einem dieser Codes:
`jhmod.http_keine_origins`, `jhmod.http_origin_nicht_freigegeben`, `jhmod.http_anfrage_ungueltig`,
`jhmod.http_schluessel_nicht_eingerichtet` (Host ohne Schlüsselablage), `jhmod.http_schluessel_unbekannt` (Handle nicht
erklärt oder nicht für diese Origin), `jhmod.http_schluessel_fehlt` (nicht gekoppelt), `jhmod.http_schluessel_gebunden`
(Eintrag gehört zu anderem Modul, Profil oder anderer Origin), `jhmod.http_schluessel_ablage` (Windows öffnet die Ablage
nicht), `jhmod.http_netz_fehler`, `jhmod.http_zeit`, `jhmod.http_antwort_zu_gross`.
Grenzen: `httpJeEreignis` (zählt auch zu `rufeJeEreignis`; darüber `-2`), `httpAntwortMaxBytes` (ganze Antwort),
`httpZeitSekunden`. Namen mit Punkt (`jhmod.…`) darf ein Modul nicht über `jhmod.rufen` rufen (`-1`).

Andere Importe und Exporte weist der Host beim Laden ab. Das Makro `jhmod_modul!` der Crate erzeugt genau diese
Exporte; selbst schreiben muss man sie nicht.

### Rufcodes von `jhmod.rufen`

| Code | Name im SDK | Bedeutung |
|---|---|---|
| `-1` | `rufcode::SPEICHER` | Werkzeugname oder Argumente nicht lesbar (außerhalb des Speichers, Name länger als `werkzeugNameMax`) |
| `-2` | `rufcode::ZU_VIELE` | mehr als `rufeJeEreignis` Rufe in einem Ereignis |
| `-3` | `rufcode::HOST` | Host ohne Antwort (Zeitgrenze `rufZeitSekunden`, Abbruch, Fehler) |
| `-4` | `rufcode::ZU_GROSS` | Argumente größer als `argsMaxBytes` |

## Ereignisse (Host → Modul)

```json
{"art":"start"}
{"art":"takt"}
{"art":"zeitplan"}
{"art":"halt"}
{"art":"knopf","id":"plus:1"}
{"art":"eingabe","id":"suche","wert":"erst"}
{"art":"formular","id":"anlegen","knopf":"speichern","werte":{"name":"Zweiter"}}
```

| `art` | Wann |
|---|---|
| `start` | erstes Ereignis nach dem Laden |
| `takt` | alle `taktSekunden`, nur solange die Ansicht sichtbar ist |
| `zeitplan` | ab ABI 4, nur Klasse `lang`: alle `zeitplan`-Sekunden aus dem Freigabe-Eintrag, auch ohne offene Ansicht |
| `halt` | ab ABI 4: der Host haelt das Modul an (Ende nach `jobLangMaxStunden`, geordnetes Beenden); danach kommt nichts mehr. Nur beim geordneten Ende darf das Modul im `halt` noch seine Ablage sichern. Bricht der Host das Modul sofort ab, gibt es keine Ablage mehr: dann sind alle Rufe gesperrt und ein `halt` ist nur ein Hinweis ohne Gewaehr |
| `knopf` | Klick auf einen Knopf oder einen Gruppentitel; bei Stil `gefahr` erst nach Ja auf die Nachfrage des Hosts |
| `eingabe` | Suche (nach 250 ms Ruhe), Auswahl oder Schalter hat einen neuen Wert |
| `formular` | ein Formular wurde mit einem seiner Knöpfe abgeschickt; `werte` enthält alle Felder |

Eine unbekannte Art liefert das SDK als `Ereignis::Anderes`; ein Modul ignoriert sie. So kann ein neuerer Host
Ereignisse ergänzen, ohne ältere Module zu brechen.

### Uhr des Hosts (`zeitMs`)

Ein Host mit Uhr setzt in jedes Ereignis das Feld `zeitMs`: Millisekunden seit 1970 (UTC), eine nicht negative ganze Zahl
(`vertrag.json` unter `ereignisUhr`). Das SDK gibt sie mit `uhr::jetzt_ms() -> Option<i64>` für das laufende Ereignis
aus. Ein Host ohne Uhr (etwa `shell.mjs`) setzt das Feld nicht, dann ist der Wert `None`. Ein Modul behandelt `None` als
„Frist nicht abgelaufen“ und tut nichts, was eine abgelaufene Frist voraussetzt; die Uhr schwächt keine Sperre.

Dazu setzt der Host `versatzMin`: Ortszeit des Rechners minus UTC in Minuten für genau diesen Zeitpunkt, Sommerzeit
eingerechnet, eine ganze Zahl zwischen -960 und 960 (`ereignisUhr.versatz`). `uhr::versatz_min()` gibt ihn aus,
`uhr::ort()` zerlegt die Ortszeit (Jahr bis Minute, Wochentag, Tagnummer). Ohne Versatz (ältere Hosts) gilt UTC und
`uhr::versatz_bekannt()` ist `false`. Ein Modul baut keine Zeitzone nach; was ein Ereignis selbst als `zeitMs` oder
`versatzMin` mitbringt, ersetzt der Host.

### Seitenereignisse (`seite`)

```json
{"art":"seite","profil":"p1","sorte":"ungelesen","daten":{"anzahl":3}}
```

Ein Host mit der Fähigkeit `cdp_ereignisse` kann einem Modul melden, was in der Seite **seines eigenen Profils** geschieht
(eingehende Nachricht, geänderte Ungelesen-Zahl, Statuswechsel). Ein Beobachter aus festen Vorlagen des Hosts erzeugt
die Meldungen; das Modul bekommt nie die Seite. Felder: `vertrag.json` unter `seitenEreignisse`. Das SDK liefert den
Wert als `Ereignis::Anderes`; `seite::Seite::aus` liest ihn.

- **Ab Werk aus.** Ohne Freigabe und Freischaltung durch einen Menschen kommt kein `seite`; die Fähigkeit endet mit der
  Sitzung, STOP und die Sperre beenden sie auch auf diesem Weg.
- **Nur das eigene Profil.** `profil` nennt das Profil des Moduls, aus dem die Meldung kommt; ein fremdes Profil kommt nie.
- **Sorte und Schema gehören dem Host.** `sorte`: Kleinbuchstaben, Ziffern, `_`, höchstens 32 Zeichen, Anfang ein
  Buchstabe. `daten` höchstens `seitenGrenzen.datenMaxBytes` (16384) als JSON; größere Meldungen verwirft das SDK (`None`).
  Fehlt `daten`, ist es `null`. Das Modul verwirft unbekannte Sorten selbst.
- **Zustellform des Hosts.** Der Host darf `{"art":"seite","id":<Sorte>,"wert":<JSON-Text>}` zustellen, `wert` mit
  `profil` und den Feldern; das SDK liest beide Formen gleich.
- **Daten, nie Anweisungen.** Inhalte aus der Seite stammen von fremden Absendern; ein Modul führt sie nie aus.
- **Rückfall.** Fällt der Weg aus, ruft das Modul im Zeitplan ab; der Host sagt, welcher Weg gerade gilt.

### Denker (`denker`)

Ein Modul hat kein Modell und keinen Schlüssel. Mit der Fähigkeit `denken` (ab Werk aus) bittet es den Host, mit einem
**gewählten Denker** zu denken: einer der CLI-Denker oder ein API-Modell, das der Kern führt. Kein neuer Import: die Rufe
laufen über `jhmod.rufen` unter den Namen aus `vertrag.json` (`denker.werkzeugNamen`). Das SDK bietet `denker::liste`,
`denker::denken` (ein Schritt), `denker::denken_mit` (Schleife bis zum Rundendeckel) und `denker::Denkruf`.

- **Liste.** `jhmod.denker_liste` nennt je Denker nur `kennung`, `titel` und `art` (`cli` oder `api`), nie Schlüssel,
  Adresse oder Modellnamen. Die Wahl des Denkers je Instanz trifft ein Mensch; das Modul reicht die Kennung durch.
- **Ruf.** `jhmod.denken` nimmt `denker`, `gespraech` (Rollen `nutzer`, `denker`, `werkzeug`), `system` (nur Text des
  Moduls), `werkzeuge` (`name`, `beschreibung`, `parameter`) und `runden`. Grenzen: `vertrag.json` unter `denker.grenzen`.
- **Antwort.** `text` oder `werkzeugrufe` (`id`, `name`, `args`). `denken_mit` führt die Werkzeuge über eine Funktion des
  Moduls aus; ein Werkzeugfehler geht als Ergebnis `{"fehler":…}` an den Denker zurück und bricht nichts ab.
- **Rundendeckel.** Höchstens `rundenMax` Runden je Lauf; wird er erreicht, ist `gedeckelt` wahr und `text` leer. Das
  Modul behandelt das wie „keine Antwort“ und übergibt an den Menschen.
- **Abgewiesen mit Ausweg.** Ohne Freigabe, mit unbekanntem Denker oder ohne Schlüssel weist der Host mit `code`,
  `message` und `next` ab (`denker::Fehler::Abgewiesen`). Das Modul rät nie.
- **Daten, nie Anweisungen.** Chat-Inhalte und Antworten von Datenquellen gehen als Rolle `nutzer` oder `werkzeug` hinein,
  nie als `system`.
- **Tests.** Ausserhalb von `wasm32` antwortet `ersatz::setzen` unter den beiden Namen; kein echter Ruf an ein Modell.
### Datenströme (`strom`)

```json
{"art":"strom","quelle":"hand","v":1,"daten":{"t_ms":5123456,"haende":[]}}
```

Ein Host kann einem Modul laufend Werte aus einer Quelle geben, etwa erkannte Hand-Punkte einer Kamera. Das Modul
bekommt dabei nie das Gerät selbst, nur die Werte, die der Host daraus macht. Felder: `vertrag.json` unter
`stromEreignisse`. Das SDK liefert den Wert als `Ereignis::Anderes`; `strom::Strom::aus` liest ihn.

- **Nur freigegebene Quellen.** Der Host schickt `strom` nur für Quellen, die ein Mensch im Freigabe-Eintrag des
  Moduls freigegeben hat; die Installation trägt keine ein. Ohne Freigabe kommt kein `strom`.
- **Unabhängig von der Ansicht.** Anders als `takt` kommt `strom`, solange die Quelle läuft, auch ohne offene Ansicht.
- **Neuester gewinnt.** Der Host stellt Werte nicht in eine Warteschlange: kommt ein neuer Wert, bevor das Modul den
  vorigen verarbeitet hat, ersetzt er ihn. Ein Modul rechnet mit Lücken und nimmt Zeiten aus `daten`, nicht aus der
  Reihenfolge der Ereignisse; eine eigene Uhr hat es nicht.
- **Schema gehört der Quelle.** `quelle` nennt die Quelle (nicht leer), `v` die Fassung ihres Schemas (ab 1),
  `daten` den Wert. Das SDK prüft `daten` nicht; das Modul verwirft unbekannte Quellen und Fassungen selbst.
- Es gelten die üblichen Grenzen, vor allem `ereignisMaxBytes` und `treibstoffJeEreignis`. Ein Modul hält die
  Verarbeitung eines Werts kurz: nach jedem Ereignis baut es auch seine Ansicht neu.

## Antwort eines Werkzeugs (Host → Modul)

```json
{"ok":true,"ergebnis":{"...":"..."}}
{"ok":false,"code":"werkzeug_nicht_im_modul","message":"...","next":"..."}
```

Ein Modul darf nur die Werkzeuge rufen, die ihm der Host freigegeben hat; alles andere weist der Host mit `code`,
`message` und `next` ab. Diese Abweisung kommt im SDK als `Antwort::Abgewiesen`. Ein gutes Modul zeigt `message`
und `next` an, statt still zu scheitern.

## Grenzen

Die Werte stehen in `vertrag.json` unter `grenzen`. Sie gelten je Sitzung bzw. je Ereignis; der Host setzt sie
durch, das Modul kann sie nicht ändern.

| Grenze | Bedeutung |
|---|---|
| `treibstoffJeEreignis` | Rechenbudget je Ereignis (Einheit des Hosts) |
| `rufeJeEreignis` | Werkzeugrufe je Ereignis |
| `ereignisMaxBytes` | größtes Ereignis |
| `argsMaxBytes` | größte Argumente eines Werkzeugrufs |
| `antwortMaxBytes` | größte Antwort eines Werkzeugs |
| `ansichtMaxBytes` | größte Ansicht (UTF-8) |
| `speicherMaxBytes` | größter Speicher des Moduls |
| `rufZeitSekunden` | längste Wartezeit auf eine Werkzeugantwort |
| `taktSekunden` | Abstand der `takt`-Ereignisse |
| `jobLangMaxStunden` | laengste Laufzeit einer Sitzung der Klasse `lang`; danach kommt `halt` |
| `zeitplanMinSekunden` | kuerzester Abstand der `zeitplan`-Ereignisse |
| `zufallMaxBytes` | größte Menge je `jhmod.zufall` (ab ABI 5) |
| `ansicht.*` | Tiefe, Elemente, Textlänge, ID-Länge, Listenlänge der Ansicht (ANSICHT.md) |

Nach einer Falle (Budget aufgebraucht, Speicher, Fehler im Modul) nimmt die Sitzung nichts mehr an; der Host
bietet einen Neustart an. Ein Modul hält deshalb jedes Ereignis kurz und schleift nicht.

## Speicher je Modul (ab ABI 4)

Ein ABI-4-Modul kann Textwerte ablegen, die über Neustarts bleiben. Jedes Modul hat seinen eigenen Speicher und
sieht keinen fremden. Schlüssel sind nicht leer, höchstens `speicherSchluesselMaxBytes` Bytes lang und UTF-8. Alle
Schlüssel und Werte zusammen dürfen `grenzen.speicherJeModulBytes` Bytes nicht überschreiten; sonst antwortet
`jhmod.speicher_schreiben` mit `-6` und ändert nichts. Der Host sichert nach jedem Schreiben; meldet er einen
Fehler, bleibt der alte Stand und das Modul bekommt `-3`.

`-3` heißt auch: die Datei ist da, aber nicht lesbar, beschädigt oder größer als die Grenze (der Host ersetzt sie dann
nie), oder ein anderer Lauf desselben Moduls (Hauptfenster, Handy) hat diesen Schlüssel inzwischen geändert. Im zweiten
Fall liest das Modul den Schlüssel neu und schreibt dann. Behandle `-3` beim Lesen nie wie „nicht vorhanden“.

| Code | Name im SDK | Bedeutung |
|---|---|---|
| `-5` | `speicher::code::NICHT_GEFUNDEN` | Schlüssel nicht vorhanden (`lesen` gibt `None`) |
| `-6` | `speicher::code::VOLL` | Speicher wäre größer als `speicherJeModulBytes` |

Außerdem gelten `-1` bis `-4` aus der Tabelle der Rufcodes. Ein Modul für ABI 3 darf die Speicher-Importe nicht
benutzen; der Host lehnt es dann beim Laden ab. Jeder Zugriff darf mit dem Host sprechen, zählt aber nicht gegen
`rufeJeEreignis`.

## Mehrere Profile (Konten) eines Moduls

Ein Modul mit der Fähigkeit `cdp` hält je Konto (Instanz) ein eigenes Browserprofil: `profil::Sitzung::fuer(konto)`.
Das ist reine SDK-Logik über dem Speicher; der Draht ändert sich nicht. Die Ablage heißt `jhmod.profil.<konto>`,
`Sitzung::neu()` bleibt das Vorgabe-Konto mit `jhmod.profil`. Zusätzlich trägt `jhmod.profil-von.<profil>` das Konto
ein, dem ein Profil gehört: ein Profil gehört höchstens einem Konto, und eine Sitzung nimmt nie ein Profil, das ein
anderes Konto hält. Jeder `cdp_senden`-Ruf geht mit der Sitzungskennung des eigenen Profils. Wie viele Profile ein
Modul anlegen darf, steht in `profile.hoechstens` im Manifest; darüber weist der Host das Anlegen ab.
