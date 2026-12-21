// Ansicht-Art widget (Ansicht 13): eine kleine Ansicht in fester Groesse auf dem Desktop des Hosts.
// Eine Pruefung fuer alle: das Manifest-Feld widget (Packwerkzeug, Paketpruefung) und die Ansicht, die ein Modul auf das
// Ereignis widget liefert (Host, Pruefstand). Grenzen nur aus ../jhmod-modul/widget.json. Laeuft in Node und im Browser
// (keine Node-Module).

import WIDGET from '../jhmod-modul/widget.json' with { type: 'json' };

export { WIDGET };

/** Groessen, die es gibt, in fester Reihenfolge (klein zuerst). */
export const widgetGroessen = (d = WIDGET) => Object.keys(d.groessen);

/**
 * Prueft das Manifest-Feld widget: {"groessen": ["2x1", …], "vorgabe": "2x1"}. Ohne Feld: kein Widget.
 * @returns {{ok:true, groessen:string[], vorgabe:string} | {ok:false, text:string} | null}
 */
export function widgetFeldPruefen(wert, d = WIDGET) {
  if (wert === undefined) return null;
  const nein = (text) => ({ ok: false, text: `widget: ${text}` });
  if (wert === null || typeof wert !== 'object' || Array.isArray(wert)) return nein('kein Objekt');
  const fremd = Object.keys(wert).filter((k) => !['groessen', 'vorgabe'].includes(k));
  if (fremd.length) return nein(`unbekanntes Feld ${fremd[0].slice(0, 30)}`);
  const alle = widgetGroessen(d);
  if (!Array.isArray(wert.groessen) || !wert.groessen.length) return nein('groessen ist keine Liste mit mindestens einer Groesse');
  const falsch = wert.groessen.find((g) => !alle.includes(g));
  if (falsch !== undefined) return nein(`Groesse ${String(falsch).slice(0, 10)} gibt es nicht (nur ${alle.join(', ')})`);
  if (new Set(wert.groessen).size !== wert.groessen.length) return nein('eine Groesse steht doppelt');
  const vorgabe = wert.vorgabe ?? wert.groessen[0];
  if (!wert.groessen.includes(vorgabe)) return nein('vorgabe steht nicht in groessen');
  return { ok: true, groessen: alle.filter((g) => wert.groessen.includes(g)), vorgabe };
}

/**
 * Prueft eine Widget-Ansicht (schon durch die Pruefung der Ansicht gegangen oder roh): Groesse wie verlangt, nur die
 * Arten aus widget.json, nicht mehr Elemente als die Groesse fasst, nicht tiefer, kein langer Text.
 * @param {object} a  Ansicht mit widget.groesse, titel, inhalt
 * @param {string} [erwartet]  die Groesse, nach der der Host gefragt hat
 * @returns {string[]} Saetze; leer heisst: passt
 */
export function widgetAnsichtPruefen(a, erwartet, d = WIDGET) {
  const saetze = [];
  const g = a?.widget?.groesse;
  if (typeof g !== 'string' || !d.groessen[g]) return [`widget.groesse fehlt oder ist unbekannt (${widgetGroessen(d).join(', ')})`];
  if (erwartet && g !== erwartet) saetze.push(`widget.groesse ${g}, verlangt war ${erwartet}`);
  if (Array.isArray(a.leiste) && a.leiste.length) saetze.push('ein Widget hat keine Leiste');
  if (a.dialog) saetze.push('ein Widget hat keinen Dialog');
  let zahl = 0;
  const gehen = (e, pfad, tiefe) => {
    if (!e || typeof e !== 'object') return;
    zahl++;
    if (tiefe > d.tiefeMax) saetze.push(`${pfad}: tiefer als ${d.tiefeMax}`);
    if (!d.arten.includes(e.art)) saetze.push(`${pfad}: Art ${String(e.art).slice(0, 20)} gibt es im Widget nicht (nur ${d.arten.join(', ')})`);
    for (const f of ['text', 'titel', 'untertitel']) if (typeof e[f] === 'string' && e[f].length > d.textMax) saetze.push(`${pfad}.${f}: laenger als ${d.textMax}`);
    for (const k of ['knoepfe', 'marken']) if (Array.isArray(e[k])) e[k].forEach((x, i) => gehen(x, `${pfad}.${k}[${i}]`, tiefe + 1));
    if (e.knopf && typeof e.knopf === 'object') gehen(e.knopf, `${pfad}.knopf`, tiefe + 1);
  };
  (Array.isArray(a.inhalt) ? a.inhalt : []).forEach((e, i) => gehen(e, `inhalt[${i}]`, 1));
  if (typeof a.titel === 'string' && a.titel.length > d.textMax) saetze.push(`titel: laenger als ${d.textMax}`);
  const max = d.groessen[g].elementeMax;
  if (zahl > max) saetze.push(`${zahl} Elemente, ${g} fasst ${max}`);
  return saetze;
}
