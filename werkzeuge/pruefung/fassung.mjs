// Darf das Pruefnetz den Unterschied zweier Staende allein beurteilen?
// Rein, ohne E/A. Jede Antwort ausser null heisst: diese Fassung entscheidet der Inhaber.
import regeln from './fassung.json' with { type: 'json' };

const name = pfad => pfad.slice(pfad.lastIndexOf('/') + 1).toLowerCase();

// Pakete einer Cargo.lock: "name version" -> Quelle (null = liegt im Repo). null: nicht lesbar.
export function lockPakete(text) {
    if (typeof text !== 'string') return null;
    const aus = new Map();
    for (const block of text.split(/^\[\[package\]\]\r?$/m).slice(1)) {
        const feld = f => new RegExp(`^${f} = "([^"\\\\]*)"\\r?$`, 'm').exec(block)?.[1] ?? null;
        const [n, v] = [feld('name'), feld('version')];
        if (!n || !v) return null;
        const key = `${n} ${v}`;
        aus.set(key, [...aus.get(key) ?? [], { name: n, quelle: feld('source'), pruefsumme: feld('checksum') }]);
    }
    return aus.size ? aus : null;
}

// Fremde Pakete, die neu sind, die Quelle oder die Pruefsumme wechseln und nicht auf der Liste stehen.
function neueCrates(alt, neu, r) {
    const gleich = (a, b) => a.quelle === b.quelle && a.pruefsumme === b.pruefsumme;
    return [...neu].flatMap(([key, eintraege]) => eintraege.filter(e => e.quelle !== null &&
        !(alt.get(key) ?? []).some(a => gleich(a, e)) &&
        !(Object.hasOwn(r.crates, e.name) && r.crates[e.name].includes(e.quelle))).map(() => key));
}

/**
 * @param {object} v         der Vergleich: { voraus, zurueck, dateien: [{ datei, vorher, status, patch, zeilen }], vollstaendig }
 * @param {string} diff      der Unterschied als Text, ungekuerzt
 * @param {{alt:string|null, neu:string|null}} lock  Cargo.lock an Basis und Kopf
 * @returns {string|null}    der Grund, warum ein Mensch entscheidet
 */
export function einwand({ v, diff, lock, limits }, r = regeln) {
    if (v.zurueck !== 0) return 'der neue Stand baut nicht auf dem freigegebenen auf';
    if (v.voraus < 1) return 'derselbe Commit wie die freigegebene Fassung';
    const zeilen = v.dateien.reduce((n, d) => n + d.zeilen, 0);
    if (!v.vollstaendig || v.dateien.length > limits.dateienHoechst || zeilen > limits.diffHoechstZeilen ||
        new TextEncoder().encode(diff).length > limits.diffHoechstBytes) return 'zu viel geändert für eine Prüfung ohne Menschen';
    for (const d of v.dateien) {
        for (const pfad of [d.datei, d.vorher].filter(Boolean)) {
            if (r.dateienMensch.includes(name(pfad)) || pfad.toLowerCase().split('/').slice(0, -1).some(o => r.ordnerMensch.includes(o))) {
                return `${pfad} verändert den Bau`;
            }
        }
        // Ohne Text im Vergleich (binaer oder unterdrueckt) liest es kein Pruefer. Umbenannt ohne Aenderung ist lesbar.
        if (typeof d.patch !== 'string' && !(d.status === 'renamed' && d.zeilen === 0)) return `${d.datei} ist nicht als Text zu lesen`;
        if (name(d.datei) === 'cargo.toml' || d.vorher && name(d.vorher) === 'cargo.toml') {
            if (d.status !== 'modified') return `${d.datei} ist neu, weg oder umbenannt`;
            const fremd = d.patch.split('\n').filter(z => /^[+-]/.test(z)).map(z => z.slice(1).replace(/\r$/, ''))
                .find(z => !r.cargoZeilen.some(m => new RegExp(m).test(z)));
            if (fremd !== undefined) return `${d.datei} ändert mehr als die Fassung`;
        }
    }
    const [alt, neu] = [lockPakete(lock.alt), lockPakete(lock.neu)];
    if (!alt || !neu) return 'Cargo.lock fehlt oder ist nicht lesbar';
    const crates = neueCrates(alt, neu, r);
    if (crates.length) return `neue Abhängigkeit ${crates.slice(0, 3).join(', ')}`;
    return null;
}
