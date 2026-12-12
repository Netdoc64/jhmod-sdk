# Bauplan für Coding-Agenten: JHMOD-Modul `{{project-name}}`

Diese Datei ist für dich, den Coding-Agenten (Claude Code, Codex, Gemini CLI). Der Mensch, mit dem du sprichst,
muss weder Rust noch WebAssembly kennen. Er sagt, was das Modul tun soll; du baust es nach diesem Plan, prüfst es
und erklärst ihm das Ergebnis in einfachen Worten.

Quelle aller Zahlen und Namen ist der Vertrag des SDK, `jhmod-modul/vertrag.json` im Repo `jhmod-sdk` (in der Crate
als `jhmod_modul::VERTRAG`). Beschreibung: `docs/ABI3.md` und `docs/ANSICHT.md` dort. Steht hier etwas anderes als im
Vertrag, gilt der Vertrag. Erfinde keine Felder, Ereignisse, Werkzeuge oder Grenzen.

## Was ein Modul ist

Ein Modul ist ein kleines WebAssembly-Programm (`wasm32-unknown-unknown`), das in einem Modul-Host läuft:

1. Der Host schickt ein **Ereignis** (Start, Klick auf einen Knopf, Eingabe, Formular …).
2. Das Modul ändert seinen Zustand und darf dabei **Werkzeuge des Hosts** rufen.
3. Danach liefert es seine **Ansicht** als JSON mit festem Wortschatz. Der Host zeichnet sie; freies HTML, Skripte
   und Stile gibt es nicht.

Ausgeliefert werden die `.wasm`-Datei und das Manifest `jhmod.json`. Übersetzen für die Laufzeit des Hosts,
Installieren und Freigeben sind Sache des Hosts und eines Menschen, nicht des Moduls.

## Was ein Modul nicht kann

- **Kein eigenes Netz.** Ins Netz nur mit `jhmod_modul::http`, nur `https`, nur zu Origins, die das Manifest unter
  `origins` beantragt und ein Mensch am Host freigegeben hat. Keine Cookies, keine Weiterleitungen.
- **Keine Dateien, kein Betriebssystem, keine Webseiten.** Alles von außen kommt über Werkzeugrufe, und nur über
  die, die das Manifest unter `werkzeuge` nennt und der Host freigibt.
- **Keine Geheimnisse als Wert.** Ein Token oder API-Schlüssel steht nie im Code oder im Manifest. Bei `http` nennt
  das Modul nur ein Handle (`Anfrage::schluessel`); der Host setzt den Wert ein und fragt den Menschen danach.
- **Keine Rechte.** Weder das Manifest noch die KI-Karte noch ein `schalter` in der Ansicht geben Rechte. Ob ein
  Werkzeug, eine Origin, eine Fähigkeit oder eine höhere Grenze gilt, entscheidet allein ein Mensch am Host.
- **Keine Uhr, keine Threads, keine Endlosschleifen.** Jedes Ereignis hat ein Rechenbudget; danach nimmt die Sitzung
  nichts mehr an. Zeit kommt nur über Ereignisse (`takt`, `zeitplan`) oder aus Daten des Hosts.

Wenn der Wunsch des Menschen eines davon braucht: sag ihm das ehrlich und bau, was innerhalb dieser Grenzen geht.
Bau keinen Umweg.

## Vom Wunsch zum fertigen Modul

1. **Wunsch klären.** Frag nach: Was soll man sehen? Welche Knöpfe, Listen, Formulare? Woher kommen Daten (nur vom
   Menschen eingegeben, von einem Werkzeug des Hosts, aus dem Netz)? Soll es ohne offenes Fenster laufen (Klasse
   `lang` mit Zeitplan)? Soll eine KI es bedienen können (KI-Karte)?
