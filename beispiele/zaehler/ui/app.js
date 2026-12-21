// Oberflaeche des Zaehlers: zeigt die Daten aus der Ansicht und schickt dieselben Knoepfe wie die Baukasten-Liste.
// Den Zustand haelt das Modul; hier wird nur gezeichnet und gemeldet.
import { verbinden } from './jhmod-ui.js';

const liste = document.getElementById('liste');
const stand = document.getElementById('stand');
const leer = document.getElementById('leer');
const vorlage = document.getElementById('zeile');

function zeichnen(daten) {
  const eintraege = Array.isArray(daten?.eintraege) ? daten.eintraege : [];
  const fokus = document.activeElement?.closest('li')?.dataset.nr;
  liste.replaceChildren(...eintraege.map((e) => {
    const li = vorlage.content.firstElementChild.cloneNode(true);
    li.dataset.nr = String(e.nr);
    const name = li.querySelector('.name');
    name.value = e.name;
    name.addEventListener('keydown', (ev) => {
      if (ev.key === 'Enter') ui.melden('umbenennen', { nr: e.nr, name: name.value });
      if (ev.key === 'Escape') name.value = e.name;
    });
    li.querySelector('.zahl').textContent = String(e.stand);
    li.querySelector('.plus').addEventListener('click', () => ui.knopf(`plus:${e.nr}`));
    li.querySelector('.minus').addEventListener('click', () => ui.knopf(`minus:${e.nr}`));
    // weg steht in der Ansicht als gefahr: der Host fragt selbst nach, bevor das Modul es bekommt.
    li.querySelector('.weg').addEventListener('click', () => ui.knopf(`weg:${e.nr}`));
    return li;
  }));
  if (fokus) liste.querySelector(`li[data-nr="${fokus}"] .name`)?.focus();
  leer.hidden = eintraege.length > 0;
  stand.textContent = `${eintraege.length} von ${daten?.gesamt ?? eintraege.length} Eintraegen`;
}

const ui = verbinden({
  bereit: (daten) => zeichnen(daten),
  daten: (daten) => zeichnen(daten),
  ende: () => { stand.textContent = 'Die Oberflaeche ist beendet.'; liste.replaceChildren(); },
});
