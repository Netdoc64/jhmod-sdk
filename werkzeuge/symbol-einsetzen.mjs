// Setzt das Bild eines Moduls: prueft es wie der Host (symbol.mjs) und traegt es als symbol in jhmod.json ein.
//
//   node werkzeuge/symbol-einsetzen.mjs <ordner des moduls> <bild.png|bild.webp>
//   node werkzeuge/symbol-einsetzen.mjs <ordner des moduls> --zeichen film --farben "#ff8a4c,#c2410c"
//   node werkzeuge/symbol-einsetzen.mjs <ordner des moduls> --pfad "M4 6h16M4 12h10" --farben "#38bdf8,#0369a1"
//
// Ohne fertiges Bild zeichnet es selbst eines: eine runde Kachel mit Farbverlauf und weissen Linien. --zeichen nimmt ein Zeichen aus
// jhmod-modul/symbol.json (satz), --pfad eigene Linien (SVG-Pfad in einem Feld von 24 mal 24). So kommt auch eine KI ohne
// Bildwerkzeug zu einem eigenen Bild. Nur Node, keine Abhaengigkeiten; schreibt nur jhmod.json.

import { readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { isDeepStrictEqual } from 'node:util';
import { crc32, deflateSync } from 'node:zlib';
import { PFLICHT, bildPflicht } from './bild-pflicht.mjs';
import { SYMBOL, symbolPruefen } from './symbol.mjs';

const MASS = /-?(?:\d+\.?\d*|\.\d+)/y;
const FARBE = /^#[0-9a-f]{6}$/i;
const JE_BOGEN = 24;

/** Ein SVG-Pfad als Linienzuege [[x, y], …]. Kennt alle Befehle, die der Zeichensatz erlaubt. */
export function linienzuege(pfad) {
  const zuege = [];
  let zug = null, i = 0, befehl = '', x = 0, y = 0, startX = 0, startY = 0, letzter = null;
  const leer = () => { while (i < pfad.length && /[\s,]/.test(pfad[i])) i++; };
  const zahl = () => {
    leer();
    MASS.lastIndex = i;
    const m = MASS.exec(pfad);
    if (!m) throw new Error(`pfad: Zahl erwartet an Stelle ${i + 1}`);
    i = MASS.lastIndex;
    return Number(m[0]);
  };
  const fahne = () => { leer(); const z = pfad[i++]; if (z !== '0' && z !== '1') throw new Error('pfad: 0 oder 1 erwartet'); return z === '1'; };
  const zu = (nx, ny) => { (zug ??= (zuege.push([[x, y]]), zuege.at(-1))).push([nx, ny]); x = nx; y = ny; };
  const kurve = (p) => { // Bezier beliebigen Grades
    const von = [[x, y], ...p];
    for (let n = 1; n <= JE_BOGEN; n++) {
      let q = von;
      while (q.length > 1) q = q.slice(1).map((b, k) => [0, 1].map((a) => q[k][a] + (b[a] - q[k][a]) * (n / JE_BOGEN)));
      zu(q[0][0], q[0][1]);
    }
  };
  const bogen = (rx, ry, drehung, gross, rum, nx, ny) => { // SVG 1.1, F.6.5
    rx = Math.abs(rx); ry = Math.abs(ry);
    if (!rx || !ry || (nx === x && ny === y)) return zu(nx, ny);
    const [s, c] = [Math.sin(drehung * Math.PI / 180), Math.cos(drehung * Math.PI / 180)];
    const [dx, dy] = [(x - nx) / 2, (y - ny) / 2];
    const [ax, ay] = [c * dx + s * dy, -s * dx + c * dy];
    const zuKlein = Math.sqrt((ax / rx) ** 2 + (ay / ry) ** 2);
    if (zuKlein > 1) { rx *= zuKlein; ry *= zuKlein; }
    const unten = (rx * ay) ** 2 + (ry * ax) ** 2;
    const f = (gross === rum ? -1 : 1) * Math.sqrt(Math.max(0, ((rx * ry) ** 2 - unten) / unten));
    const [mx, my] = [f * rx * ay / ry, -f * ry * ax / rx];
    const a = Math.atan2((ay - my) / ry, (ax - mx) / rx);
    let weite = Math.atan2((-ay - my) / ry, (-ax - mx) / rx) - a;
    if (rum && weite < 0) weite += 2 * Math.PI;
    if (!rum && weite > 0) weite -= 2 * Math.PI;
    const [ox, oy] = [c * mx - s * my + (x + nx) / 2, s * mx + c * my + (y + ny) / 2];
    for (let n = 1; n < JE_BOGEN; n++) {
      const w = a + weite * n / JE_BOGEN;
      zu(ox + c * rx * Math.cos(w) - s * ry * Math.sin(w), oy + s * rx * Math.cos(w) + c * ry * Math.sin(w));
    }
    zu(nx, ny);
  };
  for (leer(); i < pfad.length; leer()) {
    if (/[a-z]/i.test(pfad[i])) befehl = pfad[i++];
    else if (!befehl || /z/i.test(befehl)) throw new Error(`pfad: Befehl erwartet an Stelle ${i + 1}`);
    const klein = befehl === befehl.toLowerCase();
    const punkt = () => { const [a, b] = [zahl(), zahl()]; return klein ? [x + a, y + b] : [a, b]; };
    const spiegel = (art) => (letzter?.art === art ? [2 * x - letzter.p[0], 2 * y - letzter.p[1]] : [x, y]);
    let merke = null;
    switch (befehl.toUpperCase()) {
      case 'M': { [x, y] = punkt(); [startX, startY] = [x, y]; zug = null; befehl = klein ? 'l' : 'L'; break; }
      case 'L': zu(...punkt()); break;
      case 'H': { const a = zahl(); zu(klein ? x + a : a, y); break; }
      case 'V': { const a = zahl(); zu(x, klein ? y + a : a); break; }
      case 'C': { const p = [punkt(), punkt(), punkt()]; kurve(p); merke = { art: 'C', p: p[1] }; break; }
      case 'S': { const p = [spiegel('C'), punkt(), punkt()]; kurve(p); merke = { art: 'C', p: p[1] }; break; }
      case 'Q': { const p = [punkt(), punkt()]; kurve(p); merke = { art: 'Q', p: p[0] }; break; }
      case 'T': { const p = [spiegel('Q'), punkt()]; kurve(p); merke = { art: 'Q', p: p[0] }; break; }
      case 'A': { const w = [zahl(), zahl(), zahl(), fahne(), fahne()]; bogen(...w, ...punkt()); break; }
      case 'Z': if (zug) zu(startX, startY); zug = null; break;
      default: throw new Error(`pfad: Befehl ${befehl} geht nicht`);
    }
    letzter = merke;
  }
  if (!zuege.length) throw new Error('pfad: zeichnet nichts');
  return zuege;
}

const grenze = (w) => Math.min(1, Math.max(0, w));

/** Rohe RGBA-Punkte: Kachel mit Verlauf von oben links nach unten rechts, darauf die Linien in Weiss. */
function male(kante, [hell, dunkel], zuege) {
  const rgb = (f) => [1, 3, 5].map((a) => parseInt(f.slice(a, a + 2), 16));
  const [von, bis] = [rgb(hell), rgb(dunkel)];
  const [radius, mass, breite] = [kante * 0.229, kante * 0.62 / 24, 2.1];
  const strecken = zuege.flatMap((z) => z.slice(1).map((p, n) => [z[n][0], z[n][1], p[0] - z[n][0], p[1] - z[n][1]]));
  const aus = Buffer.alloc(kante * kante * 4);
  for (let py = 0; py < kante; py++) for (let px = 0; px < kante; px++) {
    const [ex, ey] = [px, py].map((p) => Math.max(0, Math.abs(p + 0.5 - kante / 2) - (kante / 2 - radius)));
    const deckung = grenze(radius - Math.hypot(ex, ey) + 0.5);
    if (!deckung) continue;
    const [x, y] = [px, py].map((p) => (p + 0.5 - kante / 2) / mass + 12);
    let nah = Infinity;
    for (const [ax, ay, dx, dy] of strecken) {
      const t = grenze(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1));
      nah = Math.min(nah, (x - ax - t * dx) ** 2 + (y - ay - t * dy) ** 2);
    }
    const weiss = grenze((breite / 2 - Math.sqrt(nah)) * mass + 0.5);
    const v = (px + py) / (2 * kante - 2);
    const o = (py * kante + px) * 4;
    for (let k = 0; k < 3; k++) { const f = von[k] + (bis[k] - von[k]) * v; aus[o + k] = Math.round(f + (255 - f) * weiss); }
    aus[o + 3] = Math.round(255 * deckung);
  }
  return aus;
}

