//! Acoustic Guitar, where's my pick?: guitars that break, a stranger's instrument over his shoulder, a giant finger, and a
//! whole sofa out of somebody else's ball. On top of his own head sits the red pick he is looking for, in all of it.

use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    his_pick(fx, s, p.who, shakes_his_head(p, b));
    match p.slot {
        Slot::Ability if p.told("swing").is_some() => once_round(fx, s, p, b),
        Slot::Ability => smash(fx, s, p, b),
        Slot::Lv2 => not_mine(fx, s, p, b),
        _ => {}
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "guitar" => worn(fx, s, it, b),
        "thrown" => thrown(fx, s, it, b),
        _ => {}
    }
}

fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.name == "thrown" && it.came.who.first() == Some(&who) {
        return robbed(it, b);
    }
    Body::SAME
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let own = match p.slot {
        Slot::Ability if p.told("swing").is_some() => goes_round(s, p, b, who),
        Slot::Ability => smashes(s, p, b, who),
        Slot::Lv2 => takes_it(s, p, b, who),
        _ => Body::SAME,
    };
    match shakes_his_head(p, b) {
        Some(u) if who == p.who => own.and(Body {
            turn: 34.0 * wave(2.5 * u) * bump(u),
            ..Body::SAME
        }),
        _ => own,
    }
}

// ---- what he is made of

/// The pick on his head: nothing else of his is red.
const RED_PICK: V3 = [232.0, 40.0, 44.0];
const CREAM: V3 = [252.0, 240.0, 214.0];
/// His hands and the giant one.
const SKIN: V3 = [250.0, 204.0, 154.0];
/// His guitars: the top from its middle out, the rim, the neck and the board on it.
const HONEY: V3 = [236.0, 166.0, 82.0];
const AMBER: V3 = [198.0, 106.0, 44.0];
const BROWN: V3 = [136.0, 56.0, 30.0];
const RIM: V3 = [92.0, 40.0, 28.0];
const BOARD: V3 = [66.0, 32.0, 28.0];
/// Torn wood.
const TORN: V3 = [252.0, 214.0, 146.0];

/// It wasn't in there: when he shakes his head after a move, how far he is through it.
fn shakes_his_head(p: &Played, b: f64) -> Option<f64> {
    let from = match p.slot {
        Slot::Ability => 1.0,
        Slot::Lv2 => 1.2,
        Slot::Lv3 => 1.4,
        Slot::Low => 1.3,
    };
    after(b, from, 1.1)
}

/// The red pick, crooked on top of his ball, where he never looks. It gleams while he `shakes` his head.
fn his_pick(fx: &mut Fx, s: &Scene, who: usize, shakes: Option<f64>) {
    let Some((mid, r)) = s.ball(who) else { return };
    let k = r / MID;
    // (beside his health bar, so all of it is seen)
    let sway = shakes.map_or(0.0, |u| 0.16 * wave(2.5 * u) * bump(u));
    let page = Place::facing(mid, 0.68 + sway);
    let place = page.moved(page.point((0.0, r + 13.0 * k)));
    a_pick(fx, place, 1.12 * k, RED_PICK);
    if let Some(u) = shakes {
        gleam(fx, place.point((4.0 * k, 16.0 * k)), 28.0 * bump(u) * k, 0.6 * u);
    }
}

/// A pick on `place`, its point down, about 33 wide.
fn a_pick(fx: &mut Fx, place: Place, size: f64, col: V3) {
    const LINE: [(f64, f64); 14] = [
        (-9.0, 17.0),
        (0.0, 18.5),
        (9.0, 17.0),
        (15.0, 13.0),
        (16.5, 7.0),
        (14.0, -1.0),
        (9.0, -10.0),
        (4.0, -17.0),
        (0.0, -19.0),
        (-4.0, -17.0),
        (-9.0, -10.0),
        (-14.0, -1.0),
        (-16.5, 7.0),
        (-15.0, 13.0),
    ];
    let inner = LINE.map(|(x, y)| (0.8 * x, 0.8 * y + 0.6));
    let mut t = Tool::sized(place, size);
    t.slab(&LINE, CREAM).slab(&inner, col).slab(
        &[(-9.5, 11.0), (1.0, 13.0), (-3.0, 6.0), (-10.5, 5.0)],
        mix(col, WHITE, 0.42),
    );
    fx.tool(t);
}

/// A sharp star of light, `r` in radius.
fn gleam(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    if r < 2.0 {
        return;
    }
    let pts: Vec<(f64, f64)> = (0..8)
        .map(|i| {
            let out = if i % 2 == 0 { r } else { 0.2 * r };
            polar((0.0, 0.0), f64::from(i) * dmath::TAU / 8.0, out)
        })
        .collect();
    let mut t = Tool::new(Place::facing(behind(at, -10.0), roll));
    t.slab(&pts, WHITE).hot();
    fx.tool(t);
    fx.glow(at, 1.5 * r, [255.0, 226.0, 190.0], 0.8);
}