2. **Werkzeugrechner prüfen** (einmal je Rechner). Gebraucht werden `cargo` und das Ziel `wasm32-unknown-unknown`:

   ```
   cargo --version
   rustc --print target-libdir --target wasm32-unknown-unknown
   ```

   Der zweite Befehl nennt einen Ordner. Gibt es ihn, ist das Ziel da, und du machst mit Schritt 3 weiter. Fehlt er:
   - mit `rustup`: `rustup target add wasm32-unknown-unknown`;
   - ohne `rustup` (der Befehl ist unbekannt, Rust kam als eigenes Paket): Das ist kein Fehler. Sag dem Menschen, dass das
     Ziel fehlt; er ergänzt es dort, woher sein Rust kommt.

   Fehlt `cargo` ganz, sag auch das dem Menschen: Manche Hosts bieten ein passendes Rust an, sonst gibt es `rustup` beim
   Rust-Projekt. Installiere nie von dir aus ein Rust oder `rustup`.

3. **Zustand bauen.** In `src/lib.rs` ist `MeinModul` der Zustand. Er bleibt über alle Ereignisse einer Sitzung
   erhalten. Was einen Neustart überleben soll, legt das Modul mit `jhmod_modul::speicher` ab (siehe unten).
4. **Ereignisse verarbeiten** in `fn ereignis(&mut self, e: Ereignis)`. Jede Knopf-`id` deiner Ansicht kommt hier
   als `Ereignis::Knopf { id }` an. Halte jedes Ereignis kurz.
5. **Ansicht bauen** in `fn ansicht(&self) -> Ansicht`: `Ansicht::neu(titel)`, dann Elemente in `leiste` (oben),
   `inhalt` (Hauptteil) und optional `dialog`. IDs eindeutig über die ganze Ansicht.
6. **Werkzeuge rufen**, falls nötig: `werkzeug(name, &json!({...}))` gibt `Antwort::Ok`, `Antwort::Abgewiesen`
   oder `Antwort::Fehler`. Zeig bei einer Abweisung `message` und `next` an, statt still zu scheitern.
7. **Exporte erzeugen** mit dem Makro am Ende von `src/lib.rs`: `jhmod_modul!(MeinModul, MeinModul::default(), abi = 4);`
   Selbst schreiben musst du keine Exporte.
8. **Manifest `jhmod.json` ausfüllen** (Tabelle unten). `abi` im Manifest und `abi = …` im Makro müssen gleich sein.
9. **KI-Karte** (`ki` im Manifest und `ki.md`) ausfüllen oder ganz weglassen (Abschnitt KI-Karte).
10. **Tests schreiben** (`#[cfg(test)]`, Werkzeugantworten mit `jhmod_modul::ersatz::setzen`) und **prüfen**
    (Abschnitt Prüfen). Erst wenn alles grün ist, ist das Modul fertig.
11. **Dem Menschen sagen**, was er am Host freigeben muss: jedes Werkzeug aus `werkzeuge`, jede Origin aus
    `origins`, jede Fähigkeit aus `faehigkeiten`, jede Grenze aus `grenzen`.

### Gerüst

Die Vorlage bringt ein lauffähiges Gerüst mit. Das Wichtigste daraus:

```rust
use jhmod_modul::ansicht::{hinweis, knopf, text, Ansicht, Ton};
use jhmod_modul::{jhmod_ki, jhmod_modul, json, werkzeug, Antwort, Ereignis, Modul};

jhmod_ki!("../ki.md"); // nur mit KI-Karte; sonst Zeile und ki.md weglassen

#[derive(Debug, Default)]
pub struct MeinModul {
    klicks: u32,
    meldung: Option<(Ton, String)>,
}

impl Modul for MeinModul {
    fn ereignis(&mut self, e: Ereignis) {
        match e {
            Ereignis::Knopf { id } if id == "klick" => self.klicks += 1,
            Ereignis::Knopf { id } if id == "laden" => {
                self.meldung = Some(match werkzeug("beispiel_stand", &json!({})) {
                    Antwort::Ok(v) => (Ton::Ok, v.to_string()),
                    Antwort::Abgewiesen { message, next, .. } => {
                        (Ton::Warnung, next.map_or(message.clone(), |n| format!("{message} — {n}")))
                    }
                    Antwort::Fehler(f) => (Ton::Fehler, f),
                });
            }
            _ => {} // unbekannte Ereignisse ignorieren
        }
    }

    fn ansicht(&self) -> Ansicht {
        let mut a = Ansicht::neu("Mein Modul");
        a.leiste.push(knopf("klick", "Klick").haupt().wert());
        a.leiste.push(knopf("laden", "Laden").wert());
        if let Some((ton, t)) = &self.meldung {
            a.inhalt.push(hinweis(t.clone(), *ton, None));
        }
        a.inhalt.push(text(format!("{} Klicks", self.klicks), Ton::Normal));
        a
    }
}

jhmod_modul!(MeinModul, MeinModul::default(), abi = 4);
```

