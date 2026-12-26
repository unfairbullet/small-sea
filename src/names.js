// What a body looks like in words, and a Latin-ish name made from it. Every name is worked out from measurements
import { Body, distance, pose, MAXSEG, TISSUE, LEAF, MOUTH, FLOAT, SHELL, HOLD, FAR, SPAN, TAU } from './body.js';
export const KIND = ['stalk', 'leaf', 'mouth', 'float', 'shell', 'holdfast'];
const T = new Float64Array(MAXSEG * 6), span = b => { pose(b.segs, 0, 0, T); let d = 1; const n = b.segs.length * 2, at = i => (i >> 1) * 6 + (i & 1) * 2; for (let i = 0; i < n; i++) for (let j = 0; j < i; j++) d = Math.max(d, Math.hypot(T[at(i)] - T[at(j)], T[at(i) + 1] - T[at(j) + 1])); return d; }; // from tip to tip
export function look(g, b = new Body(g)) {
  const n = [0, 0, 0, 0, 0, 0], len = [0, 0, 0, 0, 0, 0]; let curl = 0, deep = 0; const depth = [];
  b.segs.forEach((s, i) => { n[s.kind]++; len[s.kind] += s.len; depth[i] = s.par < 0 ? 1 : depth[s.par] + 1; deep = Math.max(deep, depth[i]); curl += Math.abs(s.rest); });
  const kids = b.segs.map(() => 0); b.segs.forEach(s => s.par >= 0 && kids[s.par]++);
  return { n, len, segs: b.segs.length, length: b.length, tips: kids.filter(k => !k).length, chain: deep, curl: curl / b.segs.length, pair: g.g.some((q, i) => i && q.mirror), swim: b.swims, /* how far it can get in 24 days */ get stride() { return b.stride / span(b); }, circles: b.moves && b.swims < .5 * b.stride * SPAN * g.om / TAU, steers: b.steers, animal: !n[LEAF] && n[MOUTH] > 0, hue: g.hue, mass: b.mass };
}
const HEAD = [['Hyal', 'Somat', 'Caul', 'Axi', 'Stel'], ['Phyll', 'Chlor', 'Thall', 'Frond', 'Prasin', 'Heli'], ['Stomat', 'Gnath', 'Odont', 'Phag', 'Labr', 'Trogl'], ['Phys', 'Cyst', 'Pneumat', 'Ampull', 'Bull', 'Aer'], ['Ostrac', 'Conch', 'Loric', 'Theca', 'Placo', 'Testul'], ['Rhiz', 'Hapt', 'Ancor', 'Pel', 'Bath', 'Lith']];
const tails = l => l.segs <= 2 ? ['omonas', 'ella', 'ina'] : l.swim >= FAR ? ['onais', 'onereis', 'oplana'] : l.pair && l.tips >= 6 ? ['oclada', 'actis', 'opteris'] : l.pair ? ['optera', 'opteryx', 'opsis'] : l.curl > .7 ? ['ospira', 'ogyra'] : l.chain >= 6 ? ['othrix', 'oseris', 'oseta'] : ['ophora', 'omorpha', 'aria', 'idia'];
const join = (a, b) => (/[aeio]$/.test(a) && /^[aeio]/.test(b) ? a.slice(0, -1) : a) + b;
export class Namer {
  constructor() { this.genera = new Map(); this.taken = new Set(); this.used = new Map(); this.names = new Map(); }
  // species must arrive parents first. A new genus starts where a body has moved far from the founder of its genus
  add(id, g, parent, depth) {
    const l = look(g), up = this.names.get(parent), far = up ? distance(g, up.founder) : 99; let genus = up?.genus, founder = up?.founder, first = false;
    if (!up || far > 8.5 || l.animal !== up.fl.animal && l.segs > 1) { genus = this.genus(l); founder = g; first = true; }
    const r = { genus, founder, fl: first ? l : up.fl, first, l, name: '' }; r.name = genus + ' ' + this.epithet(genus, l, up?.l, depth); this.names.set(id, r); return r;
  }
  genus(l) {
    const main = l.animal ? MOUTH : [SHELL, FLOAT, HOLD, MOUTH, TISSUE].find(k => l.len[k] > .22 * l.length) ?? LEAF, t = tails(l);
    for (const k of [main, l.n[MOUTH] ? MOUTH : LEAF, LEAF, TISSUE, HOLD, FLOAT, SHELL, MOUTH]) for (const b of t) for (const a of HEAD[k]) { const w = join(a, b); if (!this.taken.has(w)) { this.taken.add(w); return w; } }
    for (const p of ['Neo', 'Para', 'Pseudo', 'Eu', 'Proto', 'Meta', 'Mega', 'Micro', 'Tri', 'Hemi', 'Crypto', 'Allo']) for (const k of [main, LEAF, MOUTH]) for (const b of t) for (const a of HEAD[k]) { const w = p + join(a, b).toLowerCase(); if (!this.taken.has(w)) { this.taken.add(w); return w; } } return 'Incerta';
  }
  epithet(genus, l, u, depth) {
    const c = [], d = (k) => u && l.n[k] && !u.n[k], lost = (k) => u && !l.n[k] && u.n[k], add = (score, ...w) => c.push([score, w]);
    if (!u) add(9, 'prima'); else {
      if (d(MOUTH)) add(9, 'vorax', 'edax', 'dentata'); if (d(SHELL)) add(8, 'testata', 'armata', 'loricata'); if (d(FLOAT)) add(8, 'inflata', 'bullosa', 'levis'); if (d(HOLD)) add(8, 'radicans', 'tenax', 'haerens'); if (d(LEAF)) add(9, 'foliosa', 'frondosa', 'virens'); if (d(TISSUE)) add(6, 'caulescens', 'pedunculata');
      if (lost(MOUTH)) add(7, 'inermis', 'innocens'); if (lost(SHELL)) add(7, 'nuda', 'mollis'); if (lost(FLOAT)) add(7, 'gravis', 'demersa'); if (lost(HOLD)) add(7, 'libera', 'vaga'); if (lost(LEAF)) add(9, 'efoliata', 'pallida', 'avida');
      if (l.swim >= FAR && u.swim < FAR) add(9, 'natans', 'agilis', 'errans'); if (l.swim > u.swim * 1.4 && u.swim >= FAR) add(6, 'velox', 'celer', 'fugax'); if (l.swim < FAR * .6 && u.swim > FAR * 1.2) add(7, 'quieta', 'sedentaria', 'lenta');
      if (l.steers && !u.steers) add(7, 'sagax', 'curiosa', 'attenta'); if (l.pair && !u.pair) add(6, 'gemina', 'bifida', 'bipennis'); if (l.segs > u.segs * 1.35) add(5, 'maior', 'multiplex', 'procera', 'amplior', 'gigantea'); if (l.segs < u.segs / 1.35) add(5, 'minor', 'reducta', 'simplex', 'nana', 'brevis'); if (l.curl > u.curl * 1.5 && l.curl > .3) add(4, 'spiralis', 'contorta', 'flexuosa');
      if (l.length > u.length * 1.2) add(3, 'longior', 'elongata', 'protensa'); if (l.length < u.length / 1.2) add(3, 'brevior', 'compacta', 'parvula'); const h = Math.abs(l.hue - u.hue); if (Math.min(h, 1 - h) > .06) add(3.5, ...[['rubra', 'coccinea'], ['aurea', 'flava'], ['viridis', 'smaragdina'], ['caerulea', 'cyanea'], ['violacea', 'purpurea'], ['rosea', 'incarnata']][Math.floor((l.hue + 1 / 12) % 1 * 6)]);
    }
    if (depth > 600) add(2.5, 'profunda', 'abyssalis', 'umbrosa'); if (depth && depth < 90) add(2.5, 'superna', 'aprica', 'summa'); add(1, 'communis', 'vulgaris', 'elegans', 'gracilis', 'affinis', 'mirabilis', 'dubia', 'insolita', 'peregrina', 'tenera', 'robusta', 'obscura', 'modesta', 'placida', 'discreta', 'amoena', 'incerta', 'solitaria', 'socialis', 'hiemalis', 'aestiva', 'antiqua', 'nova', 'vicina', 'remota', 'varia', 'mutabilis', 'fallax', 'lepida', 'pulchra', 'exigua', 'marina', 'fluitans', 'serena', 'inquieta', 'decora', 'composita', 'distans', 'proxima', 'altera', 'alpina', 'arcana', 'arguta', 'australis', 'borealis', 'bella', 'blanda', 'candida', 'cauta', 'clara', 'crispa', 'debilis', 'densa', 'diffusa', 'digna', 'dulcis', 'egregia', 'erecta', 'eximia', 'facilis', 'festiva', 'fidelis', 'formosa', 'fragilis', 'frigida', 'glabra', 'grata', 'hirta', 'honesta', 'humilis', 'ignota', 'imbellis', 'inconstans', 'indivisa', 'ingens', 'integra', 'iucunda', 'laeta', 'laevis', 'lata', 'laxa', 'limosa', 'lucida', 'maculata', 'media', 'mira', 'mitis', 'montana', 'nitida', 'nobilis', 'notabilis', 'nutans', 'occulta', 'orientalis', 'ornata', 'patens', 'pelagica', 'perplexa', 'plana', 'plebeia', 'praecox', 'prolifera', 'pudica', 'pusilla', 'rara', 'recta', 'rigida', 'rustica', 'secunda', 'serotina', 'severa', 'sincera', 'sobria', 'spectabilis', 'splendens', 'squalida', 'stricta', 'superba', 'tacita', 'tarda', 'tenuis', 'trivialis', 'tumida', 'ultima', 'undulata', 'urbana', 'valida', 'variabilis', 'venusta', 'vera', 'verna', 'vitrea', 'volubilis');
    c.sort((a, b) => b[0] - a[0]); for (const [, w] of c) for (const e of w) if (this.free(genus, e)) return e; for (const p of ['sub', 'per', 'prae', 'semi', 'quasi']) for (const [, w] of c) for (const e of w) if (this.free(genus, p + e)) return p + e; // a crowded genus uses up every plain word: then two-part names, and after those names of places that do not exist
    const n = this.used.get(genus).size, FORE = ['albi', 'nigri', 'rubri', 'flavi', 'longi', 'brevi', 'lati', 'tenui', 'multi', 'pauci', 'acuti', 'curvi', 'recti', 'grandi', 'parvi', 'clari', 'levi', 'densi', 'laxi', 'mobili'], AFT = ['folia', 'caulis', 'cornis', 'spina', 'collis', 'formis', 'ramea', 'costa', 'flora', 'stellata', 'lineata', 'marginata', 'punctata', 'cristata', 'comata'], SY = ['ba', 'be', 'ca', 'do', 'fe', 'la', 'lo', 'ma', 'me', 'mi', 'na', 'ne', 'no', 'pa', 'ra', 're', 'ro', 'sa', 'so', 'ta', 'to', 'va', 've', 'vi'], END = ['l', 'm', 'n', 'r', 't', 'v', 'd'];
    for (let i = 0; i < 300; i++) { const k = (n + i) * 77 % 300, e = FORE[k % 20] + AFT[k / 20 | 0]; if (this.free(genus, e)) return e; }
    for (let i = 0; i < 4032; i++) { const k = (n + i) * 1511 % 4032, e = SY[k % 24] + SY[(k / 24 | 0) % 24] + END[k / 576 | 0] + 'ensis'; if (this.free(genus, e)) return e; } for (let i = 2; ; i++) if (this.free(genus, 'altera-' + i)) return 'altera-' + i;
  }
  free(g, e) { const s = this.used.get(g) ?? this.used.set(g, new Set()).get(g); if (s.has(e)) return false; s.add(e); return true; }
}
const NUM = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve', 'thirteen', 'fourteen', 'fifteen', 'sixteen', 'seventeen', 'eighteen', 'nineteen', 'twenty']; export const num = n => NUM[n] ?? String(n);
const many = (n, w) => num(n) + ' ' + (n === 1 ? w : w === 'leaf' ? 'leaves' : w === 'length of shell' ? 'lengths of shell' : w + 's');
// "eight leaves, two mouths and a float"
export function parts(l) { const a = [LEAF, MOUTH, FLOAT, SHELL, HOLD, TISSUE].filter(k => l.n[k]).map(k => many(l.n[k], k === SHELL ? 'length of shell' : k === TISSUE ? 'stalk piece' : KIND[k])); return a.length > 1 ? a.slice(0, -1).join(', ') + ' and ' + a.at(-1) : a[0]; }
