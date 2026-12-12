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

| Code | Name im SDK | Bedeutung |
|---|---|---|
| `-5` | `speicher::code::NICHT_GEFUNDEN` | Schlüssel nicht vorhanden (`lesen` gibt `None`) |
| `-6` | `speicher::code::VOLL` | Speicher wäre größer als `speicherJeModulBytes` |

Außerdem gelten `-1` bis `-4` aus der Tabelle der Rufcodes. Ein Modul für ABI 3 darf die Speicher-Importe nicht
benutzen; der Host lehnt es dann beim Laden ab. Jeder Zugriff darf mit dem Host sprechen, zählt aber nicht gegen
`rufeJeEreignis`.