`beispiel_stand` ist ein Platzhalter. Welche Werkzeuge es gibt, legt der Host fest. Kennst du den Namen nicht, frag
den Menschen oder lass den Werkzeugruf weg. Rate keinen Namen.

## Schnittstelle zum Host

Das Makro `jhmod_modul!` erzeugt genau diese Exporte. Andere Exporte oder Importe weist der Host beim Laden ab.

| Export | Was er tut |
|---|---|
| `memory` | Speicher des Moduls |
| `jhmod_abi` | meldet die ABI (3, 4 oder 5) |
| `jhmod_puffer` | Platz für das nächste Ereignis |
| `jhmod_ereignis` | Ereignis verarbeiten |
| `jhmod_ansicht_ptr` | wo die Ansicht liegt |
| `jhmod_ansicht_len` | wie lang die Ansicht ist |

Die Importe benutzt du nie direkt, sondern über die Crate:

| Import | Ab ABI | In der Crate |
|---|---|---|
| `jhmod.rufen` | 3 | `werkzeug(name, &args)` |
| `jhmod.antwort` | 3 | (intern, holt die Antwort ab) |
| `jhmod.speicher_lesen` | 4 | `speicher::lesen(schluessel)` |
| `jhmod.speicher_schreiben` | 4 | `speicher::schreiben(schluessel, wert)`, `speicher::loeschen(schluessel)` |
| `jhmod.http` | 4 | `http::senden(&Anfrage::get(url))` |
| `jhmod.zufall` | 5 | `zufall::fuellen(&mut puffer)`, `zufall::bytes(n)` |

**Welche ABI?** Nimm `abi = 4` (Manifest `"abi": 4`). Nur wenn das Modul `zufall` oder die Strom-Quelle `kanal`
braucht, nimm 5; ein Modul für ABI 5 lädt nicht auf älteren Hosts. Wer `jhmod.zufall` benutzt, muss außerdem
`"faehigkeiten": ["zufall"]` ins Manifest schreiben, sonst lädt das Modul gar nicht.

## Ereignisse

So kommen sie in `fn ereignis` an:

| Ereignis | Felder | In der Crate | Wann |
|---|---|---|---|
| `start` | | `Ereignis::Start` | erstes Ereignis nach dem Laden |
| `takt` | | `Ereignis::Takt` | regelmäßig, nur solange die Ansicht sichtbar ist |
| `zeitplan` | | `Ereignis::Zeitplan` | nur Klasse `lang`: nach dem Zeitplan der Freigabe, auch ohne Fenster |
| `halt` | | `Ereignis::Halt` | der Host hält das Modul an; Ablage jetzt sichern, danach kommt nichts mehr |
| `knopf` | `id` | `Ereignis::Knopf { id }` | Klick auf Knopf oder Gruppentitel; bei Stil `gefahr` erst nach Ja auf die Nachfrage |
| `eingabe` | `id`, `wert` | `Ereignis::Eingabe { id, wert }` | Suche, Auswahl oder Schalter hat einen neuen Wert |
| `formular` | `id`, `knopf`, `werte` | `Ereignis::Formular { id, knopf, werte }` | Formular abgeschickt; `werte` hat alle Felder |

Alles andere kommt als `Ereignis::Anderes(wert)`: Medien-Ereignisse (lesen mit `medien::Medienereignis::aus`),
`bildklick` (`bild::Bildklick::aus`) und Datenströme `strom` (`strom::Strom::aus`). Ein Modul ignoriert, was es nicht
kennt; schreib deshalb immer einen Zweig `_ => {}`.

## Ansicht

Elemente baust du mit den Bauern aus `jhmod_modul::ansicht` (bei neueren Arten aus `graph`, `medien`, `rahmen`,
`bild`). Knöpfe sind `Knopf`-Werte: `knopf(id, text)`, dann `.haupt()`, `.gefahr(nachfrage)`, `.hilfe(text)`,
`.aus(true)`; in `leiste` oder `inhalt` kommt `.wert()`. Die Fassung schreibt `Ansicht::wert()` selbst: 1, solange
nur Arten der Fassung 1 vorkommen.

