// Pruefstand: ein gebautes Modul ohne Jihad ausprobieren. Nur Node (ab 20), kein Netz, kein Konto.
//
//   node werkzeuge/pruefstand.mjs <modul.wasm> [Optionen]
//
// Laedt das .wasm und sein jhmod.json, schickt Ereignisse wie der Host (zuerst start) und beantwortet
// Werkzeugrufe so, wie Jihad sie beantworten oder abweisen wuerde: nicht im Manifest -> werkzeug_nicht_im_modul,
// Faehigkeit fehlt -> jhmod.faehigkeit_fehlt, unbekannt -> werkzeug_unbekannt, sonst die Antwort aus der
// Antwortdatei oder das Beispiel aus jhmod-modul/werkzeuge.json. Jede Ansicht wird gegen den Vertrag geprueft
// (wasm-pruefen.mjs). Exit 0: keine Befunde. Abweisungen sind keine Befunde, sie stehen im Bericht.
//
// Optionen:
//   --manifest <jhmod.json>   sonst das erste jhmod.json ueber dem .wasm
//   --antworten <datei.json>  Antworten je Werkzeug: { "<name>": <Antwort> | [<Antwort>, ...], "jhmod.http": { "GET <url>": { status, koerper } } }
//                             <Antwort> ist das JSON des Hosts: { "ok": true, "ergebnis": ... } oder { "ok": false, "code", "message", "next" }
//   --ereignis <e>            weiteres Ereignis, mehrfach: JSON, art, art:id oder eingabe:id=wert (etwa knopf:plus)
//   --ablauf <datei.json>     Liste von Ereignissen (JSON) nach start
//   --knoepfe                 nach start jeden Knopf der Ansicht einmal druecken; Knoepfe eines Formulars schicken es mit Beispielwerten ab
//   --handy                   wie der Modul-Laeufer (Handy, bietet): nur Werkzeuge mit wo laeufer, kein Netz, kein schirm,
//                             nach start das Ereignis ziel (Handy, nicht Ende-zu-Ende)
//   --ohne-freigabe           wie direkt nach dem lokalen Laden: noch nichts freigegeben, jeder Ruf wird abgewiesen
//   --ohne-connector          der Mensch hat dem Modul keine Connector-Faehigkeiten gegeben
//   --zeit <ms>               Hoechstzeit je Ereignis (Vorgabe 5000)
//   --json                    Bericht als JSON
//
// Was der Pruefstand NICHT nachbaut, steht in vorlage/AGENTS.md (Abschnitt "An Jihad anschliessen").

import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { randomFillSync } from 'node:crypto';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';
import { ereignisSchicken, modulPruefen, vertrag } from './wasm-pruefen.mjs';

const HIER = dirname(fileURLToPath(import.meta.url));
export const KATALOG = JSON.parse(readFileSync(join(HIER, '..', 'jhmod-modul', 'werkzeuge.json'), 'utf8'));
const WERKZEUGE_HOECHSTENS = 64;
const g = vertrag.grenzen;

const nein = (code, message, next = null) => ({ ok: false, code, message, next });

/**
 * Der nachgebaute Host fuer ein Modul. Unabhaengig von WebAssembly testbar: importe(speicher) liefert die
 * Funktionen fuer den Import jhmod, ruf(name, args) die Entscheidung des Hosts als JSON.
 */
