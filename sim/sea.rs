// The sea: a slice of water, wide and wrapping, with light from above and one closed stock of matter.
use crate::body::*; use std::f32::consts::PI; use std::rc::Rc;
pub const CELL: f32 = 20.; pub const NX: usize = 160; pub const NY: usize = 50; pub const W: f32 = CELL * NX as f32; pub const H: f32 = CELL * NY as f32; pub const NC: usize = NX * NY;
pub const BT: u64 = 8; pub const YEAR: u64 = 12000; pub const CHANS: usize = 6; // light, detritus, leaves, flesh, dissolved, up
#[derive(Clone)] pub struct Rules { pub light: f32, pub season: f32, pub kw: f32, pub kc: f32, pub alpha: f64, pub kn: f64, pub mouth: f64, pub kd: f64, pub bite: f64, pub eff: f64, pub power: f32, pub grav: f32, pub flow: f32, pub sink: f32, pub decay: f64, pub mix: f32, pub deep: f32, pub age: f32, pub matter: f64, pub reach: f32, pub base: f32, pub pace: f64, pub meal: f64, pub stir: f32, pub green: f32, pub both: f64 }
impl Default for Rules { fn default() -> Self { Rules { light: 1.0, season: 0.2, kw: 0.002, kc: 0.04, alpha: 0.02, kn: 10., mouth: 0.05, kd: 8., bite: 0.06, eff: 0.8, power: 4.0e-5, grav: 0.35, flow: 0.06, sink: 0.12, decay: 1. / 9000., mix: 4., deep: 0.6, age: 14000., matter: 50., reach: 5., base: 0.006, pace: 3., meal: 0.5, stir: 2., green: 0.002, both: 0.7 } } }
pub struct Variant { pub g: Genome, pub b: Rc<Body>, pub parent: u32, pub alive: u32, pub kids: u32, pub keep: bool, pub sp: u32, pub born: u64, pub used: bool, pub gen: u32 }
#[derive(Clone)] pub struct Cr { pub x: f32, pub y: f32, pub a: f32, pub ph: f32, pub bias: f32, pub tempo: f32, pub mem: f32, pub r: f64, pub v: u32, pub born: u64, pub gen: u32, pub ate: [f32; 4], pub held: bool, pub hurt: bool, pub trav: f32, pub id: u64 }
pub struct Species { pub parent: i32, pub typ: u32, pub born: u64, pub died: u64, pub n: u32, pub peak: u32, pub total: u64, pub peak_at: u64, pub hist: Vec<(u32, u32)>, pub ate: [f64; 4], pub depth: f64, pub depth_n: u64, pub killed: u64, pub kills: u64 }
pub struct Sea { pub t: u64, pub rng: Rng, pub uid: u32, pub ids: u64, pub r: Rules, pub n: Vec<f64>, pub d: Vec<f64>, pub light: Vec<f32>, pub leaf: Vec<f32>, pub scent: [Vec<f32>; 2], pub bed: Vec<f32>, pub fine: Vec<f32>, living: Vec<u32>, pack: Vec<[f32; 4]>, pub open: Vec<bool>, pub fx: Vec<f32>, pub fy: Vec<f32>, pub cr: Vec<Cr>, pub va: Vec<Variant>, pub free: Vec<u32>, pub sp: Vec<Species>, sx: Vec<[f32; 6]>, own: Vec<(u32, u8, u8)>, rng_of: Vec<(u32, u32)>, head: Vec<u32>, list: Vec<u32>, tmp: Vec<[f32; 6]>, pub flux: [f64; 4], pub deaths: [u64; 3], pub births: u64, pub kin: f32, pub thresh: f32 }
pub fn bed_at(x: f32) -> f32 { let u = x / W * 2. * PI; let s = 0.5 - 0.5 * (u).cos(); let s = s * s * (3. - 2. * s); (190. + 790. * s + 28. * (3. * u + 1.).sin() + 16. * (7. * u + 0.4).sin() + 8. * (17. * u).sin()).clamp(120., H - 10.) }
impl Sea {
    pub fn new(seed: u64, r: Rules) -> Sea {
        let bed: Vec<f32> = (0..NX).map(|i| bed_at((i as f32 + 0.5) * CELL)).collect(); let mut open = vec![false; NC]; for i in 0..NX { for j in 0..NY { open[j * NX + i] = (j as f32) * CELL < bed[i] - 4. } }
        // circulation from a stream function that vanishes at the surface and along the seabed, so no water crosses either
        let psi = |x: f32, y: f32| { let b = bed_at(x.rem_euclid(W)); let z = (y / b).clamp(0., 1.); let u = x / W * 2. * PI; r.flow * 60. * (PI * z).sin() * ((3. * u).sin() + 0.6 * (5. * u + 1.3).sin()) };
        let mut fx = vec![0.; NC]; let mut fy = vec![0.; NC]; // face fluxes: fx on the right face, fy on the lower face
        let solid = |i: usize, j: usize| j >= NY || !open[j * NX + i % NX]; let node = |i: usize, j: usize| { let s = j == 0 || solid(i + NX - 1, j) || solid(i, j) || solid(i + NX - 1, j - 1) || solid(i, j - 1); if s { 0. } else { psi(i as f32 * CELL, j as f32 * CELL) } };
        for j in 0..NY { for i in 0..NX { fx[j * NX + i] = (node(i + 1, j + 1) - node(i + 1, j)) / CELL; fy[j * NX + i] = -(node(i + 1, j + 1) - node(i, j + 1)) / CELL; } }
        let n: Vec<f64> = open.iter().map(|o| if *o { r.matter } else { 0. }).collect();
        let mut s = Sea { t: 0, rng: Rng::new(seed), uid: 0, ids: 0, n, d: vec![0.; NC], light: vec![0.; NC], leaf: vec![0.; NC], fine: (0..W as usize).map(|i| bed_at(i as f32 + 0.5)).collect(), living: vec![0], pack: vec![], scent: [vec![0.; NC], vec![0.; NC]], bed, open, fx, fy, cr: vec![], va: vec![], free: vec![], sp: vec![], sx: vec![], own: vec![], rng_of: vec![], head: vec![0; NC + 1], list: vec![], tmp: vec![], flux: [0.; 4], deaths: [0; 3], births: 0, kin: 0.03, thresh: 1.6, r };
        let v = s.variant(first_cell(), u32::MAX, 0); s.va[0].keep = true; s.sp.push(Species { parent: -1, typ: 0, born: 0, died: 0, n: 0, peak: 0, total: 0, peak_at: 0, hist: vec![], ate: [0.; 4], depth: 0., depth_n: 0, killed: 0, kills: 0 });
        for _ in 0..300 { let x = s.rng.f() * W; let y = s.rng.f() * 80. + 5.; let a = s.rng.f() * 2. * PI; let m = s.va[0].b.mass as f64 * 1.5; let c = s.cell(x, y); let c = if s.n[c] > m { c } else { continue }; s.n[c] -= m; s.join(Cr { x, y, a, ph: 0., bias: 0., tempo: 1., mem: 0., r: m / 3., v, born: 0, gen: 0, ate: [0.; 4], held: false, hurt: false, trav: 0., id: 0 }) }
        s
    }
    fn join(&mut self, mut c: Cr) { self.ids += 1; c.id = self.ids; let v = &mut self.va[c.v as usize]; v.alive += 1; let s = &mut self.sp[v.sp as usize]; if s.n == 0 && c.v > 0 { self.living.push(v.sp) } s.n += 1; s.total += 1; if s.n > s.peak { s.peak = s.n; s.peak_at = self.t } self.cr.push(c) }
    pub fn cell(&self, x: f32, y: f32) -> usize { let i = ((x / CELL) as i32).rem_euclid(NX as i32) as usize; let mut j = ((y / CELL).max(0.) as usize).min(NY - 1); while j > 0 && !self.open[j * NX + i] { j -= 1 } j * NX + i }
    fn variant(&mut self, g: Genome, parent: u32, sp: u32) -> u32 { let b = Rc::new(Body::new(&g)); let gen = if parent == u32::MAX { 0 } else { self.va[parent as usize].kids += 1; self.va[parent as usize].gen + 1 }; let v = Variant { g, b, parent, alive: 0, kids: 0, keep: false, sp, born: self.t, used: true, gen }; if let Some(i) = self.free.pop() { self.va[i as usize] = v; i } else { self.va.push(v); self.va.len() as u32 - 1 } }
    // forget genomes that left no living descendants, unless they define a species
    fn release(&mut self, mut v: u32) { while v != u32::MAX { let q = &mut self.va[v as usize]; if q.alive > 0 || q.kids > 0 || q.keep { return } q.used = false; q.g.g = Vec::new(); let p = q.parent; self.free.push(v); if p == u32::MAX { return } self.va[p as usize].kids -= 1; v = p } }
    pub fn total(&self) -> f64 { self.n.iter().sum::<f64>() + self.d.iter().sum::<f64>() + self.cr.iter().map(|c| c.r + self.va[c.v as usize].b.mass as f64).sum::<f64>() }
    pub fn sun(&self, x: f32) -> f32 { let y = self.t as f32 / YEAR as f32 * 2. * PI; let _ = x; self.r.light * (1. + self.r.season * y.sin()) }
    // Between meals nothing interacts, so each body takes its whole 8 ticks at once, in as many steps as its stroke needs
    pub fn step(&mut self) {
        let g = self.r.grav; for c in self.cr.iter_mut() { let va = &self.va[c.v as usize]; travel(c, &va.b, va.g.om, g, BT as f32) }
        self.t += BT; self.live();
    }
    fn live(&mut self) {
        let dt = BT as f32; let nc = self.cr.len();
        // drift with the current, jostling, and the edges of the world
        for k in 0..nc { let (x, y) = (self.cr[k].x.rem_euclid(W), self.cr[k].y.max(1.)); let q = self.cell(x, y); let b = self.va[self.cr[k].v as usize].b.clone(); let c = &mut self.cr[k]; if !c.held { let i = q % NX; let l = q - i + (i + NX - 1) % NX; let fx = (x / CELL).fract(); let fy = (y / CELL).fract(); let u = self.fx[l] * (1. - fx) + self.fx[q] * fx; let up = if q >= NX { self.fy[q - NX] } else { 0. }; let v = up * (1. - fy) + self.fy[q] * fy; let eddy = self.r.stir * if y < 100. { 1. } else { 0.35 }; c.x = x + u * dt + self.rng.t() * eddy; c.y = y + v * dt + self.rng.t() * eddy; c.a += self.rng.t() * (b.jiggle * dt).sqrt() * 0.8 } c.a = c.a.rem_euclid(2. * PI); c.x = c.x.rem_euclid(W); c.y = c.y.clamp(1.5, self.fine[(c.x as usize).min(W as usize - 1)] - 1.5) }
        // lay every body out in the water
        self.sx.clear(); self.own.clear(); self.rng_of.clear(); self.leaf.iter_mut().for_each(|v| *v = 0.); let (mut sc0, mut sc1) = (std::mem::take(&mut self.scent[0]), std::mem::take(&mut self.scent[1])); for v in sc0.iter_mut().chain(sc1.iter_mut()) { *v *= 0.8 }
        for k in 0..nc { let c = &self.cr[k]; let b = self.va[c.v as usize].b.clone(); if b.still.is_empty() { pose(&b.segs, c.ph, c.bias, &mut self.tmp) } let body = if b.still.is_empty() { &self.tmp } else { &b.still }; let (si, co) = sc(c.a); let mut top = 0f32; for p in body.iter() { top = top.min(c.y + (p[0] * si + p[1] * co).min(p[2] * si + p[3] * co)) } let lift = top; /* nothing stands out of the water */ let s0 = self.sx.len() as u32; let mut touch = false; let floor = self.fine[(c.x as usize).min(W as usize - 1)];
            for (j, p) in body.iter().enumerate() { let s = &b.segs[j]; let y = c.y - lift; let q = [c.x + p[0] * co - p[1] * si, y + p[0] * si + p[1] * co, c.x + p[2] * co - p[3] * si, y + p[2] * si + p[3] * co, p[4] + c.a, 0.]; let e = { let i = (((q[0] + q[2]) / 2. / CELL).floor() as i32).rem_euclid(NX as i32) as usize; let mut jj = (((q[1] + q[3]) / 2. / CELL).max(0.) as usize).min(NY - 1); while jj > 0 && !self.open[jj * NX + i] { jj -= 1 } jj * NX + i };
                if s.kind == LEAF { self.leaf[e] += s.len; sc0[e] += 0.2 * s.len } else { sc1[e] += 0.2 * s.len } if s.kind == HOLD && (q[1].max(q[3]) > floor - 5. || q[3] > self.fine[(q[2].rem_euclid(W) as usize).min(W as usize - 1)] - 5.) { touch = true } self.sx.push(q); self.own.push((k as u32, s.kind, j as u8)); self.list.push(e as u32) }
            self.rng_of.push((s0, self.sx.len() as u32)); self.cr[k].held = touch; self.cr[k].y -= lift }
        self.scent = [blur(&sc0, &self.open), blur(&sc1, &self.open)];
        // sort segments into cells
        let cells = std::mem::take(&mut self.list); self.head.iter_mut().for_each(|v| *v = 0); for e in &cells { self.head[*e as usize + 1] += 1 } for i in 0..NC { self.head[i + 1] += self.head[i] } let mut at = self.head.clone(); let mut list = vec![0u32; cells.len()]; for (i, e) in cells.iter().enumerate() { list[at[*e as usize] as usize] = i as u32; at[*e as usize] += 1 }
        let mut pack = std::mem::take(&mut self.pack); pack.clear(); for &i in &list { let p = &self.sx[i as usize]; let (dx, dy) = (p[2] - p[0], p[3] - p[1]); pack.push([((p[0] + p[2]) / 2.).rem_euclid(W), (p[1] + p[3]) / 2., (dx * dx + dy * dy).sqrt() / 2., 0.]) }
        // light fades through water and through leaves
        for i in 0..NX { let mut tau = 0.; let s = self.sun(i as f32 * CELL); for j in 0..NY { let e = j * NX + i; if !self.open[e] { self.light[e] = 0.; continue } let k = self.r.kw * CELL + self.r.kc * self.leaf[e] / CELL; self.light[e] = s * (-tau as f32).exp() * (1. - (-k).exp()) / k; tau += k; } }
        // eat
        let rl = self.r.clone(); let dtt = dt as f64 * rl.pace; let flip = (self.t / BT) % 2 == 1; let mut dead = vec![0u8; nc];
        for kk in 0..nc { let k = if flip { nc - 1 - kk } else { kk }; if dead[k] > 0 { continue } let v = self.cr[k].v as usize; let b = self.va[v].b.clone(); let hue = self.va[v].g.hue; let full = b.mass as f64 * self.va[v].g.rep as f64 * 1.6 + 6.; let (s0, s1) = self.rng_of[k]; let plant = 1. - rl.both * (1. - b.mix as f64); let beast = 1. - rl.both * b.mix as f64; // the price of being both
            for i in s0 as usize..s1 as usize { let (_, kind, sj) = self.own[i]; let len = b.segs[sj as usize].len as f64; let e = cells[i] as usize; if self.cr[k].r > full { break }
                if kind == LEAF { let a = (rl.alpha * plant * len * self.light[e] as f64 * self.n[e] / (self.n[e] + rl.kn) * dtt).min(self.n[e] * 0.5); self.n[e] -= a; self.cr[k].r += a; self.cr[k].ate[0] += a as f32; self.flux[0] += a }
                else if kind == MOUTH { let m = len.min(12.); let a = (rl.mouth * beast * m * self.d[e] / (self.d[e] + rl.kd) * dtt).min(self.d[e] * 0.5); self.d[e] -= a; self.cr[k].r += a; self.cr[k].ate[1] += a as f32; self.flux[1] += a;
                    let q = self.sx[i]; let (tx, ty) = (q[2], q[3]); let (ci, cj) = ((tx / CELL).floor() as i32, (ty / CELL).floor() as i32); let reach = rl.reach + 0.25 * m as f32; let mut best = (reach, usize::MAX); let txw = tx.rem_euclid(W);
                    for dj in -1..=1 { let jj = cj + dj; if jj < 0 || jj >= NY as i32 { continue } for di in -1..=1 { let ii = (ci + di).rem_euclid(NX as i32) as usize; let e2 = jj as usize * NX + ii; for zi in self.head[e2] as usize..self.head[e2 + 1] as usize { let pk = &pack[zi]; let mut mx = pk[0] - txw; if mx > W / 2. { mx -= W } else if mx < -W / 2. { mx += W } let my = pk[1] - ty; let far = pk[2] + best.0; if mx * mx + my * my > far * far { continue } let z = list[zi] as usize; let o = self.own[z].0 as usize; if o == k || dead[o] > 0 { continue } let p = self.sx[z]; let mut px = tx - p[0]; px -= W * (px / W).round(); let py = ty - p[1]; let (ux, uy) = (p[2] - p[0], p[3] - p[1]); let l2 = ux * ux + uy * uy; let h = ((px * ux + py * uy) / l2).clamp(0., 1.); let d = ((px - h * ux).powi(2) + (py - h * uy).powi(2)).sqrt(); if d < best.0 { best = (d, z) } } } }
                    if best.1 != usize::MAX { let (o, ok, _) = self.own[best.1]; let o = o as usize; let ov = self.cr[o].v as usize; let dh = (self.va[ov].g.hue - hue).abs(); let dh = dh.min(1. - dh); if ok != SHELL && dh > self.kin { let a = (rl.bite * beast * m * dtt).min(self.cr[o].r); let gain = a * rl.eff; self.cr[o].r -= a; self.cr[k].r += gain; self.d[e] += a - gain; self.cr[o].hurt = true; let w = if ok == LEAF { 2 } else { 3 }; self.cr[k].ate[w] += gain as f32; self.flux[w] += gain; if self.cr[o].r <= 1e-9 { dead[o] = 2; let q = self.va[v].sp as usize; self.sp[q].kills += 1; let m = self.va[ov].b.mass as f64 * rl.meal; self.cr[k].r += m; self.cr[o].r = -m; self.cr[k].ate[w] += m as f32; self.flux[w] += m } } } }
            } }
        self.pack = pack;
        // spend, sense, breed
        for k in 0..nc { if dead[k] > 0 { continue } let v = self.cr[k].v as usize; let b = self.va[v].b.clone(); let e = self.cell(self.cr[k].x, self.cr[k].y); let age = (self.t - self.cr[k].born) as f32 * rl.pace as f32 / rl.age; let om = self.va[v].g.om; let te = if b.moves { self.cr[k].tempo } else { 0. };
            let cost = (((b.upkeep + rl.base + rl.green * b.leaf) * (1. + age * age) + rl.power * b.power * om * om * te * te) as f64 * dtt); let c = &mut self.cr[k]; let a = cost.min(c.r); c.r -= a; self.n[e] += a; if c.r <= 0. { dead[k] = 1; continue }
            if b.steers || b.moves { let (s0, _) = self.rng_of[k]; let (mut sb, mut st) = (0f32, 0f32); let mut any = false; let mut mean = 0.; let mut nn = 0.; for (j, s) in b.segs.iter().enumerate() { if s.sb == 0. && s.st == 0. { continue } any = true; let q = self.sx[s0 as usize + j]; let e = cells[s0 as usize + j] as usize; let v = match s.chan { 0 => self.light[e] * 3., 1 => (self.d[e] as f32 * 0.1).ln_1p(), 2 => (self.scent[0][e] * 0.1).ln_1p(), 3 => (self.scent[1][e] * 0.1).ln_1p(), 4 => (self.n[e] as f32 * 0.1).ln_1p(), _ => -(q[4]).sin() }; mean += v; nn += 1.; sb += s.sb * v; st += s.st * (v - self.cr[k].mem) }
                let c = &mut self.cr[k]; if any { mean /= nn; c.bias += ((sb).tanh() - c.bias) * 0.5; c.tempo += ((1. + st * 2.).clamp(0.1, 2.) - c.tempo) * 0.5; c.mem += (mean - c.mem) * self.va[v].g.mem } }
            let need = b.mass as f64 * self.va[v].g.rep as f64;
            if self.cr[k].r > need && self.cr.len() < 30000 { let mu = self.va[v].g.mu; let nv = if self.rng.f() < mu { let g = self.va[v].g.mutate(&mut self.rng, &mut self.uid); if g == self.va[v].g { v as u32 } else { let sp = self.va[v].sp; let nv = self.variant(g, v as u32, sp); self.classify(nv); nv } } else { v as u32 };
                let m = self.va[nv as usize].b.mass as f64; let left = self.cr[k].r - m; if left <= 0.02 * m { if self.va[nv as usize].alive == 0 && nv != v as u32 { let sp = self.va[nv as usize].sp; if self.sp[sp as usize].typ == nv && self.sp[sp as usize].total == 0 { self.va[nv as usize].keep = false; self.sp.pop(); } self.release(nv) } self.cr[k].r *= 0.98; let back = self.cr[k].r / 0.98 * 0.02; self.n[e] += back; continue }
                let inv = self.va[v].g.inv as f64; self.cr[k].r = left * (1. - inv); let a = self.rng.f() * 2. * PI; let d = 4. + 0.3 * b.length.min(60.); let c = &self.cr[k]; let ch = Cr { x: c.x + a.cos() * d, y: (c.y + a.sin() * d).max(1.5), a: self.rng.f() * 2. * PI, ph: self.rng.f() * 2. * PI, bias: 0., tempo: 1., mem: c.mem, r: left * inv, v: nv, born: self.t, gen: c.gen + 1, ate: [0.; 4], held: false, hurt: false, trav: 0., id: 0 }; self.births += 1; self.join(ch); }
        }
        // the dead become detritus where they lie
        for k in (0..nc).rev() { if dead[k] == 0 { continue } let v = self.cr[k].v; let b = self.va[v as usize].b.clone(); let (s0, _) = self.rng_of[k]; let left = if self.cr[k].r < 0. { 1. + self.cr[k].r / b.mass as f64 } else { 1. }; /* what the hunter left of each part */ for (j, s) in b.segs.iter().enumerate() { self.d[cells[s0 as usize + j] as usize] += (MATTER[s.kind as usize] * s.len) as f64 * left } // body mass is f32: settle the rounding
            let mut m = 0f64; for s in &b.segs { m += (MATTER[s.kind as usize] * s.len) as f64 } let e = cells[s0 as usize] as usize; self.d[e] += self.cr[k].r.max(0.) + (b.mass as f64 - m) * left; let age = self.t - self.cr[k].born; let why = if dead[k] == 2 { 1 } else if age as f32 > rl.age { 2 } else { 0 }; self.deaths[why] += 1; let sp = self.va[v as usize].sp as usize; if dead[k] == 2 { self.sp[sp].killed += 1; }
            for i in 0..4 { self.sp[sp].ate[i] += self.cr[k].ate[i] as f64 } let y = self.cr[k].y as f64; let s = &mut self.sp[sp]; s.depth += y; s.depth_n += 1; s.n -= 1; if s.n == 0 { s.died = self.t } self.cr.swap_remove(k); self.va[v as usize].alive -= 1; self.release(v); }
        self.water();
    }
    fn classify(&mut self, nv: u32) {
        let sp = self.va[nv as usize].sp as usize; let g = self.va[nv as usize].g.clone(); let an = animal(&self.va[nv as usize].b); let near = |s: &Sea, q: usize| { let t = &s.va[s.sp[q].typ as usize]; if animal(&t.b) != an { f32::MAX } else { g.distance(&t.g) } }; if near(self, sp) < self.thresh { return } // plants and animals are never one species
        // near a living sister, daughter or cousin species? then it belongs there
        let mut best = (self.thresh, usize::MAX); let mut i = 0; while i < self.living.len() { let q = self.living[i] as usize; let s = &self.sp[q]; if s.n == 0 { self.living.swap_remove(i); continue } i += 1; if q == sp { continue } if s.parent as usize != sp && s.parent != self.sp[sp].parent && self.sp[sp].parent != q as i32 { continue } let d = near(self, q); if d < best.0 { best = (d, q) } }
        if best.1 != usize::MAX { self.va[nv as usize].sp = best.1 as u32; return }
        self.va[nv as usize].keep = true; self.va[nv as usize].sp = self.sp.len() as u32; self.sp.push(Species { parent: sp as i32, typ: nv, born: self.t, died: 0, n: 0, peak: 0, total: 0, peak_at: self.t, hist: vec![], ate: [0.; 4], depth: 0., depth_n: 0, killed: 0, kills: 0 });
    }
    // dissolved matter and detritus: carried by the current, mixed, sinking, decaying. Written as exchanges, so nothing is lost
    fn water(&mut self) {
        let h = BT as f64 / CELL as f64; let k2 = BT as f64 / (CELL * CELL) as f64; for f in 0..2 { let src = if f == 0 { self.n.clone() } else { self.d.clone() }; let dst = if f == 0 { &mut self.n } else { &mut self.d };
            for j in 0..NY { for i in 0..NX { let a = j * NX + i; if !self.open[a] { continue } let r = j * NX + (i + 1) % NX; let mix = if (j as f32 + 0.5) * CELL < 100. { self.r.mix } else { self.r.deep } as f64;
                if self.open[r] { let u = self.fx[a] as f64; let q = (if u > 0. { u * src[a] } else { u * src[r] }) * h + mix * k2 * (src[a] - src[r]); dst[a] -= q; dst[r] += q }
                if j + 1 < NY { let b = a + NX; if self.open[b] { let u = self.fy[a] as f64 + if f == 1 { self.r.sink as f64 } else { 0. }; let q = (if u > 0. { u * src[a] } else { u * src[b] }) * h + mix * k2 * (src[a] - src[b]); dst[a] -= q; dst[b] += q } } } } }
        let k = self.r.decay * BT as f64 * self.r.pace; for i in 0..NC { let a = self.d[i] * k; self.d[i] -= a; self.n[i] += a }
    }
}
// a body that eats but grows no leaves
pub fn animal(b: &Body) -> bool { b.leaf == 0. && b.segs.iter().any(|s| s.kind == MOUTH) }
fn blur(s: &[f32], open: &[bool]) -> Vec<f32> { let mut o = s.to_vec(); for j in 0..NY { for i in 0..NX { let a = j * NX + i; if !open[a] { o[a] = 0.; continue } let mut m = 0.; for b in [j * NX + (i + 1) % NX, j * NX + (i + NX - 1) % NX, if j > 0 { a - NX } else { a }, if j + 1 < NY { a + NX } else { a }] { m += if open[b] { s[b] } else { s[a] } } o[a] = 0.6 * s[a] + 0.1 * m } } o }

