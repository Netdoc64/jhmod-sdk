// Schnittstellen eines Moduls: was es anderen anbietet, als Datei schnittstellen/<name>-<haupt>.json.
// Ein Pruefer fuer Herausgeber und Host: Form, erlaubte Schema-Woerter, Beispiele, Abgleich mit bietet im Manifest,
// und ob eine neue Fassung die alte bricht. Form: jhmod-modul/schnittstelle.schema.json, Grenzen: vertrag.json unter
// schnittstellen; hier steht kein Grenzwert. Nur Standard-JavaScript, kein Node: ein Host darf das auch in einem
// Worker benutzen. Auf der Kommandozeile: schnittstelle-cli.mjs.
//
// Die Datei kommt vom Herausgeber und ist eine Angabe, kein Recht: wirkung "liest" oeffnet nichts.
import FORM from '../jhmod-modul/schnittstelle.schema.json' with { type: 'json' };
import VERTRAG from '../jhmod-modul/vertrag.json' with { type: 'json' };

export const REGELN = VERTRAG.schnittstellen;
const VERBOTEN = VERTRAG.kiKarte.verboten;

const befund = (code, text) => ({ code, text });
const hat = (o, k) => Object.hasOwn(o, k);
export const art = w => (w === null ? 'null' : Array.isArray(w) ? 'array' : Number.isInteger(w) ? 'integer' : typeof w);
const istObjekt = w => art(w) === 'object';

/** Gehoert der Code zu den Schnittstellen? Ein Modul mit so einem Befund laeuft, nur seine Beschreibung gilt nicht. */
export const istSchnittstellenBefund = code => hat(REGELN.codes, code);

// ── Werte gegen eine Teilmenge von JSON-Schema ──

/** Prueft w gegen das Schema s; Befunde als Saetze nach aus. wurzel nur fuer $ref auf #/$defs/<name>. */
export function gegen(s, w, pfad, aus, wurzel = s) {
  if (s.$ref) return gegen(wurzel.$defs[s.$ref.slice('#/$defs/'.length)], w, pfad, aus, wurzel);
  if (hat(s, 'const') && w !== s.const) aus.push(`${pfad}: muss ${JSON.stringify(s.const)} sein`);
  if (s.enum && !s.enum.includes(w)) aus.push(`${pfad}: nicht erlaubt`);
  if (s.type) {
    const a = art(w);
    const arten = Array.isArray(s.type) ? s.type : [s.type];
    if (!arten.some(t => t === a || (t === 'number' && a === 'integer'))) { aus.push(`${pfad}: Typ ${arten.join(' oder ')} erwartet`); return; }
  }
  if (typeof w === 'string') {
    if (s.pattern && !new RegExp(s.pattern).test(w)) aus.push(`${pfad}: Muster verletzt`);
    if (s.minLength != null && w.length < s.minLength) aus.push(`${pfad}: zu kurz`);
    if (s.maxLength != null && w.length > s.maxLength) aus.push(`${pfad}: zu lang`);
  }
  if (typeof w === 'number') {
    if (s.minimum != null && w < s.minimum) aus.push(`${pfad}: unter ${s.minimum}`);
    if (s.maximum != null && w > s.maximum) aus.push(`${pfad}: über ${s.maximum}`);
  }
  if (Array.isArray(w)) {
    if (s.minItems != null && w.length < s.minItems) aus.push(`${pfad}: weniger als ${s.minItems} Eintraege`);
    if (s.maxItems != null && w.length > s.maxItems) aus.push(`${pfad}: mehr als ${s.maxItems} Eintraege`);
    if (s.uniqueItems && new Set(w.map(x => JSON.stringify(x))).size !== w.length) aus.push(`${pfad}: doppelte Eintraege`);
    if (s.items) w.forEach((x, i) => gegen(s.items, x, `${pfad}[${i}]`, aus, wurzel));
  }
  if (istObjekt(w)) {
    const namen = Object.keys(w);
    if (s.minProperties != null && namen.length < s.minProperties) aus.push(`${pfad}: weniger als ${s.minProperties} Eintraege`);
    if (s.maxProperties != null && namen.length > s.maxProperties) aus.push(`${pfad}: mehr als ${s.maxProperties} Eintraege`);
    for (const f of s.required ?? []) if (!hat(w, f)) aus.push(`${pfad}.${f}: fehlt`);
    for (const k of namen) {
      if (s.propertyNames) gegen(s.propertyNames, k, `${pfad}.${k} (Name)`, aus, wurzel);
      if (s.properties && hat(s.properties, k)) gegen(s.properties[k], w[k], `${pfad}.${k}`, aus, wurzel);
      else if (s.additionalProperties === false) aus.push(`${pfad}.${k}: unbekanntes Feld`);
      else if (istObjekt(s.additionalProperties)) gegen(s.additionalProperties, w[k], `${pfad}.${k}`, aus, wurzel);
    }
  }
}

