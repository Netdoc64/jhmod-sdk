// Schnittstellen auf der Kommandozeile. Liest nur; allein "bietet --schreiben" aendert jhmod.json.
//
//   node werkzeuge/schnittstelle-cli.mjs pruefen <ordner des moduls>               Form, Beispiele, Abgleich mit bietet
//   node werkzeuge/schnittstelle-cli.mjs bietet <ordner des moduls> [--schreiben]  die Liste bietet aus den Dateien erzeugen
//   node werkzeuge/schnittstelle-cli.mjs vergleichen <alt> <neu>                   bricht neu die Aufrufer von alt?
//   node werkzeuge/schnittstelle-cli.mjs beispiele <ordner> <antworten.json> [--schreiben]
//                                                   Beispiele aus echten Antworten setzen (nur mit --schreiben)
//
// antworten.json: { "<werkzeug>": { "eingabe": {...}, "ausgabe": {...} }, ... }, etwa aus einem Test des Moduls, der
// jedes Werkzeug mit Beispieldaten ruft und schreibt, was es antwortet. So zeigen die Beispiele, was das Modul wirklich
// liefert, statt was jemand von Hand hineinschrieb. Geschrieben wird nur, wenn danach alles passt.
//
// <alt> und <neu> sind je ein Modulordner oder ein .jhmod. Ausgang: 0 gut, 1 Befunde, 2 falscher Aufruf.
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { FORMAT } from './packen.mjs';
import { REGELN, ausPaket, bietetAus, dateiname, modulBefunde, schnittstelleBefunde, vertraeglichkeit } from './schnittstelle.mjs';

const melden = (code, text) => ({ code, text });

/** Die Schnittstellen im Ordner eines Moduls, nach Dateiname sortiert. Ohne Ordner eine leere Liste. */
export function ausOrdner(ordner) {
  const dort = join(ordner, REGELN.ordner);
  const liste = [], befunde = [];
  if (!existsSync(dort)) return { liste, befunde };
  for (const datei of readdirSync(dort).filter(n => n.endsWith('.json')).sort()) {
    try {
      const roh = readFileSync(join(dort, datei));
      if (roh.length > REGELN.dateiHoechstBytes) { befunde.push(melden('schnittstelle_zu_gross', `${datei}: ${roh.length} Bytes, erlaubt ${REGELN.dateiHoechstBytes}`)); continue; }
      const s = JSON.parse(roh.toString('utf8'));
      if (datei !== dateiname(s?.name)) befunde.push(melden('schnittstelle_name', `${datei}: muss ${dateiname(s?.name)} heissen`));
      liste.push(s);
    } catch (fehler) { befunde.push(melden('schnittstelle_ungueltig', `${datei}: ${fehler.message}`)); }
  }
  return { liste, befunde };
}

/** Schnittstellen eines Modulordners oder eines .jhmod, geprueft gegen dessen Manifest. */
export function lesen(quelle) {
  if (statSync(quelle).isDirectory()) {
    const manifest = JSON.parse(readFileSync(join(quelle, 'jhmod.json'), 'utf8'));
    const { liste, befunde } = ausOrdner(quelle);
    return { manifest, liste, befunde: befunde.length ? befunde : liste.length || manifest.bietet?.length ? modulBefunde(manifest, liste) : [] };
  }
  const b = readFileSync(quelle);
  const kopf = FORMAT.magic.length + 4;
  if (b.subarray(0, FORMAT.magic.length).toString('ascii') !== FORMAT.magic) throw new Error(`${quelle} ist kein .jhmod`);
  const n = b.readUInt32BE(FORMAT.magic.length);
  const manifest = JSON.parse(b.subarray(kopf, kopf + n).toString('utf8'));
  const teile = WebAssembly.Module.customSections(new WebAssembly.Module(b.subarray(kopf + n)), REGELN.abschnitt);
  return { manifest, ...ausPaket(manifest, teile.map(t => new Uint8Array(t))) };
}

/**
 * Setzt die Beispiele der Schnittstellen eines Modulordners aus echten Antworten. Ohne `schreiben` nur Befunde und
 * die Liste, was sich aendern wuerde.
 * @returns {{befunde:{code:string,text:string}[], geaendert:string[]}}
 */
