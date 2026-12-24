//! Ophicleide, the snake game: a thick brass snake with key cups on its back crawls behind the ball and lies in everybody's
//! way, slips out of its skin, turns the stage into an old computer game, and grows out of its head like Medusa's hair.

use super::prelude::*;

mod serpent;

use serpent::{Coat, HEAD, HELD, Head, Lying, Trail};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => coil(fx, s, p, b),
        Slot::Lv2 => shed_skin(fx, s, p, b),
        _ => {}
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "snake" => snake(fx, s, it, b),
        "skin" => skin(fx, s, it, b),
        _ => {}
    }
}

fn body(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability if who == p.who => strains(b),
        _ => Body::SAME,
    }
}

fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "snake" => squeezed(it, b, who).and(bitten(it, b, who)),
        "skin" => clapped(it, b, who),
        _ => Body::SAME,
    }
}

// ---- its body

/// How long before it is told where it lies next its head sets off there.
const HOPS: f64 = 0.45;

/// The line it lies on now, where on it the ball is, and how many squares behind that it reaches.
fn lies(s: &Scene, it: &Stay, b: f64) -> Option<(Trail, f64, f64)> {
    let all: Vec<&Told> = it.all("lies").collect();
    let next = all.iter().position(|t| t.b > b + 1e-6).unwrap_or(all.len());
    let now = next.checked_sub(1).map(|i| all[i]);
    let before = next.checked_sub(2).map(|i| all[i]);
    let foot = s.foot_at(it.by, it.from + b * s.beat);
    let from = |t: &Told| {
        let trail = Trail::over(s, &t.sq);
        let k = trail.nearest(foot);
        (trail, k)
    };
    let head = |t: Option<&Told>| t.and_then(|t| t.sq.first().copied());
    let long = |t: Option<&Told>| t.map_or(0.0, |t| t.n);
    // (its head is on its way already)
    if let Some(&t) = all.get(next).filter(|t| t.b - b < HOPS && head(Some(t)) != head(now)) {
        let (trail, k) = from(t);
        let far = if now.is_some() {
            k.clamp(0.0, 1.0)
        } else {
            1.0 - seg(b, t.b - HOPS, t.b)
        };
        return Some((trail, k, lerp(t.n, long(now), far)));
    }
    let t = now?;
    let (trail, k) = from(t);
    let grown = eo(seg(b, t.b, t.b + 0.35));
    let long = if before.is_none() || head(before) == head(now) {
        lerp(long(before), t.n, grown)
    } else {
        lerp(t.n, long(before), k.clamp(0.0, 1.0).min(1.0 - 0.5 * grown))
    };
    Some((trail, k, long))
}

/// How tight it squeezes now whom it has squeezed last, 0 to 1, and who that is.
fn tight(it: &Stay, b: f64) -> Vec<(usize, f64)> {
    let last = it.last("squeezes", b + 0.2).map(|t| t.b);
    let now = it.all("squeezes").filter(|t| Some(t.b) == last);
    now.map(|t| {
        let u = b - t.b;
        let k =
            ei(seg(u, -0.16, 0.0)) * (1.0 - eo(seg(u, 0.75, 1.15))) * (1.0 + 0.1 * wave(4.0 * u) * hop(u, 0.0, 0.7));
        (t.who[0], k)
    })
    .collect()
}

/// Which way it holds its head when its body lies toward `way`: it shows us its face, and never its nape.
fn faces_us(way: f64) -> f64 {
    dmath::atan2(dmath::sin(way).max(0.32), dmath::cos(way))
}