// ── Eine Schnittstelle ──

const TYPEN = ['null', 'boolean', 'integer', 'number', 'string', 'array', 'object'];
const ZAHLEN = ['minimum', 'maximum', 'minLength', 'maxLength', 'minItems', 'maxItems'];

// eingabe und ausgabe schreibt der Herausgeber. Kein pattern (ein boeses Muster haelt den Host an), kein $ref, kein anyOf:
// was bleibt, laesst sich anzeigen und zwischen zwei Fassungen vergleichen.
function schemaBefunde(s, pfad, aus, ausgabe, tiefe = 0) {
  const melde = t => aus.push(`${pfad}: ${t}`);
  if (!istObjekt(s)) return melde('ist kein Schema');
  if (tiefe > REGELN.tiefeHoechst) return melde(`tiefer als ${REGELN.tiefeHoechst} Ebenen`);
  for (const k of Object.keys(s)) if (!REGELN.schemaWorte.includes(k)) melde(`${k} ist hier nicht erlaubt (erlaubt: ${REGELN.schemaWorte.join(', ')})`);
  const typen = s.type === undefined ? [] : Array.isArray(s.type) ? s.type : [s.type];
  if (!typen.every(t => TYPEN.includes(t)) || (Array.isArray(s.type) && !s.type.length)) melde('type unbekannt');
  for (const k of ZAHLEN) if (hat(s, k) && typeof s[k] !== 'number') melde(`${k} ist keine Zahl`);
  if (hat(s, 'enum') && !(Array.isArray(s.enum) && s.enum.length && s.enum.every(w => !['object', 'array'].includes(art(w))))) melde('enum ist keine Liste einfacher Werte');
  if (hat(s, 'const') && ['object', 'array'].includes(art(s.const))) melde('const ist kein einfacher Wert');
  if (hat(s, 'uniqueItems') && typeof s.uniqueItems !== 'boolean') melde('uniqueItems ist kein Wahrheitswert');
  if (hat(s, 'description') && typeof s.description !== 'string') melde('description ist kein Text');
  if (hat(s, 'additionalProperties')) {
    if (typeof s.additionalProperties !== 'boolean') melde('additionalProperties ist nur true oder false');
    // Ein neues Feld in der Antwort muss in derselben Hauptfassung moeglich bleiben.
    else if (ausgabe && !s.additionalProperties) melde('eine Ausgabe darf neue Felder nicht ausschliessen (additionalProperties false)');
  }
  const eigenschaften = s.properties ?? {};
  if (!istObjekt(eigenschaften)) melde('properties ist kein Objekt');
  else for (const [k, v] of Object.entries(eigenschaften)) schemaBefunde(v, `${pfad}.${k}`, aus, ausgabe, tiefe + 1);
  if (hat(s, 'required')) {
    if (!Array.isArray(s.required) || !s.required.every(x => typeof x === 'string')) melde('required ist keine Liste von Namen');
    else for (const f of s.required) if (!istObjekt(eigenschaften) || !hat(eigenschaften, f)) melde(`required nennt ${f}, properties nicht`);
  }
  if (hat(s, 'items')) schemaBefunde(s.items, `${pfad}[]`, aus, ausgabe, tiefe + 1);
}

