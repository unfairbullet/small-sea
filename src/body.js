// Genomes, growth and swimming: the same rules as sim/body.rs, checked against it by tools/check.mjs
export const PI = Math.PI, TAU = 2 * PI, TISSUE = 0, LEAF = 1, MOUTH = 2, FLOAT = 3, SHELL = 4, HOLD = 5, KINDS = 6;
export const MATTER = [.5, 1, 1.2, .5, 1.2, .6], UPKEEP = [.0005, .0012, .0018, .0006, .0003, .0005], WEIGHT = [.03, .08, .12, -.6, .5, .15];
export const MAXSEG = 48, MAXGENE = 14, NP = 48, NB = 5, NT = 12;
export function rng(seed) { let a = seed >>> 0; const f = () => { a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; return { f, n: k => f() * k | 0, g: () => Math.sqrt(-2 * Math.log(Math.max(1e-7, f()))) * Math.cos(TAU * f()), t: () => (f() + f() - 1) * 2.4494897 }; }
const cl = (v, a, b) => v < a ? a : v > b ? b : v, mod1 = v => v - Math.floor(v), exp = Math.exp, abs = Math.abs;
export const wrap = a => { a %= TAU; return a > PI ? a - TAU : a < -PI ? a + TAU : a; };
// genes travel as short arrays; here they get names
export const gene = a => ({ uid: a[0], parent: a[1], kind: a[2], rep: a[3], mirror: !!a[4], all: !!a[5], chan: a[6], len: a[7], ang: a[8], curl: a[9], amp: a[10], ph: a[11], lag: a[12], steer: a[13], sb: a[14], st: a[15] });
export const genome = o => ({ ...o, g: o.g.map(gene) });
export function mutate(o, r, uid) {
  const m = { ...o, g: o.g.map(g => ({ ...g })) }; let k = 1; while (k < 6 && r.f() < .35) k++;
  for (; k--;) {
    const n = m.g.length, i = r.n(n), s = r.f() < .75 ? .12 : .5, x = r.f();
    if (x < .55) { const z = r.g() * s, g = m.g[i]; switch (r.n(11)) { case 0: case 1: g.len = cl(g.len * exp(z), 1.5, 24); break; case 2: case 3: g.ang = wrap(g.ang + z * 2); break; case 4: g.curl = cl(g.curl + z, -1.5, 1.5); break; case 5: g.amp = cl(g.amp + z, 0, 1.3); break; case 6: g.ph = wrap(g.ph + z * 3); break; case 7: g.lag = cl(g.lag + z * 2, -2.5, 2.5); break; case 8: g.steer = cl(g.steer + z, -.8, .8); break; case 9: if (r.f() < .25) g.chan = r.n(6); g.sb = cl(g.sb + z * 3, -3, 3); break; default: if (r.f() < .25) g.chan = r.n(6); g.st = cl(g.st + z * 3, -3, 3); } }
    else if (x < .66) { const z = r.g() * s; switch (r.n(6)) { case 0: m.om = cl(m.om * exp(z), .02, .5); break; case 1: m.hue = mod1(m.hue + z * .5); break; case 2: m.rep = cl(m.rep * exp(z), 1.05, 6); break; case 3: m.inv = cl(m.inv + z * .5, .1, .9); break; case 4: m.mem = cl(m.mem * exp(2 * z), .005, 1); break; default: m.mu = cl(m.mu * exp(z), .02, .6); } }
    else if (x < .74) m.g[i].kind = r.n(KINDS);
    else if (x < .77) { const g = m.g[i]; if (r.f() < .6) g.mirror = !g.mirror && i > 0; else g.all = !g.all; }
    else if (x < .81) { const g = m.g[i]; g.rep = cl(g.rep + (r.f() < .5 ? 1 : -1), 1, 12); }
    else if (x < .88 && n < MAXGENE) m.g.push({ uid: ++uid.n, parent: i, kind: r.n(KINDS), rep: 1 + r.n(3), mirror: r.f() < .4, all: r.f() < .3, chan: r.n(6), len: 4 + 8 * r.f(), ang: r.g() * .9, curl: 0, amp: r.f() < .4 ? r.f() * .6 : 0, ph: r.f() * TAU - PI, lag: r.g() * .6, steer: 0, sb: 0, st: 0 });
    else if (x < .93 && n < MAXGENE) { const g = { ...m.g[i], uid: ++uid.n }; if (i === 0 || r.f() < .5) g.parent = i; m.g.push(g); }
    else if (n > 1) { const i = 1 + r.n(n - 1), p = m.g[i].parent; m.g.splice(i, 1); for (const g of m.g) if (g.parent === i) g.parent = p; else if (g.parent > i) g.parent--; }
  }
  return m;
}
export function distance(o, q) {
  let d = 0, same = 0;
  for (const a of o.g) { const b = q.g.find(b => b.uid === a.uid); if (!b) continue; same++; d += Math.min(1.2, (a.kind !== b.kind ? .6 : 0) + (a.mirror !== b.mirror ? .4 : 0) + (a.all !== b.all ? .2 : 0) + abs(Math.log(a.len / b.len)) * .5 + abs(wrap(a.ang - b.ang)) * .4 + abs(a.rep - b.rep) * .12 + abs(a.curl - b.curl) * .4 + abs(a.amp - b.amp) * .6); }
  return d + o.g.length + q.g.length - 2 * same + abs(Math.log(o.om / q.om)) * .2;
}
export function grow(o) {
  const out = [], ends = o.g.map(() => []);
  for (let i = 0; i < o.g.length; i++) { const g = o.g[i], at = i === 0 ? [[-1, 1]] : ends[g.parent].filter(e => g.all || e[2]);
    for (const [p, h0] of at) for (let side = 0; side < (g.mirror ? 2 : 1); side++) { const h = side ? -h0 : h0; let par = p;
      for (let k = 0; k < g.rep; k++) { if (out.length >= MAXSEG) return out; const root = par < 0;
        out.push({ par, gene: i, kind: g.kind, chan: g.chan, len: g.len, rest: root ? 0 : h * (k === 0 ? g.ang : g.curl), amp: root ? 0 : h * g.amp, ph: g.ph + k * g.lag, steer: root ? 0 : g.steer, sb: h * g.sb, st: g.st }); par = out.length - 1; ends[i].push([par, h, k + 1 === g.rep]); } } }
  return out;
}
// x0,y0,x1,y1,angle,rate for every segment, in the body's own frame
export function pose(s, ph, bias, out) {
  for (let i = 0, o = 0; i < s.length; i++, o += 6) { const q = s[i]; let x = 0, y = 0, a = 0, w = 0; if (q.par >= 0) { const p = q.par * 6; x = out[p + 2]; y = out[p + 3]; a = out[p + 4]; w = out[p + 5]; } const t = ph + q.ph; a += q.rest + q.amp * Math.sin(t) + bias * q.steer; w += q.amp * Math.cos(t); out[o] = x; out[o + 1] = y; out[o + 2] = x + q.len * Math.cos(a); out[o + 3] = y + q.len * Math.sin(a); out[o + 4] = a; out[o + 5] = w; }
}
const T = new Float64Array(MAXSEG * 6), U = new Float64Array(MAXSEG * 9);
// Slender rods in water with no inertia: the forces must cancel, and that fixes the velocity
export function solve(s, ph, bias, out, o) {
  pose(s, ph, bias, T); let a = 0, b = 0, c = 0, d = 0, e = 0, f = 0, b0 = 0, b1 = 0, b2 = 0, wx = 0, wy = 0;
  for (let k = 0; k < s.length; k++) { const q = k * 6, u = k * 9, l = s[k].len, w = T[q + 5], co = Math.cos(T[q + 4]), si = Math.sin(T[q + 4]), mx = (T[q] + T[q + 2]) / 2, my = (T[q + 1] + T[q + 3]) / 2; let vx = 0, vy = 0; if (s[k].par >= 0) { const p = s[k].par * 9; vx = U[p + 7]; vy = U[p + 8]; }
    U[u + 7] = vx - l * w * si; U[u + 8] = vy + l * w * co; vx -= l / 2 * w * si; vy += l / 2 * w * co; const xx = l * (co * co + 2 * si * si), xy = -l * co * si, yy = l * (si * si + 2 * co * co), i = l * l * l / 6; U[u] = vx; U[u + 1] = vy; U[u + 2] = xx; U[u + 3] = xy; U[u + 4] = yy; U[u + 5] = mx; U[u + 6] = my;
    const ex = -xx * my + xy * mx, ey = -xy * my + yy * mx; a += xx; b += xy; c += ex; d += yy; e += ey; f += -my * ex + mx * ey + i; const fx = xx * vx + xy * vy, fy = xy * vx + yy * vy; b0 += fx; b1 += fy; b2 += -my * fx + mx * fy + i * w; const g = WEIGHT[s[k].kind] * l; wx += g * mx; wy += g * my; }
  const A = d * f - e * e, B = c * e - b * f, C = b * e - c * d, D = a * f - c * c, E = b * c - a * e, F = a * d - b * b, z = 1 / (a * A + b * B + c * C), v0 = -(A * b0 + B * b1 + C * b2) * z, v1 = -(B * b0 + D * b1 + E * b2) * z, v2 = -(C * b0 + E * b1 + F * b2) * z; let pw = 0;
  for (let k = 0; k < s.length; k++) { const u = k * 9, l = s[k].len, x = U[u] + v0 - v2 * U[u + 6], y = U[u + 1] + v1 + v2 * U[u + 5], t = v2 + T[k * 6 + 5]; pw += U[u + 2] * x * x + 2 * U[u + 3] * x * y + U[u + 4] * y * y + l * l * l / 6 * t * t; }
  out[o] = v0; out[o + 1] = v1; out[o + 2] = v2; out[o + 3] = pw; out[o + 4] = A * z; out[o + 5] = B * z; out[o + 6] = C * z; out[o + 7] = D * z; out[o + 8] = E * z; out[o + 9] = F * z; out[o + 10] = wx; out[o + 11] = wy;
}
export class Body {
  constructor(g) {
    const s = this.segs = grow(g); let mass = 0, upkeep = .0015, length = 0, weight = 0, moves = false, sb = false, steer = false;
    for (const q of s) { mass += MATTER[q.kind] * q.len; upkeep += UPKEEP[q.kind] * q.len; length += q.len; weight += WEIGHT[q.kind] * q.len; moves ||= q.amp !== 0; steer ||= q.steer !== 0; if (q.sb || q.st) { sb = true; upkeep += .001; } }
    let leaf = 0, maw = 0; for (const q of s) if (q.kind === LEAF) leaf += q.len; else if (q.kind === MOUTH) maw += q.len; this.leaf = leaf; this.maw = maw; this.mix = leaf + maw ? leaf / (leaf + maw) : 0;
    Object.assign(this, { mass, upkeep, length, weight, moves, steers: steer && sb, jiggle: .5 / Math.max(1, length ** 3), speed: 0, power: 0, whirl: 0 }); const nb = this.steers ? NB : 1, np = moves ? NP : 1; this.table = new Float32Array(np * nb * NT);
    for (let b = 0; b < nb; b++) for (let p = 0; p < np; p++) solve(s, p / NP * TAU, this.steers ? b / (NB - 1) * 2 - 1 : 0, this.table, (b * np + p) * NT); if (moves) { this.stroke(this.steers ? 2 : 0); for (let i = 2; i < this.table.length; i += NT) this.whirl = Math.max(this.whirl, abs(this.table[i])); }
    // how far it reaches, for framing
    pose(s, 0, 0, T); let r = 0; for (let i = 0; i < s.length; i++) r = Math.max(r, Math.hypot(T[i * 6 + 2], T[i * 6 + 3])); this.reach = Math.max(r, s[0].len);
  }
  stroke(b) { let x = 0, y = 0, a = 0, w = 0; const h = TAU / NP, t = this.table; for (let c = 0; c < 4; c++) { for (let p = 0; p < NP; p++) { const i = (b * NP + p) * NT, m = a + t[i + 2] * h / 2; x += (t[i] * Math.cos(m) - t[i + 1] * Math.sin(m)) * h; y += (t[i] * Math.sin(m) + t[i + 1] * Math.cos(m)) * h; a += t[i + 2] * h; if (!c) w += t[i + 3] / NP; } this.speed = Math.hypot(x, y) / (c + 1); } this.power = w; }
  at(ph, bias, o) {
    const t = this.table; if (!this.moves && !this.steers) { for (let i = 0; i < NT; i++) o[i] = t[i]; return o; }
    let np = 1, p0 = 0, p1 = 0, fp = 0, b0 = 0, b1 = 0, fb = 0; if (this.moves) { const q = Math.max(0, ph / TAU * NP), i = q | 0; np = NP; p0 = i % NP; p1 = (i + 1) % NP; fp = q - i; } if (this.steers) { const q = (bias + 1) / 2 * (NB - 1), i = Math.min(q | 0, NB - 2); b0 = i; b1 = i + 1; fb = q - i; }
    const i0 = (b0 * np + p0) * NT, i1 = (b0 * np + p1) * NT, i2 = (b1 * np + p0) * NT, i3 = (b1 * np + p1) * NT, w0 = (1 - fb) * (1 - fp), w1 = (1 - fb) * fp, w2 = fb * (1 - fp), w3 = fb * fp; for (let i = 0; i < NT; i++) o[i] = w0 * t[i0 + i] + w1 * t[i1 + i] + w2 * t[i2 + i] + w3 * t[i3 + i]; return o;
  }
}