export function hostBauen({ manifest, antworten = {}, handy = false, ohneFreigabe = false, ohneConnector = false, katalog = KATALOG }) {
  const werkzeuge = new Map(katalog.werkzeuge.map(w => [w.name, w]));
  const faehigkeiten = new Set(manifest.faehigkeiten ?? []);
  const imManifest = new Set(manifest.werkzeuge ?? []);
  const origins = new Set(manifest.origins ?? []);
  const verbraucht = new Map();
  const ablage = new Map();
  const protokoll = [];
  let rufe = 0;
  let httpRufe = 0;

  const ausDatei = name => {
    const a = antworten[name];
    if (a === undefined) return undefined;
    if (!Array.isArray(a)) return a;
    const n = verbraucht.get(name) ?? 0;
    verbraucht.set(name, n + 1);
    return a[Math.min(n, a.length - 1)];
  };

  function denken(name) {
    if (!faehigkeiten.has(vertrag.denker.faehigkeit)) {
      return nein('jhmod.denken_nicht_freigegeben', `Das Werkzeug „${name}“ braucht die Fähigkeit ${vertrag.denker.faehigkeit}, und die ist für dieses Modul nicht gegeben.`,
        `Die Fähigkeit ${vertrag.denker.faehigkeit} ins Manifest schreiben; geben tut sie ein Mensch bei der Freigabe.`);
    }
    return ausDatei(name) ?? nein('pruefstand_keine_antwort', `Für ${name} hat der Prüfstand keine Antwort.`, `In --antworten unter „${name}“ eintragen.`);
  }

  /** Entscheidung fuer einen Werkzeugruf, in der Reihenfolge des Hosts. */
  function ruf(name, args) {
    if (name === vertrag.denker.werkzeugNamen.liste || name === vertrag.denker.werkzeugNamen.denken) return denken(name);
    if (name === vertrag.http.werkzeugName) return http(args);
    if (ohneFreigabe || !imManifest.has(name)) {
      return handy
        ? nein('werkzeug_nicht_freigegeben', `Das Werkzeug „${name}“ ist für dieses Modul nicht freigegeben.`, 'Ein Mensch gibt Werkzeuge am PC frei (Module, Rechte).')
        : nein('werkzeug_nicht_im_modul', `${name} steht nicht in der Werkzeugliste dieses Moduls.`,
          ohneFreigabe ? 'Ein Mensch gibt das Modul in Jihad frei (Bereich Module, „Freigeben …“).' : 'Ins Manifest unter werkzeuge eintragen. Freigeben tut nur ein Mensch in Jihad (Bereich Module).');
    }
    const w = werkzeuge.get(name);
    const eigene = antworten[name] !== undefined;
    if (!w && !eigene) {
      return nein('werkzeug_unbekannt', `Dafür gibt es keine Freigaberegel: ${name}.`,
        'Nur Namen aus jhmod-modul/werkzeuge.json rufen. Werkzeuge anderer Module (bietet) beantwortet hier nur --antworten.');
    }
    if (w && handy && !w.wo.includes('laeufer')) return nein('werkzeug_unbekannt', `Das Werkzeug „${name}“ gibt es am Handy nicht.`, 'Am Handy nur Werkzeuge mit wo laeufer rufen.');
    if (w && !handy && !w.wo.includes('hauptfenster')) {
      return nein('werkzeug_unbekannt', `Dafür gibt es keine Freigaberegel: ${name}.`,
        `${name} gibt es nur dort, wo Jihad das Modul selbst ausführt (wo laeufer: Handy, bietet). Im Hauptfenster am PC weist Jihad es ab; prüfe das mit --handy.`);
    }
    const ohneFaehigkeit = w?.faehigkeit && !faehigkeiten.has(w.faehigkeit);
    const fehlt = () => nein('faehigkeit_fehlt', `Das Werkzeug „${name}“ braucht die Fähigkeit ${w.faehigkeit}, und die ist für dieses Modul nicht gegeben.`, 'Ein Mensch gibt die Fähigkeit am PC frei (Module, Rechte).');
    // Im Hauptfenster haelt der Browser nur Werkzeuge mit der Vorsilbe ihrer Faehigkeit an (jhmod.faehigkeit_fehlt); die uebrigen
    // (stimme_*) weist erst Jihad hinter dem Connector ab, mit demselben Code wie am Handy.
    const vorsilbe = w?.faehigkeit ? katalog.faehigkeiten?.modul?.[w.faehigkeit]?.werkzeugVorsilbe : undefined;
    if (ohneFaehigkeit && handy) return fehlt();
    if (ohneFaehigkeit && (!w.connector || (vorsilbe && name.startsWith(vorsilbe)))) {
      return nein('jhmod.faehigkeit_fehlt', `${name} verlangt die Fähigkeit ${w.faehigkeit}.`, `Die Fähigkeit ${w.faehigkeit} ins Manifest unter faehigkeiten schreiben. Geben tut sie nur ein Mensch bei der Freigabe.`);
    }
    // Am Handy beantwortet ein Werkzeug des Laeufers (stimme_*) Jihad selbst, ohne Connector.
    if (w && !(handy && w.quelle === 'laeufer') && ohneConnector && w.connector && !w.connector.some(l => l.length === 0)) {
      return nein('faehigkeit_gesperrt', `Nicht freigegeben: ${w.connector[0].join(', ')}.`, 'Erneut versuchen hilft nicht. Mit dem arbeiten, was erlaubt ist, oder den Menschen um die Fähigkeit bitten.');
    }
    if (ohneFaehigkeit) return fehlt();
    const a = ausDatei(name);
    if (a !== undefined) return a;
    if (w?.antwort?.beispiel !== undefined) return { ok: true, ergebnis: w.antwort.beispiel };
    return nein('pruefstand_keine_antwort', `Für ${name} hat der Prüfstand keine Antwort; Jihad würde es ausführen.`, `In --antworten unter „${name}“ eintragen, was du erwartest.`);
  }

  function http(args) {
    if (handy || origins.size === 0) return nein('jhmod.http_keine_origins', 'Dieses Modul hat kein Netz.', 'Ursprünge ins Manifest unter origins schreiben; geben tut sie ein Mensch bei der Freigabe.');
    let url;
    try { url = new URL(args?.url); } catch { return nein('jhmod.http_anfrage_ungueltig', 'Die Anfrage hat keine gültige url.', null); }
    const methode = args?.methode ?? 'GET';
    if (!vertrag.http.methoden.includes(methode)) return nein('jhmod.http_anfrage_ungueltig', `Methode ${String(methode).slice(0, 10)} gibt es nicht.`, null);
    if (!origins.has(url.origin)) return nein('jhmod.http_origin_nicht_freigegeben', `${url.origin} ist nicht freigegeben.`, 'Den Ursprung ins Manifest unter origins schreiben.');
    if (++httpRufe > g.httpJeEreignis) return null; // wie zu viele Rufe
    const tafel = antworten[vertrag.http.werkzeugName] ?? {};
    const a = tafel[`${methode} ${url.href}`] ?? tafel[url.href];
    if (a) return { ok: true, ergebnis: a };
    return nein('jhmod.http_netz_fehler', `Der Prüfstand geht nicht ins Netz (${methode} ${url.href}).`, `In --antworten unter „${vertrag.http.werkzeugName}“ „${methode} ${url.href}“ eintragen.`);
  }

  function importe(speicher) {
    const mem = () => new Uint8Array(speicher().buffer);
    const lies = (p, n) => new TextDecoder().decode(mem().subarray(p, p + n));
    let offen = new Uint8Array(0);
    const ablegen = antwort => { offen = new TextEncoder().encode(JSON.stringify(antwort)); return offen.length; };
    return {
      rufen(wp, wl, ap, al) {
        if (++rufe > g.rufeJeEreignis) return vertrag.rufcodes.zuViele;
        if (al > g.argsMaxBytes) return vertrag.rufcodes.zuGross;
        let name;
        let args;
        try { name = lies(wp, wl); args = JSON.parse(lies(ap, al)); } catch { return vertrag.rufcodes.speicher; }
        const antwort = ruf(name, args);
        if (antwort === null) return vertrag.rufcodes.zuViele; // jhmod.http ueber rufen: zu viele Netzrufe je Ereignis
        protokoll.push({ werkzeug: name, args, antwort });
        return ablegen(antwort);
      },
      antwort(ptr, cap) {
        const n = Math.min(cap, offen.length);
        mem().set(offen.subarray(0, n), ptr);
        return n;
      },
      speicher_lesen(kp, kl, ziel, cap) {
        const wert = ablage.get(lies(kp, kl));
        if (wert === undefined) return vertrag.speicherCodes.nichtGefunden;
        if (wert.length > cap) return vertrag.rufcodes.zuGross;
        mem().set(wert, ziel);
        return wert.length;
      },
      speicher_schreiben(kp, kl, vp, vl) {
        if (kl > vertrag.speicherSchluesselMaxBytes) return vertrag.rufcodes.zuGross;
        const schluessel = lies(kp, kl);
        const wert = mem().slice(vp, vp + vl);
        const summe = [...ablage].reduce((s, [k, v]) => s + (k === schluessel ? 0 : k.length + v.length), 0) + kl + vl;
        if (summe > g.speicherJeModulBytes) return vertrag.speicherCodes.voll;
        ablage.set(schluessel, wert);
        return 0;
      },
      http(ap, al) {
        let args;
        try { args = JSON.parse(lies(ap, al)); } catch { return vertrag.rufcodes.speicher; }
        const antwort = http(args);
        if (antwort === null) return vertrag.rufcodes.zuViele;
        protokoll.push({ werkzeug: vertrag.http.werkzeugName, args, antwort });
        return ablegen(antwort);
      },
      zufall(ptr, len) {
        if (len > g.zufallMaxBytes) return vertrag.zufall.codes.zuViel;
        randomFillSync(mem(), ptr, len);
        return vertrag.zufall.codes.ok;
      },
    };
  }

  return {
    ruf, importe, ablage,
    /** Vor jedem Ereignis: Zaehler zuruecksetzen, Protokoll des letzten Ereignisses abholen. */
    neuesEreignis() { rufe = 0; httpRufe = 0; return protokoll.splice(0); },
  };
}

