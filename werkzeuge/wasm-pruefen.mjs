// Prueft ein gebautes Modul gegen den Vertrag (jhmod-modul/vertrag.json):
// genau die Exporte, nur erlaubte Importe, jhmod_abi() eine der ABIs aus abiAkzeptiert
// (welche, steht im jhmod.json des Moduls; das prueft die Paketpruefung), und die
// Ereignisse "start", "takt", "strom" (unbekannte Quelle) und "schirm" liefern je
// eine Ansicht der richtigen Fassung, deren Aufbau zum Vertrag passt. Werkzeugrufe
// beantwortet ein Ersatz mit einer Abweisung.
//
//   node werkzeuge/wasm-pruefen.mjs <modul.wasm> [...]
//
// Als Bibliothek (werkzeuge/pruefstand.mjs nutzt sie): modulPruefen, ansichtPruefen,
// benoetigteFassung, ereignisSchicken.

import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

export const vertrag = JSON.parse(readFileSync(new URL('../jhmod-modul/vertrag.json', import.meta.url), 'utf8'));
const LINKER_GLOBALS = ['__data_end', '__heap_base'];

// Felder, die eine Art erst ab einer hoeheren Fassung hat (nurAbFassungFelder): an der
// Werkbank selbst, an ihren Knoten und an ihren Kanten, an Figur, Video, Buehne (bild), Knopf und Marke (Baukasten),
// an der Wurzel (Rahmen) und an ihrem Dialog.
const hoechste = (o, felder) => Math.max(0, ...Object.entries(felder ?? {}).filter(([f]) => f in o).map(([, n]) => n));
function felderFassung(v) {
  const ab = vertrag.nurAbFassungFelder;
  if (typeof v.ansicht === 'number' && !('art' in v)) {
    const d = v.dialog && typeof v.dialog === 'object' ? hoechste(v.dialog, ab.dialog) : 0;
    return Math.max(hoechste(v, ab.wurzel), d);
  }
  if (['figur', 'video', 'buehne', 'knopf', 'marke'].includes(v.art)) return hoechste(v, ab[v.art]);
  if (v.art !== 'werkbank') return 0;
  return Math.max(hoechste(v, ab.werkbank), ...(v.knoten ?? []).map(k => hoechste(k, ab.werkbankKnoten)),
    ...(v.kanten ?? []).map(k => hoechste(k, ab.werkbankKante)));
}

/** Die Fassung, die eine Ansicht nach nurAbFassung und nurAbFassungFelder tragen muss. */
export function benoetigteFassung(wert) {
  let soll = vertrag.ansichtGrundfassung;
  const gehe = v => {
    if (Array.isArray(v)) v.forEach(gehe);
    else if (v && typeof v === 'object') {
      soll = Math.max(soll, (typeof v.art === 'string' && vertrag.nurAbFassung[v.art]) || 0, felderFassung(v));
      Object.values(v).forEach(gehe);
    }
  };
  gehe(wert);
  return soll;
}

/**
 * Exporte und Importe eines Moduls gegen den Vertrag. abi (aus jhmod.json) und faehigkeiten pruefen
 * zusaetzlich, ob ein Import zu der ABI passt und ob zufall ohne die Faehigkeit gebunden waere.
 * Liefert Saetze; leer heisst: passt.
 */