/// A hand of his: a fist with a thumb.
fn fist(fx: &mut Fx, at: P3, roll: f64) {
    let mut t = Tool::new(Place::facing(behind(at, -14.0), roll));
    t.dot((0.0, 0.0), 11.0, SKIN)
        .rod((-6.0, 5.0), (5.0, 8.0), 4.0, mix(SKIN, WHITE, 0.25));
    fx.tool(t);
}

// ---- Smash hit

/// How far his hand is from the middle of the lower bout, where a head goes through.
const ARM: f64 = 118.0;
/// How long the swing takes, up to the big beat: as the rules have it.
const ROUND: f64 = 0.9;
/// How far from him somebody goes round.
const OUT: f64 = 165.0;

/// How half a guitar's body widens along it, from the middle of its lower bout.
const BOUTS: [(f64, f64); 18] = [
    (-57.0, 6.0),
    (-54.0, 17.0),
    (-48.0, 30.0),
    (-39.0, 42.0),
    (-25.0, 52.0),
    (-9.0, 57.0),
    (6.0, 56.0),
    (19.0, 50.0),
    (30.0, 42.0),
    (39.0, 37.0),
    (48.0, 36.0),
    (57.0, 38.5),
    (66.0, 40.0),
    (73.0, 37.5),
    (79.0, 30.0),
    (82.0, 17.0),
    (83.0, 6.0),
    (83.0, 0.0),
];

/// The line round it, `k` as wide and as long, moved by `by`.
fn bouts(k: f64, by: (f64, f64)) -> Vec<(f64, f64)> {
    let to = |&(x, y): &(f64, f64), side: f64| (13.0 + k * (x - 13.0) + by.0, k * side * y + by.1);
    let there = BOUTS.iter().map(|p| to(p, 1.0));
    there.chain(BOUTS.iter().rev().map(|p| to(p, -1.0))).collect()
}

/// A brown guitar with the middle of its lower bout at `at` and its neck `toward` some way through the air, with a hole there
/// or without.
fn guitar(fx: &mut Fx, at: P3, toward: P3, size: f64, hole: bool) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::axis(at, toward), size);
    t.slab(&bouts(1.0, (0.0, 0.0)), BROWN)
        .slab(&bouts(1.0, (0.0, -9.0)), RIM)
        .flat();
    for (k, col) in [(1.0, BROWN), (0.9, AMBER), (0.72, HONEY)] {
        t.slab(&bouts(k, (0.0, 0.0)), col).flat();
    }
    if hole {
        let rim: Vec<(f64, f64)> = (0..22)
            .map(|i| {
                let r = if i % 2 == 0 { 45.0 } else { 37.0 };
                polar((0.0, 0.0), f64::from(i) * dmath::TAU / 22.0, r)
            })
            .collect();
        t.slab(&rim, [48.0, 20.0, 20.0]).flat();
    } else {
        t.dot((26.0, 0.0), 17.0, CREAM)
            .flat()
            .dot((26.0, 0.0), 13.5, [48.0, 20.0, 20.0])
            .flat()
            .slab(&[(-26.0, 20.0), (-17.0, 20.0), (-17.0, -20.0), (-26.0, -20.0)], BOARD)
            .flat();
    }
    neck(&mut t, 46.0);
    if !hole {
        for y in [-3.2, 3.2] {
            t.rod((-21.0, 2.0 * y), (124.0, y), 0.9, CREAM).flat();
        }
    }
    fx.tool(t);
}

/// Its neck from `from` on, and its head with the pegs.
fn neck(t: &mut Tool, from: f64) {
    t.slab(&[(from, 8.0), (120.0, 7.0), (120.0, -7.0), (from, -8.0)], BOARD)
        .flat();
    for x in [70.0, 86.0, 101.0].into_iter().filter(|&x| x > from) {
        t.rod((x, -6.5), (x, 6.5), 1.3, BRASS).flat();
    }
    for (x, y) in [(125.0, 14.5), (134.0, 15.5), (143.0, 15.0)] {
        t.dot((x, y), 4.0, CREAM).dot((x, -y), 4.0, CREAM);
    }
    t.slab(
        &[
            (118.0, 7.0),
            (124.0, 11.0),
            (146.0, 12.5),
            (151.0, 7.0),
            (151.0, -7.0),
            (146.0, -12.5),
            (124.0, -11.0),
            (118.0, -7.0),
        ],
        RIM,
    );
}

/// A guitar with somebody's ball stuck in it, its neck `toward` some way through the air: the torn wood lies against the ball in
/// front.
fn collar(fx: &mut Fx, (mid, r): (P3, f64), toward: P3, seed: u32) {
    guitar(fx, behind(mid, 26.0), toward, 1.26 * r / MID, true);
    let mut t = Tool::sized(Place::facing(behind(mid, -24.0), 0.0), r / MID);
    for i in 0..13 {
        let d = |k: u64| dice(seed, 7 * i + k);
        let ang = (i as f64 + 0.6 * d(0)) * dmath::TAU / 13.0;
        let (wide, tip) = (0.13 + 0.12 * d(1), 27.0 + 11.0 * d(2));
        let at = |a: f64, r: f64| polar((0.0, 0.0), a, r);
        t.slab(
            &[
                at(ang - wide, 45.0),
                at(ang + 0.16 * (d(3) - 0.5), tip),
                at(ang + wide, 45.0),
            ],
            if i % 3 == 0 { HONEY } else { TORN },
        );
    }
    fx.tool(t);
}