/** Ein Ereignis aus der Befehlszeile: JSON, art, art:id oder eingabe:id=wert. */
export function ereignisLesen(text) {
  if (text.trim().startsWith('{')) return JSON.parse(text);
  const [art, rest] = text.split(/:(.*)/s);
  if (rest === undefined) return { art };
  if (art === 'eingabe' && rest.includes('=')) {
    const [id, wert] = rest.split(/=(.*)/s);
    return { art, id, wert };
  }
  return { art, id: rest };
}

/** Saetze zu einem Ereignis, das der Vertrag so nicht kennt (fehlende Felder). */
export function ereignisPruefen(e) {
  const alle = { ...vertrag.ereignisse, ...vertrag.medienEreignisse, ...vertrag.bildEreignisse, ...vertrag.figurEreignisse,
    ...vertrag.werkbankEreignisse, ...vertrag.stromEreignisse, ...vertrag.seitenEreignisse, ...vertrag.widgetEreignisse,
    ...vertrag.zielEreignisse, ...vertrag.menueEreignisse };
  if (!alle[e?.art]) return [`Ereignis ${String(e?.art).slice(0, 20)} kennt der Vertrag nicht`];
  // Pflichtfelder nur fuer die Grundereignisse; Medien-, Werkbank- und andere Ereignisse tragen je nach Tat andere Felder.
  return (vertrag.ereignisse[e.art] ?? []).filter(f => !(f in e)).map(f => `Ereignis ${e.art}: Feld ${f} fehlt`);
}