export function modulPruefen(modul, { abi = null, faehigkeiten = null } = {}) {
  const befunde = [];
  // __data_end und __heap_base legt der Linker je nach rustc-Fassung als
  // Globals dazu. Der Host fragt nur die Exporte des Vertrags ab, sie stoeren
  // ihn nicht; alles andere muss genau dem Vertrag entsprechen.
  const exporte = WebAssembly.Module.exports(modul)
    .filter(e => !(e.kind === 'global' && LINKER_GLOBALS.includes(e.name)))
    .map(e => e.name)
    .sort();
  const erwartet = [...vertrag.exporte].sort();
  if (JSON.stringify(exporte) !== JSON.stringify(erwartet)) {
    befunde.push(`Exporte ${exporte.join(', ')}; erwartet ${erwartet.join(', ')}`);
  }
  for (const i of WebAssembly.Module.imports(modul)) {
    if (!(vertrag.importe[i.module] ?? []).includes(i.name)) {
      befunde.push(`unerlaubter Import ${i.module}.${i.name}`);
      continue;
    }
    const ab = vertrag.importeNurAbAbi?.[i.name];
    if (abi !== null && ab && abi < ab) befunde.push(`Import ${i.module}.${i.name} gibt es erst ab ABI ${ab}, jhmod.json nennt abi ${abi}`);
    if (faehigkeiten !== null && i.name === 'zufall' && !faehigkeiten.includes(vertrag.zufall.faehigkeit)) {
      befunde.push(`Import ${i.module}.zufall ohne Faehigkeit ${vertrag.zufall.faehigkeit} im Manifest: das Modul laedt nicht`);
    }
  }
  return befunde;
}

// Welche Liste von Unterobjekten unter welchem Feld steht (Feldnamen aus dem Vertrag).
const UNTER = { fakten: 'fakt', optionen: 'option', spuren: 'spur', abschnitte: 'abschnitt', eintraege: 'eintrag',
  objekte: 'objekt', kaesten: 'kasten', palette: 'werkbankSorte',
  // Ansicht 11 (Baukasten): Spalten und Zeilen der Tabelle, Zellen einer Zeile, Posten der Liste, Schritte.
  spalten: 'tabellenSpalte', zeilen: 'tabellenZeile', zellen: 'zelle', posten: 'listenPosten', schritte: 'schritt' };
// Unterlisten, deren ids nur in ihrem Element eindeutig sind.
const LOKALE_IDS = ['spalten', 'zeilen', 'posten'];
const ELEMENTLISTEN = ['kinder', 'inhalt', 'leiste', 'abzeichen'];
const KNOPFLISTEN = ['knoepfe', 'aktionen', 'massen', 'menue'];

/**
 * Prueft den Aufbau einer Ansicht gegen den Vertrag: Wurzel, Arten und ihre Felder, Toene, Stile,
 * Feldtypen, eindeutige ids, Grenzen (tiefe, elemente, text, id, liste, knoten, kanten, bild) und die
 * Fassung. Liefert Saetze mit Pfad; leer heisst: passt. Der Host prueft strenger (etwa Zeiten der
 * Medien-Arten und Muster einzelner Felder); was hier durchfaellt, nimmt er aber sicher nicht.
 */
