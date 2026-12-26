// Das eigene Bild eines Moduls (Manifest-Feld symbol) als Pflicht beim Veroeffentlichen. Was ein gueltiges Bild ist, prueft symbol.mjs;
// was darueber hinaus noetig ist, steht in jhmod-modul/bild-pflicht.json. Nur Standard-JavaScript (laeuft auch im Dienst-Worker).

import PFLICHT from '../jhmod-modul/bild-pflicht.json' with { type: 'json' };
import { SYMBOL, symbolPruefen } from './symbol.mjs';

export { PFLICHT };

/**
 * Was einem Modul zum Veroeffentlichen am Bild fehlt, als Satz mit Ausweg, oder null. Zum Laufen braucht ein Modul kein Bild:
 * der Host zeigt dann eine Kachel mit Zeichen oder Buchstabe.
 */
export function bildPflicht(wert, pflicht = PFLICHT, d = SYMBOL) {
  const so = `Nimm ein quadratisches PNG oder WebP mit ${pflicht.kante_min} bis ${d.bild.kante_max} Pixeln Kante und höchstens ${d.bild.bytes_max} Bytes und setz es ein: `
    + 'node <sdk>/werkzeuge/symbol-einsetzen.mjs <ordner des moduls> <bild.png>. Ohne fertiges Bild zeichnet dasselbe Werkzeug eins (--zeichen, --farben).';
  if (wert === undefined || wert === null || wert === '') return `Das Modul hat kein Bild (symbol in jhmod.json). ${so}`;
  const r = symbolPruefen(wert, d);
  if (!r.ok) return `Das Bild des Moduls geht nicht: ${r.text}. ${so}`;
  if (r.art === 'satz') return `Das Modul hat noch kein eigenes Bild, nur das Zeichen „${r.name}“. ${so}`;
  if (wert.endsWith(pflicht.vorlage_ende)) return `Das Modul trägt noch das Platzhalter-Bild der Vorlage. ${so}`;
  if (r.kante < pflicht.kante_min) return `Das Bild des Moduls ist mit ${r.kante} Pixeln Kante zu klein. ${so}`;
  return null;
}