/** Beispielwert eines Formularfelds: sein eigener wert, sonst einer, der zu typ passt. */
function beispielWert(f) {
  if (f.wert !== undefined && f.wert !== null && f.wert !== '') return f.wert;
  if (f.typ === 'zahl') return 1;
  if (f.typ === 'schalter') return true;
  if (f.typ === 'auswahl') return f.optionen?.[0]?.wert ?? '';
  return 'Probe';
}

/**
 * Was --knoepfe schickt: jeden freien Knopf ausserhalb eines Formulars als knopf, jeden Knopf eines Formulars als
 * formular mit Beispielwerten aller Felder (so schickt Jihad es, wenn der Mensch das Formular abschickt).
 */
export function knopfEreignisse(ansicht) {
  const aus = [];
  const gehe = (v, imFormular) => {
    if (Array.isArray(v)) return v.forEach(x => gehe(x, imFormular));
    if (!v || typeof v !== 'object') return;
    if (v.art === 'formular' && typeof v.id === 'string') {
      const werte = Object.fromEntries((v.felder ?? []).filter(f => typeof f?.id === 'string').map(f => [f.id, beispielWert(f)]));
      for (const k of v.knoepfe ?? []) if (k && !k.aus && typeof k.id === 'string') aus.push({ art: 'formular', id: v.id, knopf: k.id, werte });
      return;
    }
    if (v.art === 'knopf' && !imFormular && !v.aus && typeof v.id === 'string') aus.push({ art: 'knopf', id: v.id });
    Object.values(v).forEach(x => gehe(x, imFormular));
  };
  gehe(ansicht, false);
  return aus;
}