export function ansichtPruefen(ansicht) {
  const g = vertrag.grenzen.ansicht;
  const befunde = [];
  const melde = (pfad, satz) => { if (befunde.length < 50) befunde.push(`${pfad}: ${satz}`); };
  const ids = new Set();
  let elemente = 0;
  const objekt = (v, pfad) => {
    if (v === null || typeof v !== 'object' || Array.isArray(v)) { melde(pfad, 'kein Objekt'); return null; }
    return v;
  };
  const nur = (o, erlaubt, pfad) => {
    for (const k of Object.keys(o)) if (!erlaubt.includes(k)) melde(pfad, `unbekanntes Feld ${k}`);
  };
  const liste = (v, pfad, hoechstens = g.listeMax) => {
    if (v === undefined) return [];
    if (!Array.isArray(v)) { melde(pfad, 'keine Liste'); return []; }
    if (v.length > hoechstens) melde(pfad, `mehr als ${hoechstens} Eintraege`);
    return v;
  };
  const id = (v, pfad, gesehen = ids) => {
    if (typeof v !== 'string' || !v) return melde(pfad, 'id fehlt oder ist kein Text');
    if (v.length > g.idMax) melde(pfad, `id laenger als ${g.idMax}`);
    if (gesehen.has(v)) melde(pfad, `id doppelt: ${v.slice(0, 40)}`);
    gesehen.add(v);
  };
  const wahl = (v, erlaubt, pfad) => { if (v !== undefined && !erlaubt.includes(v)) melde(pfad, `unbekannt: ${String(v).slice(0, 40)}`); };
  // Jeder Text hoechstens textMax, ausser Bildquellen (bildMax, Muster) und den werte einer Figur (figurWerteMaxBytes).
  const texte = (v, pfad) => {
    if (typeof v === 'string') { if (v.length > g.textMax) melde(pfad, `Text laenger als ${g.textMax}`); }
    else if (Array.isArray(v)) v.forEach((x, i) => texte(x, `${pfad}[${i}]`));
    else if (v && typeof v === 'object') for (const [k, x] of Object.entries(v)) if (!(k === 'quelle' && typeof x === 'string') && !(k === 'werte' && v.art === 'figur')) texte(x, `${pfad}.${k}`);
  };
  const bw = vertrag.baukastenWahl;
  const zeichen = (v, pfad) => wahl(v, vertrag.symbole, pfad);
  const unter = (o, art, pfad, tiefe = 1) => {
    for (const [feld, sorte] of Object.entries(UNTER)) {
      if (o[feld] === undefined) continue;
      // `spalten` und `schritte` sind auch Arten: dort stehen Elemente bzw. nur in der Art schritte Schritte.
      if (feld === 'spalten' && art !== 'tabelle') continue;
      if (feld === 'schritte' && art !== 'schritte') continue;
      const lokal = new Set();
      liste(o[feld], `${pfad}.${feld}`).forEach((x, i) => {
        const p = `${pfad}.${feld}[${i}]`;
        const u = objekt(x, p);
        if (!u) return;
        nur(u, vertrag[sorte], p);
        if (LOKALE_IDS.includes(feld)) id(u.id, `${p}.id`, lokal);
        if (feld === 'zeilen' || feld === 'posten') {
          wahl(u.ton, vertrag.toene, `${p}.ton`);
          zeichen(u.symbol, `${p}.symbol`);
          for (const f of KNOPFLISTEN) liste(u[f], `${p}.${f}`).forEach((k, j) => element(k, `${p}.${f}[${j}]`, tiefe + 1, 'knopf'));
          liste(u.abzeichen, `${p}.abzeichen`).forEach((k, j) => element(k, `${p}.abzeichen[${j}]`, tiefe + 1, 'marke'));
          if (u.avatar !== undefined) element(u.avatar, `${p}.avatar`, tiefe + 1, 'avatar');
          if (feld === 'zeilen') unter(u, 'zeile', p, tiefe);
        }
        if (feld === 'zellen') { wahl(u.ton, vertrag.toene, `${p}.ton`); zeichen(u.symbol, `${p}.symbol`); }
        if (feld === 'spalten') { wahl(u.ausrichtung, bw.spaltenAusrichtung, `${p}.ausrichtung`); wahl(u.breite, bw.spaltenBreite, `${p}.breite`); }
        if (feld === 'schritte') wahl(u.stand, bw.schrittStand, `${p}.stand`);
        if (sorte === 'kasten') wahl(u.art, vertrag.kastenArten, `${p}.art`);
        if (sorte === 'werkbankSorte') { wahl(u.symbol, vertrag.werkbankSymbole, `${p}.symbol`); wahl(u.farbe, vertrag.werkbankFarben, `${p}.farbe`); }
        if (feld === 'spuren') unter(u, 'spur', p);
      });
    }
    if (o.markierung !== undefined && objekt(o.markierung, `${pfad}.markierung`)) nur(o.markierung, vertrag.markierung, `${pfad}.markierung`);
    // Ansicht 10: wie das Bild aussieht, nur Zahlen in festen Bereichen; Ausschnitt und Spiegeln nur am Video.
    if ((art === 'video' || art === 'buehne') && o.bild !== undefined && objekt(o.bild, `${pfad}.bild`)) {
      const b = o.bild;
      nur(b, art === 'video' ? vertrag.medienBild : vertrag.medienBild.filter(f => !vertrag.medienBildNurVideo.includes(f)), `${pfad}.bild`);
      for (const [f, [min, max]] of Object.entries(vertrag.medienBildBereiche)) {
        if (b[f] !== undefined && !(typeof b[f] === 'number' && b[f] >= min && b[f] <= max)) melde(`${pfad}.bild.${f}`, `keine Zahl von ${min} bis ${max}`);
      }
      if (b.spiegeln !== undefined && typeof b.spiegeln !== 'boolean') melde(`${pfad}.bild.spiegeln`, 'kein Ja-Nein');
      const a = liste(b.ausschnitt, `${pfad}.bild.ausschnitt`);
      if (b.ausschnitt !== undefined && a.length === 0) melde(`${pfad}.bild.ausschnitt`, 'leer');
      a.forEach((x, i) => { const p = `${pfad}.bild.ausschnitt[${i}]`; if (objekt(x, p)) nur(x, vertrag.ausschnitt, p); });
    }
    const wb = art === 'werkbank';
    for (const [feld, sorte, max] of [['knoten', wb ? 'werkbankKnoten' : 'knoten', g.knotenMax], ['kanten', wb ? 'werkbankKante' : 'kante', g.kantenMax]]) {
      if (art !== 'graph' && !wb) continue;
      const lokal = new Set();
      liste(o[feld], `${pfad}.${feld}`, max ?? g.listeMax).forEach((x, i) => {
        const p = `${pfad}.${feld}[${i}]`;
        const u = objekt(x, p);
        if (!u) return;
        nur(u, vertrag[sorte], p);
        if (feld === 'knoten') id(u.id, `${p}.id`, lokal);
        if (wb && feld === 'knoten') { wahl(u.symbol, vertrag.werkbankSymbole, `${p}.symbol`); wahl(u.farbe, vertrag.werkbankFarben, `${p}.farbe`); wahl(u.ton, vertrag.toene, `${p}.ton`); }
      });
    }
  };
  const element = (v, pfad, tiefe, nurArt = null) => {
    const o = objekt(v, pfad);
    if (!o) return;
    if (++elemente === g.elementeMax + 1) melde(pfad, `mehr als ${g.elementeMax} Elemente`);
    if (tiefe > g.tiefeMax) melde(pfad, `tiefer als ${g.tiefeMax}`);
    const felder = vertrag.elemente[o.art];
    if (!felder) return melde(pfad, `unbekannte Art ${String(o.art).slice(0, 40)}`);
    if (nurArt && o.art !== nurArt) melde(pfad, `erwartet ${nurArt}, nicht ${o.art}`);
    nur(o, felder, pfad);
    if (felder.includes('id') && !(o.id === undefined && (vertrag.idWahlfrei ?? []).includes(o.art))) id(o.id, `${pfad}.id`);
    wahl(o.ton, vertrag.toene, `${pfad}.ton`);
    zeichen(o.symbol, `${pfad}.symbol`);
    if (o.kuerzel !== undefined && !(typeof o.kuerzel === 'string' && new RegExp(vertrag.kuerzelMuster).test(o.kuerzel))) melde(`${pfad}.kuerzel`, 'kein Tastenkuerzel');
    for (const [f, wl] of [['ausrichtung', bw.ausrichtung], ['richtung', bw.richtung], ['auswahl', bw.auswahl], ['groesse', bw.avatarGroesse]]) wahl(o[f], wl, `${pfad}.${f}`);
    if (o.art === 'raster') wahl(o.breite, bw.rasterBreite, `${pfad}.breite`);
    for (const [f, [min, max]] of Object.entries(vertrag.baukastenBereiche)) {
      const werte = f === 'gewicht' ? (Array.isArray(o.gewichte) ? o.gewichte : []) : (o[f] === undefined || o.art === 'knopf' ? [] : [o[f]]);
      for (const x of werte) if (!(typeof x === 'number' && x >= min && x <= max)) melde(`${pfad}.${f}`, `keine Zahl von ${min} bis ${max}`);
    }
    if (o.art === 'teiler' && !(Array.isArray(o.kinder) && o.kinder.length === 2)) melde(`${pfad}.kinder`, 'genau zwei Bereiche');
    if (o.sortierung !== undefined && objekt(o.sortierung, `${pfad}.sortierung`)) {
      nur(o.sortierung, vertrag.sortierung, `${pfad}.sortierung`);
      wahl(o.sortierung.richtung, bw.sortierRichtung, `${pfad}.sortierung.richtung`);
    }
    if (o.leer !== undefined) element(o.leer, `${pfad}.leer`, tiefe + 1, 'leer');
    if (o.art === 'knopf') {
      wahl(o.stil, vertrag.stile, `${pfad}.stil`);
      if (o.stil === 'gefahr' && !(typeof o.nachfrage === 'string' && o.nachfrage)) melde(pfad, 'Stil gefahr braucht eine nachfrage');
    }
    if (o.art === 'bild' && typeof o.quelle === 'string') {
      if (o.quelle.length > g.bildMax) melde(`${pfad}.quelle`, `Bild laenger als ${g.bildMax}`);
      else if (!new RegExp(vertrag.bildQuelleMuster).test(o.quelle)) melde(`${pfad}.quelle`, 'keine Bildquelle (data:image/jpeg, png oder webp in Base64)');
    }
    if (o.knopf !== undefined) element(o.knopf, `${pfad}.knopf`, tiefe + 1, 'knopf');
    for (const f of KNOPFLISTEN) liste(o[f], `${pfad}.${f}`).forEach((k, i) => element(k, `${pfad}.${f}[${i}]`, tiefe + 1, 'knopf'));
    for (const f of ELEMENTLISTEN) liste(o[f], `${pfad}.${f}`).forEach((k, i) => element(k, `${pfad}.${f}[${i}]`, tiefe + 1));
    if (o.art === 'formular') {
      const lokal = new Set();
      liste(o.felder, `${pfad}.felder`).forEach((x, i) => {
        const p = `${pfad}.felder[${i}]`;
        const f = objekt(x, p);
        if (!f) return;
        nur(f, vertrag.feld, p);
        id(f.id, `${p}.id`, lokal);
        wahl(f.typ, vertrag.feldtypen, `${p}.typ`);
        liste(f.optionen, `${p}.optionen`).forEach((y, j) => { const op = objekt(y, `${p}.optionen[${j}]`); if (op) nur(op, vertrag.option, `${p}.optionen[${j}]`); });
      });
    }
    unter(o, o.art, pfad, tiefe);
  };

  const w = objekt(ansicht, 'ansicht');
  if (!w) return befunde;
  // `antwort` schreibt angebot::antworten der Crate auf die Antwort eines angebotenen Werkzeugs (bietet); der Host gibt
  // sie dem Rufer statt der Ansicht. Sie steht nicht unter vertrag.wurzel, gehoert aber dazu.
  nur(w, [...vertrag.wurzel, 'antwort'], 'ansicht');
  if (w.antwort !== undefined) {
    const a = objekt(w.antwort, 'ansicht.antwort');
    if (a) {
      nur(a, ['werkzeug', 'wert'], 'ansicht.antwort');
      if (typeof a.werkzeug !== 'string') melde('ansicht.antwort.werkzeug', 'kein Text');
    }
  }
  if (typeof w.titel !== 'string') melde('ansicht.titel', 'kein Text');
  for (const f of ['leiste', 'inhalt', 'werkzeuge']) liste(w[f], `ansicht.${f}`).forEach((e, i) => element(e, `ansicht.${f}[${i}]`, 1));
  // Ansicht 11: der Rahmen (Kopf, Navigation, Meldungen).
  if (w.kopf !== undefined && w.kopf !== null && objekt(w.kopf, 'ansicht.kopf')) {
    nur(w.kopf, vertrag.kopf, 'ansicht.kopf');
    liste(w.kopf.pfad, 'ansicht.kopf.pfad').forEach((x, i) => {
      const p = `ansicht.kopf.pfad[${i}]`;
      if (!objekt(x, p)) return;
      nur(x, vertrag.pfadGlied, p);
      if (x.id !== undefined) id(x.id, `${p}.id`);
    });
    liste(w.kopf.aktionen, 'ansicht.kopf.aktionen').forEach((e, i) => element(e, `ansicht.kopf.aktionen[${i}]`, 1, 'knopf'));
    liste(w.kopf.abzeichen, 'ansicht.kopf.abzeichen').forEach((e, i) => element(e, `ansicht.kopf.abzeichen[${i}]`, 1, 'marke'));
  }
  if (w.navigation !== undefined && w.navigation !== null && objekt(w.navigation, 'ansicht.navigation')) {
    nur(w.navigation, vertrag.navigation, 'ansicht.navigation');
    wahl(w.navigation.art, vertrag.navigationArten, 'ansicht.navigation.art');
    const punkte = liste(w.navigation.punkte, 'ansicht.navigation.punkte');
    punkte.forEach((x, i) => {
      const p = `ansicht.navigation.punkte[${i}]`;
      if (!objekt(x, p)) return;
      nur(x, vertrag.navigationPunkt, p);
      id(x.id, `${p}.id`);
      zeichen(x.symbol, `${p}.symbol`);
    });
    if (w.navigation.gewaehlt !== undefined && w.navigation.gewaehlt !== '' && !punkte.some(x => x?.id === w.navigation.gewaehlt)) melde('ansicht.navigation.gewaehlt', 'unbekannter Punkt');
  }
  liste(w.meldungen, 'ansicht.meldungen').forEach((x, i) => {
    const p = `ansicht.meldungen[${i}]`;
    if (!objekt(x, p)) return;
    nur(x, vertrag.meldung, p);
    id(x.id, `${p}.id`);
    wahl(x.ton, vertrag.toene, `${p}.ton`);
    if (x.knopf !== undefined) element(x.knopf, `${p}.knopf`, 2, 'knopf');
  });
  if (w.dialog !== undefined && w.dialog !== null) {
    const d = objekt(w.dialog, 'ansicht.dialog');
    if (d) {
      nur(d, vertrag.dialog, 'ansicht.dialog');
      wahl(d.ton, vertrag.baukastenWahl.dialogTon, 'ansicht.dialog.ton');
      wahl(d.breite, vertrag.baukastenWahl.dialogBreite, 'ansicht.dialog.breite');
      liste(d.inhalt, 'ansicht.dialog.inhalt').forEach((e, i) => element(e, `ansicht.dialog.inhalt[${i}]`, 1));
      liste(d.knoepfe, 'ansicht.dialog.knoepfe').forEach((e, i) => element(e, `ansicht.dialog.knoepfe[${i}]`, 1, 'knopf'));
    }
  }
  texte(w, 'ansicht');
  const soll = benoetigteFassung(w);
  if (w.ansicht !== soll) melde('ansicht.ansicht', `Fassung ${w.ansicht}, erwartet ${soll}`);
  if (typeof w.ansicht === 'number' && w.ansicht > vertrag.ansicht) melde('ansicht.ansicht', `Fassung ${w.ansicht} kennt der Vertrag nicht (hoechstens ${vertrag.ansicht})`);
  return befunde;
}