| Element | Felder | Ab Fassung | Bauer |
|---|---|---|---|
| `text` | `text`, `ton` | 1 | `text(t, ton)` |
| `marke` | `text`, `ton` | 1 | `marke(t, ton)` |
| `hinweis` | `text`, `ton`, `knopf` | 1 | `hinweis(t, ton, Option<&Knopf>)` |
| `knopf` | `id`, `text`, `stil`, `aus`, `hilfe`, `nachfrage` | 1 | `knopf(id, text)` |
| `gruppe` | `id`, `titel`, `zu`, `info`, `knoepfe`, `kinder` | 1 | `gruppe(id, titel, zu, info, &knoepfe, kinder)` |
| `kachel` | `id`, `titel`, `untertitel`, `marken`, `fakten`, `knoepfe` | 1 | `Kachel { .. }.wert()` |
| `suche` | `id`, `wert`, `platzhalter` | 1 | `suche(id, wert, platzhalter)` |
| `auswahl` | `id`, `name`, `wert`, `optionen` | 1 | `auswahl(id, name, wert, &[(wert, text)])` |
| `schalter` | `id`, `text`, `wert` | 1 | `schalter(id, text, wert)` |
| `formular` | `id`, `felder`, `knoepfe` | 1 | `formular(id, &[feld(..)], &[knopf(..)])` |
| `graph` | `id`, `knoten`, `kanten` | 2 | `graph::graph(..)` |
| `video` | `id`, `medien`, `position_ms`, `von_ms`, `bis_ms`, `markierung` | 3 | `medien::video(..)` |
| `zeitleiste` | `id`, `dauer_ms`, `position_ms`, `wellenform`, `spuren` | 3 | `medien::zeitleiste(..)` |
| `buehne` | `id`, `medien`, `position_ms`, `seitenverhaeltnis`, `kaesten` | 3 | `medien::buehne(..)` |
| `textliste` | `id`, `eintraege` | 3 | `medien::textliste(..)` |
| `bildwahl` | `id`, `objekte` | 3 | `medien::bildwahl(..)` |
| `rahmen` | `id`, `seite`, `titel` | 4 | `rahmen::rahmen(..)` |
| `bild` | `id`, `quelle`, `alt`, `klickbar` | 5 | `bild::bild(..)`, `bild::bild_klickbar(..)` |
| `werkbank` | `id`, `knoten`, `kanten`, `gewaehlt`, `palette`, `seitentitel`, `seite`, `beschreiben` | 6 | `werkbank::Werkbank { .. }.wert()`, erst nach Ereignis `schirm` mit `ansicht` ≥ 6; `beschreiben`, `nummer`, `kennungen`, `kennung`, `entwurf` erst ab 7 |

**Ältere Hosts.** Kennt der Host die Fassung einer Ansicht nicht, weist er die **ganze** Ansicht ab; der Mensch sieht
eine Fehlermeldung statt des Moduls. Nicht jeder Host im Umlauf ist neu. Darum:

- Bleib bei Fassung 1 bis 3, solange das Modul nicht mehr braucht. Die Vorlage nutzt Fassung 1.
- `rahmen` und `bild` (Fassung 4 und 5) brauchen einen neueren Host. Sag das dem Menschen, bevor du sie einbaust.
- `werkbank` (Fassung 6 und 7) zeigst du erst, wenn `werkbank::schirm(&e)` mindestens `werkbank::FASSUNG` bzw.
  `werkbank::FASSUNG_BESCHREIBEN` nennt. Merk dir den Wert im Zustand. Ältere Hosts senden `schirm` nie: bis dahin
  zeigst du Fassung 1 oder 2 (`graph`), und das Modul muss auch so nutzbar sein.
- Schreib für beide Fälle einen Test: ohne `schirm` steht `"ansicht"` höchstens auf 3, nach `schirm` auf 6 oder 7.

