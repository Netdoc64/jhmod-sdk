// jhmod-ui.js: Bruecke einer eigenen Modul-Oberflaeche zum Host (Ansicht 12, docs/OBERFLAECHE.md). Diese Datei in den
// Ordner ui/ des Moduls kopieren und als Modul-Skript laden: <script type="module" src="app.js"></script>, in app.js
// `import { verbinden } from './jhmod-ui.js';`. Inline-Skripte und alles von aussen laesst der Host nicht zu.
//
// Protokoll und Felder stehen in jhmod-modul/vertrag.json (oberflaeche.bruecke). Nachrichten gehen nur an die Seite,
// die die Oberflaeche einbettet; einbetten darf sie nur der Host selbst.

const PROTOKOLL = 'jhmod-ui';
const FASSUNG = 1;

/**
 * Verbindet die Oberflaeche mit dem Host.
 * @param {object} [o]
 * @param {(daten: any, info: {modul: string, titel: string}) => void} [o.bereit] einmal, mit den Daten aus der Ansicht
 * @param {(daten: any) => void} [o.daten] bei jeder neuen Ansicht des Moduls, ohne Neuladen
 * @param {(grund: string) => void} [o.ende] der Host beendet die Oberflaeche (sitzung, gesperrt, ...)
 * @param {boolean} [o.hoeheMelden=true] die Hoehe des Inhalts an den Host melden
 */
export function verbinden(o = {}) {
  const zu = window.parent;
  const offen = new Map();
  let nr = 0;
  let verbunden = false;
  const senden = (art, felder = {}) => zu.postMessage({ protokoll: PROTOKOLL, fassung: FASSUNG, art, ...felder }, '*');

  window.addEventListener('message', (ev) => {
    if (ev.source !== zu) return;
    const m = ev.data;
    if (!m || m.protokoll !== PROTOKOLL || m.fassung !== FASSUNG) return;
    switch (m.art) {
      case 'bereit': verbunden = true; o.bereit?.(m.daten ?? null, { modul: m.modul, titel: m.titel }); break;
      case 'daten': o.daten?.(m.daten ?? null); break;
      case 'design':
        for (const [k, v] of Object.entries(m.variablen ?? {})) {
          if (/^--jd-[a-z0-9-]+$/.test(k) && typeof v === 'string') document.documentElement.style.setProperty(k, v);
        }
        // Hell oder dunkel wie das Hauptfenster: damit gelten die light-dark()-Ersatzfarben, wo ein Wert fehlt.
        if (m.variablen?.['--jd-thema-modus'] === 'dunkel') document.documentElement.style.colorScheme = 'dark';
        else if (m.variablen?.['--jd-thema-modus'] === 'hell') document.documentElement.style.colorScheme = 'light';
        break;
      case 'puls': senden('puls', { n: m.n }); break;
      case 'antwort': {
        const w = offen.get(m.nr);
        if (!w) break;
        offen.delete(m.nr);
        if (m.ok) w.ja(m.ergebnis ?? null);
        else w.nein(Object.assign(new Error(m.message || m.code), { code: m.code, next: m.next }));
        break;
      }
      case 'ende':
        verbunden = false;
        for (const w of offen.values()) w.nein(Object.assign(new Error('beendet'), { code: 'beendet' }));
        offen.clear();
        o.ende?.(m.grund);
        break;
      default: break;
    }
  });

  // Unerwartete Fehler meldet die Oberflaeche nur mit Teil und Art, nie mit Text oder Inhalten.
  window.addEventListener('error', () => senden('fehler', { teil: 'skript', fehlerart: 'fehler' }));
  window.addEventListener('unhandledrejection', () => senden('fehler', { teil: 'skript', fehlerart: 'zusage' }));

  if (o.hoeheMelden !== false && 'ResizeObserver' in window) {
    let zuletzt = 0;
    new ResizeObserver(() => {
      const h = Math.ceil(document.documentElement.scrollHeight);
      if (Math.abs(h - zuletzt) > 2) { zuletzt = h; senden('hoehe', { hoehe: h }); }
    }).observe(document.body);
  }

  senden('hallo');

  const ereignis = (e) => senden('ereignis', { ereignis: e });
  return {
    /** Ob der Host geantwortet hat. */
    get verbunden() { return verbunden; },
    /** Wie ein Knopf der Baukasten-Ansicht (Ereignis knopf). Ein Knopf, der in der Ansicht als gefahr steht, fragt der Host nach. */
    knopf: (id) => ereignis({ art: 'knopf', id }),
    /** Wie eine Eingabe (Ereignis eingabe): wert ist Text, Zahl, Ja/Nein oder null. */
    eingabe: (id, wert) => ereignis({ art: 'eingabe', id, wert }),
    /** Wie ein Formular (Ereignis formular). */
    formular: (id, werte, knopf = id) => ereignis({ art: 'formular', id, werte, knopf }),
    /** Eigene Meldung an das Modul (Ereignis oberflaeche): name nach [a-z][a-z0-9_-]{0,39}. */
    melden: (name, daten) => ereignis(daten === undefined ? { art: 'oberflaeche', name } : { art: 'oberflaeche', name, daten }),
    /** Ein Werkzeug des Hosts, mit den Rechten des Moduls. Gibt das Ergebnis oder wirft {code, message, next}. */
    werkzeug: (name, args = {}) => new Promise((ja, nein) => {
      const n = ++nr;
      offen.set(n, { ja, nein });
      senden('werkzeug', { nr: n, name, args });
    }),
    /** Ein kurzer Satz in der Statuszeile des Hosts. */
    anzeige: (text) => senden('anzeige', { text: String(text) }),
  };
}