/** Kurzfassung einer Ansicht fuer Menschen und Agenten: Titel, Zahl der Elemente, Knoepfe, Formulare, Felder. */
export function ansichtKurz(a) {
  const knoepfe = [];
  const formulare = [];
  const eingaben = [];
  let n = 0;
  const gehe = v => {
    if (Array.isArray(v)) return v.forEach(gehe);
    if (!v || typeof v !== 'object') return;
    if (typeof v.art === 'string' && vertrag.elemente[v.art]) {
      n += 1;
      if (v.art === 'knopf') knoepfe.push(v.aus ? `${v.id} (aus)` : v.stil === 'gefahr' ? `${v.id} (gefahr)` : v.id);
      if (v.art === 'formular') formulare.push(`${v.id}[${(v.felder ?? []).map(f => f.id).join(',')}]`);
      if (['suche', 'auswahl', 'schalter'].includes(v.art)) eingaben.push(`${v.art}:${v.id}`);
    }
    Object.values(v).forEach(gehe);
  };
  gehe(a);
  return { titel: a?.titel ?? '', fassung: a?.ansicht, elemente: n, knoepfe, formulare, eingaben, dialog: Boolean(a?.dialog) };
}

// --- Laufen ------------------------------------------------------------------------------------------------------------
function manifestFinden(wasm) {
  for (let d = dirname(resolve(wasm)); ; d = dirname(d)) {
    if (existsSync(join(d, 'jhmod.json'))) return join(d, 'jhmod.json');
    if (dirname(d) === d) return null;
  }
}

/** Startet das Modul in einem Worker. Liefert { ereignis(e) -> Promise<Ergebnis>, ende() }. */
export async function modulStarten({ wasm, manifest, antworten = {}, handy = false, ohneFreigabe = false, ohneConnector = false, zeitMs = 5000 }) {
  const worker = new Worker(fileURLToPath(import.meta.url), { workerData: { wasm, manifest, antworten, handy, ohneFreigabe, ohneConnector } });
  const bereit = await new Promise((ok, fehler) => {
    worker.once('message', ok);
    worker.once('error', fehler);
  });
  if (bereit.fehler) { await worker.terminate(); throw new Error(bereit.fehler); }
  let tot = false;
  return {
    abi: bereit.abi,
    async ereignis(e) {
      if (tot) return { ereignis: e, befunde: ['Modul ist nach einem früheren Fehler beendet'], rufe: [] };
      return new Promise(ok => {
        const uhr = setTimeout(() => {
          tot = true;
          worker.terminate();
          ok({ ereignis: e, befunde: [`${e.art} lief länger als ${zeitMs} ms (Endlosschleife?). Jihad bricht so ein Modul ab.`], rufe: [] });
        }, zeitMs);
        worker.once('message', m => { clearTimeout(uhr); ok(m); });
        worker.once('error', f => { clearTimeout(uhr); tot = true; ok({ ereignis: e, befunde: [`Falle im Modul bei ${e.art}: ${f.message}`], rufe: [] }); });
        worker.postMessage(e);
      });
    },
    ende: () => worker.terminate(),
  };
}

function workerLauf() {
  const { wasm, manifest, antworten, handy, ohneFreigabe, ohneConnector } = workerData;
  let x;
  const host = hostBauen({ manifest, antworten, handy, ohneFreigabe, ohneConnector });
  try {
    const modul = new WebAssembly.Module(readFileSync(wasm));
    const imp = host.importe(() => x.memory);
    const genutzt = Object.fromEntries(WebAssembly.Module.imports(modul).filter(i => i.module === 'jhmod').map(i => [i.name, imp[i.name]]));
    x = new WebAssembly.Instance(modul, { jhmod: genutzt }).exports;
    parentPort.postMessage({ abi: x.jhmod_abi() });
  } catch (f) {
    parentPort.postMessage({ fehler: `Modul lädt nicht: ${f.message}` });
    return;
  }
  parentPort.on('message', e => {
    host.neuesEreignis();
    const jetzt = new Date();
    const r = ereignisSchicken(x, { ...e, [vertrag.ereignisUhr.feld]: jetzt.getTime(), [vertrag.ereignisUhr.versatz]: -jetzt.getTimezoneOffset() });
    parentPort.postMessage({ ereignis: e, rc: r.rc, ansicht: r.ansicht, befunde: r.befunde, rufe: host.neuesEreignis() });
  });
}

