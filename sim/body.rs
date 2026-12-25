// Genomes, how they grow into bodies, and how a body moves through water with no inertia.
use std::f32::consts::PI;
pub struct Rng(pub u64, pub u64);
impl Rng {
    pub fn new(s: u64) -> Self { let mut r = Rng(s.wrapping_mul(0x9E3779B97F4A7C15) | 1, s ^ 0xD1B54A32D192ED03); for _ in 0..20 { r.u(); } r }
    pub fn u(&mut self) -> u64 { let (mut a, b) = (self.0, self.1); let out = a.wrapping_add(b); self.0 = b; a ^= a << 23; self.1 = a ^ b ^ (a >> 18) ^ (b >> 5); out }
    pub fn f(&mut self) -> f32 { (self.u() >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn n(&mut self, k: usize) -> usize { ((self.u() >> 32) * k as u64 >> 32) as usize }
    pub fn t(&mut self) -> f32 { let u = self.u(); ((u >> 44) as f32 + ((u >> 24) & 0xFFFFF) as f32 - 1048576.) * (2.449_489_7 / 1048576.) } // a cheap bell curve: two dice, unit variance
    pub fn g(&mut self) -> f32 { let a = self.f().max(1e-7); let b = self.f(); (-2. * a.ln()).sqrt() * (2. * PI * b).cos() }
}
pub const TISSUE: u8 = 0; pub const LEAF: u8 = 1; pub const MOUTH: u8 = 2; pub const FLOAT: u8 = 3; pub const SHELL: u8 = 4; pub const HOLD: u8 = 5; pub const KINDS: usize = 6;
//                                 tissue  leaf   mouth  float  shell  hold
pub const MATTER: [f32; KINDS] = [0.5, 1.0, 1.2, 0.5, 1.2, 0.6]; // matter per unit length
pub const UPKEEP: [f32; KINDS] = [0.0005, 0.0012, 0.0018, 0.0006, 0.0003, 0.0005]; // matter respired per unit length per tick
pub const WEIGHT: [f32; KINDS] = [0.03, 0.08, 0.12, -0.6, 0.5, 0.15]; // weight in water per unit length
pub const MAXSEG: usize = 48; pub const MAXGENE: usize = 14;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gene { pub uid: u32, pub parent: u8, pub kind: u8, pub rep: u8, pub mirror: bool, pub all: bool, pub chan: u8, pub len: f32, pub ang: f32, pub curl: f32, pub amp: f32, pub ph: f32, pub lag: f32, pub steer: f32, pub sb: f32, pub st: f32 }
#[derive(Clone, PartialEq, Debug)]
pub struct Genome { pub g: Vec<Gene>, pub om: f32, pub hue: f32, pub rep: f32, pub inv: f32, pub mem: f32, pub mu: f32 }
#[derive(Clone, Copy, Debug)]
pub struct Seg { pub par: i16, pub gene: u8, pub kind: u8, pub chan: u8, pub len: f32, pub rest: f32, pub amp: f32, pub ph: f32, pub steer: f32, pub sb: f32, pub st: f32 }
pub const NP: usize = 48; pub const NB: usize = 5; pub const NT: usize = 12;
pub struct Body { pub segs: Vec<Seg>, pub mass: f32, pub upkeep: f32, pub length: f32, pub weight: f32, pub moves: bool, pub steers: bool, pub table: Vec<f32>, pub jiggle: f32, pub leaf: f32, pub mix: f32, pub still: Vec<[f32; 6]>, pub speed: f32, pub power: f32, pub whirl: f32 }
pub fn first_cell() -> Genome { Genome { g: vec![Gene { uid: 0, parent: 0, kind: LEAF, rep: 1, mirror: false, all: false, chan: 0, len: 8., ang: 0., curl: 0., amp: 0., ph: 0., lag: 0., steer: 0., sb: 0., st: 0. }], om: 0.15, hue: 0.33, rep: 1.3, inv: 0.5, mem: 0.1, mu: 0.3 } }
fn wrap(a: f32) -> f32 { let mut a = a % (2. * PI); if a > PI { a -= 2. * PI } if a < -PI { a += 2. * PI } a }
impl Genome {
    pub fn mutate(&self, r: &mut Rng, uid: &mut u32) -> Genome {
        let mut m = self.clone(); let mut k = 1; while k < 6 && r.f() < 0.35 { k += 1; }
        for _ in 0..k {
            let n = m.g.len(); let i = r.n(n); let s = if r.f() < 0.75 { 0.12 } else { 0.5 }; let x = r.f();
            if x < 0.55 { let z = r.g() * s; let g = &mut m.g[i]; match r.n(11) { 0 | 1 => g.len = (g.len * z.exp()).clamp(1.5, 24.), 2 | 3 => g.ang = wrap(g.ang + z * 2.), 4 => g.curl = (g.curl + z).clamp(-1.5, 1.5), 5 => g.amp = (g.amp + z).clamp(0., 1.3), 6 => g.ph = wrap(g.ph + z * 3.), 7 => g.lag = (g.lag + z * 2.).clamp(-2.5, 2.5), 8 => g.steer = (g.steer + z).clamp(-0.8, 0.8), 9 => { if r.f() < 0.25 { g.chan = r.n(6) as u8 } g.sb = (g.sb + z * 3.).clamp(-3., 3.) } _ => { if r.f() < 0.25 { g.chan = r.n(6) as u8 } g.st = (g.st + z * 3.).clamp(-3., 3.) } } }
            else if x < 0.66 { let z = r.g() * s; match r.n(6) { 0 => m.om = (m.om * z.exp()).clamp(0.02, 0.5), 1 => m.hue = (m.hue + z * 0.5).rem_euclid(1.), 2 => m.rep = (m.rep * z.exp()).clamp(1.05, 6.), 3 => m.inv = (m.inv + z * 0.5).clamp(0.1, 0.9), 4 => m.mem = (m.mem * (2. * z).exp()).clamp(0.005, 1.), _ => m.mu = (m.mu * z.exp()).clamp(0.02, 0.6) } }
            else if x < 0.74 { m.g[i].kind = r.n(KINDS) as u8 }
            else if x < 0.77 { let g = &mut m.g[i]; if r.f() < 0.6 { g.mirror = !g.mirror && i > 0 } else { g.all = !g.all } }
            else if x < 0.81 { let g = &mut m.g[i]; g.rep = (g.rep as i32 + if r.f() < 0.5 { 1 } else { -1 }).clamp(1, 12) as u8 }
            else if x < 0.88 && n < MAXGENE { *uid += 1; m.g.push(Gene { uid: *uid, parent: i as u8, kind: r.n(KINDS) as u8, rep: 1 + r.n(3) as u8, mirror: r.f() < 0.4, all: r.f() < 0.3, chan: r.n(6) as u8, len: 4. + 8. * r.f(), ang: r.g() * 0.9, curl: 0., amp: if r.f() < 0.4 { r.f() * 0.6 } else { 0. }, ph: r.f() * 2. * PI - PI, lag: r.g() * 0.6, steer: 0., sb: 0., st: 0. }) }
            else if x < 0.93 && n < MAXGENE { *uid += 1; let mut g = m.g[i]; g.uid = *uid; if i == 0 || r.f() < 0.5 { g.parent = i as u8 } m.g.push(g) }
            else if n > 1 { let i = 1 + r.n(n - 1); let p = m.g[i].parent; m.g.remove(i); for g in m.g.iter_mut() { if g.parent as usize == i { g.parent = p } else if g.parent as usize > i { g.parent -= 1 } } }
        }
        // a gene's parent always comes earlier in the list; removal keeps that true
        m
    }
    pub fn distance(&self, o: &Genome) -> f32 {
        let mut d = 0.; let mut same = 0;
        for a in &self.g { if let Some(b) = o.g.iter().find(|b| b.uid == a.uid) { same += 1; let mut e = 0.; if a.kind != b.kind { e += 0.6 } if a.mirror != b.mirror { e += 0.4 } if a.all != b.all { e += 0.2 } e += (a.len / b.len).ln().abs() * 0.5 + wrap(a.ang - b.ang).abs() * 0.4 + (a.rep as f32 - b.rep as f32).abs() * 0.12 + (a.curl - b.curl).abs() * 0.4 + (a.amp - b.amp).abs() * 0.6; d += e.min(1.2) } }
        d + (self.g.len() + o.g.len() - 2 * same) as f32 + (self.om / o.om).ln().abs() * 0.2
    }
    pub fn grow(&self) -> Vec<Seg> {
        let mut out: Vec<Seg> = Vec::new(); let mut ends: Vec<Vec<(i16, f32, bool)>> = vec![Vec::new(); self.g.len()]; // per gene: (segment, handedness, last of its chain)
        for (i, g) in self.g.iter().enumerate() {
            let at: Vec<(i16, f32)> = if i == 0 { vec![(-1, 1.)] } else { ends[g.parent as usize].iter().filter(|e| g.all || e.2).map(|e| (e.0, e.1)).collect() };
            for (p, h) in at { for side in 0..(if g.mirror { 2 } else { 1 }) { let h = if side == 1 { -h } else { h }; let mut par = p;
                for k in 0..g.rep { if out.len() >= MAXSEG { return out } let root = par < 0;
                    out.push(Seg { par, gene: i as u8, kind: g.kind, chan: g.chan, len: g.len, rest: if root { 0. } else { h * if k == 0 { g.ang } else { g.curl } }, amp: if root { 0. } else { h * g.amp }, ph: g.ph + k as f32 * g.lag, steer: if root { 0. } else { g.steer }, sb: h * g.sb, st: g.st });
                    par = out.len() as i16 - 1; ends[i].push((par, h, k + 1 == g.rep)); } } }
        }
        out
    }
}
// sine and cosine together, by reducing to a quarter turn: good to about 1e-6
#[inline(always)] pub fn sc(x: f32) -> (f32, f32) { let k = (x * std::f32::consts::FRAC_2_PI).round(); let r = (x - k * 1.570_796_4) + k * 4.371_139e-8; let z = r * r; let s = r + r * z * (-1.666_665_5e-1 + z * (8.332_161e-3 - z * 1.951_529_6e-4)); let c = 1. - 0.5 * z + z * z * (4.166_664_6e-2 + z * (-1.388_731_6e-3 + z * 2.443_315_7e-5)); match k as i32 & 3 { 0 => (s, c), 1 => (c, -s), 2 => (-s, -c), _ => (-c, s) } }
// joint positions at a stroke phase and steering bias, in the body's own frame. out: x0,y0,x1,y1,angle,rate
pub fn pose(s: &[Seg], ph: f32, bias: f32, out: &mut Vec<[f32; 6]>) {
    out.clear();
    for q in s { let (x, y, a, w) = if q.par < 0 { (0., 0., 0., 0.) } else { let p = &out[q.par as usize]; (p[2], p[3], p[4], p[5]) }; let t = ph + q.ph; let (st, ct) = if q.amp != 0. { sc(t) } else { (0., 0.) }; let a = a + q.rest + q.amp * st + bias * q.steer; let w = w + q.amp * ct; let (sa, ca) = sc(a); out.push([x, y, x + q.len * ca, y + q.len * sa, a, w]); }
}
fn inv3(a: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let c = |i: usize, j: usize| { let (p, q, r, s) = ((i + 1) % 3, (i + 2) % 3, (j + 1) % 3, (j + 2) % 3); a[p][r] * a[q][s] - a[p][s] * a[q][r] }; let d = a[0][0] * c(0, 0) + a[0][1] * c(0, 1) + a[0][2] * c(0, 2); let mut o = [[0.; 3]; 3]; for i in 0..3 { for j in 0..3 { o[j][i] = c(i, j) / d } } o
}
// Resistive force theory: slender rods in Stokes flow, twice as hard to push sideways as endways.
// A body with no inertia must feel no net force or torque, which fixes its velocity exactly.
// returns [vx, vy, turn, power] per unit phase rate, the mobility [m00 m01 m02 m11 m12 m22], and the centre of weight x length
pub fn solve(s: &[Seg], ph: f32, bias: f32, tmp: &mut Vec<[f32; 6]>) -> [f32; NT] {
    pose(s, ph, bias, tmp); let mut a = [[0f64; 3]; 3]; let mut b = [0f64; 3]; let mut wv = [(0f64, 0f64); MAXSEG]; let (mut wx, mut wy) = (0f64, 0f64); let mut start = [(0f64, 0f64); MAXSEG];
    let parts = |k: usize, tmp: &Vec<[f32; 6]>| { let q = tmp[k]; let l = s[k].len as f64; let (c, n) = ((q[4] as f64).cos(), (q[4] as f64).sin()); ((q[0] as f64 + q[2] as f64) / 2., (q[1] as f64 + q[3] as f64) / 2., l, l * (c * c + 2. * n * n), l * (-c * n), l * (n * n + 2. * c * c), c, n) };
    for k in 0..s.len() {
        let (mx, my, l, dxx, dxy, dyy, c, n) = parts(k, tmp); let w = tmp[k][5] as f64; let v0 = if s[k].par < 0 { (0., 0.) } else { let p = s[k].par as usize; let (pc, pn) = ((tmp[p][4] as f64).cos(), (tmp[p][4] as f64).sin()); let pw = tmp[p][5] as f64; let pl = s[p].len as f64; (start[p].0 - pl * pw * pn, start[p].1 + pl * pw * pc) }; start[k] = v0;
        let u = (v0.0 - l / 2. * w * n, v0.1 + l / 2. * w * c); wv[k] = u; let (jx, jy) = (-my, mx); let i = 2. * l * l * l / 12.;
        a[0][0] += dxx; a[0][1] += dxy; a[1][1] += dyy; let (ex, ey) = (dxx * jx + dxy * jy, dxy * jx + dyy * jy); a[0][2] += ex; a[1][2] += ey; a[2][2] += jx * ex + jy * ey + i;
        let (fx, fy) = (dxx * u.0 + dxy * u.1, dxy * u.0 + dyy * u.1); b[0] += fx; b[1] += fy; b[2] += jx * fx + jy * fy + i * w; let g = WEIGHT[s[k].kind as usize] as f64 * l; wx += g * mx; wy += g * my;
    }
    a[1][0] = a[0][1]; a[2][0] = a[0][2]; a[2][1] = a[1][2]; let m = inv3(a); let mut v = [0f64; 3]; for i in 0..3 { for j in 0..3 { v[i] -= m[i][j] * b[j] } }
    let mut pw = 0.; for k in 0..s.len() { let (mx, my, l, dxx, dxy, dyy, _, _) = parts(k, tmp); let (x, y) = (wv[k].0 + v[0] - v[2] * my, wv[k].1 + v[1] + v[2] * mx); let t = v[2] + tmp[k][5] as f64; pw += dxx * x * x + 2. * dxy * x * y + dyy * y * y + 2. * l * l * l / 12. * t * t; }
    [v[0] as f32, v[1] as f32, v[2] as f32, pw as f32, m[0][0] as f32, m[0][1] as f32, m[0][2] as f32, m[1][1] as f32, m[1][2] as f32, m[2][2] as f32, wx as f32, wy as f32]
}
impl Body {
    pub fn new(g: &Genome) -> Body {
        let segs = g.grow(); let (mut mass, mut upkeep, mut length, mut weight) = (0., 0.0015, 0., 0.); let (mut moves, mut sb, mut steer) = (false, false, false);
        for s in &segs { let k = s.kind as usize; mass += MATTER[k] * s.len; upkeep += UPKEEP[k] * s.len; length += s.len; weight += WEIGHT[k] * s.len; moves |= s.amp != 0.; steer |= s.steer != 0.; if s.sb != 0. || s.st != 0. { sb = true; upkeep += 0.001 } }
        let steers = steer && sb; let (np, nb) = (if moves { NP } else { 1 }, if steers { NB } else { 1 }); let mut table = Vec::with_capacity(np * nb * NT); let mut tmp = Vec::with_capacity(segs.len());
        for b in 0..nb { let bias = if steers { b as f32 / (NB - 1) as f32 * 2. - 1. } else { 0. }; for p in 0..np { table.extend_from_slice(&solve(&segs, p as f32 / NP as f32 * 2. * PI, bias, &mut tmp)) } }
        let leaf: f32 = segs.iter().filter(|s| s.kind == LEAF).map(|s| s.len).sum(); let maw: f32 = segs.iter().filter(|s| s.kind == MOUTH).map(|s| s.len).sum(); let mix = if leaf + maw > 0. { leaf / (leaf + maw) } else { 0. }; let mut still = vec![]; if !moves && !steers { pose(&segs, 0., 0., &mut still) } let jiggle = 0.5 / (length * length * length).max(1.); let mut o = Body { segs, mass, upkeep, length, weight, moves, steers, table, still, leaf, mix, jiggle, speed: 0., power: 0., whirl: 0. }; if moves { o.whirl = o.table.chunks(NT).fold(0., |m, t| t[2].abs().max(m));  let (d, p) = o.stroke(if steers { 2 } else { 0 }); o.speed = d; o.power = p } o
    }
    // distance covered in one stroke cycle, and mean power at unit phase rate
    pub fn stroke(&self, b: usize) -> (f32, f32) { let (mut x, mut y, mut a, mut w) = (0f32, 0f32, 0f32, 0f32); let h = 2. * PI / NP as f32; let mut far = 0f32; for c in 0..4 { for p in 0..NP { let t = &self.table[(b * NP + p) * NT..]; let am = a + t[2] * h / 2.; x += (t[0] * am.cos() - t[1] * am.sin()) * h; y += (t[0] * am.sin() + t[1] * am.cos()) * h; a += t[2] * h; if c == 0 { w += t[3] / NP as f32 } } far = (x * x + y * y).sqrt() / (c + 1) as f32 } (far, w) }
    pub fn at(&self, ph: f32, bias: f32) -> [f32; NT] {
        let mut o = [0f32; NT]; if !self.moves && !self.steers { o.copy_from_slice(&self.table[..NT]); return o }
        let (np, p0, p1, fp) = if self.moves { let q = (ph / (2. * PI) * NP as f32).max(0.); let i = q as usize; (NP, i % NP, (i + 1) % NP, q - i as f32) } else { (1, 0, 0, 0.) };
        let (b0, b1, fb) = if self.steers { let q = (bias + 1.) / 2. * (NB - 1) as f32; let i = (q as usize).min(NB - 2); (i, i + 1, q - i as f32) } else { (0, 0, 0.) };
        for (b, wb) in [(b0, 1. - fb), (b1, fb)] { if wb == 0. { continue } for (p, wp) in [(p0, 1. - fp), (p1, fp)] { let t = &self.table[(b * np + p) * NT..(b * np + p) * NT + NT]; let w = wb * wp; for i in 0..NT { o[i] += w * t[i] } } } o
    }
}