function png(kante, punkte) {
  const stueck = (typ, daten) => {
    const inhalt = Buffer.concat([Buffer.from(typ, 'latin1'), daten]);
    const [laenge, summe] = [Buffer.alloc(4), Buffer.alloc(4)];
    laenge.writeUInt32BE(daten.length);
    summe.writeUInt32BE(crc32(inhalt));
    return Buffer.concat([laenge, inhalt, summe]);
  };
  const kopf = Buffer.alloc(13);
  kopf.writeUInt32BE(kante, 0);
  kopf.writeUInt32BE(kante, 4);
  kopf.set([8, 6, 0, 0, 0], 8);
  // Filter 2 (Unterschied zur Zeile darueber) macht aus einem Verlauf fast nur Nullen.
  const breite = kante * 4;
  const zeilen = Buffer.alloc((breite + 1) * kante);
  for (let y = 0; y < kante; y++) {
    zeilen[y * (breite + 1)] = 2;
    for (let x = 0; x < breite; x++) zeilen[y * (breite + 1) + 1 + x] = punkte[y * breite + x] - (y ? punkte[(y - 1) * breite + x] : 0);
  }
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), stueck('IHDR', kopf), stueck('IDAT', deflateSync(zeilen, { level: 9 })), stueck('IEND', Buffer.alloc(0))]);
}