/// It lies behind the ball, its key cups go open and shut, and round whom it squeezes it pulls tight. Without its fighter it
/// falls to pieces, from the tail to the head.
fn snake(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let shed = it.last("pales", it.goes).is_some_and(|t| t.b > it.goes - 3.5);
    let gone = b - it.goes;
    let Some((trail, from, long)) = lies(s, it, b.min(it.goes)) else {
        return;
    };
    let strike = strikes(it, b);
    if long.max(strike.map_or(0.0, |t| t.1)) < 0.05 || gone > 0.0 && (shed || gone > 1.6) {
        return;
    }
    let tight = tight(it, b);
    let feet: Vec<((f64, f64), f64)> = tight.iter().map(|&(v, k)| (s.foot(v), k)).collect();
    // (it shivers as it goes pale)
    let pales = it.last("pales", b).map_or(-1.0, |t| b - t.b);
    let shivers = 5.0 * hop(pales, -0.1, 1.9);
    let at = |p: (f64, f64), k: f64| {
        let by = shivers * wave(4.0 * b + 0.8 * k);
        pulled((p.0 + by, p.1 + 0.6 * by), &feet)
    };
    // (its lids stand open while it crawls, and clap shut as it squeezes)
    let clap = it.last("squeezes", b).map_or(f64::INFINITY, |t| b - t.b);
    let shut = eo(seg(clap, 0.0, 0.08)) * (1.0 - eo(seg(clap, 1.0, 1.7)));
    let soon = it.next("squeezes", b).map_or(0.0, |t| eo(seg(b, t.b - 0.9, t.b - 0.3)));
    let open = |k: f64| (0.86 + 0.14 * wave((0.5 + 3.0 * soon) * b - 0.4 * k) + 0.1 * soon) * (1.0 - shut);
    let whole = |k: f64| 1.0 - seg(gone, 0.14 * (long - k), 0.14 * (long - k) + 0.6);
    // (one that has just come out of its skin is wet for a while)
    let fresh = it.came.n > 0.0;
    let coat = match fresh {
        true => Coat::WET.turning(Coat::BRASS, seg(b, 2.5, 5.0)),
        false => Coat::BRASS.turning(Coat::PAPER, seg(pales, 0.0, 1.7)),
    };
    let mut look = rests(&trail, from, b, &at);
    look.size = whole(0.0) * if fresh { seg(b, 0.0, 0.5) } else { 1.0 };
    look.tongue = hop(b.rem_euclid(2.0), 1.1, 1.8);
    if let Some((foe, k, jaw)) = strike {
        let (foot, way) = (s.foot(foe), angle(s.foot(it.by), s.foot(foe)));
        let to = up(polar(foot, way, -40.0), s.mid(foe).2 + 26.0);
        look = Head {
            jaw,
            tongue: 0.0,
            anger: 1.0,
            size: look.size * lerp(1.0, 1.15, k),
            ..look.striking(to, way, k)
        };
    }
    let over = strike.map_or(0.0, |t| t.1);
    let lying = Lying {
        trail: &trail,
        from,
        long: long.max(over),
        nape: look.nape(),
        over: over.max(0.0),
        at: &at,
        open: &open,
        whole: &whole,
        coat,
    };
    comes_over(fx, it, b);
    lying.draw(fx);
    look.draw(fx, &coat);
    if clap < 1.0 {
        for (i, (_, p, r)) in lying.cups().enumerate() {
            fx.star(moved(p, (0.0, 0.0, 4.0)), 1.9 * r, WHITE, clap * s.beat, i as u64);
        }
    }
    // one more piece pops on at its tail
    let grown = it.last("lies", b).filter(|t| {
        it.all("lies")
            .any(|u| u.b < t.b && u.b > t.b - 2.5 && u.sq[0] == t.sq[0] && u.n < t.n)
    });
    if let Some(t) = grown {
        let (tail, r) = lying.point(long + 0.1);
        let age = (b - t.b) * s.beat;
        fx.star(tail, 34.0, GOLD, age, it.id.into());
        fx.chips(up((tail.0, tail.1), r), None, age, 0.7, 7, 230.0, BRASS, it.id.into());
        fx.shock((tail.0, tail.1), 70.0, seg(age, 0.0, 0.3), GOLD);
    }
    if gone > 0.0 {
        for k in 1..=long as u32 {
            let age = (gone - 0.14 * (long - f64::from(k))) * s.beat;
            fx.chips(
                up(lying.foot(f64::from(k)), 20.0),
                None,
                age,
                0.9,
                5,
                200.0,
                BRASS,
                u64::from(k),
            );
        }
    }
}

/// How it holds its head when it does nothing: up a little on its neck behind the ball, its face to us.
fn rests(trail: &Trail, from: f64, b: f64, at: &dyn Fn((f64, f64), f64) -> (f64, f64)) -> Head {
    let way = trail.way(from + HEAD);
    // (it keeps low before the ball, or one couldn't see that)
    let low = seg(-dmath::sin(way), 0.0, 0.8);
    let foot = at(trail.at(from + HEAD + 0.06 * low), HEAD);
    let high = lerp(HELD, 8.0, low) + 4.0 * wave(0.5 * b).abs();
    Head::new(up(foot, high), faces_us(way))
}

