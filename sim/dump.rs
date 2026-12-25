// Random mutants with everything the page's version must agree on. Read by tools/check.mjs
#[path = "body.rs"] mod body; use body::*;
fn main() {
    let mut r = Rng::new(77); let mut uid = 0; let mut last = first_cell(); println!("[");
    for i in 0..300 { let mut g = first_cell(); for _ in 0..(1 + i) { g = g.mutate(&mut r, &mut uid) } let b = Body::new(&g);
        let v: Vec<String> = g.g.iter().map(|g| format!("[{},{},{},{},{},{},{},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?}]", g.uid, g.parent, g.kind, g.rep, g.mirror as u8, g.all as u8, g.chan, g.len, g.ang, g.curl, g.amp, g.ph, g.lag, g.steer, g.sb, g.st)).collect();
        let at = b.at(1.234, 0.3); println!("{{\"g\":{{\"g\":[{}],\"om\":{:?},\"hue\":{:?},\"rep\":{:?},\"inv\":{:?},\"mem\":{:?},\"mu\":{:?}}},\"n\":{},\"mass\":{:?},\"upkeep\":{:?},\"length\":{:?},\"weight\":{:?},\"leaf\":{:?},\"mix\":{:?},\"swims\":{:?},\"effort\":{:?},\"nb\":{},\"whirl\":{:?},\"curl\":{:?},\"moves\":{},\"steers\":{},\"dist\":{:?},\"at\":{:?}}}{}", v.join(","), g.om, g.hue, g.rep, g.inv, g.mem, g.mu, b.segs.len(), b.mass, b.upkeep, b.length, b.weight, b.leaf, b.mix, b.swims, b.effort(0.3, 0.7, 0.05), b.nb, b.whirl, b.curl, b.moves, b.steers, g.distance(&last), at, if i < 299 { "," } else { "" }); last = g }
    println!("]");
}
