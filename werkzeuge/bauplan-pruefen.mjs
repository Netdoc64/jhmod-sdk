// Prueft den Bauplan fuer Coding-Agenten (vorlage/AGENTS.md) gegen den Vertrag
// (jhmod-modul/vertrag.json): Exporte, Importe, Ereignisse, Elemente der Ansicht,
// Wertlisten, Grenzen und die KI-Karte. Dazu: die Verweise CLAUDE.md und
// GEMINI.md, die ABI von Manifest, Makro und README in Vorlage und Beispiel, die
// Quelle der Crate in der Vorlage und das Beispiel-Manifest im Bauplan. Ohne Rust, in Millisekunden.
//
//   node werkzeuge/bauplan-pruefen.mjs
//
// Andere Pruefungen koennen pruefen() und tabelle() importieren.

import { existsSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const SDK = resolve(fileURLToPath(new URL('..', import.meta.url)));

/** Backtick-Woerter einer Zelle, in Reihenfolge. */
export const woerter = zelle => [...zelle.matchAll(/`([^`]+)`/g)].map(m => m[1]);

/**
 * Die Markdown-Tabelle, deren erste Kopfzelle `kopf` heisst, als Zeilen von Zellen
 * (ohne Kopf und Trennzeile). Wirft, wenn es sie nicht genau einmal gibt.
 */
export function tabelle(text, kopf) {
  const zeilen = text.split(/\r?\n/);
  const zellen = z => z.trim().replace(/^\|/, '').replace(/\|$/, '').split('|').map(c => c.trim());
  const funde = [];
  for (let i = 0; i < zeilen.length; i++) {
    const davor = i > 0 ? zeilen[i - 1].trim() : '';
    if (!zeilen[i].trim().startsWith('|') || davor.startsWith('|')) continue;
    if (zellen(zeilen[i])[0] !== kopf) continue;
    const rows = [];
    for (let j = i + 2; j < zeilen.length && zeilen[j].trim().startsWith('|'); j++) rows.push(zellen(zeilen[j]));
    funde.push(rows);
  }
  if (funde.length !== 1) throw new Error(`Tabelle „${kopf}“ ${funde.length}-mal gefunden, erwartet genau einmal`);
  return funde[0];
}

const gleich = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const sortiert = a => [...a].sort();

/** Prueft den Bauplan. Gibt Befunde als Saetze zurueck; leer heisst gut. */
export function pruefen(wurzel = SDK) {
  const lies = p => readFileSync(join(wurzel, p), 'utf8');
  const vertrag = JSON.parse(lies('jhmod-modul/vertrag.json'));
  const plan = lies('vorlage/AGENTS.md');
  const befunde = [];
  const soll = (ok, satz) => {
    if (!ok) befunde.push(satz);
  };
  const tab = kopf => {
    try {
      return tabelle(plan, kopf);
    } catch (e) {
      befunde.push(`vorlage/AGENTS.md: ${e.message}`);
      return [];
    }
  };
  const ersteSpalte = rows => rows.map(r => woerter(r[0])[0]);

  // Exporte
  const exporte = ersteSpalte(tab('Export'));
  soll(gleich(sortiert(exporte), sortiert(vertrag.exporte)),
    `Exporte im Bauplan ${exporte} ≠ Vertrag ${vertrag.exporte}`);

  // Importe mit ab-ABI
  const ab = Math.min(...vertrag.unterstuetzt);
  const importe = tab('Import');
  const namen = importe.map(r => (woerter(r[0])[0] ?? '').replace(/^jhmod\./, ''));
  soll(gleich(sortiert(namen), sortiert(vertrag.importe.jhmod)),
    `Importe im Bauplan ${namen} ≠ Vertrag ${vertrag.importe.jhmod}`);
  for (const r of importe) {
    const n = (woerter(r[0])[0] ?? '').replace(/^jhmod\./, '');
    const erwartet = vertrag.importeNurAbAbi[n] ?? ab;
    soll(Number(r[1]) === erwartet, `Import jhmod.${n}: ab ABI ${r[1]} im Bauplan, Vertrag ${erwartet}`);
  }

  // Ereignisse und ihre Felder
  const ereignisse = tab('Ereignis');
  soll(gleich(sortiert(ersteSpalte(ereignisse)), sortiert(Object.keys(vertrag.ereignisse))),
    `Ereignisse im Bauplan ${ersteSpalte(ereignisse)} ≠ Vertrag ${Object.keys(vertrag.ereignisse)}`);
  for (const r of ereignisse) {
    const art = woerter(r[0])[0];
    const felder = (vertrag.ereignisse[art] ?? []).filter(f => f !== 'art');
    soll(gleich(woerter(r[1]), felder), `Ereignis ${art}: Felder ${woerter(r[1])} im Bauplan, Vertrag ${felder}`);
  }

  // Elemente der Ansicht, Felder und Fassung
  const elemente = tab('Element');
  soll(gleich(sortiert(ersteSpalte(elemente)), sortiert(Object.keys(vertrag.elemente))),
    `Elemente im Bauplan ${ersteSpalte(elemente)} ≠ Vertrag ${Object.keys(vertrag.elemente)}`);
  for (const r of elemente) {
    const art = woerter(r[0])[0];
    const felder = (vertrag.elemente[art] ?? []).filter(f => f !== 'art');
    soll(gleich(woerter(r[1]), felder), `Element ${art}: Felder ${woerter(r[1])} im Bauplan, Vertrag ${felder}`);
    const fassung = vertrag.nurAbFassung[art] ?? vertrag.ansichtGrundfassung;
    soll(Number(r[2]) === fassung, `Element ${art}: ab Fassung ${r[2]} im Bauplan, Vertrag ${fassung}`);
  }

  // Wertlisten
  const listen = { ton: vertrag.toene, stil: vertrag.stile, feldtyp: vertrag.feldtypen };
  const wertlisten = tab('Wertliste');
  soll(gleich(sortiert(ersteSpalte(wertlisten)), sortiert(Object.keys(listen))),
    `Wertlisten im Bauplan ${ersteSpalte(wertlisten)} ≠ ${Object.keys(listen)}`);
  for (const r of wertlisten) {
    const name = woerter(r[0])[0];
    soll(gleich(woerter(r[1]), listen[name]), `Wertliste ${name}: ${woerter(r[1])} im Bauplan, Vertrag ${listen[name]}`);
  }

  // Grenzen: jede genannte gibt es im Vertrag, mit demselben Wert
  const grenzen = tab('Grenze');
  soll(grenzen.length > 0, 'Tabelle Grenze ist leer');
  for (const r of grenzen) {
    const name = woerter(r[0])[0] ?? '';
    const wert = name.split('.').reduce((o, k) => o?.[k], vertrag.grenzen);
    soll(typeof wert === 'number', `Grenze ${name} gibt es im Vertrag nicht`);
    soll(Number(r[1]) === wert, `Grenze ${name}: ${r[1]} im Bauplan, Vertrag ${wert}`);
  }
  // Fliesstext nennt zwei Grenzen als Zahl
  soll(plan.includes(`höchstens ${vertrag.speicherSchluesselMaxBytes} Bytes`),
    `Bauplan nennt die Laenge eines Speicher-Schluessels nicht als ${vertrag.speicherSchluesselMaxBytes} Bytes`);

  // Erweitern statt doppeln: der Abschnitt steht vor dem Bauweg, der Bauweg beginnt mit ihm, und die Regeln nennen `bietet`
  const erweitern = plan.indexOf('\n## Erweitern statt doppeln');
  const bauweg = plan.indexOf('\n## Vom Wunsch zum fertigen Modul');
  soll(erweitern >= 0 && erweitern < bauweg, 'Bauplan: Abschnitt „Erweitern statt doppeln“ fehlt oder steht nicht vor dem Bauweg');
  soll(/^0\. \*\*Vorhandenes prüfen\*\*/m.test(plan.slice(bauweg)), 'Bauplan: der Bauweg beginnt nicht mit „Vorhandenes prüfen“');
  const regeln = tab('Regel');
  soll(regeln.length >= 5, `Bauplan: Tabelle der Bauregeln (Kopf „Regel“) hat ${regeln.length} Zeilen, verlangt sind mindestens 5`);
  soll(regeln.some(r => woerter(r[0]).includes('bietet')), 'Bauplan: keine Bauregel nennt `bietet`');

  // KI-Karte: Grenzen und Ueberschriften des Geruests
  for (const r of tab('KI-Grenze')) {
    const name = woerter(r[0])[0] ?? '';
    soll(Number(r[1]) === vertrag.kiKarte[name], `KI-Grenze ${name}: ${r[1]} im Bauplan, Vertrag ${vertrag.kiKarte[name]}`);
  }
  const ki = plan.slice(plan.indexOf('## KI-Karte'));
  const geruest = ki.match(/```markdown\r?\n([\s\S]*?)```/);
  soll(geruest, 'Bauplan: Geruest von ki.md (```markdown) im Abschnitt KI-Karte fehlt');
  const ueber = t => [...t.matchAll(/^## (.+?)\s*$/gm)].map(m => m[1]);
  if (geruest) {
    soll(gleich(ueber(geruest[1]), vertrag.kiKarte.ueberschriften),
      `Geruest von ki.md: ${ueber(geruest[1])} ≠ Vertrag ${vertrag.kiKarte.ueberschriften}`);
  }
  soll(gleich(ueber(lies('vorlage/ki.md')), vertrag.kiKarte.ueberschriften),
    `vorlage/ki.md: Ueberschriften ${ueber(lies('vorlage/ki.md'))} ≠ Vertrag`);

  // Manifest: Beispiel im Bauplan, Vorlage und Beispielmodul nennen nur Felder der Tabelle
  const manifest = tab('Manifest-Feld');
  const felder = ersteSpalte(manifest);
  const pflicht = manifest.filter(r => r[1] === 'ja').map(r => woerter(r[0])[0]);
  const beispiel = plan.match(/```json\r?\n(\{[\s\S]*?\})\r?\n```/);
  soll(beispiel, 'Bauplan: Beispiel-Manifest (```json) fehlt');
  const manifeste = { 'vorlage/jhmod.json': lies('vorlage/jhmod.json'), 'beispiele/zaehler/jhmod.json': lies('beispiele/zaehler/jhmod.json') };
  if (beispiel) manifeste['Beispiel im Bauplan'] = beispiel[1];
  for (const [ort, text] of Object.entries(manifeste)) {
    let m;
    try {
      m = JSON.parse(text);
    } catch (e) {
      befunde.push(`${ort}: kein JSON (${e.message})`);
      continue;
    }
    for (const k of Object.keys(m)) soll(felder.includes(k), `${ort}: Feld ${k} fehlt in der Tabelle Manifest-Feld`);
    for (const k of pflicht) soll(k in m, `${ort}: Pflichtfeld ${k} fehlt`);
    soll(vertrag.abiAkzeptiert.includes(m.abi), `${ort}: abi ${m.abi} nicht in abiAkzeptiert`);
  }

  // ABI im Manifest = ABI im Makro
  for (const [manifestPfad, lib] of [['vorlage/jhmod.json', 'vorlage/src/lib.rs'], ['beispiele/zaehler/jhmod.json', 'beispiele/zaehler/src/lib.rs']]) {
    const abi = JSON.parse(lies(manifestPfad)).abi;
    const makro = lies(lib).match(/jhmod_modul!\([^;]*?abi\s*=\s*(\d+)\s*\)/);
    const gemeldet = makro ? Number(makro[1]) : vertrag.abi;
    soll(gemeldet === abi, `${lib}: jhmod_modul! meldet abi ${gemeldet}, ${manifestPfad} sagt ${abi}`);
  }

  // Die Fassungen der Ansicht stehen ueberall gleich
  for (const datei of ['README.md', 'docs/ANSICHT.md', 'jhmod-modul/Cargo.toml']) {
    soll(lies(datei).includes(`v1 bis v${vertrag.ansicht}`), `${datei}: nennt nicht „v1 bis v${vertrag.ansicht}“`);
  }

  // README der Vorlage nennt die ABI des Manifests
  const abiReadme = lies('vorlage/README.md').match(/Modul für ABI (\d+)/)?.[1];
  const abiVorlage = JSON.parse(lies('vorlage/jhmod.json')).abi;
  soll(Number(abiReadme) === abiVorlage, `vorlage/README.md: ABI ${abiReadme}, vorlage/jhmod.json sagt ${abiVorlage}`);

  // Quelle der Crate: das Repo, das die Crate selbst nennt, mit der Hauptversion des Vertrags. Eine Registry-Angabe
  // allein ("5") laesst sich nicht aufloesen, solange die Crate dort nicht liegt.
  const repo = lies('jhmod-modul/Cargo.toml').match(/^repository = "([^"]+)"/m)?.[1];
  const quelle = `jhmod-modul = { git = "${repo}", version = "${vertrag.abi}" }`;
  for (const datei of ['vorlage/Cargo.toml', 'README.md', 'jhmod-modul/README.md']) {
    soll(lies(datei).split(/\r?\n/).includes(quelle), `${datei}: Zeile ${quelle} fehlt`);
  }

  // Ein Rust ohne rustup ist erlaubt: der Befehl steht nie ohne Bedingung in einem Codeblock.
  for (const datei of ['README.md', 'AGENTS.md', 'vorlage/README.md', 'vorlage/AGENTS.md']) {
    soll(!/^\s*rustup /m.test(lies(datei)), `${datei}: rustup ohne Bedingung; ein Rust aus einem eigenen Paket hat es nicht`);
  }

  // Der Befehl zum Anlegen fragt sonst nach der Beschreibung und scheitert ohne Terminal (Coding-Agenten)
  for (const datei of ['README.md', 'AGENTS.md', 'vorlage/cargo-generate.toml']) {
    for (const z of lies(datei).split(/\r?\n/).filter(x => x.includes('cargo generate --git'))) {
      soll(z.includes(' -d beschreibung='), `${datei}: cargo generate ohne -d beschreibung=`);
    }
  }

  // Verweise fuer Claude Code und Gemini CLI
  for (const [datei, verweis] of [['vorlage/CLAUDE.md', '@AGENTS.md'], ['vorlage/GEMINI.md', '@./AGENTS.md'], ['CLAUDE.md', '@AGENTS.md'], ['GEMINI.md', '@./AGENTS.md']]) {
    soll(existsSync(join(wurzel, datei)) && lies(datei).split(/\r?\n/).includes(verweis), `${datei} fehlt oder verweist nicht mit ${verweis}`);
  }
  soll(existsSync(join(wurzel, 'AGENTS.md')), 'AGENTS.md im SDK fehlt');

  // Platzhalter: nur die drei der Vorlage
  for (const p of plan.matchAll(/\{\{\s*([^}]*?)\s*\}\}/g)) {
    soll(['project-name', 'crate_name', 'beschreibung'].includes(p[1]), `vorlage/AGENTS.md: unbekannter Platzhalter ${p[0]}`);
  }
  soll(!/\{%/.test(plan), 'vorlage/AGENTS.md: {% ist eine Anweisung von cargo-generate');
  return befunde;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const befunde = pruefen();
  if (befunde.length) {
    console.error(`Bauplan weicht vom Vertrag ab:\n- ${befunde.join('\n- ')}`);
    process.exit(1);
  }
  console.log('Bauplan ok');
}