/// Where its neck sticks out to while somebody wears it: up, on the side he stands on.
fn sticks_out(way: f64) -> P3 {
    let side = if dmath::cos(way) < -0.3 { -1.0 } else { 1.0 };
    (0.8 * side, 0.0, 0.6)
}

fn worn(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    if it.last("swing", b + 0.4).is_some() {
        return;
    }
    let Some((mid, r)) = s.ball(on).filter(|_| b >= 0.0) else {
        return;
    };
    let gone = b - it.goes;
    if gone > 0.0 {
        // it slips down and falls to pieces on the boards
        let (foot, seed) = ((mid.0, mid.1), it.id * 17 + 3);
        pieces(fx, s, up(foot, 40.0), gone, 0.55, seed);
        return;
    }
    let me = s.foot_at(it.by, it.from);
    let way = angle((mid.0, mid.1), me);
    let hit = (dmath::cos(way), dmath::sin(way), 0.21);
    let toward = between(hit, sticks_out(way), spring(seg(b, 0.2, 1.1)));
    let wobble = 0.05 * wave(0.5 * b) * seg(b, 1.0, 1.5);
    let toward = (toward.0, toward.1, toward.2 + wobble);
    collar(fx, (mid, r), toward, it.id);
}

/// When he pulls it out, and when it comes down.
const PULLS: f64 = -2.0;
const DOWN: f64 = -0.34;

/// How he holds it: the angle over his shoulder toward whom he hits, in radians: over PI / 2 is behind him.
fn shoulders(b: f64) -> f64 {
    let back = lerp(3.9, 2.45, eo(seg(b, PULLS, PULLS + 0.7))) + 0.2 * eo(seg(b, -0.9, DOWN));
    lerp(back, -0.21, ei(seg(b, DOWN, 0.0)))
}

/// From him to the one he hits: how far, and which way.
fn from_him(s: &Scene, p: &Played, foe: usize) -> (f64, f64) {
    let (me, to) = (s.at(p.at), s.foot_at(foe, p.one));
    (dist(me, to), angle(me, to))
}

fn smashes(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(foe) = p.foe() else { return Body::SAME };
    if who == foe {
        let k = hop(b, 0.0, 0.5);
        return Body {
            squash: (1.0 + 0.24 * k, 1.0 - 0.3 * k),
            ..Body::SAME
        };
    }
    if who != p.who {
        return Body::SAME;
    }
    // he needs an arm's length: a leap forward, or a hop back
    let (d, way) = from_him(s, p, foe);
    let (goes, back) = (ei(seg(b, -0.55, 0.0)), eo(seg(b, 0.45, 1.0)));
    let to = polar((0.0, 0.0), way, (d - ARM - 8.0) * (goes - back));
    let lean = -15.0 * seg(b, PULLS, -0.7) + 33.0 * ei(seg(b, DOWN, 0.0)) - 18.0 * eo(seg(b, 0.3, 0.9));
    Body {
        by: (to.0, to.1, 46.0 * hop(b, -0.55, 0.0) + 26.0 * hop(b, 0.45, 1.0)),
        roll: lean * dmath::cos(way),
        ..Body::SAME
    }
}

/// He pulls it out from behind his back, and breaks it over a head.
fn smash(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let (mid, (_, way)) = (s.mid(p.who), from_him(s, p, foe));
    let hand = moved(mid, (10.0 * dmath::cos(way), 10.0 * dmath::sin(way), 30.0));
    if (PULLS..0.0).contains(&b) {
        let (e, size) = (shoulders(b), 0.3 + 0.7 * eo(seg(b, PULLS, PULLS + 0.6)));
        let (out, high) = (dmath::cos(e), dmath::sin(e));
        let to = (out * dmath::cos(way), out * dmath::sin(way), high);
        let arm = ARM * size;
        let at = moved(hand, (arm * to.0, arm * to.1, arm * to.2));
        // (behind his back it is behind him)
        let at = if b < -0.8 { behind(at, 50.0) } else { at };
        guitar(fx, at, (-to.0, -to.1, -to.2), size, false);
        if b > DOWN {
            let old: Vec<P3> = (0..=8)
                .map(|i| {
                    let e = shoulders(b - 0.16 * f64::from(8 - i) / 8.0);
                    let out = 1.15 * arm * dmath::cos(e);
                    let there = polar((hand.0, hand.1), way, out);
                    up(there, hand.2 + 1.15 * arm * dmath::sin(e))
                })
                .collect();
            fx.trail(&old, 70.0, HONEY, 0.5);
        }
    }
    if (PULLS + 0.2..0.32).contains(&b) {
        fist(fx, hand, 0.0);
    }
    let (age, seed) = (b * s.beat, p.sn);
    let top = s.top(foe);
    let hit = moved(top, (-18.0 * dmath::cos(way), 0.0, 4.0));
    fx.blow(hit, None, AMBER, 1.35, age, seed.into());
    fx.chips(hit, None, age, 1.0, 12, 330.0, HONEY, u64::from(seed) + 5);
    snapped_strings(fx, s.mid(foe), b, seed);
    // a sock was in it
    let (from, to) = (s.mid(foe), s.foot(foe));
    let side = if dmath::cos(way) < -0.3 { -1.0 } else { 1.0 };
    let fall = Throw::new(
        moved(from, (20.0 * side, 10.0, 0.0)),
        (to.0 + 34.0 * side, to.1 + 46.0, 8.0),
        54.0,
    );
    let there = seg(b, 0.05, 0.2) * (1.0 - seg(b, 2.2, 2.6));
    if there > 0.0 {
        let u = seg(b, 0.1, 0.75);
        let land = 0.35 * hop(b, 0.75, 1.0);
        let at = up((fall.at(u).0, fall.at(u).1), fall.at(u).2 + 14.0 * land);
        sock(fx, Place::facing(at, side * lerp(-2.9, 0.2, u)), there);
    }
}