export function beispieleSetzen(ordner, antworten, { schreiben = false } = {}) {
  const { liste, befunde } = ausOrdner(ordner);
  if (befunde.length) return { befunde, geaendert: [] };
  if (!antworten || typeof antworten !== 'object' || Array.isArray(antworten)) {
    return { befunde: [melden('beispiele_ungueltig', 'Die Antworten sind kein Objekt { werkzeug: { eingabe, ausgabe } }.')], geaendert: [] };
  }
  const bekannt = new Set(bietetAus(liste));
  const aus = [];
  for (const [name, b] of Object.entries(antworten)) {
    if (!bekannt.has(name)) aus.push(melden('beispiele_unbekannt', `${name}: steht in keiner Schnittstelle dieses Moduls`));
    else if (!b || typeof b.eingabe !== 'object' || typeof b.ausgabe !== 'object' || !b.eingabe || !b.ausgabe) {
      aus.push(melden('beispiele_ungueltig', `${name}: braucht eingabe und ausgabe als Objekt`));
    }
  }
  if (aus.length) return { befunde: aus, geaendert: [] };
  const geaendert = [];
  const neu = liste.map(s => {
    const werkzeuge = Object.fromEntries(Object.entries(s.werkzeuge).map(([name, w]) => {
      const b = antworten[name];
      if (!b) return [name, w];
      const beispiel = { eingabe: b.eingabe, ausgabe: b.ausgabe };
      if (JSON.stringify(beispiel) !== JSON.stringify(w.beispiel)) geaendert.push(name);
      return [name, { ...w, beispiel }];
    }));
    return { ...s, werkzeuge };
  });
  for (const s of neu) aus.push(...schnittstelleBefunde(s));
  if (aus.length || !schreiben) return { befunde: aus, geaendert };
  for (const s of neu) writeFileSync(join(ordner, REGELN.ordner, dateiname(s.name)), `${JSON.stringify(s, null, 2)}\n`);
  return { befunde: lesen(ordner).befunde, geaendert };
}

function lauf([befehl, ...rest]) {
  const schreiben = rest.includes('--schreiben');
  const [a, b] = rest.filter(x => x !== '--schreiben');
  if (befehl === 'pruefen' && a) return lesen(a).befunde;
  if (befehl === 'vergleichen' && b) {
    const [alt, neu] = [lesen(a), lesen(b)];
    return [...alt.befunde, ...neu.befunde].length ? [...alt.befunde, ...neu.befunde] : vertraeglichkeit(alt.liste, neu.liste);
  }
  if (befehl === 'bietet' && a) {
    const { liste, befunde } = ausOrdner(a);
    if (befunde.length) return befunde;
    const namen = bietetAus(liste);
    if (!schreiben) { console.log(JSON.stringify(namen)); return []; }
    const datei = join(a, 'jhmod.json');
    const manifest = JSON.parse(readFileSync(datei, 'utf8'));
    writeFileSync(datei, `${JSON.stringify({ ...manifest, bietet: namen }, null, 2)}\n`);
    return lesen(a).befunde;
  }
  if (befehl === 'beispiele' && b) {
    const { befunde, geaendert } = beispieleSetzen(a, JSON.parse(readFileSync(b, 'utf8')), { schreiben });
    if (!befunde.length) console.log(`${schreiben ? 'gesetzt' : 'würde setzen'}: ${geaendert.length ? geaendert.join(', ') : 'nichts, die Beispiele stimmen schon'}`);
    return befunde;
  }
  console.error('Aufruf: node werkzeuge/schnittstelle-cli.mjs pruefen <ordner> | bietet <ordner> [--schreiben] | vergleichen <alt> <neu> | beispiele <ordner> <antworten.json> [--schreiben]');
  process.exit(2);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const befunde = lauf(process.argv.slice(2));
    for (const x of befunde) console.error(`${x.code}: ${x.text}`);
    if (befunde.length) process.exitCode = 1;
    else if (!['bietet', 'beispiele'].includes(process.argv[2]) || process.argv.includes('--schreiben')) console.log('ok');
  } catch (fehler) {
    console.error(fehler.message);
    process.exitCode = 1;
  }
}