/** Zeichnet ein Bild und gibt es als data:-Adresse zurueck, so gross, wie es in die Grenze passt. */
export function zeichneSymbol({ zeichen, pfad, farben }) {
  if (!Array.isArray(farben) || farben.length !== 2 || !farben.every((f) => FARBE.test(f))) throw new Error('farben: zwei Farben wie "#ff8a4c,#c2410c", erst hell, dann dunkel');
  if (pfad === undefined && !Object.hasOwn(SYMBOL.satz, zeichen ?? '')) throw new Error(`zeichen: eines von ${Object.keys(SYMBOL.satz).join(', ')}, oder eigene Linien mit pfad`);
  const zuege = linienzuege(pfad ?? SYMBOL.satz[zeichen]);
  for (let kante = SYMBOL.bild.kante_max; kante >= PFLICHT.kante_min; kante -= 32) {
    const bild = png(kante, male(kante, farben, zuege));
    if (bild.length <= SYMBOL.bild.bytes_max) return `data:image/png;base64,${bild.toString('base64')}`;
  }
  throw new Error('Das gezeichnete Bild ist zu gross. Nimm weniger oder ruhigere Linien.');
}

/** jhmod.json als Text mit neuem symbol; der Rest bleibt, wie er dasteht. */
export function mitSymbol(text, symbol) {
  const soll = { ...JSON.parse(text), symbol };
  const zeile = `"symbol": ${JSON.stringify(symbol)}`;
  const neu = /^ {2}"symbol": "[^"\n]*"/m.test(text) ? text.replace(/^ {2}"symbol": "[^"\n]*"/m, () => `  ${zeile}`)
    : text.replace(/^( {2}"titel": .*,)(\r?\n)/m, (_, titel, ende) => `${titel}${ende}  ${zeile},${ende}`);
  try { if (isDeepStrictEqual(JSON.parse(neu), soll)) return neu; } catch { /* anders eingerueckt: ganz neu schreiben */ }
  return `${JSON.stringify(soll, null, 2)}\n`;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [ordner, ...rest] = process.argv.slice(2);
  const wert = (name) => (rest.includes(name) ? rest[rest.indexOf(name) + 1] : undefined);
  try {
    if (!ordner || !rest.length) throw new Error('Aufruf: node werkzeuge/symbol-einsetzen.mjs <ordner des moduls> <bild.png|bild.webp>  oder  --zeichen <name> --farben "#hell,#dunkel"');
    const symbol = rest[0].startsWith('--') ? zeichneSymbol({ zeichen: wert('--zeichen'), pfad: wert('--pfad'), farben: wert('--farben')?.split(',').map((f) => f.trim()) })
      : `data:image/${/\.webp$/i.test(rest[0]) ? 'webp' : 'png'};base64,${readFileSync(rest[0]).toString('base64')}`;
    const r = symbolPruefen(symbol);
    if (!r.ok) throw new Error(r.text);
    const fehlt = bildPflicht(symbol);
    if (fehlt) throw new Error(fehlt);
    const datei = join(ordner, 'jhmod.json');
    writeFileSync(datei, mitSymbol(readFileSync(datei, 'utf8'), symbol));
    console.log(`ok ${datei}: ${r.format} ${r.kante}×${r.kante}, ${r.bytes} Bytes`);
  } catch (fehler) {
    console.error(fehler.message);
    process.exit(1);
  }
}
