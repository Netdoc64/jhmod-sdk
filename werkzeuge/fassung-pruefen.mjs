// Liest den Unterschied zweier Staende eines Moduls und laesst eine KI urteilen. Laeuft im gemeinsamen
// Workflow, nie auf dem PC des Autors. Fuehrt nichts aus dem Repo aus und gibt der KI kein Werkzeug: sie sieht nur den Text.
//
//   node werkzeuge/fassung-pruefen.mjs <ordner des moduls> <basis> <kopf>
//
// Braucht das Programm claude und CLAUDE_CODE_OAUTH_TOKEN. Schreibt urteil und grund nach GITHUB_OUTPUT. Kommt kein Urteil
// zustande, endet es mit Fehler: dann wartet die Fassung auf einen Menschen.
import { execFileSync, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { appendFileSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { einwand } from './pruefung/fassung.mjs';

const EIGENE = JSON.parse(readFileSync(new URL('./pruefung/eigene.json', import.meta.url), 'utf8'));
const COMMIT = /^[0-9a-f]{40}$/;
const NORMALE_DATEI = ['000000', '100644', '100755'];

// Bild, Schrift oder Ton unter ui/, und der Inhalt faengt auch so an.
function istMedium(pfad, bytes, medien) {
  const endung = /\.([a-z0-9]+)$/.exec(pfad)?.[1];
  // Den Namen liest die KI, den Inhalt nicht: nur schlichte Namen.
  if (!/^[\w./-]{1,120}$/.test(pfad) || !/^(?:.+\/)?ui\//.test(pfad) || !endung || !Object.hasOwn(medien, endung)) return false;
  return medien[endung].some(k => bytes.subarray(k.ab, k.ab + k.hex.length / 2).toString('hex') === k.hex);
}

/** Der Vergleich zweier Commits, wie ihn einwand() erwartet, dazu der Text fuer die KI und die geaenderten Medien. */
export function vergleich(ordner, basis, kopf, daten = EIGENE) {
  for (const c of [basis, kopf]) if (!COMMIT.test(c)) throw new Error('basis und kopf: volle Commits.');
  const roh = (...args) => execFileSync('git', ['-C', ordner, ...args], { maxBuffer: 256 * 1024 * 1024 });
  const git = (...args) => roh(...args).toString('utf8');
  const da = args => spawnSync('git', ['-C', ordner, ...args]).status === 0;
  if (!da(['cat-file', '-e', `${basis}^{commit}`]) || !da(['merge-base', '--is-ancestor', basis, kopf])) {
    return { v: { voraus: 0, zurueck: 1, dateien: [], vollstaendig: true }, diff: '', medien: [], lock: { alt: null, neu: null } };
  }
  // --text: ein Eintrag in .gitattributes kann nichts vor dem Pruefer verstecken. Umbenannt zaehlt als weg und neu.
  const unterschied = (zeilen, pfad) => git('diff', '--text', '--no-ext-diff', '--no-textconv', '--no-renames', '--no-color',
    `-U${zeilen}`, basis, kopf, '--', `:(top,literal)${pfad}`);
  const teile = git('diff', '--raw', '-z', '--no-abbrev', '--no-renames', basis, kopf).split('\0').filter(Boolean);
  const [dateien, medien, texte] = [[], [], []];
  for (let i = 0; i < teile.length; i += 2) {
    const [altModus, neuModus, altBlob, neuBlob, art] = teile[i].slice(1).split(' ');
    const datei = teile[i + 1];
    const status = { A: 'added', D: 'removed', M: 'modified' }[art] ?? 'changed';
    const normal = [altModus, neuModus].every(m => NORMALE_DATEI.includes(m));
    const inhalte = !normal ? [] : [altBlob, neuBlob].filter(b => !/^0+$/.test(b)).map(b => roh('cat-file', 'blob', b));
    // Verweise, Submodule und Binaeres bekommen keinen patch: das liest niemand, also ein Mensch.
    if (!normal || inhalte.some(b => b.includes(0) || !Buffer.from(b.toString('utf8')).equals(b))) {
      if (normal && inhalte.every(b => istMedium(datei, b, daten.medien))) medien.push(`${datei} (${{ added: 'neu', removed: 'weg' }[status] ?? 'geaendert'})`);
      else dateien.push({ datei, vorher: null, status, zeilen: 0 });
      continue;
    }
    const kurz = unterschied(0, datei);
    const ab = kurz.indexOf('\n@@');
    const patch = ab === -1 ? '' : kurz.slice(ab + 1);
    dateien.push({ datei, vorher: null, status, patch, zeilen: patch.split('\n').filter(z => /^[+-]/.test(z)).length });
    texte.push(unterschied(daten.umfeldZeilen, datei));
  }
  const lock = stand => (da(['cat-file', '-e', `${stand}:Cargo.lock`]) ? git('show', `${stand}:Cargo.lock`) : null);
  return { v: { voraus: Number(git('rev-list', '--count', `${basis}..${kopf}`)), zurueck: 0, dateien, vollstaendig: true },
    diff: texte.join('\n'), medien, lock: { alt: lock(basis), neu: lock(kopf) } };
}

/** Der Auftrag an die KI. Ersetzt wird in einem Durchgang: Platzhalter im Diff bleiben Text. */
export function auftragText(werte, daten = EIGENE) {
  return daten.auftrag.join('\n').replace(/\{(\w+)\}/g, (ganz, name) => (Object.hasOwn(werte, name) ? werte[name] : ganz));
}

// Eine Zeile ohne Steuerzeichen: der Grund geht nach GITHUB_OUTPUT, und Dateinamen darin bestimmt der Autor.
const einzeilig = text => text.replace(/[\p{C}\p{Zl}\p{Zp}]+/gu, ' ').trim().slice(0, 1000);

/** Das Urteil aus der Antwort von claude --output-format json. Wirft, wenn es keins ist. */
export function liesUrteil(text, kopf) {
  let r;
  try { r = JSON.parse(text); } catch { throw new Error('Die KI antwortet nicht als JSON.'); }
  const u = r?.structured_output;
  if (r?.is_error || !u || !['sicher', 'unsicher'].includes(u.urteil) || typeof u.grund !== 'string') throw new Error('Die KI hat kein Urteil abgegeben.');
  if (u.kopf !== kopf) throw new Error('Das Urteil gilt fuer einen anderen Stand.');
  return { urteil: u.urteil, grund: einzeilig(u.grund) };
}

export function frageClaude(auftrag, daten = EIGENE, programm = 'claude') {
  const leer = mkdtempSync(join(tmpdir(), 'pruefer-'));
  try {
    // Leerer Ordner, keine Einstellungen, keine Werkzeuge: das Repo kann dem Pruefer nichts unterschieben.
    const r = spawnSync(programm, ['-p', '--output-format', 'json', '--model', daten.modell, '--tools', '', '--strict-mcp-config',
      '--setting-sources', '', '--no-session-persistence', '--json-schema', JSON.stringify(daten.antwort)],
    { cwd: leer, input: auftrag, encoding: 'utf8', timeout: daten.minuten * 60_000, maxBuffer: 16 * 1024 * 1024 });
    if (r.error || r.status !== 0) throw new Error(`Die KI lief nicht durch (${r.error?.code ?? `Ende ${r.status}`}).`);
    return r.stdout;
  } finally { rmSync(leer, { recursive: true, force: true }); }
}

/** @returns {{urteil:'sicher'|'unsicher', grund:string}} */
export function pruefe({ ordner, basis, kopf, repo, frage = frageClaude, marke = `GRENZE-${randomBytes(16).toString('hex')}` }, daten = EIGENE) {
  const { v, diff, medien, lock } = vergleich(ordner, basis, kopf, daten);
  // Nur Medien geaendert: die Fassung aendert sich trotzdem immer in jhmod.json, dort liest die KI mit.
  const grund = v.dateien.length + medien.length > daten.grenzen.dateienHoechst ? 'zu viel geändert für eine Prüfung ohne Menschen'
    : einwand({ v, diff, lock, limits: daten.grenzen });
  if (grund) return { urteil: 'unsicher', grund: einzeilig(grund) };
  const manifest = JSON.parse(execFileSync('git', ['-C', ordner, 'show', `${kopf}:jhmod.json`], { encoding: 'utf8' }));
  const werte = { repo, modul: String(manifest.id), fassung: String(manifest.fassung), basis, kopf, marke, diff, medien: medien.join(', ') || 'keine' };
  return liesUrteil(frage(auftragText(werte, daten), daten), kopf);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const [ordner, basis, kopf] = process.argv.slice(2);
    const r = pruefe({ ordner, basis, kopf, repo: process.env.GITHUB_REPOSITORY ?? 'unbekannt' });
    console.log(`Urteil: ${r.urteil}. ${r.grund}`);
    if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `urteil=${r.urteil}\ngrund=${r.grund}\n`);
  } catch (error) {
    console.error(`Kein Urteil: ${error.message} Die Fassung wartet auf einen Menschen.`);
    process.exitCode = 1;
  }
}
