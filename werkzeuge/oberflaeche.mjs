// Eigene Web-Oberflaeche eines Moduls (Ansicht 12, docs/OBERFLAECHE.md): die Dateien unter ui/ als Abschnitt
// jhmod.ui ans .wasm haengen. Aufbau und Grenzen stehen in jhmod-modul/vertrag.json (oberflaeche); hier steht kein
// Grenzwert. Gleiche Dateien geben Byte fuer Byte denselben Abschnitt (nach Pfad sortiert).
//
//   node werkzeuge/oberflaeche.mjs <ordner des moduls>     zeigt, was gepackt wuerde, oder warum nicht

import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const OBERFLAECHE = JSON.parse(readFileSync(new URL('../jhmod-modul/vertrag.json', import.meta.url), 'utf8')).oberflaeche;

const G = OBERFLAECHE;
const PFAD = new RegExp(G.pfadMuster);
const utf8 = new TextEncoder();

/** MIME-Typ eines Pfads oder null, wenn die Endung nicht gepackt wird. */
export function mimeVon(pfad) {
  const i = pfad.lastIndexOf('.');
  return i >= 0 && Object.hasOwn(G.endungen, pfad.slice(i)) ? G.endungen[pfad.slice(i)] : null;
}

/** Saetze zu allem, was an den Dateien nicht passt; leer heisst: packbar. */
export function pruefen(dateien) {
  const aus = [];
  if (!dateien.length) return ['ui/ ist leer'];
  if (dateien.length > G.dateienMax) aus.push(`mehr als ${G.dateienMax} Dateien`);
  let gesamt = 0;
  const gesehen = new Set();
  for (const { pfad, bytes } of dateien) {
    if (pfad.length > G.pfadMaxZeichen || !PFAD.test(pfad)) aus.push(`Pfad nicht erlaubt (nur a-z, 0-9, -, _, Punkt zwischen Zeichen, hoechstens 8 Ordner): ${pfad}`);
    else if (mimeVon(pfad) === null) aus.push(`Endung nicht erlaubt: ${pfad} (erlaubt: ${Object.keys(G.endungen).join(' ')})`);
    if (gesehen.has(pfad)) aus.push(`Pfad doppelt: ${pfad}`);
    gesehen.add(pfad);
    if (bytes.length > G.dateiMaxBytes) aus.push(`${pfad}: groesser als ${G.dateiMaxBytes} Bytes`);
    gesamt += bytes.length;
  }
  if (gesamt > G.gesamtMaxBytes) aus.push(`zusammen groesser als ${G.gesamtMaxBytes} Bytes`);
  return aus;
}

/** Liest alle Dateien unter `ordner` (Pfade relativ, mit /). */
export function ordnerLesen(ordner) {
  const aus = [];
  const lauf = d => {
    for (const n of readdirSync(d).sort()) {
      const p = join(d, n);
      if (statSync(p).isDirectory()) lauf(p);
      else aus.push({ pfad: relative(ordner, p).replaceAll('\\', '/'), bytes: new Uint8Array(readFileSync(p)) });
    }
  };
  lauf(ordner);
  return aus;
}

const vergleich = (a, b) => Buffer.compare(Buffer.from(a, 'utf8'), Buffer.from(b, 'utf8'));

/** Der Abschnitt aus Dateien; wirft mit allen Saetzen aus [`pruefen`]. */
export function abschnittBauen(dateien) {
  const fehler = pruefen(dateien);
  if (fehler.length) throw new Error(`ui/: ${fehler.join('; ')}`);
  const teile = [Buffer.from(G.magie, 'ascii'), Buffer.of(G.fassung), u32(dateien.length)];
  for (const d of [...dateien].sort((a, b) => vergleich(a.pfad, b.pfad))) {
    const p = utf8.encode(d.pfad);
    teile.push(Buffer.of(p.length >> 8, p.length & 0xff), p, u32(d.bytes.length), d.bytes);
  }
  return Buffer.concat(teile);
}

/** Das .wasm mit dem Abschnitt als eigenem Abschnitt (custom section) am Ende. */
export function mitOberflaeche(wasm, abschnitt) {
  const name = utf8.encode(G.abschnitt);
  const koerper = Buffer.concat([leb(name.length), name, abschnitt]);
  return Buffer.concat([wasm, Buffer.of(0), leb(koerper.length), koerper]);
}

/**
 * Die Oberflaeche aus dem Modulordner fuer packen.mjs: null ohne Feld und ohne ui/, sonst der Abschnitt.
 * Wirft, wenn Feld und Ordner nicht zusammenpassen oder der Einstieg fehlt.
 */
export function oberflaecheFuer(ordner, manifest) {
  const ui = join(ordner, 'ui');
  const feld = manifest.oberflaeche;
  const da = existsSync(ui) && statSync(ui).isDirectory();
  if (feld === undefined && !da) return null;
  if (feld === undefined) throw new Error('ui/ ist da, jhmod.json nennt aber kein Feld oberflaeche, zum Beispiel {"einstieg": "index.html"}');
  if (!da) throw new Error('jhmod.json nennt oberflaeche, der Ordner ui/ fehlt');
  const dateien = ordnerLesen(ui);
  const einstieg = feld?.einstieg ?? G.einstiegVorgabe;
  if (!dateien.some(d => d.pfad === einstieg) || mimeVon(einstieg) !== 'text/html') throw new Error(`Einstieg ${einstieg} fehlt unter ui/ (eine .html-Datei)`);
  return abschnittBauen(dateien);
}

function u32(n) { const b = Buffer.alloc(4); b.writeUInt32BE(n); return b; }
function leb(n) { const b = []; do { let x = n & 0x7f; n >>>= 7; if (n) x |= 0x80; b.push(x); } while (n); return Buffer.from(b); }

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [ordner] = process.argv.slice(2);
  if (!ordner) {
    console.error('Aufruf: node werkzeuge/oberflaeche.mjs <ordner des moduls>');
    process.exit(2);
  }
  try {
    const manifest = JSON.parse(readFileSync(join(ordner, 'jhmod.json'), 'utf8'));
    const a = oberflaecheFuer(ordner, manifest);
    console.log(a ? `ok ${ordnerLesen(join(ordner, 'ui')).length} Dateien, ${a.length} Bytes im Abschnitt ${G.abschnitt}` : 'keine Oberflaeche (kein Feld oberflaeche, kein ui/)');
  } catch (fehler) {
    console.error(fehler.message);
    process.exit(1);
  }
}
