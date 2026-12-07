// Prueft ein gebautes Modul gegen den Vertrag (jhmod-modul/vertrag.json):
// genau die Exporte, nur erlaubte Importe, jhmod_abi() = abi, und die
// Ereignisse "start", "takt" und "strom" (unbekannte Quelle) liefern je eine
// Ansicht der richtigen Fassung. Werkzeugrufe und http beantwortet ein Ersatz
// mit einer Abweisung; der Speicher ist leer und nimmt Schreiben an.
//
//   node werkzeuge/wasm-pruefen.mjs <modul.wasm> [...]

import { readFileSync } from 'node:fs';

const vertrag = JSON.parse(readFileSync(new URL('../jhmod-modul/vertrag.json', import.meta.url), 'utf8'));
const LINKER_GLOBALS = ['__data_end', '__heap_base'];
const dateien = process.argv.slice(2);
if (!dateien.length) {
  console.error('Aufruf: node werkzeuge/wasm-pruefen.mjs <modul.wasm> [...]');
  process.exit(2);
}

function benoetigteFassung(wert) {
  let soll = vertrag.ansichtGrundfassung;
  const gehe = v => {
    if (Array.isArray(v)) v.forEach(gehe);
    else if (v && typeof v === 'object') {
      soll = Math.max(soll, vertrag.nurAbFassung[v.art] ?? 0);
      Object.values(v).forEach(gehe);
    }
  };
  gehe(wert);
  return soll;
}

const fehler = [];
for (const datei of dateien) {
  const melde = satz => fehler.push(`${datei}: ${satz}`);
  const modul = new WebAssembly.Module(readFileSync(datei));

  // __data_end und __heap_base legt der Linker je nach rustc-Fassung als
  // Globals dazu. Der Host fragt nur die Exporte des Vertrags ab, sie stoeren
  // ihn nicht; alles andere muss genau dem Vertrag entsprechen.
  const exporte = WebAssembly.Module.exports(modul)
    .filter(e => !(e.kind === 'global' && LINKER_GLOBALS.includes(e.name)))
    .map(e => e.name)
    .sort();
  const erwartet = [...vertrag.exporte].sort();
  if (JSON.stringify(exporte) !== JSON.stringify(erwartet)) {
    melde(`Exporte ${exporte.join(', ')}; erwartet ${erwartet.join(', ')}`);
  }
  for (const i of WebAssembly.Module.imports(modul)) {
    if (!(vertrag.importe[i.module] ?? []).includes(i.name)) melde(`unerlaubter Import ${i.module}.${i.name}`);
  }
  if (fehler.length) continue;

  let speicher;
  const abweisung = new TextEncoder().encode(JSON.stringify({ ok: false, code: 'pruefung', message: 'kein Host', next: null }));
  // Ersatz fuer jeden Import des Vertrags. Was das Modul nicht importiert,
  // ignoriert WebAssembly.Instance; fehlt hier einer, scheitert das Laden.
  const ersatz = {
    rufen: () => abweisung.length,
    antwort: (ptr, cap) => {
      const n = Math.min(cap, abweisung.length);
      new Uint8Array(speicher.buffer, ptr, n).set(abweisung.subarray(0, n));
      return n;
    },
    speicher_lesen: () => vertrag.speicherCodes.nichtGefunden,
    speicher_schreiben: () => 0,
    http: () => abweisung.length,
  };
  const fehlt = (vertrag.importe.jhmod ?? []).filter(n => !(n in ersatz));
  if (fehlt.length) {
    console.error(`wasm-pruefen.mjs kennt Importe des Vertrags nicht: ${fehlt.join(', ')}`);
    process.exit(2);
  }
  const instanz = new WebAssembly.Instance(modul, { jhmod: ersatz });
  const x = instanz.exports;
  speicher = x.memory;
  if (x.jhmod_abi() !== vertrag.abi) melde(`jhmod_abi() = ${x.jhmod_abi()}, erwartet ${vertrag.abi}`);

  const probe = [
    { art: 'start' },
    { art: 'takt' },
    { art: 'strom', quelle: 'pruefung.unbekannt', v: 1, daten: { wert: 1 } },
  ];
  for (const ereignis of probe) {
    const bytes = new TextEncoder().encode(JSON.stringify(ereignis));
    const ptr = x.jhmod_puffer(bytes.length);
    new Uint8Array(speicher.buffer, ptr, bytes.length).set(bytes);
    const rc = x.jhmod_ereignis(ptr, bytes.length);
    if (rc !== 0) {
      melde(`jhmod_ereignis(${ereignis.art}) = ${rc}`);
      continue;
    }
    const laenge = x.jhmod_ansicht_len();
    if (laenge > vertrag.grenzen.ansichtMaxBytes) melde(`Ansicht groesser als ${vertrag.grenzen.ansichtMaxBytes} Bytes`);
    const text = new TextDecoder('utf-8', { fatal: true })
      .decode(new Uint8Array(speicher.buffer, x.jhmod_ansicht_ptr(), laenge));
    const ansicht = JSON.parse(text);
    // Wie das SDK (graph::fassung): die Grundfassung, ausser ein Element braucht
    // nach nurAbFassung eine hoehere.
    const soll = benoetigteFassung(ansicht);
    if (ansicht.ansicht !== soll) melde(`Ansicht-Fassung ${ansicht.ansicht}, erwartet ${soll}`);
  }
  if (!fehler.some(f => f.startsWith(datei))) console.log(`ok ${datei}`);
}

if (fehler.length) {
  for (const f of fehler) console.error(f);
  process.exit(1);
}