/**
 * Schickt ein Ereignis an eine Instanz und liest die Ansicht. Liefert { rc, text, ansicht, befunde }.
 * speicher: () => WebAssembly.Memory (erst nach dem Instanziieren bekannt).
 */
export function ereignisSchicken(x, ereignis) {
  const befunde = [];
  const bytes = new TextEncoder().encode(JSON.stringify(ereignis));
  if (bytes.length > vertrag.grenzen.ereignisMaxBytes) befunde.push(`Ereignis groesser als ${vertrag.grenzen.ereignisMaxBytes} Bytes`);
  const ptr = x.jhmod_puffer(bytes.length);
  new Uint8Array(x.memory.buffer, ptr, bytes.length).set(bytes);
  const rc = x.jhmod_ereignis(ptr, bytes.length);
  if (rc !== 0) return { rc, text: null, ansicht: null, befunde: [...befunde, `jhmod_ereignis(${ereignis.art}) = ${rc}`] };
  const laenge = x.jhmod_ansicht_len();
  if (laenge > vertrag.grenzen.ansichtMaxBytes) befunde.push(`Ansicht groesser als ${vertrag.grenzen.ansichtMaxBytes} Bytes`);
  let text = null;
  let ansicht = null;
  try {
    text = new TextDecoder('utf-8', { fatal: true }).decode(new Uint8Array(x.memory.buffer, x.jhmod_ansicht_ptr(), laenge));
    ansicht = JSON.parse(text);
  } catch {
    befunde.push(`Ansicht nach ${ereignis.art} ist kein JSON in UTF-8`);
  }
  if (ansicht) befunde.push(...ansichtPruefen(ansicht));
  return { rc, text, ansicht, befunde };
}

