// Prueft ein gebautes Modul gegen den Vertrag (jhmod-modul/vertrag.json):
// genau die Exporte, nur erlaubte Importe, jhmod_abi() eine der ABIs aus abiAkzeptiert
// (welche, steht im jhmod.json des Moduls; das prueft die Paketpruefung), und die
// Ereignisse "start", "takt", "strom" (unbekannte Quelle) und "schirm" liefern je
// eine Ansicht der richtigen Fassung. Werkzeugrufe beantwortet ein Ersatz mit einer
// Abweisung.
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

// Felder, die eine Art erst ab einer hoeheren Fassung hat (nurAbFassungFelder): an der
// Werkbank selbst, an ihren Knoten und an ihren Kanten.
function felderFassung(v) {
  if (v.art !== 'werkbank') return 0;
  const ab = vertrag.nurAbFassungFelder;
  const hoechste = (o, felder) => Math.max(0, ...Object.entries(felder).filter(([f]) => f in o).map(([, n]) => n));
  return Math.max(hoechste(v, ab.werkbank), ...(v.knoten ?? []).map(k => hoechste(k, ab.werkbankKnoten)),
    ...(v.kanten ?? []).map(k => hoechste(k, ab.werkbankKante)));
}

function benoetigteFassung(wert) {
  let soll = vertrag.ansichtGrundfassung;
  const gehe = v => {
    if (Array.isArray(v)) v.forEach(gehe);
    else if (v && typeof v === 'object') {
      soll = Math.max(soll, vertrag.nurAbFassung[v.art] ?? 0, felderFassung(v));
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
  const instanz = new WebAssembly.Instance(modul, {
    jhmod: {
      rufen: () => abweisung.length,
      antwort: (ptr, cap) => {
        const n = Math.min(cap, abweisung.length);
        new Uint8Array(speicher.buffer, ptr, n).set(abweisung.subarray(0, n));
        return n;
      },
      // Ab ABI 4: ein leerer Speicher (Lesen -5 = nicht gefunden, Schreiben gelingt)
      // und kein Netz (-1). Ein Modul muss mit beidem starten koennen.
      speicher_lesen: () => -5,
      speicher_schreiben: () => 0,
      http: () => -1,
      // Ab ABI 5: Zufall ohne Host (-3); wer ihn braucht, muss auch damit starten koennen.
      zufall: () => -3,
    },
  });
  const x = instanz.exports;
  speicher = x.memory;
  const akzeptiert = vertrag.abiAkzeptiert ?? [vertrag.abi];
  if (!akzeptiert.includes(x.jhmod_abi())) {
    melde(`jhmod_abi() = ${x.jhmod_abi()}, erwartet eine von ${akzeptiert.join(', ')}`);
  }

  const probe = [
    { art: 'start' },
    { art: 'takt' },
    { art: 'strom', quelle: 'pruefung.unbekannt', v: 1, daten: { wert: 1 } },
    { art: 'schirm', ansicht: vertrag.ansicht },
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
