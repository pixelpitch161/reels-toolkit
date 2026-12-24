//! Ophicleide, the snake game: a thick brass snake with key cups on its back crawls behind the ball and lies in everybody's
//! way, slips out of its skin, turns the stage into an old computer game, and grows out of its head like Medusa's hair.

use bf_picture::dive::tricks::*;

use super::prelude::*;

mod serpent;

use serpent::{Coat, HEAD, HELD, Head, Lying, Trail};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => coil(fx, s, p, b),
        Slot::Lv2 => shed_skin(fx, s, p, b),
        Slot::Lv3 => old_game(fx, s, p, b),
        Slot::Low => bad_hair_day(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "snake" => snake(fx, s, it, b),
        "skin" => skin(fx, s, it, b),
        "stone" => statue(fx, s, it, b),
        _ => {}
    }
}

fn body(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability if who == p.who => strains(b),
        Slot::Lv3 => in_the_game(p, b, who),
        Slot::Low if who == p.who => sprouts(b),
        _ => Body::SAME,
    }
}

fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "snake" => squeezed(it, b, who).and(bitten(it, b, who)),
        "skin" => clapped(it, b, who),
        "stone" if it.came.who.contains(&who) => stands_still(it, b),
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
    let Some(shown) = after_the_game(it, b) else {
        return;
    };
    let long = long * eo(shown);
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
    look.size = whole(0.0) * eo(2.0 * shown.min(0.5)) * if fresh { seg(b, 0.0, 0.5) } else { 1.0 };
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
const FIRST: f64 = 1.25;
const NEXT: f64 = 0.125;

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

// ---- SNAKE

/// The screen of the old game, and what is black on it.
const SCREEN: V3 = [178.0, 210.0, 118.0];
const PIXEL: V3 = [66.0, 92.0, 46.0];
/// When the game is over and the colours come back, and how long after the rules have the snake back its brass is seen again.
const OVER: f64 = 0.9;
const SHOWN: f64 = 0.35;

/// How much of the snake shows after the game, more than 1 for all of it from head to tail; nothing while the game runs.
fn after_the_game(it: &Stay, b: f64) -> Option<f64> {
    let back = |from: f64| it.all("back").map(|t| t.b).find(|&t| t >= from);
    let plays = it.last("plays", b).is_some_and(|t| back(t.b).unwrap_or(t.b + 4.0) > b);
    let last = it.last("back", b).map_or(f64::INFINITY, |t| b - t.b - SHOWN);
    (!plays && last > 0.0).then_some(last / 0.4)
}

/// A way of the race from square to square: where it goes, and whether that is out over an edge and in again at the opposite one.
struct Tick {
    at: (f64, f64),
    way: f64,
    round: bool,
}

