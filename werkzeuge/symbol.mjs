// Prueft das Symbol eines Moduls (Manifest-Feld `symbol`). Eine Quelle fuer alle Orte, die Symbole zeigen: Packwerkzeug,
// Paketpruefung und Anzeige im Host (Leiste, Desktop, Modulliste, Handy). Grenzen und Zeichensatz stehen nur in
// jhmod-modul/symbol.json. Nur Standard-JavaScript (laeuft auch im Dienst-Worker und im Browser), wirft nie.
//
//   symbolPruefen('film')                         → { ok: true, art: 'satz', name: 'film' }
//   symbolPruefen('data:image/png;base64,iVBO…')  → { ok: true, art: 'bild', quelle, format: 'png', kante: 64, bytes: 812 }
//   symbolPruefen('<svg …')                       → { ok: false, text: '…' }

import SYMBOL from '../jhmod-modul/symbol.json' with { type: 'json' };

export { SYMBOL };

const NAME = /^[a-z][a-z0-9-]{0,31}$/;

/** Das Muster fuer manifest.schema.json: ein Name oder eine data:-Adresse der erlaubten Formate. */
export function symbolMuster(d = SYMBOL) {
  return `^([a-z][a-z0-9-]{0,31}|data:image/(${d.bild.formate.join('|')});base64,[A-Za-z0-9+/]+={0,2})$`;
}

/** Laengste erlaubte Zeichenkette: Vorsatz des laengsten Formats und Base64 von bytes_max. */
export function symbolMaxZeichen(d = SYMBOL) {
  const vorsatz = Math.max(...d.bild.formate.map((f) => `data:image/${f};base64,`.length));
  return vorsatz + Math.ceil(d.bild.bytes_max / 3) * 4;
}

function base64(text) {
  try {
    const roh = atob(text);
    const b = new Uint8Array(roh.length);
    for (let i = 0; i < roh.length; i++) b[i] = roh.charCodeAt(i);
    return b;
  } catch {
    return null;
  }
}

const gleich = (b, at, text) => [...text].every((z, i) => b[at + i] === z.charCodeAt(0));
const u16le = (b, at) => b[at] | (b[at + 1] << 8);
const u24le = (b, at) => b[at] | (b[at + 1] << 8) | (b[at + 2] << 16);
const u32be = (b, at) => ((b[at] << 24) >>> 0) + (b[at + 1] << 16) + (b[at + 2] << 8) + b[at + 3];

/** Breite und Hoehe aus dem Kopf; null, wenn die Bytes nicht zum Format passen. */
export function bildMasse(b, format) {
  if (format === 'png') {
    if (b.length < 24 || !(b[0] === 0x89 && gleich(b, 1, 'PNG\r\n\x1a\n') && gleich(b, 12, 'IHDR'))) return null;
    return { breite: u32be(b, 16), hoehe: u32be(b, 20) };
  }
  if (format === 'webp') {
    if (b.length < 30 || !gleich(b, 0, 'RIFF') || !gleich(b, 8, 'WEBP')) return null;
    if (gleich(b, 12, 'VP8 ')) {
      if (!(b[23] === 0x9d && b[24] === 0x01 && b[25] === 0x2a)) return null;
      return { breite: u16le(b, 26) & 0x3fff, hoehe: u16le(b, 28) & 0x3fff };
    }
    if (gleich(b, 12, 'VP8L')) {
      if (b[20] !== 0x2f) return null;
      const bits = (b[21] | (b[22] << 8) | (b[23] << 16) | (b[24] << 24)) >>> 0;
      return { breite: (bits & 0x3fff) + 1, hoehe: ((bits >>> 14) & 0x3fff) + 1 };
    }
    if (gleich(b, 12, 'VP8X')) return { breite: u24le(b, 24) + 1, hoehe: u24le(b, 27) + 1 };
  }
  return null;
}

/**
 * @param {unknown} wert  der Wert aus dem Manifest
 * @returns {{ok: true, art: 'satz', name: string} | {ok: true, art: 'bild', quelle: string, format: string, kante: number, bytes: number} | {ok: false, text: string}}
 */
export function symbolPruefen(wert, d = SYMBOL) {
  const nein = (text) => ({ ok: false, text: `symbol: ${text}` });
  if (typeof wert !== 'string' || !wert) return nein('Text erwartet: ein Name aus dem Symbolsatz oder ein Bild als data:image/png oder webp');
  if (NAME.test(wert)) {
    if (!Object.hasOwn(d.satz, wert)) return nein(`„${wert}“ steht nicht im Symbolsatz. Bekannt: ${Object.keys(d.satz).join(', ')}`);
    return { ok: true, art: 'satz', name: wert };
  }
  if (wert.length > symbolMaxZeichen(d)) return nein(`Bild zu groß, höchstens ${d.bild.bytes_max} Bytes`);
  const m = /^data:image\/([a-z]+);base64,([A-Za-z0-9+/]+={0,2})$/.exec(wert);
  if (!m) return nein('nur data:image/png oder data:image/webp in Base64; SVG, HTML und Adressen gehen nicht');
  const format = m[1];
  if (!d.bild.formate.includes(format)) return nein(`Format ${format} geht nicht, nur ${d.bild.formate.join(' oder ')}`);
  const b = base64(m[2]);
  if (!b) return nein('Base64 ist kaputt');
  if (b.length > d.bild.bytes_max) return nein(`Bild zu groß: ${b.length} Bytes, höchstens ${d.bild.bytes_max}`);
  const masse = bildMasse(b, format);
  if (!masse) return nein(`die Bytes sind kein ${format.toUpperCase()}`);
  const { breite, hoehe } = masse;
  if (d.bild.quadratisch && breite !== hoehe) return nein(`Bild muss quadratisch sein, ist ${breite}×${hoehe}`);
  const kante = Math.max(breite, hoehe);
  if (Math.min(breite, hoehe) < d.bild.kante_min || kante > d.bild.kante_max) return nein(`Kante ${d.bild.kante_min} bis ${d.bild.kante_max} Pixel, ist ${breite}×${hoehe}`);
  return { ok: true, art: 'bild', quelle: wert, format, kante, bytes: b.length };
}

/** Was ein Anzeigeort braucht: das gepruefte Symbol oder null (dann zeigt er zwei Buchstaben). Nie mit Fehlertext. */
export function symbolFuerAnzeige(wert, d = SYMBOL) {
  if (wert === undefined || wert === null) return null;
  const r = symbolPruefen(wert, d);
  if (!r.ok) return null;
  return r.art === 'satz' ? { art: 'satz', name: r.name } : { art: 'bild', quelle: r.quelle };
}