/// The floor point `p` of its body when it pulls tight round those who stand on `feet`, each so much.
fn pulled(p: (f64, f64), feet: &[((f64, f64), f64)]) -> (f64, f64) {
    feet.iter().fold(p, |p, &(foot, k)| {
        let far = dist(p, foot);
        if !(1.0..170.0).contains(&far) {
            return p;
        }
        let near = lerp(far, 56.0, k * (1.0 - seg(far, 110.0, 170.0)));
        polar(foot, angle(foot, p), near.min(far))
    })
}

/// Every square it gets onto lights up.
fn comes_over(fx: &mut Fx, it: &Stay, b: f64) {
    let mut had: &[Sq] = &[];
    for t in it.all("lies") {
        let on = &t.sq[1..(1 + t.n as usize).min(t.sq.len())];
        if let Some(u) = after(b, t.b - 0.1, 0.9) {
            for q in on.iter().filter(|q| !had.contains(q)) {
                fx.square(*q, GOLD, 0.7 * (1.0 - u));
            }
        }
        had = on;
    }
}

// ---- Coil

/// It strains as it squeezes.
fn strains(b: f64) -> Body {
    let k = ei(seg(b, -0.9, -0.05)) * (1.0 - eo(seg(b, 0.6, 1.1)));
    Body {
        roll: 5.0 * k * wave(5.0 * b),
        squash: (1.0 + 0.12 * k, 1.0 - 0.1 * k),
        ..Body::SAME
    }
}

/// Whom it squeezes gets tall and thin.
fn squeezed(it: &Stay, b: f64, who: usize) -> Body {
    let k = tight(it, b).into_iter().find(|t| t.0 == who).map_or(0.0, |t| t.1);
    Body {
        squash: (lerp(1.0, 0.6, k), lerp(1.0, 1.42, k)),
        ..Body::SAME
    }
}

fn coil(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    for blow in &p.blows {
        let (at, way) = s.side(blow.who, s.at(p.at));
        let age = (b - blow.b) * s.beat;
        fx.blow(at, Some(way), GOLD, 1.0, age, p.sn.into());
    }
}

// ---- SHED SKIN

/// Whom its new head strikes just now, how far it is out over the ball (0 to 1), and how far its mouth is open.
fn strikes(it: &Stay, b: f64) -> Option<(usize, f64, f64)> {
    let t = it.all("strikes").find(|t| (t.b - 0.55..t.b + 1.1).contains(&b))?;
    let u = b - t.b;
    let back = -0.12 * hop(u, -0.55, -0.2);
    let k = ei(seg(u, -0.24, 0.0)) * (1.0 - eo(seg(u, 0.4, 1.05)));
    let jaw = seg(u, -0.5, -0.15) * (1.0 - 0.55 * eo(seg(u, 0.0, 0.12))) * (1.0 - seg(u, 0.4, 0.8));
    Some((*t.who.first()?, if k > 0.0 { k } else { back }, jaw))
}

/// Whom it has bitten is thrown back.
fn bitten(it: &Stay, b: f64, who: usize) -> Body {
    let hit = it.all("strikes").find(|t| t.who.contains(&who) && t.b <= b);
    let Some(u) = hit.and_then(|t| after(b, t.b, 1.1)) else {
        return Body::SAME;
    };
    let k = (1.0 - u) * (1.0 - u);
    Body {
        roll: 26.0 * k * wave(1.5 * u + 0.2),
        squash: (1.0 + 0.22 * k, 1.0 - 0.2 * k),
        ..Body::SAME
    }
}

/// When its keys clap shut from its front end to its tail, one after the other: so many beats after it came, and from square
/// to square.
const FIRST: f64 = 1.2;
const NEXT: f64 = 0.12;