/// A green sock, about 70 high, its toes to the right.
fn sock(fx: &mut Fx, place: Place, size: f64) {
    const GREEN: V3 = [52.0, 170.0, 92.0];
    let mut t = Tool::sized(place, size);
    t.taper(&[(-8.0, 38.0), (-8.0, 0.0)], 12.0, 13.0, GREEN)
        .taper(&[(-8.0, -2.0), (22.0, -9.0)], 13.5, 11.5, GREEN)
        .dot((24.0, -9.5), 10.5, CREAM)
        .dot((-13.0, -6.0), 8.0, CREAM)
        .slab(&[(-20.5, 24.0), (4.5, 24.0), (4.5, 17.0), (-20.5, 17.0)], CREAM)
        .flat()
        .rod((-19.0, 41.0), (3.0, 41.0), 6.0, CREAM);
    fx.tool(t);
}

/// Its strings fly up from `at` as they snap.
fn snapped_strings(fx: &mut Fx, at: P3, b: f64, seed: u32) {
    let Some(u) = after(b, 0.0, 0.9) else { return };
    for i in 0..4 {
        let d = |k: u64| dice(seed, 300 + 10 * i + k);
        let way = -0.35 + 0.9 * i as f64 + 0.4 * d(0);
        let (long, a) = (120.0 * eo(2.0 * u) * (0.7 + 0.5 * d(1)), 1.0 - u);
        let pts: Vec<P3> = (0..=8)
            .map(|j| {
                let v = f64::from(j) / 8.0;
                let curl = 22.0 * v * wave(1.4 * v + 2.0 * u + d(2));
                (
                    at.0 + long * v * dmath::cos(way) + curl,
                    at.1,
                    at.2 + 30.0 + long * v * dmath::sin(way).abs() + 0.6 * curl,
                )
            })
            .collect();
        fx.trail(&pts, 5.0, CREAM, a);
    }
}

/// It bursts at `at`, `b` beats ago: the boards of its body and its long neck fly off, `hard` or not, and lie there a moment.
fn pieces(fx: &mut Fx, s: &Scene, at: P3, b: f64, hard: f64, seed: u32) {
    const LASTS: f64 = 1.7;
    if !(0.0..LASTS).contains(&b) {
        return;
    }
    let left = 1.0 - ei(seg(b, LASTS - 0.45, LASTS));
    for i in 0..9 {
        let d = |k: u64| dice(seed, 20 + 11 * i + k);
        let way = (i as f64 + 0.8 * d(0)) * dmath::TAU / 9.0;
        let far = hard * (80.0 + 90.0 * d(1));
        let to = polar((at.0, at.1), way, far);
        let fly = Throw::new(at, up(to, 6.0), hard * (70.0 + 70.0 * d(2))).in_view(s, 20.0);
        let u = seg(b, 0.0, 0.7 + 0.25 * d(3));
        let roll = dmath::TAU * (d(4) + 1.6 * u * (d(5) - 0.5).signum());
        let (long, wide) = (18.0 + 16.0 * d(6), 8.0 + 7.0 * d(7));
        let mut t = Tool::sized(Place::facing(fly.at(u), roll), left);
        let col = [HONEY, AMBER, BROWN][(i % 3) as usize];
        t.slab(
            &[
                (-long, -0.5 * wide),
                (-0.7 * long, wide),
                (0.3 * long, 0.7 * wide),
                (long, 0.9 * wide),
                (0.6 * long, 0.0),
                (0.9 * long, -wide),
                (-0.2 * long, -0.7 * wide),
            ],
            col,
        )
        .slab(&[(0.3 * long, 0.7 * wide), (long, 0.9 * wide), (0.6 * long, 0.0)], TORN);
        fx.tool(t);
    }
    // the neck is the last to come down
    let side = if dice(seed, 9) < 0.5 { -1.0 } else { 1.0 };
    let to = (at.0 + 110.0 * side * hard, at.1 + 30.0, 10.0);
    let fly = Throw::new(moved(at, (0.0, 0.0, 20.0)), to, 170.0 * hard).in_view(s, 40.0);
    let u = seg(b, 0.0, 1.0);
    let place = Place::facing(fly.at(u), side * (0.6 + 1.5 * dmath::TAU * u));
    let mut t = Tool::sized(place.moved(place.point((-98.0, 0.0))), left);
    t.slab(
        &[(56.0, 0.0), (46.0, 8.0), (62.0, 7.0), (62.0, -7.0), (50.0, -8.0)],
        TORN,
    );
    neck(&mut t, 58.0);
    fx.tool(t);
}