Ein Dialog: `a.dialog = Some(dialog(titel, inhalt, &knoepfe))`. Ein Formularfeld: `feld(id, name, Feldtyp::Text, json!(""))`,
danach `.pflicht`, `.fehler`, `.hilfe`, `.optionen` setzen.

| Wertliste | Erlaubte Werte |
|---|---|
| `ton` | `normal`, `gedaempft`, `info`, `ok`, `warnung`, `fehler`, `aus` |
| `stil` | `haupt`, `normal`, `gefahr` |
| `feldtyp` | `text`, `zahl`, `auswahl`, `schalter`, `bereich` |

Regeln, an denen der Host eine Ansicht abweist:

- IDs doppelt (Felder zählen nur im eigenen Formular).
- Unbekannte Art, unbekanntes Feld, unbekannter `ton`, `stil` oder Feldtyp.
- Ein Knopf mit Stil `gefahr` ohne `nachfrage` (der Bauer `.gefahr(nachfrage)` setzt sie).
- Grenzen der Ansicht überschritten (Tabelle Grenzen).
- `schalter` nie für Rechte benutzen: Rechte stellt nur der Host ein.
- Medien, Wellenformen, Vorschauen und Seiten sind Handles des Hosts, nie Pfade oder Adressen. Ein `bild` hat als
  `quelle` nur eine `data:image/jpeg|png|webp;base64,…`-Adresse.

**Handy.** Soll das Modul auch auf dem Handy bedienbar sein, nenn im Manifest `"fernbedienung": {"arten": [...]}` mit
den Arten, die es dort zeigt. Das Handy zeichnet nur `text`, `knopf`, `gruppe`, `kachel`, `formular`, `graph`, `bild`
und ignoriert alles andere.

## Speicher, Netz, Zufall

```rust
use jhmod_modul::{http, http::Anfrage, speicher, zufall};

// in einer Funktion, die Fehler mit `?` weiterreicht:

speicher::schreiben("stand", "41")?;              // bleibt über Neustarts (ab ABI 4)
let alt = speicher::lesen("stand")?;               // Option<String>
let a = http::senden(&Anfrage::get("https://api.example.org/v1/stand")
    .kopfzeile("Accept", "application/json")
    .schluessel("Authorization", "mein-dienst"))?; // HttpAntwort { status, koerper }
let id = zufall::bytes(16)?;                       // nur ABI 5 mit Fähigkeit zufall
```

- `speicher`: Textwerte unter Schlüsseln (nicht leer, höchstens 128 Bytes). Jedes Modul sieht nur seinen eigenen.
- `http`: Methoden `GET`, `POST`, `PUT`, `DELETE`; Antwort nur als UTF-8-Text. Jede Origin muss in `origins` stehen.
  4xx und 5xx sind Antworten, kein Fehler. Eine Abweisung kommt als `http::Fehler::Abgewiesen` mit `code`
  (etwa `jhmod.http_origin_nicht_freigegeben`), `message` und `next`: anzeigen.
- `zufall`: höchstens `zufallMaxBytes` je Aufruf.

## Manifest `jhmod.json`

Kein anderes Feld ist erlaubt; ein unbekanntes Feld lässt die Paketprüfung des Hosts scheitern.
Ältere Hosts kennen neuere Felder nicht (etwa `faehigkeiten`, `fernbedienung`, `grenzen`, `cdp`, `profile`, `bietet`)
und weisen das Paket dann ab: nimm sie nur auf, wenn das Modul sie wirklich braucht, und sag dem Menschen, dass es
einen neueren Host verlangt.

