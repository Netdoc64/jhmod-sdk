// Vorlage: zeigt die Daten aus der Ansicht (Element oberflaeche, Feld daten) und schickt einen Knopf an das Modul.
import { verbinden } from './jhmod-ui.js';

const stand = document.getElementById('stand');
const zeigen = (daten) => { document.getElementById('daten').textContent = JSON.stringify(daten, null, 2); };

const ui = verbinden({
  bereit: (daten, info) => { stand.textContent = `Verbunden mit ${info.modul}.`; zeigen(daten); },
  daten: zeigen,
  ende: () => { stand.textContent = 'Die Oberflaeche ist beendet.'; },
});

// Kommt beim Modul als Ereignis knopf mit id "hallo" an, wie ein Knopf der Ansicht.
document.getElementById('hallo').addEventListener('click', () => ui.knopf('hallo'));
