// Prueft die Vorlage fuer neue Modul-Repos ohne cargo-generate: Platzhalter
// ersetzen wie cargo-generate, gegen die Crate dieses Repos bauen
// ([patch.crates-io]), testen, fuer wasm32 bauen und mit wasm-pruefen.mjs
// gegen den Vertrag pruefen.
//
//   node werkzeuge/vorlage-pruefen.mjs [Zielordner]

import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync, appendFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const wurzel = resolve(fileURLToPath(new URL('..', import.meta.url)));
const ziel = process.argv[2] ? resolve(process.argv[2]) : mkdtempSync(join(tmpdir(), 'jhmod-vorlage-'));
const projekt = 'probe-modul';
const werte = { 'project-name': projekt, crate_name: projekt.replaceAll('-', '_'), beschreibung: 'Probe der Vorlage' };

rmSync(ziel, { recursive: true, force: true });
cpSync(join(wurzel, 'vorlage'), ziel, { recursive: true, filter: q => !q.includes('target') });
rmSync(join(ziel, 'cargo-generate.toml'));

const dateien = d => readdirSync(d).flatMap(n => (statSync(join(d, n)).isDirectory() ? dateien(join(d, n)) : [join(d, n)]));
for (const datei of dateien(ziel)) {
  let text = readFileSync(datei, 'utf8');
  for (const [k, w] of Object.entries(werte)) text = text.replaceAll(`{{${k}}}`, w);
  const rest = text.match(/\{\{[^}]*\}\}/);
  if (rest) throw new Error(`${datei}: unbekannter Platzhalter ${rest[0]}`);
  writeFileSync(datei, text);
}
const sdk = join(wurzel, 'jhmod-modul').replaceAll('\\', '/');
appendFileSync(join(ziel, 'Cargo.toml'), `\n[patch.crates-io]\njhmod-modul = { path = "${sdk}" }\n`);

const lauf = (...args) => execFileSync('cargo', args, { cwd: ziel, stdio: 'inherit' });
lauf('test');
lauf('build', '--release', '--target', 'wasm32-unknown-unknown');
const wasm = join(ziel, 'target', 'wasm32-unknown-unknown', 'release', `${werte.crate_name}.wasm`);
execFileSync(process.execPath, [join(wurzel, 'werkzeuge', 'wasm-pruefen.mjs'), wasm], { stdio: 'inherit' });
console.log(`Vorlage ok (${ziel})`);