/// Where the one he swings is, against where it stands: how far from him, at which angle, and how high.
fn on_its_round(s: &Scene, p: &Played, b: f64, foe: usize) -> P3 {
    let (d, way) = from_him(s, p, foe);
    let u = seg(b, -ROUND, 0.0);
    let k = eo(seg(b, -1.2, -0.7)) * (1.0 - ei(seg(b, -0.2, 0.0)));
    let (me, home) = (s.at(p.at), polar(s.at(p.at), way, d));
    let at = polar(me, way + dmath::TAU * u, lerp(d, OUT, k));
    (at.0 - home.0, at.1 - home.1, 30.0 * k)
}

fn goes_round(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(foe) = p.told("swing").map(|t| t.who[0]) else {
        return Body::SAME;
    };
    let ((_, way), u) = (from_him(s, p, foe), seg(b, -ROUND, 0.0));
    let now = way + dmath::TAU * u;
    if who == foe {
        let k = hop(b, 0.0, 0.5);
        return Body {
            by: if b < 0.0 {
                on_its_round(s, p, b, foe)
            } else {
                (0.0, 0.0, 0.0)
            },
            roll: 16.0 * dmath::cos(now) * hop(b, -1.0, 0.1),
            squash: (1.0 + 0.26 * k, 1.0 - 0.32 * k),
            ..Body::SAME
        };
    }
    if who == p.who {
        // he leans against it and turns with it
        let k = seg(b, -1.1, -0.8) * (1.0 - seg(b, -0.05, 0.4));
        let to = polar((0.0, 0.0), now, -14.0 * k);
        return Body {
            by: (to.0, to.1, 0.0),
            roll: -14.0 * k * dmath::cos(now),
            turn: if b < 0.0 { 360.0 * u } else { 0.0 },
            ..Body::SAME
        };
    }
    // whoever is in its way is knocked aside
    let Some(hit) = p.blows.iter().find(|h| h.who == who) else {
        return Body::SAME;
    };
    let k = hop(b, hit.b, hit.b + 0.6);
    let to = polar((0.0, 0.0), hit_way(p, way, hit.b), 40.0 * k);
    Body {
        by: (to.0, to.1, 34.0 * k),
        roll: 0.5 * to.0,
        ..Body::SAME
    }
}

/// Which way the one he swings goes at beat `b`: it started from him at the angle `way`.
fn hit_way(_: &Played, way: f64, b: f64) -> f64 {
    way + dmath::TAU * seg(b, -ROUND, 0.0) + dmath::PI / 2.0
}

/// By the neck once round, and what is left of the guitar.
fn once_round(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("swing").map(|t| t.who[0]) else {
        return;
    };
    let ((_, way), me) = (from_him(s, p, foe), s.mid(p.who));
    let now = way + dmath::TAU * seg(b, -ROUND, 0.0);
    if let Some((mid, r)) = s.ball(foe).filter(|_| (-ROUND - 0.4..0.0).contains(&b)) {
        let back = (me.0 - mid.0, me.1 - mid.1, me.2 + 14.0 - mid.2);
        let l = dist((mid.0, mid.1), (me.0, me.1)).max(1.0);
        let back = (back.0 / l, back.1 / l, back.2 / l);
        let toward = between(sticks_out(way + dmath::PI), back, eo(seg(b, -ROUND - 0.4, -ROUND)));
        collar(fx, (mid, r), toward, p.sn);
        if b > -ROUND - 0.15 {
            let hold = |far: f64| moved(up(polar((me.0, me.1), now, far), me.2), (0.0, 0.0, 14.0));
            fist(fx, hold(30.0), 0.0);
            fist(fx, hold(50.0), 0.0);
        }
        let from = (now - 1.9).max(way);
        if now - from > 0.1 {
            fx.blade(up((me.0, me.1), mid.2), OUT + 6.0, from, now - 0.12, 62.0, HONEY, 0.85);
            fx.streaks(mid, now + dmath::PI / 2.0, 90.0, 34.0, CREAM, 0.8);
        }
    }
    for (i, hit) in p.blows.iter().enumerate() {
        let (age, seed) = ((b - hit.b) * s.beat, p.sn * 9 + i as u32);
        if hit.who != foe {
            let ((x, y), to) = (s.at(p.at), s.foot_at(hit.who, p.one + hit.b * s.beat));
            let on = along((x, y), to, 0.75);
            let way = hit_way(p, way, hit.b);
            fx.blow(up(on, MID + 12.0), Some(way), GOLD, 0.95, age, seed.into());
        }
    }
    let (at, age) = (s.mid(foe), b * s.beat);
    fx.blow(moved(at, (0.0, 0.0, 30.0)), None, AMBER, 1.45, age, p.sn.into());
    fx.chips(at, None, age, 1.0, 14, 380.0, HONEY, p.sn.into());
    snapped_strings(fx, at, b, p.sn);
    pieces(fx, s, at, b, 1.0, p.sn);
}