function main(dateien) {
  if (!dateien.length) {
    console.error('Aufruf: node werkzeuge/wasm-pruefen.mjs <modul.wasm> [...]');
    process.exit(2);
  }
  const fehler = [];
  for (const datei of dateien) {
    const melde = satz => fehler.push(`${datei}: ${satz}`);
    const modul = new WebAssembly.Module(readFileSync(datei));
    const vorher = fehler.length;
    modulPruefen(modul).forEach(melde);
    if (fehler.length > vorher) continue;

    let speicher;
    const abweisung = new TextEncoder().encode(JSON.stringify({ ok: false, code: 'pruefung', message: 'kein Host', next: null }));
    const instanz = new WebAssembly.Instance(modul, {
      jhmod: {
        rufen: () => abweisung.length,
        antwort: (ptr, cap) => {
          const n = Math.min(cap, abweisung.length);
          new Uint8Array(speicher.buffer, ptr, n).set(abweisung.subarray(0, n));
          return n;
        },
        // Ab ABI 4: ein leerer Speicher (Lesen -5 = nicht gefunden, Schreiben gelingt)
        // und kein Netz (-1). Ein Modul muss mit beidem starten koennen.
        speicher_lesen: () => -5,
        speicher_schreiben: () => 0,
        http: () => -1,
        // Ab ABI 5: Zufall ohne Host (-3); wer ihn braucht, muss auch damit starten koennen.
        zufall: () => -3,
      },
    });
    const x = instanz.exports;
    speicher = x.memory;
    const akzeptiert = vertrag.abiAkzeptiert ?? [vertrag.abi];
    if (!akzeptiert.includes(x.jhmod_abi())) {
      melde(`jhmod_abi() = ${x.jhmod_abi()}, erwartet eine von ${akzeptiert.join(', ')}`);
    }

    const probe = [
      { art: 'start' },
      { art: 'takt' },
      { art: 'strom', quelle: 'pruefung.unbekannt', v: 1, daten: { wert: 1 } },
      { art: 'schirm', ansicht: vertrag.ansicht },
    ];
    // Wie das SDK (graph::fassung): die Grundfassung, ausser ein Element braucht
    // nach nurAbFassung eine hoehere; dazu der Aufbau nach dem Vertrag.
    for (const ereignis of probe) ereignisSchicken(x, ereignis).befunde.forEach(b => melde(`nach ${ereignis.art}: ${b}`));
    if (fehler.length === vorher) console.log(`ok ${datei}`);
  }

  if (fehler.length) {
    for (const f of fehler) console.error(f);
    process.exit(1);
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) main(process.argv.slice(2));