function optionenLesen(argv) {
  const o = { ereignisse: [], json: false, knoepfe: false, handy: false, ohneFreigabe: false, ohneConnector: false, zeitMs: 5000 };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const wert = () => { if (i + 1 >= argv.length || argv[i + 1] === '' || argv[i + 1].startsWith('--')) throw new Error(`${a} braucht einen Wert`); return argv[++i]; };
    if (a === '--manifest') o.manifest = wert();
    else if (a === '--antworten') o.antworten = wert();
    else if (a === '--ereignis') o.ereignisse.push(ereignisLesen(wert()));
    else if (a === '--ablauf') o.ereignisse.push(...JSON.parse(readFileSync(wert(), 'utf8')));
    else if (a === '--zeit') o.zeitMs = Number(wert());
    else if (a === '--json') o.json = true;
    else if (a === '--knoepfe') o.knoepfe = true;
    else if (a === '--handy') o.handy = true;
    else if (a === '--ohne-freigabe') o.ohneFreigabe = true;
    else if (a === '--ohne-connector') o.ohneConnector = true;
    else if (a.startsWith('--')) throw new Error(`unbekannte Option ${a}`);
    else if (!o.wasm) o.wasm = a;
    else throw new Error(`zweites .wasm ${a}: der Prüfstand nimmt eines`);
  }
  if (!o.wasm) throw new Error('Aufruf: node werkzeuge/pruefstand.mjs <modul.wasm> [--manifest jhmod.json] [--antworten datei] [--ereignis e] [--ablauf datei] [--knoepfe] [--handy] [--ohne-freigabe] [--ohne-connector] [--json]');
  return o;
}

/** Ganzer Lauf wie auf der Befehlszeile. Liefert den Bericht { modul, hinweise, befunde, ereignisse }. */
export async function pruefen(o) {
  const bericht = { modul: o.wasm, manifest: null, hinweise: [], befunde: [], ereignisse: [] };
  const manifestPfad = o.manifest ?? manifestFinden(o.wasm);
  if (!manifestPfad) { bericht.befunde.push('kein jhmod.json gefunden (--manifest angeben)'); return bericht; }
  bericht.manifest = manifestPfad;
  let manifest;
  try { manifest = JSON.parse(readFileSync(manifestPfad, 'utf8')); } catch (e) {
    bericht.befunde.push(`${manifestPfad}: kein lesbares jhmod.json (${e.code ?? e.message})`);
    return bericht;
  }
  const antworten = o.antworten ? JSON.parse(readFileSync(o.antworten, 'utf8')) : {};
  const modul = new WebAssembly.Module(readFileSync(o.wasm));
  bericht.befunde.push(...modulPruefen(modul, { abi: manifest.abi ?? null, faehigkeiten: manifest.faehigkeiten ?? [] }));
  const werkzeuge = manifest.werkzeuge ?? [];
  if (werkzeuge.length > WERKZEUGE_HOECHSTENS) bericht.befunde.push(`jhmod.json nennt ${werkzeuge.length} Werkzeuge; Jihad nimmt höchstens ${WERKZEUGE_HOECHSTENS}`);
  const namen = new Set(KATALOG.werkzeuge.map(w => w.name));
  for (const w of werkzeuge) {
    const k = KATALOG.werkzeuge.find(x => x.name === w);
    if (!namen.has(w) && antworten[w] === undefined) bericht.hinweise.push(`${w} steht nicht im Katalog: Jihad weist es ab (werkzeug_unbekannt), außer es ist ein Werkzeug eines anderen Moduls (braucht_module)`);
    if (k?.faehigkeit && !(manifest.faehigkeiten ?? []).includes(k.faehigkeit)) bericht.hinweise.push(`${w} braucht die Fähigkeit ${k.faehigkeit}; sie fehlt unter faehigkeiten`);
    if (k && k.abAbi > (manifest.abi ?? vertrag.abi)) bericht.hinweise.push(`${w} gibt es erst ab ABI ${k.abAbi}`);
    if (k && o.handy && !k.wo.includes('laeufer')) bericht.hinweise.push(`${w} gibt es am Handy nicht`);
    if (k && !o.handy && !k.wo.includes('hauptfenster')) bericht.hinweise.push(`${w} gibt es im Hauptfenster am PC nicht, nur am Handy und für bietet (--handy)`);
  }
  if (bericht.befunde.length) return bericht;

  const lauf = await modulStarten({ wasm: o.wasm, manifest, antworten, handy: o.handy, ohneFreigabe: o.ohneFreigabe, ohneConnector: o.ohneConnector, zeitMs: o.zeitMs })
    .catch(f => { bericht.befunde.push(f.message); return null; });
  if (!lauf) return bericht;
  if (manifest.abi !== undefined && lauf.abi !== manifest.abi) bericht.befunde.push(`jhmod_abi() = ${lauf.abi}, jhmod.json nennt abi ${manifest.abi}`);
  const schicken = async e => {
    const r = await lauf.ereignis(e);
    const befunde = [...ereignisPruefen(e).map(b => `Eingabe: ${b}`), ...r.befunde];
    bericht.ereignisse.push({ ereignis: e, rc: r.rc, rufe: r.rufe, ansicht: r.ansicht ?? null, kurz: r.ansicht ? ansichtKurz(r.ansicht) : null, befunde });
    bericht.befunde.push(...befunde.map(b => `nach ${e.art}${e.id ? ` ${e.id}` : ''}: ${b}`));
    return r;
  };
  try {
    const start = await schicken({ art: 'start' });
    // Wie der Modul-Laeufer: am Handy gleich nach start das Ziel, ohne Ende-zu-Ende-Weg.
    if (o.handy) await schicken({ art: 'ziel', geraet: 'handy', endeZuEnde: false });
    const folge = [...o.ereignisse];
    if (o.knoepfe && start.ansicht) folge.push(...knopfEreignisse(start.ansicht));
    if (!o.ereignisse.length && !o.knoepfe) folge.push({ art: 'takt' }, ...(o.handy ? [] : [{ art: 'schirm', ansicht: vertrag.ansicht }]));
    for (const e of folge) {
      if (o.handy && e.art === 'schirm') { bericht.hinweise.push('schirm gibt es am Handy nicht; übersprungen'); continue; }
      await schicken(e);
    }
  } finally {
    await lauf.ende();
  }
  return bericht;
}

