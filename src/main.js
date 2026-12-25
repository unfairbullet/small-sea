import { S, start, open, load, book, animateCard, looks } from './stage.js'; import { river, family, plates, ten, teeth } from './museum.js'; import { num } from './names.js';
const $ = q => document.querySelector(q), text = (q, t) => { $(q).textContent = t; };
const NOTES = [
  ['Swimming is real physics', 'At this scale water feels like honey and nothing coasts. Each body is a chain of thin rods, and dragging a rod sideways costs twice as much as dragging it lengthwise. The forces must cancel at every instant, and that alone decides where the body goes. A single hinge that flaps gets nowhere, as Purcell showed in 1977, and it gets nowhere here too.'],
  ['Light and food are real in outline', 'Light fades with depth by the Beer-Lambert law and leaves shade what is below them. Uptake levels off when food is plentiful. Matter is never made or lost: what a creature eats came from the water, and goes back when it dies.'],
  ['The numbers are mine', 'What a leaf earns, what a bite takes and what a day costs are invented. I tuned them over dozens of trial runs, keeping settings where the sea stayed alive and busy, and then fixed them before making the ten histories shown here. A body that mixes roles pays for it: one that is half leaf and half mouth does each job less well. Without that rule, most bodies were plant and hunter at once.'],
  ['The genes are simplified', 'A genome is a short list of growing instructions, up to 14, that build a body of up to 48 pieces. Real development is nothing like so tidy. Adults do not grow, and there is no sex: every creature has one parent.'],
  ['Species are a line I drew', 'A creature counts as a new species when its genes are far enough from the first member of its parent species. Animals and plants are always counted apart. Move the line and the counts change; who descends from whom does not. Names are built by rule from what changed, so a real genus may share one by accident.'],
  ['What the page shows', 'The long histories were computed beforehand. When you choose a year, the page loads the creatures alive at that moment and runs the same rules in your browser, so from then on the sea is yours, and nobody has seen what happens next. Each history of 160 years took six to twelve minutes to compute. Here, at 1× speed, a single year takes nearly seven minutes, and at 16× about 25 seconds.'],
];
(async () => {
  try { start(); } catch (e) { S.blind = true; $('#stage').classList.add('blind'); text('#wait', 'This page needs WebGL2 to draw the living sea, and this browser does not offer it. The museum below still works.'); }
  $('#cols').innerHTML = NOTES.map(() => '<div><h3></h3><p></p></div>').join(''); [...$('#cols').children].forEach((d, i) => { d.children[0].textContent = NOTES[i][0]; d.children[1].textContent = NOTES[i][1]; });
  let d; try { d = await load('seas.json'); } catch { text('#wait', 'The sea did not arrive. Check your connection and reload the page.'); return; } S.seas = d.seas; const main = d.seas.find(s => s.main), last = main.shots.at(-1); open(main.seed, last).catch(() => {});
  text('#lead', d.lead); d.found.forEach((t, i) => text(`#found p:nth-child(${i + 1})`, t)); text('#teethsub', d.teeth.text); plates(d.plates); ten(d.seas); teeth(d.teeth); text('#teethend', d.teeth.end);
  const m = await book(main.seed); river(m, main.years); family(m, main.years);
  const spin = () => { if (S.pick) animateCard(); requestAnimationFrame(spin); }; spin();
})();