// Texte landen vor Menschen und vor einer KI: dieselben Listen wie bei der KI-Karte.
function textBefunde(w, pfad, aus) {
  if (typeof w === 'string') {
    const klein = w.toLowerCase();
    for (const liste of ['versteckt', 'anmassung', 'geheimnisse']) {
      for (const t of VERBOTEN[liste]) if (klein.includes(t)) aus.push(`${pfad}: enthaelt ${JSON.stringify(t)}`);
    }
    if (/[\u0000-\u0008\u000b-\u001f\u007f‪-‮⁦-⁩]/.test(w)) aus.push(`${pfad}: enthaelt Steuerzeichen`);
  } else if (Array.isArray(w)) w.forEach((x, i) => textBefunde(x, `${pfad}[${i}]`, aus));
  else if (istObjekt(w)) for (const [k, v] of Object.entries(w)) { textBefunde(k, `${pfad} (Name)`, aus); textBefunde(v, `${pfad}.${k}`, aus); }
}

const zahlen = s => String(s).split('.').map(Number);
/** Stand a gegen b: kleiner, gleich oder groesser 0. */
export const standVergleich = (a, b) => zahlen(a)[0] - zahlen(b)[0] || zahlen(a)[1] - zahlen(b)[1];
const haupt = name => Number(String(name).split('/')[1]);
/** Dateiname zu einer Schnittstelle: whatsapp/1 liegt in whatsapp-1.json. */
export const dateiname = name => `${String(name).replace('/', '-')}.json`;
/** Wirkung eines Werkzeugs; fehlt die Angabe, gilt das Schwerste. */
export const wirkungVon = w => (REGELN.wirkungen.includes(w?.wirkung) ? w.wirkung : REGELN.wirkungen.at(-1));

/**
 * Prueft eine Schnittstelle. Wirft nie.
 * @param {unknown} s    Inhalt der Datei
 * @param {{id?:string}} [o]  id: Kennung des Moduls, dem sie gehoert
 * @returns {{code:string,text:string}[]}
 */
export function schnittstelleBefunde(s, { id } = {}) {
  const wo = istObjekt(s) && typeof s.name === 'string' ? s.name : 'Schnittstelle';
  const form = [];
  gegen(FORM, s, wo, form);
  if (form.length) return form.map(t => befund('schnittstelle_ungueltig', t));
  const aus = [];
  const melde = (code, text) => aus.push(befund(code, text));
  const eigner = s.name.split('/')[0].split('.')[0];
  if (id !== undefined && eigner !== id) melde('schnittstelle_name', `${s.name} gehoert nicht zum Modul ${id}: der Name beginnt mit der Modulkennung`);
  if (zahlen(s.stand)[0] !== haupt(s.name)) melde('schnittstelle_name', `${s.name}: Stand ${s.stand} gehoert zu einer anderen Hauptfassung`);
  const werkzeuge = Object.entries(s.werkzeuge);
  if (werkzeuge.length > REGELN.werkzeugeHoechst) melde('schnittstelle_zu_gross', `${s.name}: mehr als ${REGELN.werkzeugeHoechst} Werkzeuge`);
  const texte = [];
  textBefunde(s, s.name, texte);
  for (const t of texte) melde('schnittstelle_inhalt', t);
  for (const [name, w] of werkzeuge) {
    const ort = `${s.name} ${name}`;
    if (zahlen(w.seit)[0] !== haupt(s.name) || standVergleich(w.seit, s.stand) > 0) melde('schnittstelle_name', `${ort}: seit ${w.seit} passt nicht zum Stand ${s.stand}`);
    const schema = [];
    for (const teil of ['eingabe', 'ausgabe']) {
      schemaBefunde(w[teil], `${ort}.${teil}`, schema, teil === 'ausgabe');
      if (w[teil].type !== 'object') schema.push(`${ort}.${teil}: type muss object sein`);
    }
    for (const t of schema) melde('schnittstelle_schema', t);
    if (schema.length) continue;
    const beispiel = [];
    for (const teil of ['eingabe', 'ausgabe']) gegen(w[teil], w.beispiel[teil], `${ort}.beispiel.${teil}`, beispiel);
    for (const t of beispiel) melde('schnittstelle_beispiel', t);
  }
  return aus;
}

/** Alle Werkzeuge der Schnittstellen in ihrer Reihenfolge: so lautet bietet im Manifest. */
export const bietetAus = liste => liste.flatMap(s => Object.keys(s?.werkzeuge ?? {}));