// ---- NOT MINE

/// When he unscrews the glass, has it open and takes out what is in it, and shuts it again.
const OPENS: f64 = -2.3;
const LIFTS: f64 = -1.65;
const SHUTS: f64 = -1.1;
/// How big it is out of its ball.
const TAKEN: f64 = 1.75;
const STEEL: V3 = [196.0, 204.0, 222.0];

/// How near to that one he comes for it: how far he moves toward it.
fn comes_near(s: &Scene, p: &Played, b: f64, foe: usize) -> P3 {
    let (d, way) = from_him(s, p, foe);
    let k = eo(seg(b, -2.75, OPENS)) * (1.0 - eo(seg(b, 0.6, 1.1)));
    let to = polar((0.0, 0.0), way, (d - 96.0).max(0.0) * k);
    (to.0, to.1, 30.0 * (hop(b, -2.75, OPENS) + hop(b, 0.6, 1.1)))
}

fn takes_it(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(foe) = p.foe() else { return Body::SAME };
    if who == foe {
        // (its glass is drawn in two parts while it is open; from the big beat on it is robbed, as long as that lasts)
        let k = hop(b, 0.0, 0.5);
        return Body {
            hidden: (OPENS..SHUTS).contains(&b),
            empty: (SHUTS..0.0).contains(&b),
            squash: (1.0 + 0.3 * k, 1.0 - 0.36 * k),
            ..Body::SAME
        };
    }
    if who != p.who {
        return Body::SAME;
    }
    let (_, way) = from_him(s, p, foe);
    let shakes = 3.0 * wave(3.0 * b) * there(b, SHUTS, -0.5, 0.1);
    let lean = 10.0 * there(b, OPENS, LIFTS, 0.2) - 16.0 * seg(b, -0.5, -0.25) + 34.0 * ei(seg(b, -0.25, 0.0));
    Body {
        by: comes_near(s, p, b, foe),
        roll: shakes + (lean - 18.0 * eo(seg(b, 0.1, 0.6))) * dmath::cos(way),
        ..Body::SAME
    }
}

fn not_mine(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let ((me, on), (_, way)) = ((s.mid(p.who), s.mid(foe)), from_him(s, p, foe));
    if (OPENS..SHUTS).contains(&b) {
        jar(fx, s, b, foe, dmath::cos(way));
    }
    let toward = |far: f64, h: f64| up(polar((me.0, me.1), way, far), me.2 + h);
    let (high, back, hit) = (toward(44.0, 74.0), toward(-30.0, 104.0), bonk(on));
    if (LIFTS..0.0).contains(&b) {
        // out of the glass, upside down over his head, back, and down on it
        let (out, up_back, down) = (
            eo(seg(b, LIFTS, SHUTS)),
            eo(seg(b, -0.5, -0.25)),
            ei(seg(b, -0.24, 0.0)),
        );
        let shakes = there(b, SHUTS - 0.1, -0.5, 0.1);
        let at = between(between(between(on, high, out), back, up_back), hit, down);
        let at = moved(
            at,
            (7.0 * wave(3.0 * b) * shakes, 0.0, 9.0 * wave(3.0 * b + 0.25) * shakes),
        );
        let roll = 180.0 * eo(seg(b, LIFTS + 0.2, SHUTS + 0.1)) + 20.0 * wave(3.0 * b) * shakes
            - 60.0 * up_back * (1.0 - down);
        let size = lerp(1.0, TAKEN, eo(seg(b, LIFTS, SHUTS)));
        // (in its glass it is behind the front of it)
        let deep = if b < SHUTS - 0.1 { 2.0 } else { -20.0 };
        let page = Place::facing(behind(at, deep), 0.0);
        fx.card(Card::instrument(foe, page).size(size).roll(roll));
        if b > SHUTS - 0.25 {
            for x in [-1.0, 1.0] {
                let turn = roll * dmath::PI / 180.0;
                let (c, z) = (dmath::cos(turn), dmath::sin(turn));
                fist(fx, moved(at, (30.0 * x * c, 14.0, -30.0 * x * z)), 0.0);
            }
        }
    }
    // what falls out of it: nothing that he is looking for
    for i in 0..4_u32 {
        let d = |k: u64| dice(p.sn, 50 + 10 * u64::from(i) + k);
        let from = SHUTS + 0.12 + 0.13 * f64::from(i);
        let Some(u) = after(b, from, 1.5) else { continue };
        let start = moved(high, (30.0 * (d(0) - 0.5), 0.0, -26.0));
        let to = (high.0 + 100.0 * (d(1) - 0.5), high.1 + 30.0 + 40.0 * d(2), 8.0);
        let (fall, left) = (seg(u, 0.0, 0.45), 1.0 - ei(seg(u, 0.7, 1.0)));
        let at = Throw::new(start, to, 26.0).at(fall);
        let at = moved(at, (0.0, 0.0, 16.0 * hop(u, 0.45, 0.65)));
        if i % 2 == 0 {
            fx.note(at, 34.0 * left, mix(s.color(foe), WHITE, 0.35), 1.5 * fall);
        } else {
            let mut t = Tool::sized(Place::facing(at, 5.0 * fall), left);
            t.dot((0.0, 0.0), 10.0, BRASS)
                .metal()
                .dot((-3.2, 0.0), 1.8, INK)
                .dot((3.2, 0.0), 1.8, INK);
            fx.tool(t);
        }
    }
    let age = b * s.beat;
    fx.blow(
        moved(hit, (0.0, 0.0, -16.0)),
        None,
        mix(s.color(foe), GOLD, 0.4),
        1.4,
        age,
        p.sn.into(),
    );
}