/// The old skin: pale, thin and empty, with holes for eyes and an open mouth. Its keys clap shut like a row of dominoes as the
/// new one strikes, and later on whoever steps next to it. In the end it is dust.
fn skin(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let trail = Trail::over(s, &it.came.sq);
    let long = it.came.sq.len() as f64 - 1.0;
    let gone = b - it.goes;
    if gone > 1.8 {
        return;
    }
    let shut = |at: f64| eo(seg(b, at, at + 0.08)) * (1.0 - eo(seg(b, at + 0.9, at + 1.6)));
    let first = |k: f64| FIRST + NEXT * (k - 1.0);
    // (the squares next to somebody, counted from its front end)
    let later: Vec<(f64, f64)> = (it.all("claps").filter(|t| t.b > FIRST + NEXT * long + 0.3))
        .flat_map(|t| {
            let on = |q: &Sq| it.came.sq.iter().position(|c| c == q);
            t.sq.iter().filter_map(on).map(|k| (t.b, k as f64))
        })
        .collect();
    let open = |k: f64| {
        let now = later.iter().filter(|l| (l.1 - k).abs() < 0.8).map(|l| shut(l.0));
        let shut = now.fold(shut(first(k)), f64::max);
        (0.8 + 0.12 * wave(0.25 * b - 0.3 * k)) * (1.0 - shut)
    };
    let falls = |k: f64| 0.16 * k;
    let whole = |k: f64| 1.0 - ei(seg(gone, falls(k), falls(k) + 0.5));
    let rustles = |p: (f64, f64), k: f64| (p.0 + 1.6 * wave(0.7 * b + 0.45 * k), p.1);
    let mut look = rests(&trail, 0.0, 0.0, &rustles);
    look.jaw = 0.25 + 0.35 * eo(seg(b, -0.1, 0.35));
    look.size = whole(0.0);
    look.at.2 = lerp(look.at.2, 4.0, eo(seg(b, 0.8, 1.6)));
    let lying = Lying {
        trail: &trail,
        from: 0.0,
        long,
        nape: look.nape(),
        over: 0.0,
        at: &rustles,
        open: &open,
        whole: &whole,
        coat: Coat::PAPER,
    };
    lying.draw(fx);
    look.draw(fx, &Coat::PAPER);
    for (i, (k, p, r)) in lying.cups().enumerate() {
        let now = later.iter().filter(|l| (l.1 - k).abs() < 0.8).map(|l| l.0);
        for at in now.chain([first(k)]) {
            fx.star(moved(p, (0.0, 0.0, 4.0)), 2.0 * r, WHITE, (b - at) * s.beat, i as u64);
        }
    }
    for t in it.all("claps") {
        if let (Some(&foe), Some(q)) = (t.who.first(), t.sq.first()) {
            let (at, way) = s.side(foe, s.at(*q));
            fx.blow(
                at,
                Some(way),
                [255.0, 240.0, 200.0],
                0.75,
                (b - t.b) * s.beat,
                it.id.into(),
            );
        }
    }
    for k in 0..=long as u32 {
        let at = up(lying.foot(f64::from(k).max(0.8)), 16.0);
        let u = seg(gone, falls(f64::from(k)), falls(f64::from(k)) + 1.1);
        cloud(fx, at, 46.0, 6, [240.0, 234.0, 222.0], u, it.id + k);
    }
}

/// Whoever its keys have clapped shut on jumps.
fn clapped(it: &Stay, b: f64, who: usize) -> Body {
    let last = it.all("claps").rfind(|t| t.who.contains(&who) && t.b <= b);
    let Some(u) = last.and_then(|t| after(b, t.b, 0.8)) else {
        return Body::SAME;
    };
    Body {
        by: (0.0, 0.0, 22.0 * hop(u, 0.0, 0.6)),
        roll: 16.0 * (1.0 - u) * wave(1.5 * u),
        ..Body::SAME
    }
}

/// The new one strikes, and it is wet: drops fly.
fn shed_skin(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    const WATER: V3 = [214.0, 240.0, 255.0];
    let Some(foe) = p.foe() else { return };
    let (at, way) = s.side(foe, s.foot(p.who));
    fx.blow(at, Some(way), GOLD, 1.25, b * s.beat, p.sn.into());
    fx.splash(at, b * s.beat, 0.8, 12, 300.0, WATER, p.sn.into());
    // out of the mouth of the old one
    if let Some(from) = p.told("skin").and_then(|t| t.sq.first()) {
        let at = up(s.at(*from), 30.0);
        for (i, u) in [0.0, 0.3, 0.6].into_iter().enumerate() {
            fx.splash(
                at,
                (b + 1.0 - u) * s.beat,
                0.7,
                6,
                220.0,
                WATER,
                u64::from(p.sn) + i as u64,
            );
        }
    }
}