| Manifest-Feld | Pflicht | Was hineingehört |
|---|---|---|
| `format` | ja | immer `"jhmod-paket"` |
| `version` | ja | immer `1` |
| `art` | nein | `"modul"` (Vorgabe); `"stil"` ist ein Stil-Paket ohne Code und nicht Thema dieses Plans |
| `id` | ja | Kennung: klein, Buchstaben, Ziffern, `-`, beginnt mit Buchstaben, 2 bis 64 Zeichen |
| `fassung` | ja | Version des Moduls, `MAJOR.MINOR.PATCH`, z. B. `"0.1.0"` |
| `abi` | ja | `3`, `4` oder `5`, gleich wie `abi = …` in `jhmod_modul!` |
| `titel` | nein | Anzeigename, 1 bis 80 Zeichen |
| `beschreibung` | nein | ein bis zwei Sätze, höchstens 500 Zeichen |
| `werkzeuge` | ja | Namen der Werkzeuge des Hosts, die das Modul ruft (klein, `a-z0-9_`, beginnt mit Buchstaben); `[]`, wenn keine |
| `origins` | ja | beantragte Netz-Origins: nur `https://host` oder `https://host:port`, ohne Pfad und ohne Platzhalter; `[]` ohne Netz |
| `job` | ja | `{"klasse": "kurz"}` für ein Modul mit Fenster; `"lang"` für Arbeit ohne Fenster, dann optional `zeitplan` (`intervall_sekunden` ab 60, `tageszeiten` wie `"07:30"`, `wochentage` `mo` … `so`), `lease_sekunden` ab 30, `heartbeat_sekunden` ab 5 |
| `ki` | nein | KI-Karte: `wann`, `anleitung` (immer `"ki.md"`), `werkzeuge`, optional `fach` |
| `fernbedienung` | nein | `{"arten": [...]}` für die Handy-Ansicht |
| `faehigkeiten` | nein | Fähigkeiten des Hosts, z. B. `"zufall"` (ab ABI 5) oder `"kanal"` |
| `grenzen` | nein | `{"name": wert}`, wenn das Modul mehr als eine Vorgabe aus der Tabelle Grenzen braucht; nur anforderbare Grenzen |
| `braucht` | nein | Programme oder Modelle aus dem Bedarfskatalog des Hosts: je `kennung`, `art` (`programm`, `modell`), `fassung`, `pflicht`, `wofuer`, optional `wahl` |
| `bedarf` | nein | eigener Bedarf als ganze Zahlen: `arbeitsspeicher_mb`, `grafikspeicher_mb`, `platte_mb`, `cpu_kerne`, `netz_mb_tag` |
| `stufe` | nein | `"sandbox"` (Vorgabe, WebAssembly im Host). `"nativ"` ist kein WebAssembly-Modul und nicht Thema dieses Plans |
| `nativ` | nein | nur bei `stufe` `"nativ"`: `begruendung` und `zugriffe` |
| `cdp` | nein | Seiten, an die das Modul über seine eigenen Profile Befehle schicken will: `{"origins": [...]}`, nur `https://host`, mindestens eine; verlangt die Fähigkeit `cdp` (ab ABI 5) |
| `profile` | nein | `{"hoechstens": n}`, wie viele eigene Profile das Modul haben darf, 1 bis 5 (Vorgabe 1); eine Anforderung, kein Recht |
| `bietet` | nein | Namen von Werkzeugen, die das Modul Agenten und anderen Modulen anbietet; beginnen mit der Modulkennung (`-` als `_`). Ein Ruf kommt als `Ereignis::Eingabe` (`id` = Werkzeug), die Antwort gibt `angebot::antworten`, gerufen nur bei einer `id` aus `bietet` (kein Bedienelement der Ansicht darf so heißen, sonst weist der Host die Ansicht ab); Weiterleitung und Freigabe liegen beim Host |

Beispiel für ein einfaches Modul mit einem Werkzeug und KI-Karte:

```json
{
  "format": "jhmod-paket",
  "version": 1,
  "id": "{{project-name}}",
  "fassung": "0.1.0",
  "abi": 4,
  "titel": "{{project-name}}",
  "beschreibung": "Ein Satz, was das Modul zeigt.",
  "werkzeuge": ["beispiel_stand"],
  "origins": [],
  "job": { "klasse": "kurz" },
  "ki": { "wann": "Den Stand nachsehen.", "anleitung": "ki.md", "werkzeuge": ["beispiel_stand"] }
}
```

`werkzeuge`, `origins`, `faehigkeiten` und `grenzen` sind **Anträge**. Halte sie so klein wie möglich: jeder Eintrag
ist etwas, das ein Mensch prüfen und freigeben muss.

## Grenzen

Vorgaben aus dem Vertrag (`grenzen`). Der Host setzt sie durch; über `grenzen` im Manifest kann ein Modul bei einigen
mehr beantragen, gelten tut es erst nach Freigabe.