/// Where it lands on the empty glass of its owner, whose middle is `on`.
fn bonk(on: P3) -> P3 {
    moved(on, (0.0, 0.0, 78.0))
}

/// A glass being opened like a jar: the lid is screwed off, held aside, and put back on. He stands to the left of it (`side` 1)
/// or to its right (-1).
fn jar(fx: &mut Fx, s: &Scene, b: f64, foe: usize, side: f64) {
    /// The rim's middle, how wide it is, and how flat it looks from above.
    const CUT: (f64, f64, f64) = (0.34, 0.877, 0.62);
    let on = s.mid(foe);
    let arc = |low: bool| {
        (0..=12).map(move |i| {
            let a = f64::from(i) * dmath::PI / 12.0;
            let y = CUT.2 * dmath::sin(a);
            (CUT.1 * dmath::cos(a), CUT.0 + if low { -y } else { y })
        })
    };
    let bowl: Vec<(f64, f64)> = [(-1.2, CUT.0), (-1.2, -1.2), (1.2, -1.2), (1.2, CUT.0)]
        .into_iter()
        .chain(arc(false))
        .collect();
    let lid: Vec<(f64, f64)> = [(-1.2, CUT.0), (-1.2, 1.2), (1.2, 1.2), (1.2, CUT.0)]
        .into_iter()
        .chain(arc(true))
        .collect();
    // it comes up with every turn, and then off to the far side
    let side = if side < -0.3 { -1.0 } else { 1.0 };
    let (screws, off) = (
        seg(b, OPENS, LIFTS),
        eo(seg(b, LIFTS - 0.05, LIFTS + 0.2)) * (1.0 - ei(seg(b, SHUTS - 0.2, SHUTS))),
    );
    let by = (
        52.0 * side * off,
        0.0,
        26.0 * screws * (1.0 - seg(b, SHUTS - 0.2, SHUTS)) + 40.0 * off,
    );
    let twist = 1.5 * dmath::TAU * screws;
    if b < LIFTS {
        fx.card(Card::instrument(foe, Place::facing(behind(on, 4.0), 0.0)));
    }
    fx.card(Card::glass(foe, Place::facing(on, 0.0)).only(&bowl));
    let rim = |at: P3| moved(at, (0.0, 0.0, 20.0));
    fx.ring3(rim(on), 37.0, 5.0, STEEL, 1.0);
    let top = moved(on, by);
    fx.card(Card::glass(foe, Place::facing(behind(top, -6.0), 0.6 * side * off)).only(&lid));
    if off < 0.05 {
        // its steel band with ridges, and both hands on it
        for i in 0..12 {
            let a = f64::from(i) * dmath::TAU / 12.0 + twist;
            if dmath::sin(a) > -0.1 {
                let at = up(polar((top.0, top.1), a, 38.0), top.2 + 22.0);
                let mut t = Tool::new(Place::facing(behind(at, -8.0), 0.0));
                t.rod((-5.0 * dmath::sin(a), 0.0), (5.0 * dmath::sin(a), 0.0), 6.5, STEEL)
                    .metal();
                fx.tool(t);
            }
        }
        let grips = 0.7 * wave(1.5 * screws * 2.0);
        for a in [grips, dmath::PI + grips] {
            let at = up(polar((top.0, top.1), a, 47.0), top.2 + 24.0);
            fist(fx, at, 0.0);
        }
    } else {
        fist(fx, moved(top, (20.0 * side, 6.0, 40.0)), 0.0);
    }
}