/** Prueft alle Schnittstellen eines Moduls zusammen und gegen bietet im Manifest. */
export function modulBefunde(manifest, liste) {
  const aus = liste.flatMap(s => schnittstelleBefunde(s, { id: manifest?.id }));
  if (liste.length > REGELN.hoechst) aus.push(befund('schnittstelle_zu_gross', `mehr als ${REGELN.hoechst} Schnittstellen`));
  if (aus.length) return aus;
  const doppelt = werte => [...new Set(werte.filter((w, i) => werte.indexOf(w) !== i))];
  for (const n of doppelt(liste.map(s => s.name))) aus.push(befund('schnittstelle_name', `${n} kommt zweimal vor`));
  const namen = bietetAus(liste);
  for (const n of doppelt(namen)) aus.push(befund('schnittstelle_name', `${n} steht in zwei Schnittstellen`));
  const bietet = Array.isArray(manifest?.bietet) ? manifest.bietet : [];
  for (const n of bietet) if (!namen.includes(n)) aus.push(befund('bietet_abweichend', `bietet nennt ${n}, keine Schnittstelle beschreibt es`));
  for (const n of new Set(namen)) if (!bietet.includes(n)) aus.push(befund('bietet_abweichend', `${n} ist beschrieben, steht aber nicht in bietet`));
  return aus;
}

/**
 * Liest die Schnittstellen aus den Abschnitten eines .wasm (jhmod_schnittstelle! legt jede Datei mit einem Nullbyte
 * dahinter ab; der Linker haengt sie aneinander). Wirft nie.
 * @param {Uint8Array[]} teile  Inhalte der Abschnitte REGELN.abschnitt
 * @returns {{liste:object[], befunde:{code:string,text:string}[]}}
 */
export function ausAbschnitt(teile) {
  const stuecke = [];
  for (const teil of teile) {
    let von = 0;
    for (let i = 0; i <= teil.length; i++) {
      if (i < teil.length && teil[i] !== 0) continue;
      if (i > von) stuecke.push(teil.subarray(von, i));
      von = i + 1;
    }
  }
  if (stuecke.length > REGELN.hoechst) return { liste: [], befunde: [befund('schnittstelle_zu_gross', `mehr als ${REGELN.hoechst} Schnittstellen`)] };
  const liste = [], befunde = [];
  for (const b of stuecke) {
    if (b.length > REGELN.dateiHoechstBytes) { befunde.push(befund('schnittstelle_zu_gross', `${b.length} Bytes, erlaubt ${REGELN.dateiHoechstBytes}`)); continue; }
    try { liste.push(JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(b))); } catch { befunde.push(befund('schnittstelle_ungueltig', 'Abschnitt ist kein JSON in UTF-8')); }
  }
  return { liste, befunde };
}

/** Aus den Abschnitten gelesen und gegen das Manifest geprueft. liste ist leer, sobald ein Befund vorliegt. */
export function ausPaket(manifest, teile) {
  if (!teile.length) return { liste: [], befunde: [] };
  const { liste, befunde } = ausAbschnitt(teile);
  const alle = befunde.length ? befunde : modulBefunde(manifest, liste);
  return { liste: alle.length ? [] : liste, befunde: alle };
}

// ── Vertraeglichkeit: Innerhalb einer Hauptfassung kommt nur etwas dazu ──

const typenVon = s => (s.type === undefined ? null : Array.isArray(s.type) ? s.type : [s.type]);
const werteVon = s => (hat(s, 'const') ? [s.const] : s.enum ?? null);

