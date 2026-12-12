// Prueft die Vorlage fuer neue Modul-Repos ohne cargo-generate: Platzhalter
// ersetzen wie cargo-generate, gegen die Crate dieses Repos bauen (Pfad statt
// Git-Quelle), dieselben Schritte wie die CI der Vorlage (fmt, clippy, test,
// Build fuer wasm32) und mit wasm-pruefen.mjs gegen den Vertrag pruefen. Vorher: den Bauplan fuer Coding-Agenten
// (bauplan-pruefen.mjs) gegen den Vertrag, und dass AGENTS.md, CLAUDE.md und
// GEMINI.md im erzeugten Modul ankommen.
//
//   node werkzeuge/vorlage-pruefen.mjs [Zielordner]

import { cpSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { pruefen as bauplanPruefen } from './bauplan-pruefen.mjs';

const wurzel = resolve(fileURLToPath(new URL('..', import.meta.url)));
const ziel = process.argv[2] ? resolve(process.argv[2]) : mkdtempSync(join(tmpdir(), 'jhmod-vorlage-'));
const projekt = 'probe-modul';
const werte = { 'project-name': projekt, crate_name: projekt.replaceAll('-', '_'), beschreibung: 'Probe der Vorlage' };

const bauplan = bauplanPruefen(wurzel);
if (bauplan.length) throw new Error(`Bauplan weicht vom Vertrag ab:\n- ${bauplan.join('\n- ')}`);

rmSync(ziel, { recursive: true, force: true });
cpSync(join(wurzel, 'vorlage'), ziel, { recursive: true, filter: q => !q.includes('target') });
rmSync(join(ziel, 'cargo-generate.toml'));
for (const datei of ['AGENTS.md', 'CLAUDE.md', 'GEMINI.md']) {
  if (!existsSync(join(ziel, datei))) throw new Error(`${datei} fehlt im erzeugten Modul`);
}

const dateien = d => readdirSync(d).flatMap(n => (statSync(join(d, n)).isDirectory() ? dateien(join(d, n)) : [join(d, n)]));
for (const datei of dateien(ziel)) {
  let text = readFileSync(datei, 'utf8');
  for (const [k, w] of Object.entries(werte)) text = text.replaceAll(`{{${k}}}`, w);
  const rest = text.match(/\{\{[^}]*\}\}/);
  if (rest) throw new Error(`${datei}: unbekannter Platzhalter ${rest[0]}`);
  writeFileSync(datei, text);
}
const sdk = join(wurzel, 'jhmod-modul').replaceAll('\\', '/');
// Die Quelle der Vorlage selbst prueft bauplan-pruefen.mjs; hier zaehlt der Stand dieses Repos.
const cargoToml = join(ziel, 'Cargo.toml');
const zeile = /^jhmod-modul = .*$/m;
const vorher = readFileSync(cargoToml, 'utf8');
if (!zeile.test(vorher)) throw new Error('Cargo.toml der Vorlage nennt jhmod-modul nicht');
writeFileSync(cargoToml, vorher.replace(zeile, `jhmod-modul = { path = "${sdk}" }`));

const lauf = (...args) => execFileSync('cargo', args, { cwd: ziel, stdio: 'inherit' });
lauf('fmt', '--check');
lauf('clippy', '--all-targets', '--', '-D', 'warnings');
lauf('test');
lauf('build', '--release', '--target', 'wasm32-unknown-unknown');
const wasm = join(ziel, 'target', 'wasm32-unknown-unknown', 'release', `${werte.crate_name}.wasm`);
execFileSync(process.execPath, [join(wurzel, 'werkzeuge', 'wasm-pruefen.mjs'), wasm], { stdio: 'inherit' });
// KI-Karte: die Anleitung muss genau einmal als Abschnitt im .wasm liegen, Byte fuer Byte.
const vertrag = JSON.parse(readFileSync(join(wurzel, 'jhmod-modul', 'vertrag.json'), 'utf8'));
const teile = WebAssembly.Module.customSections(new WebAssembly.Module(readFileSync(wasm)), vertrag.kiKarte.abschnitt);
const ki = readFileSync(join(ziel, vertrag.kiKarte.anleitung));
if (teile.length !== 1 || !Buffer.from(teile[0]).equals(ki)) {
  throw new Error(`Abschnitt ${vertrag.kiKarte.abschnitt} fehlt im .wasm oder weicht von ${vertrag.kiKarte.anleitung} ab`);
}
console.log(`Vorlage ok (${ziel})`);
