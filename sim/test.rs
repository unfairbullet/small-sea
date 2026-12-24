#[path = "body.rs"] mod body; use body::*; use std::f32::consts::PI;
fn chain(n: u8, len: f32, amp: f32, lag: f32) -> Genome { let mut g = first_cell(); g.g[0].kind = TISSUE; g.g[0].rep = n; g.g[0].len = len; g.g[0].amp = amp; g.g[0].lag = lag; g }
const E: f32 = 4e-2;
fn drift(b: &Body) -> f32 { b.stroke(0).0 }
fn main() {
    let mut ok = 0; let mut bad = 0; let mut t = |n: &str, c: bool, s: String| { if c { ok += 1 } else { bad += 1 } println!("{} {n}: {s}", if c { "ok  " } else { "FAIL" }) };
    // scallop theorem: one hinge, any amplitude, no net travel
    let w = [0.2, 0.6, 1.2].map(|a| drift(&Body::new(&chain(2, 10., a, 0.)))); t("one hinge cannot swim", w.iter().all(|d| *d < 2e-3), format!("{w:?} units per stroke, body 20"));
    // many hinges all moving in step are still reciprocal
    let d = drift(&Body::new(&chain(6, 10., 0.4, 0.))); t("hinges in step cannot swim", d < 5e-3, format!("{d}"));
    // Purcell's three link swimmer can
    let d = drift(&Body::new(&chain(3, 10., 0.8, PI / 2.))); t("two hinges out of step can", d > 0.2, format!("{d} per stroke, body 30"));
    let worm = Body::new(&chain(10, 6., 0.45, 0.65)); t("a travelling wave swims well", worm.speed > 3., format!("{} per stroke, body 60", worm.speed));
    // worm goes the other way when the wave does
    let one = |lag: f32| { let b = Body::new(&chain(10, 6., 0.45, lag)); let (mut x, mut y, mut a) = (0f32, 0f32, 0f32); let (mut hx, mut hy) = (0f32, 0f32); let mut tmp = vec![]; let h = 2. * PI / NP as f32; for p in 0..NP { pose(&b.segs, p as f32 * h, 0., &mut tmp); let e = tmp[9]; hx += (e[2] * a.cos() - e[3] * a.sin()) / 1.; hy += e[2] * a.sin() + e[3] * a.cos(); let t = &b.table[p * NT..]; let am = a + t[2] * h / 2.; x += (t[0] * am.cos() - t[1] * am.sin()) * h; y += (t[0] * am.sin() + t[1] * am.cos()) * h; a += t[2] * h; } let l = hx.hypot(hy); ((x * hx + y * hy) / l, (y * hx - x * hy) / l) }; let (p, q) = (one(0.65), one(-0.65)); t("reversing the wave reverses the worm", p.0 * q.0 < 0. && (p.0 + q.0).abs() < 0.1 * p.0.abs(), format!("along the body {:.2} and {:.2}, across it {:.2} and {:.2}", p.0, q.0, p.1, q.1));
    // sinking rod: endways twice as fast as sideways
    let r = Body::new(&chain(1, 20., 0., 0.)); let m = &r.table;
    // solve it about the centre instead: force through the midpoint, v = F/(xi L)
    let f = r.weight; let (tx, ty) = (0f32, 10. * f); let v_side = m[7] * f + m[8] * ty + tx; let v_end = m[4] * f; let om = m[8] * f + m[9] * ty; t("a rod sinks at F/L endways and F/2L sideways, without turning", (v_side - f / 40.).abs() < 1e-5 && om.abs() < 1e-6 && (v_end - f / 20.).abs() < 1e-5, format!("{v_side} {} {om:e}", f / 40.));
    // force free: total force on a swimmer is zero, checked by numerical integration over 4000 slices
    let mut r = Rng::new(5); let mut uid = 0; let mut worst = 0f64; let mut segs = 0; let mut sym = 0f32; let mut tab = 0f32; let mut neg = 0; let mut mirror = 0f64; let mut nm = 0;
    for _ in 0..400 { let mut g = first_cell(); for _ in 0..60 { g = g.mutate(&mut r, &mut uid) } for (i, x) in g.g.iter().enumerate() { assert!(i == 0 || (x.parent as usize) < i) } let s = g.grow(); assert!(!s.is_empty() && s.len() <= MAXSEG); segs = segs.max(s.len());
        let mut tmp = vec![]; let ph = r.f() * 6.28; let v = solve(&s, ph, 0.3, &mut tmp); let a = tmp.clone(); let e = E; pose(&s, ph + e, 0.3, &mut tmp); let b = tmp.clone(); pose(&s, ph - e, 0.3, &mut tmp); let c = tmp.clone(); pose(&s, ph + 2. * e, 0.3, &mut tmp); let b2 = tmp.clone(); pose(&s, ph - 2. * e, 0.3, &mut tmp); let c2 = tmp.clone();
        let (mut fx, mut fy, mut tq, mut big) = (0f64, 0f64, 0f64, 0f64); for k in 0..s.len() { let (co, si) = (a[k][4].cos() as f64, a[k][4].sin() as f64); for q in 0..200 { let z = (q as f32 + 0.5) / 200.; let at = |p: &[f32; 6]| ((p[0] + (p[2] - p[0]) * z) as f64, (p[1] + (p[3] - p[1]) * z) as f64); let (x, y) = at(&a[k]); let (x1, y1) = at(&b[k]); let (x0, y0) = at(&c[k]); let (x3, y3) = at(&b2[k]); let (x4, y4) = at(&c2[k]); let ux = (8. * (x1 - x0) - (x3 - x4)) / (12. * e as f64) + v[0] as f64 - v[2] as f64 * y; let uy = (8. * (y1 - y0) - (y3 - y4)) / (12. * e as f64) + v[1] as f64 + v[2] as f64 * x; let al = ux * co + uy * si; let ac = -ux * si + uy * co; let dl = s[k].len as f64 / 200.; let (gx, gy) = (dl * (al * co - 2. * ac * si), dl * (al * si + 2. * ac * co)); fx += gx; fy += gy; tq += x * gy - y * gx; big += gx.hypot(gy); } }
        if big > 1. { worst = worst.max((fx.hypot(fy)) / big).max(tq.abs() / big / 50.) }
        if v[3] < -1e-6 { neg += 1 }
        let bd = Body::new(&g); if bd.steers || bd.moves { let ph = (r.n(NP)) as f32 / NP as f32 * 2. * PI; let bi = if bd.steers { r.n(NB) as f32 / 4. * 2. - 1. } else { 0. }; let u = bd.at(ph, bi); let w = solve(&s, ph, bi, &mut tmp); for i in 0..4 { tab = tab.max((u[i] - w[i]).abs() / (1. + w[i].abs())) } }
        // mirrored genome swims the mirrored path
        let mut h = g.clone(); for x in h.g.iter_mut() { x.ang = -x.ang; x.curl = -x.curl; x.amp = -x.amp; x.steer = -x.steer } let s2 = h.grow(); let v2 = solve(&s2, ph, 0.3, &mut tmp); if g.g.iter().all(|x| !x.mirror) { nm += 1; mirror = mirror.max(((v[1] + v2[1]).abs() + (v[0] - v2[0]).abs()) as f64 / (1. + v[0].abs() + v[1].abs()) as f64) } sym = sym.max((g.distance(&g)).abs()); }
    t("no net force or twist on 400 random bodies", worst < 5e-3, /* the slices and time step limit this measurement, more so for big bodies */ format!("worst leftover {worst:.1e} of the total drag, up to {segs} segments"));
    t("swimming always costs power", neg == 0, format!("{neg} negative")); t("lookup tables match the direct solution", tab < 1e-3, format!("worst {tab:.1e}")); t("a mirror image swims the mirrored way", mirror < 1e-3, format!("{mirror:.1e} over {nm} bodies")); t("distance to itself is zero", sym == 0., format!("{sym}"));
    let st = std::time::Instant::now(); let mut n = 0; let mut g = first_cell(); let mut c = 0; for i in 0..4000 { if i % 80 == 0 { g = first_cell() } g = g.mutate(&mut r, &mut uid); let b = Body::new(&g); n += b.segs.len(); c += b.table.len(); } println!("bodies: {:.1} us each, mean {:.1} segments, table {} floats", st.elapsed().as_secs_f64() / 4000. * 1e6, n as f64 / 4000., c / 4000);
    println!("{ok} ok, {bad} failed");
}