// An eighth of a radian of stroke at a time, and never more of a turn than that. A limit on turning here once gave fast whirlers a free ride, and
// evolution found it; steps four times longer than these still gave some swimmers 4% too much. tools/audit.mjs looks for such mistakes
pub fn travel(c: &mut Cr, b: &Body, om: f32, g: f32, ticks: f32) {
    let w = if b.moves { om * c.tempo } else { 0. };
    if c.held { let t = b.at(c.ph, c.bias); let tq = t[10] * c.a.cos() - t[11] * c.a.sin(); c.a += (g * tq * t[9]).clamp(-0.05, 0.05) * ticks; c.ph = (c.ph + w * ticks) % (2. * PI); return }
    let n = (w * ticks * 8. * b.whirl.max(1.)).ceil().max(1.); let h = ticks / n;
    for _ in 0..n as u32 {
        let t = b.at((c.ph + w * h / 2.) % (2. * PI), c.bias); let (co, si) = (c.a.cos(), c.a.sin());
        // weight pulls down (+y); in the body's own frame that is (sin a, cos a)
        let (gx, gy) = (g * b.weight * si, g * b.weight * co); let tq = g * (t[10] * co - t[11] * si);
        let (vx, vy, om) = (w * t[0] + t[4] * gx + t[5] * gy + t[6] * tq, w * t[1] + t[5] * gx + t[7] * gy + t[8] * tq, w * t[2] + t[6] * gx + t[8] * gy + t[9] * tq); let turn = om * h;
        let am = c.a + turn / 2.; let (co, si) = (am.cos(), am.sin()); c.x += (vx * co - vy * si) * h; c.y += (vx * si + vy * co) * h; c.a += turn; c.ph = (c.ph + w * h) % (2. * PI);
    }
}