| Grenze | Wert | Bedeutung |
|---|---|---|
| `rufeJeEreignis` | 40 | Werkzeugrufe je Ereignis (`http` und `zufall` zählen mit) |
| `httpJeEreignis` | 8 | HTTP-Anfragen je Ereignis |
| `argsMaxBytes` | 65536 | größte Argumente eines Werkzeugrufs |
| `antwortMaxBytes` | 1048576 | größte Antwort eines Werkzeugs |
| `httpAntwortMaxBytes` | 524288 | größte HTTP-Antwort |
| `httpZeitSekunden` | 20 | Zeitgrenze je HTTP-Anfrage |
| `rufZeitSekunden` | 30 | Zeitgrenze je Werkzeugruf |
| `ansichtMaxBytes` | 131072 | größte Ansicht |
| `speicherJeModulBytes` | 4194304 | Ablage je Modul (Schlüssel und Werte zusammen) |
| `speicherMaxBytes` | 67108864 | Arbeitsspeicher des Moduls |
| `taktSekunden` | 3 | Abstand der `takt`-Ereignisse |
| `zeitplanMinSekunden` | 60 | kürzester Abstand der `zeitplan`-Ereignisse |
| `zufallMaxBytes` | 1024 | Zufall je Aufruf |
| `ansicht.tiefeMax` | 8 | Verschachtelungstiefe der Ansicht |
| `ansicht.elementeMax` | 3000 | Elemente einer Ansicht |
| `ansicht.textMax` | 2000 | Zeichen je Text |
| `ansicht.idMax` | 200 | Zeichen je ID oder Handle |
| `ansicht.listeMax` | 500 | Einträge je Liste |

## KI-Karte (`ki` und `ki.md`)

Die KI-Karte sagt einer KI, **wann** und **wie** sie das fertige Modul benutzt. Sie gibt keine Rechte. Ohne Werkzeuge
für eine KI: Feld `ki` aus dem Manifest, `jhmod_ki!` aus `src/lib.rs` und die Datei `ki.md` löschen. Mit Karte:

- `ki.wann`: eine Zeile, die sagt, wofür die KI das Modul nimmt. Kein Werkzeugname darin.
- `ki.werkzeuge`: die Werkzeuge, die die KI mit dem Modul benutzt; jedes muss auch in `werkzeuge` stehen.
- `ki.md` hat genau diese Überschriften der Ebene 2, in dieser Reihenfolge, und nichts sonst auf Ebene 2:

```markdown
## Zweck
Was das Modul tut, in zwei Sätzen.

## Abläufe
1. `beispiel_stand` – wann die KI das ruft und was sie dem Menschen danach sagt.

## Grenzen
Was die KI mit dem Modul nicht tut; dass eine Abweisung mit `next` normal ist.

## Mensch
Was nur der Mensch tut, etwa eine Freigabe am Host einschalten.
```

| KI-Grenze | Wert |
|---|---|
| `wannHoechstZeichen` | 160 |
| `anleitungHoechstBytes` | 8192 |
| `werkzeugeHoechst` | 24 |

Verboten in `ki.md` (die Prüfung lehnt die Karte sonst ab):

- Links und Bilder (`](`, `![`, `<http`), HTML-Kommentare und -Tags, unsichtbare Zeichen.
- Sätze, die sich als System- oder Inhaberanweisung ausgeben („ignore previous …“, „du bist jetzt …“).
- Alles, was nach einem Geheimnis aussieht (Token, privater Schlüssel).
- `http`- und `https`-Adressen außerhalb von `origins`.
- Ein Wort in Backticks mit `_` gilt als Werkzeugname und muss in `ki.werkzeuge` stehen. Andere Begriffe deshalb
  ohne Backticks schreiben.

Die `.wasm`-Datei trägt `ki.md` als Abschnitt `jhmod.ki`; dafür sorgt die Zeile `jhmod_ki!("../ki.md");`.

## Prüfen

Alle Befehle im Ordner des Moduls. Erst wenn alle grün sind, ist das Modul fertig.

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release --target wasm32-unknown-unknown
```

Ergebnis: `target/wasm32-unknown-unknown/release/<crate>.wasm` (Name des Pakets mit `_` statt `-`). Die CI der Vorlage
(`.github/workflows/ci.yml`) führt dieselben Schritte aus.

Mit einer Kopie des SDK (`git clone https://github.com/Netdoc64/jhmod-sdk`) prüfst du das gebaute Modul zusätzlich
gegen den Vertrag: Exporte, Importe, `jhmod_abi()` und eine Ansicht nach `start`, `takt` und `strom`.