/// What he threw away, from the bonk on: over his shoulder, along the boards, and then it lies there and glows until its owner
/// has it back.
fn thrown(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    const LANDS: f64 = 0.8;
    let (Some(&on), Some(&q)) = (it.came.who.first(), it.came.sq.get(1)) else {
        return;
    };
    if b < 0.0 || !s.there(on) {
        return;
    }
    let (at, gone) = (s.at(q), b - it.goes);
    let from = bonk(s.mid_at(on, it.from));
    let way = angle((from.0, from.1), at);
    // it comes down before its square and skids onto it
    let down = polar(at, way, -46.0);
    let fly = Throw::new(from, up(down, 20.0), 150.0).in_view(s, 60.0);
    if b < LANDS {
        let u = seg(b, 0.06, LANDS);
        let hit = hop(b, 0.0, 0.2);
        let card = Card::instrument(on, Place::facing(behind(fly.at(u), -10.0), 0.0));
        fx.card(
            card.size(TAKEN)
                .roll(180.0 + 620.0 * u)
                .squash(1.0 + 0.4 * hit, 1.0 - 0.4 * hit),
        );
        if u > 0.05 {
            fx.trail(&fly.trail(u, 0.25), 34.0, mix(s.color(on), WHITE, 0.4), 0.5);
        }
        return;
    }
    let ring = s.ring(on);
    if gone < 0.0 {
        let skid = eo(seg(b, LANDS, LANDS + 0.6));
        let foot = along(down, at, skid);
        fx.dust(down, 46.0, seg(b, LANDS, LANDS + 0.7), it.id.into());
        if skid < 1.0 {
            fx.puff(up(foot, 8.0), 18.0, SMOKE, seg(b, LANDS, LANDS + 0.6), it.id.into());
        }
        let glows = seg(b, LANDS + 0.4, LANDS + 1.0);
        let pulse = 0.5 + 0.5 * wave(0.5 * b);
        fx.square(q, ring, glows * (0.3 + 0.3 * pulse));
        fx.pool(at, 74.0, ring, glows * (0.5 + 0.4 * pulse));
        let high = 17.0 + 9.0 * glows * wave(0.5 * b).abs();
        let place = Place {
            at: up(foot, high),
            x: (1.0, 0.0, 0.0),
            y: (0.0, -0.88, 0.47),
        };
        let roll = 100.0 - 70.0 * skid;
        fx.card(Card::instrument(on, place).size(TAKEN).roll(roll));
        fx.glow(up(at, 26.0), 60.0, mix(ring, WHITE, 0.4), 0.3 * glows * pulse);
        let calls = (0.5 * b).fract();
        fx.ring3(up(at, 4.0), 34.0 + 34.0 * eo(calls), 6.0, ring, glows * (1.0 - calls));
        let twinkle = seg((0.5 * b).fract(), 0.0, 0.3);
        gleam(fx, up((at.0 + 24.0, at.1), 52.0), 20.0 * glows * bump(twinkle), 0.0);
        return;
    }
    // back into its ball, by itself if nobody came for it
    let u = seg(gone, 0.0, BACK);
    if u < 1.0 {
        let home = Throw::new(up(at, 20.0), s.mid(on), 60.0 + 0.3 * dist(at, s.foot(on)));
        let page = Place::facing(behind(home.at(u), -6.0), 0.0);
        fx.card(
            Card::instrument(on, page)
                .size(lerp(TAKEN, 1.0, ei(u)))
                .roll(30.0 + 330.0 * u),
        );
    }
    let age = (gone - BACK) * s.beat;
    fx.star(moved(s.mid(on), (0.0, 0.0, 30.0)), 40.0, ring, age, it.id.into());
    if let Some(u) = after(gone, BACK, 0.5) {
        fx.ring3(s.mid(on), 40.0 + 40.0 * eo(u), 6.0, mix(ring, WHITE, 0.5), 1.0 - u);
    }
}

/// How long it takes back into its ball.
const BACK: f64 = 0.3;

/// Its ball is empty: it looks down at itself, jumps, and trembles until it has it back.
fn robbed(it: &Stay, b: f64) -> Body {
    if b < 0.0 || b >= it.goes + BACK {
        let pop = hop(b, it.goes + BACK, it.goes + BACK + 0.4);
        return Body {
            squash: (1.0 + 0.12 * pop, 1.0 + 0.12 * pop),
            glow: 0.3 * pop,
            ..Body::SAME
        };
    }
    let looks = there(b, 0.35, 0.95, 0.15);
    let jumps = hop(b, 0.95, 1.25);
    let trembles = seg(b, 1.5, 2.0);
    Body {
        by: (0.0, 0.0, 34.0 * jumps),
        roll: 14.0 * looks * wave(1.67 * (b - 0.35)) + 3.0 * trembles * wave(2.0 * b),
        squash: (1.0 + 0.08 * looks - 0.08 * jumps, 1.0 - 0.12 * looks + 0.1 * jumps),
        ..Body::EMPTY
    }
}
