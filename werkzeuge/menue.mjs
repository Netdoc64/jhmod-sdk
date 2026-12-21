// Rechtsklick-Menues: eine Beschreibung und eine Pruefung fuer Shell, Module (Manifest-Feld menue) und Handy.
// Grenzen nur aus ../jhmod-modul/menue.json, Symbolnamen aus ../jhmod-modul/symbol.json. Laeuft in Node und im Browser.
//
// Eintrag: { id, text, symbol?, kuerzel?, aus?, eintraege? } oder { trenner: true }.
// Was nicht passt, faellt samt Eintrag weg und steht in `verworfen` (der Host meldet es ins Fehlerregister); das Menue
// selbst bleibt nutzbar.

import MENUE from '../jhmod-modul/menue.json' with { type: 'json' };
import SYMBOL from '../jhmod-modul/symbol.json' with { type: 'json' };

export { MENUE };
const FELDER = ['id', 'text', 'symbol', 'kuerzel', 'aus', 'eintraege'];
const ID = new RegExp(MENUE.idMuster);

/**
 * @param {unknown} liste  Eintraege, wie sie aus einem Manifest, einer Ansicht oder der Shell kommen
 * @param {{max?: number, tiefe?: number}} [o]  max: hoechstens so viele Eintraege oben (Vorgabe eintraegeMax)
 * @returns {{eintraege: object[], verworfen: string[]}}
 */
export function menuePruefen(liste, o = {}, d = MENUE) {
  const verworfen = [];
  const max = o.max ?? d.eintraegeMax;
  const gehen = (l, pfad, tiefe) => {
    if (!Array.isArray(l)) { verworfen.push(`${pfad}: keine Liste`); return []; }
    const aus = [];
    const ids = new Set();
    l.forEach((e, i) => {
      const wo = `${pfad}[${i}]`;
      const nein = (t) => verworfen.push(`${wo}: ${t}`);
      if (!e || typeof e !== 'object' || Array.isArray(e)) return nein('kein Objekt');
      if (e.trenner === true) {
        if (Object.keys(e).length !== 1) return nein('ein Trenner hat nur trenner: true');
        // Kein Trenner am Anfang und keine zwei hintereinander.
        if (aus.length && !aus.at(-1).trenner) aus.push({ trenner: true });
        return;
      }
      const fremd = Object.keys(e).find((k) => !FELDER.includes(k));
      if (fremd) return nein(`unbekanntes Feld ${fremd.slice(0, 30)}`);
      if (typeof e.id !== 'string' || !ID.test(e.id)) return nein('id fehlt oder passt nicht (a-z, 0-9, _ . : -)');
      if (ids.has(e.id)) return nein(`id ${e.id} doppelt`);
      if (typeof e.text !== 'string' || !e.text.trim() || e.text.length > d.textMax) return nein(`text fehlt oder ist laenger als ${d.textMax}`);
      if (e.symbol !== undefined && !(typeof e.symbol === 'string' && Object.hasOwn(SYMBOL.satz, e.symbol))) return nein('symbol ist kein Name aus dem Symbolsatz');
      if (e.kuerzel !== undefined && !(typeof e.kuerzel === 'string' && e.kuerzel.length <= d.kuerzelMax)) return nein(`kuerzel ist laenger als ${d.kuerzelMax}`);
      if (e.aus !== undefined && !(typeof e.aus === 'string' && e.aus.trim() && e.aus.length <= d.grundMax)) return nein(`aus ist kein Satz bis ${d.grundMax} Zeichen`);
      const neu = { id: e.id, text: e.text.trim() };
      for (const k of ['symbol', 'kuerzel', 'aus']) if (e[k] !== undefined) neu[k] = e[k];
      if (e.eintraege !== undefined) {
        if (tiefe >= d.tiefeMax) return nein(`Untermenue tiefer als ${d.tiefeMax}`);
        neu.eintraege = gehen(e.eintraege, `${wo}.eintraege`, tiefe + 1);
        if (!neu.eintraege.length) return nein('leeres Untermenue');
      }
      if (aus.filter((x) => !x.trenner).length >= (tiefe === 1 ? max : d.eintraegeMax)) return nein(`mehr als ${tiefe === 1 ? max : d.eintraegeMax} Eintraege`);
      ids.add(e.id);
      aus.push(neu);
    });
    while (aus.at(-1)?.trenner) aus.pop();
    return aus;
  };
  return { eintraege: gehen(liste, 'menue', 1), verworfen };
}

/** Manifest-Feld menue: wie menuePruefen, hoechstens manifestMax Eintraege; ein Verwurf macht das Paket ungueltig. */
export function menueFeldPruefen(wert, d = MENUE) {
  if (wert === undefined) return null;
  const { eintraege, verworfen } = menuePruefen(wert, { max: d.manifestMax }, d);
  if (verworfen.length) return { ok: false, text: `menue: ${verworfen[0]}` };
  if (!eintraege.length) return { ok: false, text: 'menue: keine Eintraege' };
  return { ok: true, eintraege };
}

/** Sucht einen Eintrag nach id, auch in Untermenues. */
export function menueEintrag(eintraege, id) {
  for (const e of eintraege ?? []) {
    if (e.id === id) return e;
    const u = menueEintrag(e.eintraege, id);
    if (u) return u;
  }
  return null;
}