/// The race, square by square: the first one is where it starts.
fn ticks(s: &Scene, squares: &[Sq]) -> Vec<Tick> {
    let (w, h) = (i32::from(s.geo.cols), i32::from(s.geo.rows));
    let step = |p: Sq, q: Sq| {
        // (it goes straight over gaps: the way on which nothing else lies between)
        let far = |d: (i32, i32)| {
            let on = |n: i32| {
                let at = (i32::from(p.c) + n * d.0, i32::from(p.r) + n * d.1);
                ((at.0.rem_euclid(w), at.1.rem_euclid(h)), at)
            };
            let there = |n: &i32| on(*n).0 == (i32::from(q.c), i32::from(q.r));
            let n = (1..=w.max(h)).find(|n| there(n) || s.geo.on(on(*n).0.0, on(*n).0.1))?;
            there(&n).then(|| (n, on(n).0 != on(n).1, dmath::atan2(f64::from(d.1), f64::from(d.0))))
        };
        let all = [(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter().filter_map(far);
        all.min_by_key(|t| t.0).map_or((0.0, false), |t| (t.2, t.1))
    };
    let mut all: Vec<Tick> = (squares.windows(2))
        .map(|w| {
            let (way, round) = step(w[0], w[1]);
            Tick {
                at: s.at(w[1]),
                way,
                round,
            }
        })
        .collect();
    let way = all.first().map_or(0.0, |t| t.way);
    let at = squares.first().map_or((0.0, 0.0), |q| s.at(*q));
    all.insert(0, Tick { at, way, round: false });
    all
}

/// Something black on the screen: `lines` of cells, `cell` big, `high` over the boards.
fn black(s: &Scene, lines: &[&str], at: (f64, f64), cell: f64, high: f64) -> Plate {
    sign(s, lines, at, cell, PIXEL)
        .glowing(PIXEL, 0.55)
        .sides([10.0, 14.0, 8.0])
        .thick(high)
        .up(high - 1.3 * cell)
}

/// One block of the snake, `wide` big, with a pale diamond on its back.
fn block(s: &Scene, at: (f64, f64), wide: f64) -> Plate {
    let r = 0.27 * wide;
    let diamond = [(at.0, at.1 - r), (at.0 + r, at.1), (at.0, at.1 + r), (at.0 - r, at.1)];
    black(s, &["#####"; 5], at, wide / 5.0, 30.0).paint(&diamond, SCREEN, SCREEN.map(|v| 0.55 * v))
}

/// What of the snake lies between two of its blocks: with it they are one body.
fn joint(s: &Scene, p: (f64, f64), q: (f64, f64)) -> Plate {
    black(s, &["###"; 3], along(p, q, 0.5), 15.0, 22.0).turned(angle(p, q))
}

/// Its head, looking `way`, of blocks too: flat and pointed as a snake's is, two round eyes on top and a red tongue, `out` so far.
/// Its upper half goes up like a lid, `gape` (0 to 1) of the way.
fn square_head(fx: &mut Fx, s: &Scene, at: (f64, f64), way: f64, gape: f64, out: f64) {
    const FLAT: [&str; 6] = [
        ".#####...",
        "########.",
        "#########",
        "#########",
        "########.",
        ".#####...",
    ];
    const CELL: f64 = 15.0;
    const TONGUE: V3 = [255.0, 46.0, 66.0];
    // (its upper half is `LOW` over the boards)
    const LOW: f64 = 20.0;
    let on = |x: f64, y: f64| (at.0 + x * CELL, at.1 + y * CELL);
    let mut low = black(s, &FLAT, at, CELL, LOW);
    if gape > 0.02 {
        let gums = [
            (-2.4, -2.2),
            (1.2, -2.0),
            (3.9, -0.6),
            (3.9, 0.6),
            (1.2, 2.0),
            (-2.4, 2.2),
        ]
        .map(|q| on(q.0, q.1));
        low = low.paint(&gums, [210.0, 30.0, 54.0], [150.0, 14.0, 34.0]);
    }
    low.turned_round(at, way).draw(fx);
    // (how far it goes toward us: below 0 away from us)
    let near = dmath::sin(way);
    if out > 0.05 {
        // (it slides out from under its upper half, farther where that hides more of it)
        let c = on(3.2 + 3.3 * out + 2.0 * (-near).max(0.0), 0.0);
        sign(
            s,
            &["....##", "...##.", "####..", "####..", "...##.", "....##"],
            c,
            9.5,
            TONGUE,
        )
        .glowing(TONGUE, 0.7)
        .thick(7.0)
        .up(LOW - 11.0)
        .turned_round(at, way)
        .draw(fx);
    }
    let back = on(-4.0, 0.0);
    // (toward us only so far that its eyes are still seen)
    let tip = (0.95 - 0.4 * near.max(0.0)) * gape;
    let lid = |plate: Plate| plate.hinged(up(back, LOW), 0.0, tip).turned_round(at, way);
    lid(black(s, &FLAT, at, CELL, 26.0).up(LOW)).draw(fx);
    if gape > 0.3 {
        // the red roof of its mouth: a plate that lies on its face
        const ROOF: V3 = [224.0, 34.0, 58.0];
        let roof = sign(s, &FLAT, at, 0.86 * CELL, ROOF).glowing(ROOF, 0.5).thick(2.0);
        let roof = roof.tipped(dmath::PI / 2.0, dmath::PI);
        lid(roof.up(LOW - 1.3 * 0.86 * CELL - 1.0)).draw(fx);
    }
    for side in [-1.0, 1.0] {
        const WHITE_OF: V3 = [250.0, 255.0, 226.0];
        let c = on(0.5, 1.7 * side);
        let pupil = [(0.0, -0.5), (1.0, -0.5), (1.0, 0.5), (0.0, 0.5)].map(|q| (c.0 + 11.0 * q.0, c.1 + 11.0 * q.1));
        let eye = sign(s, &["##", "##"], c, 11.5, WHITE_OF)
            .glowing(WHITE_OF, 0.5)
            .sides([170.0, 186.0, 132.0])
            .thick(10.0)
            .up(LOW + 26.0 + 10.0 - 1.3 * 11.5)
            .paint(&pupil, [10.0, 14.0, 8.0], [0.0; 3]);
        lid(eye).draw(fx);
        if gape > 0.3 {
            // a white tooth under the edge of its upper half
            let c = on(2.4, 0.9 * side);
            let tooth = sign(s, &["#"], c, 9.0, WHITE_OF)
                .glowing(WHITE_OF, 0.4)
                .thick(15.0)
                .up(LOW - 11.7);
            lid(tooth).draw(fx);
        }
    }
}

/// The stage goes out and is the pale screen of an old game. The snake is a chain of black blocks that jumps on square by
/// square, out over one edge and in at the other, and snaps whoever is in its way.
fn old_game(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(race) = p.told("race") else { return };
    let on = |r: i32| {
        let late = 0.05 * f64::from(r);
        eo(seg(b, -3.4 + late, -3.25 + late)) * (1.0 - eo(seg(b, OVER + late, OVER + 0.15 + late)))
    };
    let all = on(i32::from(s.geo.rows) / 2);
    fx.out.dark = fx.out.dark.max(0.85 * all);
    fx.lamps().fill([128.0, 196.0, 70.0], 0.85 * all);
    for (c, r) in s.geo.squares() {
        let (x, y, w, h) = s.geo.sq_rect(f64::from(c), f64::from(r), 0.0);
        fx.floor().rect(x, y, w, h, [6.0, 10.0, 4.0], on(r));
        // (every square is one big cell of the screen)
        fx.light().rect(x + 2.0, y + 2.0, w - 4.0, h - 4.0, SCREEN, 0.8 * on(r));
    }
    if !(-3.1..OVER).contains(&b) {
        return;
    }
    let ticks = ticks(s, &race.sq);
    let last = ticks.len() - 1;
    let now = ((last as f64 + (b / race.n + 1e-6).floor()).max(0.0) as usize).min(last);
    // (in the end it is back in front of the one it has bitten)
    let end = p.told("back").and_then(|t| t.sq.first()).map(|q| s.at(*q));
    let rests = (0..last)
        .rev()
        .find(|&i| end == Some(ticks[i].at))
        .unwrap_or(last.saturating_sub(1));
    let head = if b < 0.0 { now } else { rests };
    // where every block lies: what it has raced over, and what was its body before
    let was = p.told("was").map_or(&[][..], |t| &t.sq[1..]);
    let bites = p.all("bite").filter(|t| t.b <= b).count();
    let long = was.len().max(2) + 1 + bites;
    let raced = ticks[..head].iter().rev().map(|t| t.at);
    let chain: Vec<(f64, f64)> = raced.chain(was.iter().map(|q| s.at(*q))).take(long).collect();
    let all = [ticks[head].at].into_iter().chain(chain.iter().copied());
    for (p, q) in all.zip(chain.iter().copied()) {
        // (not from one edge to the other)
        if dist(p, q) < 1.5 * Geo::SQ {
            joint(s, p, q).draw(fx);
        }
    }
    for (i, at) in chain.iter().enumerate() {
        let wide = match long - i {
            1 => 44.0,
            2 => 64.0,
            _ => 80.0,
        };
        block(s, *at, wide).draw(fx);
    }
    // its head: its tongue flicks at every other tick, and at the end it opens its mouth wide and lunges at whom it bites
    let half = (b / race.n).rem_euclid(1.0) > 0.5;
    let at = &ticks[head];
    let flicks = if half { 1.0 } else { 0.45 };
    let (gape, out) = match b {
        b if b < -1.0 => (0.0, flicks),
        b if b < 0.0 => (if half { 1.0 } else { 0.6 }, 0.0),
        b if b < 0.25 => (0.0, 0.0),
        b if b < 0.4 => (0.45, 0.0),
        _ => (0.0, flicks),
    };
    let way = if b >= 0.0 { ticks[last].way } else { at.way };
    let lunge = match b {
        b if b < 0.0 => 0.0,
        // (toward us less far: its snout stays behind the ball)
        b if b < 0.5 => 46.0 - 20.0 * dmath::sin(way).max(0.0),
        _ => 0.0,
    };
    square_head(fx, s, polar(at.at, way, lunge), way, gape, out);
    // out over an edge, and in at the opposite one
    if b < 0.0
        && half
        && let Some(next) = ticks.get(head + 1).filter(|t| t.round)
    {
        square_head(fx, s, polar(at.at, next.way, 100.0), next.way, gape, out);
        square_head(fx, s, polar(next.at, next.way, -100.0), next.way, gape, out);
    }
    if lunge > 0.0 && ticks[last].round {
        square_head(fx, s, polar(ticks[last].at, way, lunge - 100.0), way, gape, out);
    }
    // whom it bites: square splinters go out of him tick by tick, eight ways
    for t in p.all("bite") {
        let (Some(&foe), Some(q)) = (t.who.first(), t.sq.first()) else {
            continue;
        };
        let u = b - t.b;
        let at = ticks
            .iter()
            .rposition(|t| t.at == s.at(*q))
            .map_or(0.0, |i| ticks[i].way);
        let (mid, way) = s.side(foe, polar(s.at(*q), at, -60.0));
        // (nearer to us than its head, or that would cut the star in two)
        fx.blow(
            behind(mid, -46.0),
            Some(way),
            [236.0, 255.0, 190.0],
            if t.b < -0.01 { 1.0 } else { 1.7 },
            u * s.beat,
            p.sn.into(),
        );
        // (flat ones, that light up on the screen in a star, one ring after the other)
        if (0.0..0.75).contains(&u) {
            let step = (u / 0.125).floor();
            for (ring, big) in [(0.0, 15.0), (1.0, 11.0), (2.0, 7.0)] {
                let far = 58.0 + 17.0 * (step - ring);
                if far < 58.0 {
                    continue;
                }
                for i in 0..12 {
                    let at = polar(s.at(*q), (f64::from(i) + 0.5) * dmath::TAU / 12.0, far);
                    black(s, &["###"; 3], at, big / 3.0, 3.0).draw(fx);
                }
            }
        }
    }
}

/// Everybody is dark on the pale screen, the snake's own ball is gone, and whoever is bitten goes on and off three times.
fn in_the_game(p: &Played, b: f64, who: usize) -> Body {
    if p.told("race").is_none() {
        return Body::SAME;
    }
    if who == p.who {
        let k = seg(b, OVER, OVER + 0.35);
        return match b {
            b if b < -3.2 => Body::SAME,
            _ if k <= 0.0 => Body::HIDDEN,
            _ => Body {
                scale: spring(k).max(0.05),
                ..Body::SAME
            },
        };
    }
    let on = eo(seg(b, -3.4, -3.1)) * (1.0 - eo(seg(b, OVER, OVER + 0.3)));
    let off = p.all("bite").filter(|t| t.who.contains(&who)).any(|t| {
        let u = b - t.b;
        (0.12..0.9).contains(&u) && (u - 0.12).rem_euclid(0.3) < 0.15
    });
    let dark = [0.42, 0.5, 0.3].map(|c| lerp(1.0, c, on));
    Body {
        tint: dark,
        ring: 1.0 - 0.7 * on,
        hidden: off,
        ..Body::SAME
    }
}

// ---- BAD HAIR DAY

/// The yellow of their eyes, and of the light that falls out of them.
const GLARE: V3 = [255.0, 222.0, 60.0];

/// The snakes on its head: which way each looks, in eighths of a turn (from 8 on it only stands wild on top), and when it
/// sprouts.
const HAIR: [(f64, f64); 11] = [
    (6.0, -3.0),
    (1.0, -2.92),
    (4.0, -2.84),
    (7.0, -2.0),
    (3.0, -1.94),
    (0.0, -1.88),
    (8.6, -1.82),
    (5.0, -1.0),
    (2.0, -0.95),
    (9.4, -0.9),
    (11.0, -0.85),
];

/// How open their eyes are.
fn glares(b: f64) -> f64 {
    eo(seg(b, -0.12, 0.02)) * (1.0 - eo(seg(b, 0.75, 1.05)))
}

/// Thin brass snakes shoot up out of its head, more of them on every beat. Then their eyes open, and yellow light falls down
/// all eight lines from its square.
fn bad_hair_day(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let light = glares(b);
    fx.out.dark = fx
        .out
        .dark
        .max(0.6 * eo(seg(b, -0.6, -0.1)) * (1.0 - eo(seg(b, 0.8, 1.2))));
    for t in p.all("look") {
        let Some((&from, squares)) = t.sq.split_first() else {
            continue;
        };
        let Some(&last) = squares.last() else { continue };
        let (from, way) = (s.at(from), t.n * dmath::TAU / 8.0);
        let far = dist(from, s.at(last)) + if t.who.is_empty() { 50.0 } else { 0.0 };
        let far = far * eo(seg(b, -0.06, 0.06));
        for (wide, a, col) in [(34.0, 0.5, GLARE), (17.0, 0.5, mix(GLARE, WHITE, 0.5))] {
            let edge = |r: f64, w: f64| {
                let p = polar(from, way, r);
                [polar(p, way + dmath::PI / 2.0, w), polar(p, way - dmath::PI / 2.0, w)]
            };
            let (a0, z) = (edge(40.0, 0.35 * wide), edge(far.max(41.0), wide));
            let lane = [a0[0], z[0], z[1], a0[1]];
            fx.floor().poly(&lane, col, a * light);
            fx.light().poly(&lane, col, 0.8 * a * light);
        }
        if let Some(&foe) = t.who.first() {
            fx.pool(s.foot(foe), 90.0, GLARE, 1.4 * light);
        }
    }
    let mid = s.mid(p.who);
    for (i, &(to, sprouts)) in HAIR.iter().enumerate() {
        let i = i as f64;
        let gone = ei(seg(b, 1.0 + 0.03 * i, 1.4 + 0.03 * i));
        let grown = spring(seg(b, sprouts, sprouts + 0.5)) * (1.0 - gone);
        if grown < 0.04 {
            continue;
        }
        let looks = to < 8.0;
        let way = to * dmath::TAU / 8.0;
        // (wild first, all over the place; then each of the eight hangs over its line and doesn't stir)
        let still = if looks {
            eo(seg(b, -0.42, -0.06)) * (1.0 - eo(seg(b, 0.75, 1.1)))
        } else {
            0.0
        };
        let high = if looks { 0.95 } else { 1.25 };
        let a = way + (1.0 - still) * 0.38 * wave(0.5 * b + 0.37 * i);
        let e = lerp(high + 0.18 * wave(0.65 * b + 0.21 * i), 0.5, still);
        let out = |a: f64, e: f64, r: f64| {
            let (c, s) = (dmath::cos(e), dmath::sin(e));
            moved(mid, (r * c * dmath::cos(a), r * c * dmath::sin(a), r * s))
        };
        let (root, tip) = (out(way, high, 34.0), out(a, e, 40.0 + 74.0 * grown));
        const PARTS: u32 = 7;
        let pts: Vec<(P3, f64)> = (0..=PARTS)
            .map(|j| {
                let u = f64::from(j) / f64::from(PARTS);
                let belly = dmath::sin(dmath::PI * u) * grown;
                let by = 15.0 * belly * wave(0.9 * u - 0.8 * b + 0.3 * i) * (1.0 - 0.6 * still);
                let to = polar((0.0, 0.0), a + dmath::PI / 2.0, by);
                (
                    moved(between(root, tip, u), (to.0, to.1, 13.0 * belly)),
                    lerp(9.5, 7.0, u),
                )
            })
            .collect();
        fx.pipe(&pts, mix(BRASS, FIRE, 0.12), 0.0);
        let turn = |a: f64| (a + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI;
        let face = faces_us(a);
        let head = Head {
            size: 0.46 * grown.min(1.1),
            anger: 1.0,
            open: glares(b),
            jaw: 0.5 * glares(b),
            nod: 0.25 * still,
            ..Head::new(tip, face + still * turn(way - face))
        };
        head.draw(fx, &Coat::BRASS);
        if looks {
            fx.glow(moved(tip, (0.0, 0.0, 8.0)), 46.0, GLARE, 0.9 * light);
        }
        let age = (b - sprouts) * s.beat;
        fx.chips(root, Some(way), age, 0.45, 3, 200.0, GOLD, i as u64);
    }
    for (i, foe) in p.all("stone").filter_map(|t| t.who.first()).enumerate() {
        let (at, way) = s.side(*foe, s.foot(p.who));
        fx.blow(
            at,
            Some(way),
            GLARE,
            if i == 0 { 1.4 } else { 1.0 },
            b * s.beat,
            i as u64,
        );
    }
}

/// Its ball gives a little under every new handful of hair.
fn sprouts(b: f64) -> Body {
    let k: f64 = [-3.0, -2.0, -1.0].iter().map(|&t| hop(b, t, t + 0.45)).sum();
    let k = k + 0.8 * hop(b, -0.05, 0.4);
    Body {
        bar: 1.0 - seg(b, -3.0, -2.9) + seg(b, 1.2, 1.4),
        squash: (1.0 + 0.12 * k, 1.0 - 0.12 * k),
        ..Body::SAME
    }
}

/// Whoever has looked into their eyes is a ball of stone, cracked, with its instrument cut into it. A pigeon sits down on it
/// for the turn it misses. Then the stone falls off, and the pigeon is gone.
fn statue(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    const STONE: V3 = [158.0, 156.0, 168.0];
    let Some(&foe) = it.came.who.first() else { return };
    let (mid, gone) = (s.mid(foe), b - it.goes);
    let age = gone * s.beat;
    if gone < 0.0 {
        // (it climbs up him from his foot)
        let k = seg(b, 0.1, 0.4);
        if k > 0.0 {
            let place = Place::facing(behind(mid, -4.0), stands_still(it, b).roll * dmath::PI / 180.0);
            let edge = |r: f64| -> Vec<(f64, f64)> {
                let top = lerp(-r, r, k);
                (0..11)
                    .map(|i| {
                        let (x, y) = polar((0.0, 0.0), (f64::from(i) + 0.3) * dmath::TAU / 11.0, r);
                        (x, y.min(top))
                    })
                    .collect()
            };
            let mut t = Tool::new(place);
            t.slab(&edge(46.0), mix(STONE, SOOT, 0.4));
            t.slab(
                &edge(39.0).iter().map(|p| (p.0 - 5.0, p.1 + 5.5)).collect::<Vec<_>>(),
                STONE,
            );
            if k >= 1.0 {
                t.slab(
                    &[
                        (-33.0, 6.0),
                        (-28.0, 26.0),
                        (-10.0, 37.0),
                        (-4.0, 28.0),
                        (-19.0, 19.0),
                        (-24.0, 5.0),
                    ],
                    mix(STONE, WHITE, 0.55),
                );
                // its cracks, and one more before it falls to pieces
                let old = b > it.goes - 0.8;
                for way in [
                    [(43.0, 12.0), (31.0, 17.0), (27.0, 6.0)],
                    [(-10.0, -43.0), (-6.0, -31.0), (-17.0, -24.0)],
                    [(4.0, 44.0), (9.0, 30.0), (-2.0, 16.0)],
                ]
                .iter()
                .take(if old { 3 } else { 2 })
                {
                    for w in way.windows(2) {
                        t.rod(w[0], w[1], 3.6, mix(STONE, SOOT, 0.9));
                    }
                }
            }
            fx.tool(t);
            if k >= 1.0 {
                let place = Place::facing(behind(mid, -24.0), stands_still(it, b).roll * dmath::PI / 180.0);
                fx.card(Card::instrument(foe, place).tint([0.5, 0.5, 0.6]));
            }
            for i in 0..5u32 {
                let x = 26.0 * (f64::from(i) - 2.0);
                fx.puff(moved(mid, (x, 0.0, lerp(-40.0, 40.0, k))), 17.0, STONE, k, u64::from(i));
            }
        }
    }
    // the pigeon: it comes for the turn he misses, sits down on him, nods, and flies off as he falls to pieces
    if let Some(t) = it.last("pigeon", it.goes + 9.0) {
        // (at the back it sits a little lower, or it would be up behind the ribbon)
        let room = headroom(s, mid) - 78.0;
        let top = moved(mid, (0.0, 0.0, 36.0_f64.min(room - mid.2).max(8.0)));
        let comes = Throw::new((top.0 + 330.0, top.1 + 10.0, 300.0), top, 20.0);
        let goes = Throw::new(top, (top.0 - 380.0, top.1 - 10.0, 330.0), 30.0);
        let u = b - t.b;
        let (at, way, open) = match gone {
            g if g > 0.0 => (goes.at(ei(seg(g, 0.0, 1.3))), dmath::PI - 0.5, 1.0),
            _ => (
                comes.at(eo(seg(u, -0.5, 0.55))),
                dmath::PI - 0.5,
                1.0 - seg(u, 0.45, 0.75),
            ),
        };
        if u > -0.5 && gone < 1.3 {
            // (it pecks at the stone, twice)
            let pecks = hop(u, 0.95, 1.2) + hop(u, 1.3, 1.55);
            pigeon(at, way, (open, flaps(b, 4.0)), 0.95 * pecks, b).draw(fx);
        }
        let land = (u - 0.55) * s.beat;
        for i in 0..4u32 {
            let by = 26.0 * (f64::from(i) - 1.5);
            fx.puff(moved(top, (by, 0.0, 0.0)), 15.0, SMOKE, land / 0.45, u64::from(i));
        }
    }
    if gone >= 0.0 {
        for (i, col) in [STONE, mix(STONE, WHITE, 0.4), mix(STONE, SOOT, 0.4)]
            .into_iter()
            .enumerate()
        {
            fx.chips(mid, None, age, 0.9, 9, 260.0, col, u64::from(it.id) + i as u64);
        }
        cloud(fx, mid, 70.0, 7, mix(STONE, WHITE, 0.4), gone / 0.9, it.id);
    }
}

/// It doesn't stir while it is stone, and hops out of it.
fn stands_still(it: &Stay, b: f64) -> Body {
    let gone = b - it.goes;
    let lands = it.last("pigeon", b).map_or(-1.0, |t| b - t.b - 0.55);
    let shakes = seg(gone, -0.7, -0.05) * wave(5.0 * b) * f64::from(u8::from(gone < 0.0));
    Body {
        by: (0.0, 0.0, 26.0 * hop(gone, 0.0, 0.7)),
        roll: 7.0 * wave(1.6 * lands) * (1.0 - seg(lands, 0.0, 0.6)) * f64::from(u8::from(lands > 0.0)) + 4.0 * shakes,
        glow: 0.35 * hop(b, -0.05, 0.3),
        bar: 1.0 - seg(lands, -0.3, 0.0) + seg(gone, 0.1, 0.4),
        ..Body::SAME
    }
}

/// A pigeon at `at` that looks `way`: gray and blue, green at its neck, with two dark bars on each wing. It nods `nod` deep.
fn pigeon(at: P3, way: f64, wings: (f64, f64), nod: f64, b: f64) -> Critter {
    const GRAY: V3 = [150.0, 160.0, 190.0];
    const PALE: V3 = [196.0, 204.0, 224.0];
    const DARK: V3 = [78.0, 80.0, 108.0];
    const FEET: V3 = [236.0, 92.0, 96.0];
    const NECK: V3 = [72.0, 158.0, 128.0];
    let bob = 3.0 * wave(b).abs() * (1.0 - wings.0);
    let mut c = Critter::new(at, way, 0.95);
    c.legs(&[(2.0, 8.0)], 15.0, 4.0, (b, 0.0), FEET, FEET)
        .limb((-16.0, 0.0, 28.0), (12.0, 0.0, 30.0), 15.0, 20.0, GRAY)
        .plate(
            &[
                (-24.0, -10.0, 34.0),
                (-54.0, -9.0, 26.0),
                (-54.0, 9.0, 26.0),
                (-24.0, 10.0, 34.0),
            ],
            DARK,
        )
        .from((16.0, 0.0, 40.0), 0.0, nod)
        .limb((0.0, 0.0, 0.0), (8.0, 0.0, 22.0 + bob), 14.0, 11.0, NECK)
        .ball((10.0, 0.0, 34.0 + bob), 13.0, GRAY)
        .limb((21.0, 0.0, 32.0 + bob), (32.0, 0.0, 28.0 + bob), 5.0, 3.2, DARK)
        .ball((21.0, 0.0, 36.0 + bob), 4.4, WHITE)
        .eyes_open((15.0, 8.5, 38.0 + bob), 6.0, (at.0 - 60.0, at.1 + 300.0, 60.0), 1.0);
    c.from((0.0, 0.0, 0.0), 0.0, 0.0);
    if wings.0 > 0.05 {
        c.wings((6.0, 14.0, 38.0), (58.0, 34.0), wings.0, wings.1, PALE);
    } else {
        for side in [-1.0, 1.0] {
            c.plate(
                &[
                    (16.0, 19.0 * side, 38.0),
                    (-8.0, 20.0 * side, 42.0),
                    (-40.0, 12.0 * side, 26.0),
                    (-6.0, 21.0 * side, 20.0),
                ],
                PALE,
            )
            .limb((-12.0, 21.0 * side, 38.0), (-16.0, 21.0 * side, 26.0), 2.6, 2.6, DARK)
            .limb((-22.0, 19.0 * side, 35.0), (-26.0, 19.0 * side, 26.0), 2.6, 2.6, DARK);
        }
    }
    c
}