function ausgeben(b) {
  const zeile = s => console.log(s);
  zeile(`Modul ${b.modul}${b.manifest ? ` (Manifest ${b.manifest})` : ''}`);
  for (const h of b.hinweise) zeile(`Hinweis: ${h}`);
  for (const e of b.ereignisse) {
    zeile(`-> ${JSON.stringify(e.ereignis).slice(0, 160)}`);
    for (const r of e.rufe) {
      const a = r.antwort;
      zeile(`   Ruf ${r.werkzeug} ${JSON.stringify(r.args).slice(0, 120)} -> ${a?.ok ? `ok ${JSON.stringify(a.ergebnis).slice(0, 120)}` : `abgewiesen ${a?.code}: ${a?.message}${a?.next ? ` | next: ${a.next}` : ''}`}`);
    }
    if (e.kurz) {
      const k = e.kurz;
      zeile(`   Ansicht v${k.fassung} „${k.titel}“: ${k.elemente} Elemente${k.dialog ? ', Dialog offen' : ''}` +
        `${k.knoepfe.length ? `; Knöpfe ${k.knoepfe.join(', ')}` : ''}${k.formulare.length ? `; Formulare ${k.formulare.join(' ')}` : ''}${k.eingaben.length ? `; Eingaben ${k.eingaben.join(', ')}` : ''}`);
    }
    for (const f of e.befunde) zeile(`   BEFUND ${f}`);
  }
  const rest = b.befunde.filter(f => !b.ereignisse.some(e => e.befunde.some(x => f.endsWith(x))));
  for (const f of rest) zeile(`BEFUND ${f}`);
  zeile(b.befunde.length ? `${b.befunde.length} Befund(e).` : 'ok: keine Befunde.');
}

if (!isMainThread && workerData?.wasm) workerLauf();
else if (isMainThread && import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  let o;
  try { o = optionenLesen(process.argv.slice(2)); } catch (f) { console.error(f.message); process.exit(2); }
  const b = await pruefen(o);
  if (o.json) console.log(JSON.stringify(b, null, 2));
  else ausgeben(b);
  process.exitCode = b.befunde.length ? 1 : 0; // kein process.exit: der Worker beendet sich gerade (libuv unter Windows)
}