// Jeder Wert, den a erlaubt, muss auch b erlauben. Fuer die Eingabe ist a die alte Fassung (alte Rufer kommen weiter durch),
// fuer die Ausgabe die neue (alte Leser verstehen die Antwort).
function schemaBruch(alt, neu, eingabe, pfad, aus) {
  const [a, b] = eingabe ? [alt, neu] : [neu, alt];
  const melde = t => aus.push(`${pfad}: ${t}`);
  const wort = eingabe ? 'strenger' : 'weiter';
  const [ta, tb] = [typenVon(a), typenVon(b)];
  if (tb && !(ta && ta.every(t => tb.includes(t) || (t === 'integer' && tb.includes('number'))))) melde(`Typ ${wort} als vorher (${typenVon(alt)?.join(' oder ') ?? 'beliebig'} → ${typenVon(neu)?.join(' oder ') ?? 'beliebig'})`);
  const [wa, wb] = [werteVon(a), werteVon(b)];
  if (wb && !(wa && wa.every(w => wb.includes(w)))) melde(`erlaubte Werte ${wort} als vorher`);
  for (const k of ['minimum', 'minLength', 'minItems']) if (hat(b, k) && !(hat(a, k) && a[k] >= b[k])) melde(`${k} ${wort} als vorher`);
  for (const k of ['maximum', 'maxLength', 'maxItems']) if (hat(b, k) && !(hat(a, k) && a[k] <= b[k])) melde(`${k} ${wort} als vorher`);
  if (b.uniqueItems && !a.uniqueItems) melde(`uniqueItems ${wort} als vorher`);
  if (b.additionalProperties === false && a.additionalProperties !== false) melde('andere Felder werden jetzt abgewiesen');
  for (const f of b.required ?? []) {
    if ((a.required ?? []).includes(f)) continue;
    // Faellt das Feld ganz weg, steht das schon unten.
    if (eingabe) melde(`${f} ist jetzt Pflicht`);
    else if (hat(neu.properties ?? {}, f)) melde(`${f} ist nicht mehr zugesichert`);
  }
  for (const [k, v] of Object.entries(alt.properties ?? {})) {
    if (!hat(neu.properties ?? {}, k)) melde(`Feld ${k} ist weg`);
    else schemaBruch(v, neu.properties[k], eingabe, `${pfad}.${k}`, aus);
  }
  if (b.items && !a.items) melde(`Eintraege ${wort} als vorher`);
  else if (b.items && a.items) schemaBruch(alt.items, neu.items, eingabe, `${pfad}[]`, aus);
}

/** Objekt mit sortierten Schluesseln als Text: gleicher Inhalt, gleicher Text. */
export const kanonisch = w => JSON.stringify(w, (_, v) => (istObjekt(v) ? Object.fromEntries(Object.keys(v).sort().map(k => [k, v[k]])) : v));

/**
 * Vergleicht die Schnittstellen zweier Fassungen eines Moduls. Beide Listen muessen gueltig sein.
 * Ein Befund heisst: so darf die neue Fassung nicht heraus. Fuer einen Bruch braucht es eine neue Hauptfassung
 * (whatsapp/2), und die alte bleibt daneben stehen.
 * @returns {{code:string,text:string}[]}
 */
export function vertraeglichkeit(alt, neu) {
  const aus = [];
  const bruch = t => aus.push(befund('schnittstelle_bruch', t));
  const stand = t => aus.push(befund('schnittstelle_stand', t));
  for (const a of alt) {
    const n = neu.find(x => x.name === a.name);
    if (!n) { bruch(`${a.name} ist weg`); continue; }
    if (kanonisch(a) === kanonisch(n)) continue;
    if (standVergleich(n.stand, a.stand) <= 0) stand(`${a.name} hat sich geaendert, der Stand ${n.stand} ist nicht hoeher als ${a.stand}`);
    for (const [name, w] of Object.entries(a.werkzeuge)) {
      const ort = `${a.name} ${name}`;
      if (!hat(n.werkzeuge, name)) { bruch(`${ort} ist weg`); continue; }
      const v = n.werkzeuge[name];
      const [vorher, jetzt] = [wirkungVon(w), wirkungVon(v)];
      if (REGELN.wirkungen.indexOf(jetzt) > REGELN.wirkungen.indexOf(vorher)) bruch(`${ort}: wirkung war ${vorher}, ist jetzt ${jetzt}`);
      if (v.seit !== w.seit) stand(`${ort}: seit war ${w.seit}, ist jetzt ${v.seit}`);
      const t = [];
      schemaBruch(w.eingabe, v.eingabe, true, `${ort}.eingabe`, t);
      schemaBruch(w.ausgabe, v.ausgabe, false, `${ort}.ausgabe`, t);
      t.forEach(bruch);
    }
    for (const [name, v] of Object.entries(n.werkzeuge)) {
      if (!hat(a.werkzeuge, name) && standVergleich(v.seit, a.stand) <= 0) stand(`${a.name} ${name} ist neu, seit ${v.seit} muss hoeher sein als ${a.stand}`);
    }
  }
  return aus;
}
