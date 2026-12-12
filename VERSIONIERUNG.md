# Versionierung

## Zusage

**Die Hauptversion der Crate `jhmod-modul` ist die Modul-ABI.** `jhmod-modul 5.y.z` baut Module für ABI 5, und
nur für ABI 5. Wer `jhmod-modul = "5"` einträgt, bekommt nie ein Modul, das ein ABI-5-Host ablehnt. Ein ABI-5-Host lädt
auch Module für ABI 3 und 4 (`unterstuetzt` im Vertrag); ein ABI-4-Host lädt kein ABI-5-Modul.

| Änderung | Neue Version | Beispiel |
|---|---|---|
| Neue ABI (Exporte, Importe, Bedeutung von Ereignis, Antwort oder Rufcodes ändert sich) | Hauptversion = neue ABI | ABI 5 → `5.0.0` |
| Neue Fassung der Ansicht, die bestehende Ansichten anders liest oder ablehnt | neue Hauptversion | |
| Neue Fassung der Ansicht, die nur neue Arten erlaubt und die `Ansicht::wert()` nur schreibt, wenn das Modul sie benutzt | Nebenversion | Fassung 3 „Medien“ in `4.1.0` |
| Neue Art, neues Feld oder neuer Wert in der Ansicht, neuer Ereignistyp | Nebenversion | `4.1.0` |
| Neue Hilfen in der Crate, die nichts am Draht ändern | Nebenversion | `4.1.0` |
| Fehlerbehebung, Doku, Tests | Patch | `4.0.1` |
| Änderung einer Grenze in `vertrag.json` | Nebenversion, im Changelog mit altem und neuem Wert | |

Innerhalb einer Hauptversion bricht die Rust-Schnittstelle nicht. Was ersetzt wird, bleibt als `#[deprecated]`
bis zur nächsten Hauptversion stehen. Namen mit `__` vorn (`__json_aus_bytes`) gehören dem Makro und sind keine
Schnittstelle.

## Nebenversionen und ältere Hosts

Eine Nebenversion kann Wortschatz ergänzen, den ein älterer Host noch nicht kennt (eine neue Art in der Ansicht).
Ein Modul, das diesen neuen Wortschatz **benutzt**, läuft erst auf einem Host, der ihn kennt; ein Modul, das ihn
nicht benutzt, läuft überall. Der Changelog nennt bei jeder solchen Ergänzung, ab wann ein Host sie annimmt.
Umgekehrt ignoriert das SDK unbekannte Ereignisse (`Ereignis::Anderes`), damit ein neuerer Host ältere Module nicht
bricht.

## Wo die Zahlen stehen

| Zahl | Ort | Geprüft durch |
|---|---|---|
| ABI | `jhmod_modul::ABI`, `vertrag.json` `abi`, Hauptversion in `Cargo.toml` | Test `hauptversion_ist_abi` |
| Fassung der Ansicht | `jhmod_modul::ANSICHT`, `vertrag.json` `ansicht` | Test `abi_und_ansicht_wie_im_vertrag` |
| Wortschatz und Grenzen | `vertrag.json` | Tests in `jhmod-modul/tests/ansicht.rs`; ein Host prüft sich gegen dieselbe Datei |

## Veröffentlichen

1. `CHANGELOG.md`: Abschnitt `[Unveröffentlicht]` in die neue Version umbenennen, Datum setzen.
2. Version in `jhmod-modul/Cargo.toml` setzen (Hauptversion nur mit neuer ABI).
3. CI grün, dann Tag `v<version>` und `cargo publish -p jhmod-modul`.
