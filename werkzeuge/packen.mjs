// Packt ein gebautes Modul als .jhmod: Kennung "JHMOD1", 4 Byte Laenge des Manifests (big endian), Manifest als
// UTF-8-JSON, danach das .wasm. Gleiche Eingaben ergeben Byte fuer Byte dieselbe Datei. Nur lesen und schreiben,
// nichts ausfuehren; ob das Modul den Vertrag erfuellt, prueft wasm-pruefen.mjs. Schnittstellen im .wasm muessen
// gueltig sein und zu bietet passen (schnittstelle.mjs).
//
//   node werkzeuge/packen.mjs <ordner des moduls> <modul.wasm> <ziel.jhmod> [tag]
//
// Mit tag (v1.2.3) muss die Fassung im Manifest dazu passen. Nennt jhmod.json oberflaeche, kommen die Dateien unter
// ui/ als Abschnitt jhmod.ui ins .wasm (oberflaeche.mjs) und stehen so unter demselben Abdruck wie der Code.

import { readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { REGELN, ausPaket } from './schnittstelle.mjs';
import { bildPflicht } from './bild-pflicht.mjs';
import { symbolPruefen } from './symbol.mjs';
import { widgetFeldPruefen } from './widget.mjs';
import { menueFeldPruefen } from './menue.mjs';
import { mitOberflaeche, oberflaecheFuer } from './oberflaeche.mjs';

export const FORMAT = { magic: 'JHMOD1', manifestMaxBytes: 65536, wasmMaxBytes: 16777216 };

/** Die Schnittstellen im .wasm, geprueft gegen das Manifest: { liste, befunde }. Ohne Abschnitt leer. */
export function schnittstellenAus(manifest, wasm) {
  let modul;
  try { modul = new WebAssembly.Module(wasm); } catch { return { liste: [], befunde: [] }; } // ein kaputtes .wasm meldet wasm-pruefen.mjs
  return ausPaket(manifest, WebAssembly.Module.customSections(modul, REGELN.abschnitt).map(t => new Uint8Array(t)));
}

/** ui: der Abschnitt aus oberflaeche.mjs oder null; er kommt ans Ende des .wasm. */
export function packen(manifest, wasm, tag = null, ui = null) {
  if (manifest === null || typeof manifest !== 'object' || Array.isArray(manifest)) throw new Error('jhmod.json ist kein Objekt');
  if (tag !== null && tag !== `v${manifest.fassung}`) throw new Error(`Tag ${tag} passt nicht zur Fassung ${manifest.fassung} in jhmod.json`);
  // Installierte alte Pakete ohne Angabe laufen weiter und zeigen „Keine Angabe“; neue sagen, was sie brauchen.
  if (manifest.bedarf === undefined) throw new Error('bedarf_fehlt: jhmod.json braucht das Feld bedarf, zum Beispiel {"arbeitsspeicher_mb": 16, "platte_mb": 1}. 0 ist eine Angabe.');
  // Symbol fuer Leiste, Desktop, Modulliste und Handy: Name aus dem Symbolsatz oder kleines quadratisches PNG/WebP (jhmod-modul/symbol.json).
  if (manifest.symbol !== undefined) { const s = symbolPruefen(manifest.symbol); if (!s.ok) throw new Error(`symbol_ungueltig: ${s.text}`); }
  // Mit Tag wird veroeffentlicht: dann gehoert ein eigenes Bild dazu (bild-pflicht.json).
  const ohneBild = tag === null ? null : bildPflicht(manifest.symbol);
  if (ohneBild) throw new Error(`bild_fehlt: ${ohneBild}`);
  if (manifest.widget !== undefined) { const w = widgetFeldPruefen(manifest.widget); if (!w.ok) throw new Error(`widget_ungueltig: ${w.text}`); }
  if (manifest.menue !== undefined) { const w = menueFeldPruefen(manifest.menue); if (!w.ok) throw new Error(`menue_ungueltig: ${w.text}`); }
  const m = Buffer.from(JSON.stringify(manifest), 'utf8');
  if (m.length > FORMAT.manifestMaxBytes) throw new Error(`jhmod.json ist groesser als ${FORMAT.manifestMaxBytes} Bytes`);
  if (ui) wasm = mitOberflaeche(Buffer.from(wasm), ui);
  if (wasm.length > FORMAT.wasmMaxBytes) throw new Error(`Das .wasm ist groesser als ${FORMAT.wasmMaxBytes} Bytes`);
  if (!Buffer.from(wasm.subarray(0, 4)).equals(Buffer.from([0, 0x61, 0x73, 0x6d]))) throw new Error('Das ist keine .wasm-Datei');
  const { befunde } = schnittstellenAus(manifest, wasm);
  if (befunde.length) throw new Error(befunde.map(b => `${b.code}: ${b.text}`).join('\n'));
  const laenge = Buffer.alloc(4);
  laenge.writeUInt32BE(m.length);
  return Buffer.concat([Buffer.from(FORMAT.magic, 'ascii'), laenge, m, wasm]);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [ordner, wasm, ziel, tag] = process.argv.slice(2);
  if (!ziel) {
    console.error('Aufruf: node werkzeuge/packen.mjs <ordner des moduls> <modul.wasm> <ziel.jhmod> [tag]');
    process.exit(2);
  }
  try {
    const manifest = JSON.parse(readFileSync(join(ordner, 'jhmod.json'), 'utf8'));
    const paket = packen(manifest, readFileSync(wasm), tag || null, oberflaecheFuer(ordner, manifest));
    if (manifest.bietet?.length && !schnittstellenAus(manifest, readFileSync(wasm)).liste.length) {
      console.warn('Hinweis: bietet ohne Schnittstelle im .wasm. Andere sehen nur die Namen der Werkzeuge (jhmod_schnittstelle! fehlt).');
    }
    writeFileSync(ziel, paket);
    const ohneBild = bildPflicht(manifest.symbol);
    if (ohneBild) console.warn(`Hinweis: So lässt sich das Modul laden, aber nicht veröffentlichen. ${ohneBild}`);
    console.log(`ok ${ziel} sha256 ${createHash('sha256').update(paket).digest('hex')}`);
  } catch (fehler) {
    console.error(fehler.message);
    process.exit(1);
  }
}
