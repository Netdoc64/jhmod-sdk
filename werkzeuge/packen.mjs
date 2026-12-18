// Packt ein gebautes Modul als .jhmod: Kennung "JHMOD1", 4 Byte Laenge des Manifests (big endian), Manifest als
// UTF-8-JSON, danach das .wasm. Gleiche Eingaben ergeben Byte fuer Byte dieselbe Datei. Nur lesen und schreiben,
// nichts ausfuehren; ob das Modul den Vertrag erfuellt, prueft wasm-pruefen.mjs. Schnittstellen im .wasm muessen
// gueltig sein und zu bietet passen (schnittstelle.mjs).
//
//   node werkzeuge/packen.mjs <ordner des moduls> <modul.wasm> <ziel.jhmod> [tag]
//
// Mit tag (v1.2.3) muss die Fassung im Manifest dazu passen.

import { readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { REGELN, ausPaket } from './schnittstelle.mjs';

export const FORMAT = { magic: 'JHMOD1', manifestMaxBytes: 65536, wasmMaxBytes: 16777216 };

/** Die Schnittstellen im .wasm, geprueft gegen das Manifest: { liste, befunde }. Ohne Abschnitt leer. */
export function schnittstellenAus(manifest, wasm) {
  let modul;
  try { modul = new WebAssembly.Module(wasm); } catch { return { liste: [], befunde: [] }; } // ein kaputtes .wasm meldet wasm-pruefen.mjs
  return ausPaket(manifest, WebAssembly.Module.customSections(modul, REGELN.abschnitt).map(t => new Uint8Array(t)));
}

export function packen(manifest, wasm, tag = null) {
  if (manifest === null || typeof manifest !== 'object' || Array.isArray(manifest)) throw new Error('jhmod.json ist kein Objekt');
  if (tag !== null && tag !== `v${manifest.fassung}`) throw new Error(`Tag ${tag} passt nicht zur Fassung ${manifest.fassung} in jhmod.json`);
  // Installierte alte Pakete ohne Angabe laufen weiter und zeigen „Keine Angabe“; neue sagen, was sie brauchen.
  if (manifest.bedarf === undefined) throw new Error('bedarf_fehlt: jhmod.json braucht das Feld bedarf, zum Beispiel {"arbeitsspeicher_mb": 16, "platte_mb": 1}. 0 ist eine Angabe.');
  const m = Buffer.from(JSON.stringify(manifest), 'utf8');
  if (m.length > FORMAT.manifestMaxBytes) throw new Error(`jhmod.json ist groesser als ${FORMAT.manifestMaxBytes} Bytes`);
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
    const paket = packen(manifest, readFileSync(wasm), tag || null);
    if (manifest.bietet?.length && !schnittstellenAus(manifest, readFileSync(wasm)).liste.length) {
      console.warn('Hinweis: bietet ohne Schnittstelle im .wasm. Andere sehen nur die Namen der Werkzeuge (jhmod_schnittstelle! fehlt).');
    }
    writeFileSync(ziel, paket);
    console.log(`ok ${ziel} sha256 ${createHash('sha256').update(paket).digest('hex')}`);
  } catch (fehler) {
    console.error(fehler.message);
    process.exit(1);
  }
}