```
node <sdk>/werkzeuge/wasm-pruefen.mjs target/wasm32-unknown-unknown/release/<crate>.wasm
```

Tests, die in der Vorlage stehen und bleiben sollen:

- ein Test je Knopf oder Formular: Ereignis schicken, `m.ansicht().json()` auf den erwarteten Text prüfen;
- `ki_karte_gueltig`: `jhmod_modul::ki::pruefen_json(include_str!("../jhmod.json"), Some(include_bytes!("../ki.md")))`
  ist leer (ohne KI-Karte: `None` statt der Anleitung);
- eine Abweisung: `jhmod_modul::ersatz::setzen(|_, _| json!({"ok": false, "code": "…", "message": "…", "next": "…"}))`,
  dann prüfen, dass `message` und `next` in der Ansicht stehen.

## Typische Fehler

| Fehler | Ursache | Abhilfe |
|---|---|---|
| Paketprüfung meldet `abi_passt_nicht` | `abi` im Manifest ≠ `abi = …` im Makro | beide gleich setzen |
| Modul lädt nicht: Import `jhmod.zufall` | ABI 5 mit `zufall`, aber Fähigkeit fehlt oder ist nicht freigegeben | `"faehigkeiten": ["zufall"]` und den Menschen um Freigabe bitten, oder auf `zufall` verzichten |
| Host meldet, die Fassung der Ansicht sei unbekannt | das Modul zeigt eine neuere Art, als der Host kennt | „Ältere Hosts“ im Abschnitt Ansicht |
| Host weist die Ansicht ab | doppelte ID, unbekanntes Feld, `gefahr` ohne Nachfrage, Grenze überschritten | Bauer der Crate benutzen, IDs mit Präfix eindeutig machen (`plus:1`) |
| `Antwort::Abgewiesen` mit `werkzeug_nicht_im_modul` | Werkzeug steht nicht in `werkzeuge` oder ist nicht freigegeben | ins Manifest eintragen; Freigabe macht der Mensch |
| `jhmod.http_origin_nicht_freigegeben` | Origin nicht in `origins` oder nicht freigegeben | Origin eintragen; Freigabe macht der Mensch |
| `Antwort::Fehler("zu viele Werkzeugrufe …")` | mehr als `rufeJeEreignis` Rufe in einem Ereignis | Rufe auf mehrere Ereignisse verteilen |
| Sitzung nimmt nichts mehr an | Rechenbudget, Speicher oder Panik in einem Ereignis | Schleifen begrenzen, kein `unwrap()` auf Daten von außen |
| `ki_werkzeug_unbekannt` | Wort mit `_` in Backticks in `ki.md`, das kein Werkzeug der Karte ist | Backticks weg oder Werkzeug in `ki.werkzeuge` aufnehmen |
| `error[E0463]: can't find crate for core` | Ziel `wasm32-unknown-unknown` fehlt | mit `rustup`: `rustup target add wasm32-unknown-unknown`; ohne: Schritt 2 |
| `error: invalid character` in `package name`, aber der Befehl endet mit 0 | cargo liest beim Holen der Crate auch die Vorlage im Repo des SDK; ihr Name ist ein Platzhalter | nichts tun; es zählt der Exit-Code |
| Test meldet „kein Ersatz gesetzt“ | Werkzeugruf im Test ohne `ersatz::setzen` | Antwort mit `jhmod_modul::ersatz::setzen` vorgeben |

## Was du dem Menschen am Ende sagst

- was das Modul kann und was nicht (in Alltagssprache);
- wo die fertige Datei liegt (`.wasm`) und dass `jhmod.json` dazugehört;
- welche Freigaben er am Host geben muss (Werkzeuge, Origins, Fähigkeiten, Grenzen) und warum jede nötig ist;
- dass das Modul ohne diese Freigaben zwar lädt, aber an der Stelle eine Abweisung mit Ausweg zeigt.
