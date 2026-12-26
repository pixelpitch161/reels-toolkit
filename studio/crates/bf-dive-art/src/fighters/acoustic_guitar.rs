//! Acoustic Guitar, where's my pick?: guitars that break, a stranger's instrument over his shoulder, a giant finger, and a
//! whole sofa out of somebody else's ball. On top of his own head sits the red pick he is looking for, in all of it.

use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if p.slot != Slot::Low || !is_inside(p, b) {
        his_pick(fx, s, p.who, shakes_his_head(p, b));
    }
    match p.slot {
        Slot::Ability if p.told("swing").is_some() => once_round(fx, s, p, b),
        Slot::Ability => smash(fx, s, p, b),
        Slot::Lv2 => not_mine(fx, s, p, b),
        Slot::Lv3 => reaches_in(fx, s, p, b),
        Slot::Low => lost_pick(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if b >= 4.0 && b < it.goes {
        his_pick(fx, s, it.by, None);
    }
    match it.came.name.as_str() {
        "guitar" => worn(fx, s, it, b),
        "thrown" => thrown(fx, s, it, b),
        "finger" => lies_there(fx, s, it, b),
        _ => in_the_way(fx, s, it, b),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "thrown" if it.came.who.first() == Some(&who) => robbed(it, b),
        "finger" => squashed(s, it, b, who),
        _ => Body::SAME,
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let own = match p.slot {
        Slot::Ability if p.told("swing").is_some() => goes_round(s, p, b, who),
        Slot::Ability => smashes(s, p, b, who),
        Slot::Lv2 => takes_it(s, p, b, who),
        Slot::Lv3 => Body::SAME,
        Slot::Low => dives(s, p, b, who),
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
    let page = Place::facing(mid, 0.85);
    let place = page.moved(page.point((0.0, r + 21.0 * k)));
    a_pick(fx, place, 1.4 * k, RED_PICK);
    if let Some(u) = shakes {
        gleam(fx, place.point((4.0 * k, 16.0 * k)), 28.0 * bump(u) * k, 0.6 * u);
    }
}

/// A pick on `place`, its point down, 34 wide: flat, and with a note printed on it.
fn a_pick(fx: &mut Fx, place: Place, size: f64, col: V3) {
    const LINE: [(f64, f64); 15] = [
        (-8.0, 17.6),
        (0.0, 18.5),
        (8.0, 17.6),
        (14.6, 14.6),
        (17.0, 9.0),
        (15.0, 1.0),
        (10.4, -8.0),
        (5.0, -15.6),
        (1.6, -18.6),
        (-1.6, -18.6),
        (-5.0, -15.6),
        (-10.4, -8.0),
        (-15.0, 1.0),
        (-17.0, 9.0),
        (-14.6, 14.6),
    ];
    let inner = LINE.map(|(x, y)| (0.78 * x, 0.78 * y + 0.8));
    let mut t = Tool::sized(place, size);
    t.slab(&LINE, mix(col, INK, 0.3))
        .flat()
        .slab(&inner, col)
        .flat()
        .dot((-3.0, 1.0), 3.6, CREAM)
        .flat()
        .rod((-0.2, 1.0), (-0.2, 11.0), 1.3, CREAM)
        .flat()
        .rod((-0.2, 11.0), (6.0, 8.0), 1.6, CREAM)
        .flat();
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
    let to = polar((0.0, 0.0), hit_way(way, hit.b), 40.0 * k);
    Body {
        by: (to.0, to.1, 34.0 * k),
        roll: 0.5 * to.0,
        ..Body::SAME
    }
}

/// Which way the one he swings goes at beat `b`: it started from him at the angle `way`.
fn hit_way(way: f64, b: f64) -> f64 {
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
            let way = hit_way(way, hit.b);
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
    // (he holds it over both of them, where all of it is seen: `h` higher than his middle on the screen, if the ribbon with
    // the name leaves room for it)
    let held = |far: f64, h: f64| {
        let q = polar((me.0, me.1), way, far);
        let room = headroom(s, up(q, 0.0)) - me.2 - 92.0;
        up(q, me.2 + (h + q.1 - me.1).min(room).max(62.0))
    };
    let (high, back) = (held(40.0, 112.0), held(-30.0, 100.0));
    let side = stands_left(way);
    let (hit, struck) = bonk(on, side);
    if (LIFTS..0.0).contains(&b) {
        // out of the glass, upside down over his head, back over his shoulder, and down on its owner like a hammer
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
        // (its bell goes from below over his shoulder and then over his head)
        let wound = 180.0 - 135.0 * side;
        let roll = 180.0 * eo(seg(b, LIFTS + 0.2, SHUTS + 0.1)) + 20.0 * wave(3.0 * b) * shakes;
        let roll = lerp(lerp(roll, wound, up_back), struck, down);
        let size = lerp(1.0, TAKEN, eo(seg(b, LIFTS, SHUTS)));
        // (in its glass it is behind the front of it)
        let deep = if b < SHUTS - 0.1 { 2.0 } else { -50.0 };
        let page = Place::facing(behind(at, deep), 0.0);
        fx.card(Card::instrument(foe, page).size(size).roll(roll));
        if b > SHUTS - 0.25 {
            // he holds it on both sides, and then by its far end
            let turn = roll * dmath::PI / 180.0;
            let (c, z) = (dmath::cos(turn), dmath::sin(turn));
            for x in [-1.0, 1.0] {
                let (across, down) = (x * lerp(30.0, 13.0, up_back), 30.0 * up_back);
                let grip = (across * c + down * z, 0.0, across * z - down * c);
                fist(fx, behind(moved(at, grip), -46.0), 0.0);
            }
        }
    }
    // what falls out of it: nothing that he is looking for
    for i in 0..4_u32 {
        let d = |k: u64| dice(p.sn, 50 + 10 * u64::from(i) + k);
        let from = SHUTS + 0.1 + 0.13 * f64::from(i);
        let Some(u) = after(b, from, 1.1) else { continue };
        let start = moved(high, (16.0 * (d(0) - 0.5), 0.0, -54.0));
        let aside = [-0.35, 0.8, -0.95, 0.3][i as usize];
        let to = (high.0 + 72.0 * aside, high.1 + 56.0 + 18.0 * d(2), 16.0);
        let (fall, left) = (seg(u, 0.0, 0.5), 1.0 - ei(seg(u, 0.75, 1.0)));
        let at = Throw::new(start, to, 12.0).at(fall);
        let at = moved(at, (0.0, 0.0, 22.0 * hop(u, 0.5, 0.75)));
        let col = mix(s.color(foe), WHITE, 0.35);
        fx.note(at, 36.0 * left, col, aside * (0.5 + fall));
    }
    // (the star is behind what he hits with, so that one sees what that is)
    fx.blow(
        behind(moved(on, (-26.0 * side, 0.0, 34.0)), -30.0),
        None,
        mix(s.color(foe), GOLD, 0.4),
        1.4,
        b * s.beat,
        p.sn.into(),
    );
}

/// On which side of somebody he stands who is `way` from him: 1 to the left of that one, -1 to the right.
fn stands_left(way: f64) -> f64 {
    if dmath::cos(way) < -0.3 { -1.0 } else { 1.0 }
}

/// Where its middle is when it hits the empty glass of its owner, whose middle is `on`, from the left (`side` 1) or the right
/// (-1), and how it is turned: its bell on that one's head.
fn bonk(on: P3, side: f64) -> (P3, f64) {
    (moved(on, (-62.0 * side, 0.0, 70.0)), 180.0 - 315.0 * side)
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
    let him = it.came.sq.first().map_or(at, |&q| s.at(q));
    let owner = s.mid_at(on, it.from);
    let side = stands_left(angle(him, (owner.0, owner.1)));
    let (from, struck) = bonk(owner, side);
    let way = angle((from.0, from.1), at);
    // it comes down before its square and skids onto it
    let down = polar(at, way, -46.0);
    let fly = Throw::new(from, up(down, 20.0), 150.0).in_view(s, 84.0);
    if b < LANDS {
        // (it stays on that head for a moment)
        let u = seg(b, 0.14, LANDS);
        let hit = hop(b, 0.0, 0.2);
        let card = Card::instrument(on, Place::facing(behind(fly.at(u), lerp(-50.0, -10.0, u)), 0.0));
        let lies = 100.0 + 360.0 * side;
        fx.card(
            card.size(TAKEN)
                .roll(lerp(struck, lies, u))
                .squash(1.0 + 0.2 * hit, 1.0 - 0.2 * hit),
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

// ---- PRESS F

/// The giant hand, what is dark on it, and its nail.
const FINGER: V3 = [246.0, 176.0, 124.0];
const CREASE: V3 = [172.0, 88.0, 66.0];
const NAIL: V3 = [255.0, 208.0, 196.0];
/// How thick half a finger is, and how high its middle lies over whom it squashes.
const THICK: f64 = 38.0;
const LIES: f64 = 62.0;

/// The row it goes for: from where to where, and how far to the front.
struct Fret {
    x: (f64, f64),
    y: f64,
}

impl Fret {
    fn of(s: &Scene, squares: &[Sq]) -> Option<Fret> {
        let y = s.at(*squares.first()?).1;
        let far = |x: (f64, f64), q: &Sq| (x.0.min(s.at(*q).0 - 50.0), x.1.max(s.at(*q).0 + 50.0));
        Some(Fret {
            x: squares.iter().fold((f64::INFINITY, f64::NEG_INFINITY), far),
            y,
        })
    }
}

/// The stage is a neck with six strings from the back to the front. Each says how much of it is there, how far it swings, and
/// in what light.
fn strings(fx: &mut Fx, s: &Scene, b: f64, each: impl Fn(usize) -> (f64, f64, f64)) {
    const POINTS: usize = 11;
    let (wide, deep) = (s.geo.x1() - s.geo.x0, s.geo.depth());
    for i in 0..6 {
        let (there, swings, light) = each(i);
        if there <= 0.02 {
            continue;
        }
        let x = s.geo.x0 + wide * (i as f64 + 0.5) / 6.0;
        let col = if i < 3 {
            [226.0, 180.0, 116.0]
        } else {
            [222.0, 224.0, 236.0]
        };
        let r = if i < 3 { 3.6 } else { 2.8 };
        let pts: Vec<(P3, f64)> = (0..POINTS)
            .map(|j| {
                let v = j as f64 / (POINTS - 1) as f64;
                let off = swings * dmath::sin(dmath::PI * v) * wave(4.0 * b + 0.37 * i as f64);
                ((x + off, there * deep * v, 7.0), r)
            })
            .collect();
        fx.pipe(&pts, mix(col, WHITE, 0.5 * light.min(1.0)), 0.3);
        if light > 0.03 {
            let shine: Vec<P3> = pts.iter().map(|p| moved(p.0, (0.0, 0.0, 3.0))).collect();
            for part in shine.chunks(4) {
                fx.trail(part, 16.0, mix(col, WHITE, 0.4), 0.6 * light);
            }
        }
    }
}

/// The first finger of a giant left hand along `row`, its tip to the left, moved `by`; the rest of the hand is a fist beside the
/// stage.
fn giant_finger(fx: &mut Fx, row: &Fret, by: P3) {
    let (long, mid) = (0.5 * (row.x.1 - row.x.0), 0.5 * (row.x.0 + row.x.1));
    let at = (mid + by.0, row.y + by.1, LIES + by.2);
    let mut t = Tool::new(Place::along(behind(at, -34.0), 0.0));
    let (tip, root) = (-long - 14.0, long + 60.0);
    // the fist with three bent fingers toward us, the thumb, and a wrist in a sleeve
    let (light, dark) = (mix(FINGER, WHITE, 0.4), CREASE);
    let mut lump = |c: (f64, f64), rx: f64, ry: f64| {
        t.oval(c, rx, ry, dark)
            .oval((c.0, c.1 + 6.0), rx - 5.0, ry - 9.0, FINGER)
            .flat();
        t.oval((c.0 - 8.0, c.1 + 0.55 * ry), 0.55 * rx, 0.16 * ry, light).flat();
    };
    lump((root + 250.0, -16.0), 130.0, 60.0);
    lump((root + 84.0, 44.0), 74.0, 30.0);
    lump((root + 96.0, -26.0), 92.0, 88.0);
    for i in 0..3 {
        let k = f64::from(i);
        lump((root + 60.0 + 10.0 * k * k, -54.0 - 40.0 * k), 62.0, 25.0 - k);
    }
    t.slab(
        &[
            (root + 215.0, 62.0),
            (root + 460.0, 84.0),
            (root + 460.0, -110.0),
            (root + 215.0, -104.0),
        ],
        [66.0, 104.0, 168.0],
    )
    .flat();
    // the finger: how thick it is along it, with a joint after a third and one after two
    let half = |x: f64| {
        let u = (x - tip) / (root - tip);
        let joint = |at: f64| bump(seg(u, at - 0.09, at + 0.09));
        let round = seg(x, tip, tip + 34.0);
        THICK
            * (0.86 + 0.16 * u + 0.09 * joint(0.31) + 0.13 * joint(0.64))
            * (1.0 - (1.0 - round) * (1.0 - round)).sqrt()
    };
    let strip = |from: f64, a: f64, b: f64| -> Vec<(f64, f64)> {
        const N: usize = 30;
        let x = |i: usize| {
            let u = i as f64 / N as f64;
            lerp(tip + from, root + 40.0, 0.35 * u + 0.65 * u * u)
        };
        let up = (0..=N).map(|i| (x(i), a * half(x(i))));
        up.chain((0..=N).rev().map(|i| (x(i), b * half(x(i))))).collect()
    };
    t.slab(&strip(0.0, 1.0, -1.0), FINGER)
        .slab(&strip(0.0, 1.0, -1.0), dark)
        .flat()
        .slab(&strip(1.0, 0.97, -0.62), mix(FINGER, dark, 0.45))
        .flat()
        .slab(&strip(2.0, 0.95, -0.38), FINGER)
        .flat()
        .slab(&strip(60.0, 0.82, 0.5), light)
        .flat();
    for joint in [0.31, 0.64] {
        let x = lerp(tip, root, joint);
        t.oval(
            (x, 0.24 * THICK),
            23.0,
            0.5 * THICK,
            mix(FINGER, [255.0, 120.0, 100.0], 0.35),
        )
        .flat();
        for (dx, k) in [(-11.0, 0.7), (0.0, 1.0), (11.0, 0.7)] {
            let line = [
                (x + dx, 0.75 * THICK * k),
                (x + 1.5 * dx, 0.25 * THICK),
                (x + dx, -0.2 * THICK * k),
            ];
            t.taper(&line, 2.2, 1.6, dark).flat();
        }
    }
    // its nail, with a white end and a white moon
    let nail = |grown: f64, from: f64, to: f64| -> Vec<(f64, f64)> {
        let at = |a: f64| {
            let (x, y) = (dmath::cos(a), dmath::sin(a));
            let boxy = |v: f64| v.signum() * dmath::pow(v.abs(), 0.6);
            (
                (tip + 39.0 + (31.0 + grown) * boxy(x)).clamp(tip + from, tip + to),
                10.0 + (16.0 + grown) * boxy(y),
            )
        };
        (0..24).map(|i| at(f64::from(i) * dmath::TAU / 24.0)).collect()
    };
    t.slab(&nail(3.0, 0.0, 90.0), dark)
        .flat()
        .slab(&nail(0.0, 0.0, 90.0), NAIL)
        .flat()
        .slab(&nail(0.0, 0.0, 17.0), CREAM)
        .flat()
        .slab(&nail(-4.0, 58.0, 90.0), CREAM)
        .flat()
        .rod((tip + 26.0, 19.0), (tip + 50.0, 20.0), 2.6, WHITE)
        .flat();
    fx.tool(t);
}

/// The strings light up one after the other, the hand comes in from the side, and its first finger takes aim.
fn reaches_in(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(row) = p.told("finger").and_then(|t| Fret::of(s, &t.sq)) else {
        return;
    };
    if b < 0.0 {
        let lights = |i: usize| {
            let from = -3.4 + 0.2 * i as f64;
            let light = 1.0 - 0.75 * seg(b, from + 0.5, from + 1.4);
            (eo(seg(b, from, from + 0.6)), 0.0, light)
        };
        strings(fx, s, b, lights);
        let u = eo(seg(b, -2.4, -1.0));
        if u > 0.0 {
            let mid = 0.5 * (row.x.0 + row.x.1);
            let most = (headroom(s, (mid, row.y, 0.0)) - LIES - THICK).clamp(30.0, 80.0);
            let aims = 0.12 * wave(1.0 * b) + 0.2 * eo(seg(b, -0.6, -0.3));
            let high = most * (0.8 + aims) * (1.0 - ei(seg(b, -0.26, 0.0)));
            giant_finger(fx, &row, ((row.x.1 - row.x.0 + 160.0) * (1.0 - u), 0.0, high));
            // its shadow says where
            let (dark, x0) = (0.34 * u, lerp(row.x.1, row.x.0, u));
            for (wide, a) in [(74.0, 0.5), (52.0, 0.5)] {
                let y = row.y - 0.5 * wide;
                fx.floor().rrect(x0, y, row.x.1 - x0, wide, 20.0, INK, a * dark);
            }
        }
        return;
    }
    // everything shakes, and dust flies out along it
    let (age, seed) = (b * s.beat, u64::from(p.sn));
    fx.stage(Moved::up(-13.0 * hop(b, 0.0, 0.3)));
    let n = ((row.x.1 - row.x.0) / 62.0) as u32;
    for i in 0..n {
        let x = row.x.0 + 62.0 * (f64::from(i) + 0.5);
        let d = dice(p.sn, 70 + u64::from(i));
        let out = 30.0 + 34.0 * eo(seg(b, 0.0, 0.8));
        let at = (x + 30.0 * (d - 0.5), row.y + out, 10.0 + 12.0 * d);
        fx.puff(
            at,
            24.0 + 10.0 * d,
            SMOKE,
            seg(b, 0.0, 0.9 + 0.3 * d),
            seed + u64::from(i),
        );
    }
    for (i, hit) in p.blows.iter().enumerate() {
        let (x, y) = s.foot(hit.who);
        fx.blow((x, y + 12.0, 44.0), None, GOLD, 1.25, age, seed + 7 * i as u64);
        if let Some(u) = after(b, 0.0, 0.7) {
            fx.shock((x, y), 110.0, u, SMOKE);
        }
    }
    strums(fx, s, p.who, b, 0.3, p.sn);
}

/// His fist goes once across the strings before him, from beat `at` on.
fn strums(fx: &mut Fx, s: &Scene, who: usize, b: f64, at: f64, seed: u32) {
    let (x, y) = s.foot(who);
    if let Some(u) = after(b, at - 0.25, 0.6) {
        let hand = (x + lerp(-62.0, 62.0, eo(u)), y + 34.0, 16.0 + 40.0 * (1.0 - bump(u)));
        fist(fx, hand, 0.5);
        fx.streaks(hand, 0.0, 60.0 * bump(u), 14.0, CREAM, 0.7);
    }
    fx.star((x, y + 34.0, 18.0), 30.0, CREAM, (b - at) * s.beat, seed.into());
}

/// How long the hand takes to be gone.
const LEAVES: f64 = 1.3;

/// It lies there. He strums, and it only buzzes; it trembles, and sweats. With the next strum it rings, and the hand goes.
fn lies_there(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(row) = Fret::of(s, &it.came.sq).filter(|_| b >= 0.0) else {
        return;
    };
    let (gone, rings) = (b - it.goes, it.last("strum", b).is_some());
    // the strings: dull and short the first time, bright and wide the second
    let buzz = after(b, 0.3, 1.6).map_or(0.0, |u| (1.0 - u) * (1.0 - u));
    let ring = if rings {
        after(gone, 0.0, 1.8).map_or(0.0, |u| 1.0 - u)
    } else {
        0.0
    };
    let left = 1.0 - seg(gone, 1.2, 1.8);
    strings(fx, s, b, |i| {
        let one = 0.75 + 0.25 * dice(it.id, i as u64);
        let swings = 5.0 * buzz * one * wave(7.0 * b + 0.2 * i as f64) + 15.0 * ring * one;
        (eo(left), swings, 0.12 + 0.9 * ring)
    });
    if gone < LEAVES {
        // it presses a little harder, and is off
        let off = ei(seg(gone, 0.3, LEAVES));
        let press = 9.0 * hop(gone, -0.15, 0.4);
        let tired = seg(b, 0.8, 2.2) * (1.0 - seg(gone, -0.1, 0.1));
        let shake = tired * (1.0 + 0.8 * seg(gone, -2.0, 0.0));
        let by = (
            1.8 * shake * wave(3.7 * b) + 900.0 * off,
            0.0,
            1.6 * shake * wave(4.3 * b) - press + 150.0 * eo(seg(gone, 0.3, 0.9)) + 7.0 * hop(b, 0.0, 0.3),
        );
        giant_finger(fx, &row, by);
        if gone < 0.0 {
            sweats(fx, s, &row, b);
        }
    }
    let (me, seed) = (it.by, it.id);
    if buzz > 0.05 {
        // a string that is not pressed right rattles
        for i in 0..6_u32 {
            let x = lerp(s.geo.x0, s.geo.x1(), (f64::from(i) + 0.5) / 6.0);
            if x > row.x.0 && x < row.x.1 && dice(seed, 60 + u64::from(i)) < 0.75 {
                let (p, q) = ((x - 26.0, row.y + 58.0, 18.0), (x + 26.0, row.y + 70.0, 14.0));
                let flick = (b * 12.0).floor() as u64 + u64::from(i) * 7;
                fx.bolt(&[p, q], 9.0 * buzz, [236.0, 214.0, 120.0], buzz.min(1.0), flick);
            }
        }
    }
    if rings {
        if s.there(me) {
            strums(fx, s, me, gone, 0.0, seed);
        }
        for i in 0..7_u32 {
            let d = |k: u64| dice(seed, 90 + 10 * u64::from(i) + k);
            let Some(u) = after(gone, 0.08 * f64::from(i), 1.5) else {
                continue;
            };
            let x = lerp(s.geo.x0, s.geo.x1(), (f64::from(i % 6) + 0.5) / 6.0);
            let y = lerp(0.2, 0.9, d(0)) * s.geo.depth();
            let at = (x + 18.0 * wave(0.6 * u + d(1)), y, 20.0 + 130.0 * eo(u));
            let k = seg(u, 0.0, 0.15) * (1.0 - ei(seg(u, 0.6, 1.0)));
            fx.note(at, 44.0 * k, [GOLD, CREAM][(i % 2) as usize], 0.25 * wave(u + d(2)));
        }
        for hit in it.all("strum").flat_map(|t| &t.who) {
            let (x, y) = s.foot(*hit);
            fx.blow(
                (x, y + 24.0, 34.0),
                None,
                GOLD,
                0.9,
                gone * s.beat,
                u64::from(seed) + *hit as u64,
            );
        }
    }
}

/// It is hard work: a fat drop swells on the finger, runs down it, and splashes, every three beats.
fn sweats(fx: &mut Fx, s: &Scene, row: &Fret, b: f64) {
    const DROP: V3 = [140.0, 214.0, 255.0];
    let round = ((b - 0.7) / 3.0).floor();
    if round < 0.0 {
        return;
    }
    let since = b - 0.7 - 3.0 * round;
    let x = lerp(row.x.0, row.x.1, if round as i64 % 2 == 0 { 0.42 } else { 0.66 });
    let (y, top) = (row.y + 44.0, LIES + 40.0);
    let (grows, runs) = (eo(seg(since, 0.0, 0.9)), ei(seg(since, 1.0, 1.7)));
    let at = (x, y, lerp(top, 6.0, runs));
    if since < 1.7 {
        let r = 13.0 * grows;
        let mut t = Tool::new(Place::facing(at, 0.0));
        t.taper(&[(0.0, 1.9 * r), (0.0, 0.0)], 0.12 * r, r, DROP)
            .dot((0.0, 0.0), r, DROP)
            .dot((-0.32 * r, 0.2 * r), 0.32 * r, WHITE)
            .flat();
        if r > 2.0 {
            fx.tool(t);
        }
    }
    fx.splash(
        (x, y, 8.0),
        (since - 1.7) * s.beat,
        0.5,
        9,
        190.0,
        DROP,
        3 + round as u64,
    );
}

/// Whoever is under it bulges out to the front, and springs up again when it lifts.
fn squashed(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(row) = Fret::of(s, &it.came.sq).filter(|_| b >= 0.0) else {
        return Body::SAME;
    };
    let ((x, y), gone) = (s.foot(who), b - it.goes);
    if x < row.x.0 || x > row.x.1 {
        return Body::SAME;
    }
    let under = 1.0 - seg((y - row.y).abs(), 12.0, 40.0);
    let k = under * eo(seg(b, 0.0, 0.08)) * (1.0 - spring(seg(gone, 0.35, 1.1)));
    let more = 0.12 * hop(b, 0.0, 0.35) + 0.1 * hop(gone, -0.1, 0.35);
    let squirms = 0.03 * wave(1.5 * b + 0.3 * who as f64) * seg(b, 0.5, 1.0);
    Body {
        by: (0.0, 32.0 * k, 0.0),
        squash: (1.0 + k * (0.32 + more + squirms), 1.0 - k * (0.38 + more + squirms)),
        ..Body::SAME
    }
}

// ---- LOST PICK

/// When he jumps, when he is in there, and how long after the last thing he comes out.
const JUMPS: f64 = -2.55;
const IN: f64 = -2.0;
const OUT_AGAIN: f64 = 0.12;
const SOFA: V3 = [66.0, 166.0, 92.0];
const LEATHER: V3 = [142.0, 78.0, 38.0];

/// When the last thing came out of there: the sofa, or what was the end of that ball.
fn the_last(p: &Played) -> f64 {
    p.told.iter().map(|t| t.b).fold(IN, f64::max)
}

/// Whether he is in somebody's ball.
fn is_inside(p: &Played, b: f64) -> bool {
    (IN..the_last(p) + OUT_AGAIN).contains(&b)
}

fn dives(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(foe) = p.foe() else { return Body::SAME };
    let out = the_last(p) + OUT_AGAIN;
    if who == p.who {
        if is_inside(p, b) {
            return Body::HIDDEN;
        }
        // head first in, out at the top again, and home
        let ((d, way), top) = (from_him(s, p, foe), 2.0 * MID - 8.0);
        let over = |k: f64, h: f64| {
            let to = polar((0.0, 0.0), way, d * k);
            (to.0, to.1, h)
        };
        if b < out {
            let u = seg(b, JUMPS, IN);
            return Body {
                by: over(eo(u), 150.0 * u * (1.35 - u) + 20.0 * bump(u)),
                roll: 180.0 * ei(seg(u, 0.2, 0.95)) * if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 },
                scale: 1.0 - 0.35 * seg(u, 0.75, 1.0),
                ..Body::SAME
            };
        }
        let (rises, home) = (eo(seg(b, out, out + 0.3)), seg(b, out + 0.75, out + 1.15));
        let most = (headroom(s, up(s.foot_at(foe, s.t), 0.0)) - 2.0 * MID - 14.0).max(40.0);
        let mut body = Body {
            by: over(
                1.0 - home,
                (top + 26.0).min(most) * rises * (1.0 - home) + 4.0 * most.min(60.0) * home * (1.0 - home),
            ),
            scale: 0.6 + 0.4 * rises,
            ..Body::SAME
        };
        if home >= 1.0 {
            body = Body::SAME;
        }
        return body;
    }
    if who != foe {
        return Body::SAME;
    }
    // he rummages about in it, and what comes next is always bigger
    let mut wide = 0.0;
    for t in &p.told {
        let much = match t.name.as_str() {
            "dives" => 0.16,
            "boot" => 0.12,
            "lamp" => 0.2,
            _ => 0.0,
        };
        wide += much * hop(b, t.b - 0.12, t.b + 0.3);
    }
    let stuck = if p.told("sofa").is_some() {
        seg(b, -0.62, -0.05) * (1.0 - seg(b, 0.0, 0.06))
    } else {
        0.0
    };
    let after = hop(b, 0.0, 0.5);
    let shivers = if is_inside(p, b) { 1.0 } else { 0.0 };
    Body {
        roll: shivers * (3.5 * wave(2.0 * b) + 2.0 * stuck * wave(6.0 * b)),
        squash: (
            1.0 + wide + 0.42 * stuck - 0.2 * after,
            1.0 - 0.7 * wide + 0.24 * stuck + 0.14 * after,
        ),
        ..Body::SAME
    }
}

/// His legs stick out of the ball under `top` and kick: white socks in sandals.
fn legs(fx: &mut Fx, top: P3, b: f64, side: f64, k: f64) {
    const SOCK: V3 = [252.0, 244.0, 226.0];
    let mut t = Tool::sized(Place::facing(behind(top, -6.0), 0.04 * wave(b)), 1.15 * k);
    t.oval((0.0, -6.0), 27.0, 11.0, INK);
    for (i, x) in [-1.0, 1.0].into_iter().enumerate() {
        let kick = wave(1.5 * b + 0.5 * i as f64);
        let knee = (13.0 * x + 5.0 * kick, 20.0);
        let heel = (17.0 * x + 15.0 * kick, 45.0 + 3.0 * kick * x);
        t.taper(&[(10.0 * x, -8.0), knee], 8.0, 7.5, SKIN)
            .rod(
                (knee.0, knee.1 - 3.0),
                (knee.0 + 0.2 * (heel.0 - knee.0), knee.1 + 2.0),
                9.5,
                SOCK,
            )
            .taper(&[knee, heel], 8.5, 9.0, SOCK);
        // the foot, sole up, in its sandal
        let tilt = 0.25 * kick;
        let at = |a: f64, h: f64| (heel.0 + side * (a - 0.4 * tilt * h), heel.1 + h + a * tilt);
        t.taper(&[at(0.0, 2.0), at(24.0, 2.0)], 9.5, 8.5, SOCK)
            .slab(
                &[at(-11.0, 10.0), at(35.0, 10.0), at(35.0, 18.0), at(-11.0, 18.0)],
                LEATHER,
            )
            .rod(at(6.0, -8.0), at(4.0, 11.0), 3.4, LEATHER)
            .rod(at(23.0, -7.0), at(21.0, 11.0), 3.4, LEATHER);
    }
    fx.tool(t);
}

/// What he finds in there.
#[derive(Clone, Copy)]
enum Find {
    Boot,
    Sandwich,
    Lamp,
    Bicycle,
}

impl Find {
    fn draw(self, fx: &mut Fx, place: Place, size: f64) {
        if size < 0.05 {
            return;
        }
        let mut t = Tool::sized(place, size);
        match self {
            Find::Boot => {
                t.slab(&[(-26.0, -28.0), (38.0, -28.0), (38.0, -18.0), (-26.0, -18.0)], INK)
                    .taper(&[(-10.0, 32.0), (-10.0, -6.0)], 14.0, 15.0, LEATHER)
                    .taper(&[(-10.0, -8.0), (22.0, -11.0)], 14.0, 12.0, LEATHER)
                    .rod((-22.0, 36.0), (2.0, 36.0), 5.0, mix(LEATHER, WHITE, 0.45));
                for y in [2.0, 11.0, 20.0] {
                    t.rod((0.0, y), (9.0, y - 2.0), 2.4, GOLD);
                }
            }
            Find::Sandwich => {
                t.slab(
                    &[(-33.0, -20.0), (33.0, -20.0), (35.0, -8.0), (-35.0, -8.0)],
                    [214.0, 146.0, 76.0],
                )
                .slab(
                    &[(-37.0, -8.0), (37.0, -8.0), (37.0, -1.0), (-37.0, -1.0)],
                    [246.0, 150.0, 150.0],
                )
                .slab(
                    &[
                        (-35.0, 5.0),
                        (35.0, 5.0),
                        (30.0, -2.0),
                        (20.0, -15.0),
                        (10.0, -2.0),
                        (-33.0, -2.0),
                    ],
                    [255.0, 214.0, 60.0],
                );
                for i in 0..6 {
                    t.dot((-32.0 + 12.8 * f64::from(i), 7.0), 7.5, [112.0, 204.0, 74.0]);
                }
                t.taper(
                    &[(-26.0, 19.0), (0.0, 23.0), (26.0, 19.0)],
                    11.0,
                    11.0,
                    [230.0, 166.0, 92.0],
                );
            }
            Find::Lamp => {
                const STAND: V3 = [120.0, 96.0, 150.0];
                t.rod((0.0, -46.0), (0.0, 24.0), 4.0, STAND)
                    .oval((0.0, -48.0), 23.0, 8.0, STAND)
                    .slab(
                        &[(-34.0, 12.0), (34.0, 12.0), (19.0, 52.0), (-19.0, 52.0)],
                        [255.0, 196.0, 84.0],
                    )
                    .rod((-32.0, 14.0), (32.0, 14.0), 3.0, WHITE)
                    .rod((-18.0, 51.0), (18.0, 51.0), 3.0, WHITE);
                fx.glow(place.point((0.0, 20.0 * size)), 70.0 * size, [255.0, 214.0, 120.0], 0.6);
            }
            Find::Bicycle => {
                const FRAME: V3 = [74.0, 178.0, 232.0];
                for x in [-38.0, 38.0] {
                    let rim = |i: usize| polar((x, -14.0), i as f64 * dmath::TAU / 14.0, 24.0);
                    for i in 0..14 {
                        t.rod(rim(i), rim(i + 1), 4.2, [52.0, 48.0, 64.0]);
                    }
                    for i in 0..3 {
                        let (p, q) = (rim(i * 2), rim(i * 2 + 7));
                        t.rod(p, q, 0.9, STEEL);
                    }
                }
                for (p, q) in [
                    ((-38.0, -14.0), (-4.0, -14.0)),
                    ((-38.0, -14.0), (-16.0, 20.0)),
                    ((-4.0, -14.0), (-16.0, 22.0)),
                    ((-4.0, -14.0), (28.0, 18.0)),
                    ((-15.0, 18.0), (28.0, 20.0)),
                    ((38.0, -14.0), (26.0, 30.0)),
                ] {
                    t.rod(p, q, 3.8, FRAME);
                }
                t.taper(&[(26.0, 30.0), (24.0, 38.0), (38.0, 40.0)], 3.4, 4.6, INK)
                    .taper(&[(-28.0, 27.0), (-8.0, 26.0)], 6.0, 3.6, LEATHER);
            }
        }
        fx.tool(t);
    }
}

/// How long before it hits somebody a thing leaves the ball.
const FLIES: f64 = 0.4;

/// A point of the floor.
type Foot = (f64, f64);

/// The best place near `from` for one more thing: `full` is where others lie.
fn room_for(s: &Scene, p: &Played, from: Foot, full: &[Foot]) -> Foot {
    let sofa = p.told("sofa").into_iter().flat_map(|t| &t.sq).map(|q| s.at(*q));
    let taken: Vec<Foot> = sofa.chain(full.iter().copied()).collect();
    let known = p.blows.iter().map(|h| h.who).chain([p.who]);
    let who: Vec<Foot> = known.map(|f| s.foot_at(f, p.one)).collect();
    let mut best = (f64::NEG_INFINITY, from);
    for (i, far) in [106.0, 150.0, 196.0].into_iter().enumerate() {
        for k in 0..20 {
            let at = polar(from, 0.3 + dmath::TAU * f64::from(k) / 20.0, far);
            if !s.geo.holds(at) {
                continue;
            }
            let clear = |of: &[Foot]| of.iter().map(|q| dist(*q, at)).fold(120.0, f64::min);
            let good = clear(&who) + clear(&taken) - 18.0 * i as f64;
            if good > best.0 + 0.01 {
                best = (good, at);
            }
        }
    }
    best.1
}

/// One thing after the other out of that ball, onto everybody near it.
fn throws(fx: &mut Fx, s: &Scene, p: &Played, b: f64, foe: usize) {
    let mut full: Vec<Foot> = Vec::new();
    for (round, (name, two, size)) in [
        ("boot", [Find::Boot, Find::Sandwich], 1.05),
        ("lamp", [Find::Lamp, Find::Bicycle], 1.2),
    ]
    .into_iter()
    .enumerate()
    {
        let Some(hit) = p.told(name).map(|t| t.b).filter(|hit| b >= hit - FLIES) else {
            continue;
        };
        let near = |h: &&bf_picture::dive::moves::Blow| (h.b - hit).abs() < 0.05 && h.who != foe;
        let others: Vec<usize> = p.blows.iter().filter(near).map(|h| h.who).collect();
        let (x, y) = s.foot_at(foe, p.one);
        for i in 0..others.len().max(2) {
            let seed = p.sn * 31 + 10 * round as u32 + i as u32;
            let what = two[i % 2];
            // whom it hits, and where it ends up: on the boards near by, in nobody's way
            let on = others.get(i).map(|&v| s.foot_at(v, p.one + hit * s.beat));
            let place = room_for(s, p, on.unwrap_or((x, y)), &full);
            full.push(place);
            let lies = up(place, if round == 0 { 30.0 } else { 44.0 });
            let from = up((x, y), 2.0 * MID + 10.0);
            let on = on.map(|foot| up(foot, 2.0 * MID));
            let spin = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (first, u) = (
                Throw::new(from, on.unwrap_or(lies), 130.0).in_view(s, 50.0),
                seg(b, hit - FLIES, hit),
            );
            let left = 1.0 - ei(seg(b, 1.5 + 0.2 * i as f64, 2.1 + 0.2 * i as f64));
            let mut at = first.at(u);
            let mut roll = spin * dmath::TAU * (1.0 - u) * 0.9;
            if b >= hit {
                let u = seg(b, hit, hit + 0.45);
                at = Throw::new(first.to, lies, 40.0).at(u);
                roll = spin * (0.12 + 0.5 * bump(u));
            }
            if u > 0.05 && u < 1.0 {
                fx.trail(&first.trail(u, 0.35), 22.0, SMOKE, 0.5);
            }
            what.draw(
                fx,
                Place::facing(behind(at, -12.0), roll),
                size * left * (0.5 + 0.5 * eo(2.0 * u)),
            );
            let age = (b - hit) * s.beat;
            match on {
                Some(top) => fx.blow(
                    moved(top, (0.0, 0.0, -6.0)),
                    None,
                    GOLD,
                    0.8 + 0.2 * round as f64,
                    age,
                    seed.into(),
                ),
                None => fx.dust((lies.0, lies.1), 44.0, seg(b, hit, hit + 0.7), seed.into()),
            }
        }
        let top = s.top(foe);
        let age = (b - hit) * s.beat;
        fx.star(
            moved(top, (0.0, 0.0, 6.0)),
            46.0 + 12.0 * round as f64,
            GOLD,
            age,
            p.sn.into(),
        );
        fx.flash(top, GOLD, 1.0, 100.0, age);
    }
}

fn lost_pick(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let (top, (_, way), seed) = (s.top(foe), from_him(s, p, foe), p.sn);
    let side = if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 };
    let last = the_last(p);
    if let Some(u) = after(b, IN, 0.5) {
        fx.ring3(top, 20.0 + 50.0 * eo(u), 8.0, WHITE, 1.0 - u);
    }
    fx.star(top, 44.0, s.color(foe), (b - IN) * s.beat, seed.into());
    // the sofa gets stuck on its way out
    let sofa = p.told("sofa");
    if let Some(u) = sofa.and_then(|_| after(b, -0.62, 0.62)) {
        let shove = 0.5 * u + 0.12 * wave(3.0 * u) * u;
        let at = moved(s.mid(foe), (-6.0 * side, -8.0, 6.0 + 52.0 * shove));
        a_sofa(fx, at, 180.0, 0.42 + 0.08 * u, -0.55 * side);
    }
    if is_inside(p, b) && s.there(foe) {
        let k = eo(seg(b, IN - 0.02, IN + 0.15)) * (1.0 - seg(b, last, last + OUT_AGAIN));
        let apart = if b > -0.62 && sofa.is_some() { 26.0 * side } else { 0.0 };
        legs(fx, moved(top, (apart, 0.0, 0.0)), b, side, k);
    }
    throws(fx, s, p, b, foe);
    if let Some(sofa) = sofa {
        let age = b * s.beat;
        fx.blow(
            moved(top, (0.0, 0.0, 10.0)),
            None,
            [150.0, 236.0, 140.0],
            1.6,
            age,
            seed.into(),
        );
        // white stuffing flies about
        cloud(fx, top, 96.0, 9, CREAM, seg(b, 0.0, 0.95), seed);
        for (i, hit) in p.blows.iter().filter(|h| h.b > -0.05 && h.who != foe).enumerate() {
            fx.blow(
                moved(s.top(hit.who), (0.0, 0.0, -8.0)),
                None,
                GOLD,
                1.0,
                age,
                u64::from(seed) + 40 + i as u64,
            );
        }
        if sofa.sq.is_empty() {
            // there is no room for it: over everybody's heads into the hall
            let u = seg(b, 0.0, 1.3);
            let (x, y) = s.foot(foe);
            let fly =
                Throw::new(up((x, y), 90.0), (x + 60.0 * side, s.geo.depth() + 330.0, -60.0), 200.0).in_view(s, 90.0);
            if u < 1.0 && b >= 0.0 {
                a_sofa(fx, fly.at(u), 180.0, 1.0 - 0.25 * u, side * 5.0 * u);
            }
        }
    }
    // out he comes, with a blue one
    let out = last + OUT_AGAIN;
    if b > out + 0.1 && b < 2.9 {
        let (me, u) = (s.mid(p.who), seg(b, 2.2, 2.9));
        let up_high = spring(seg(b, out + 0.1, out + 0.6));
        let hand = moved(
            me,
            (
                -46.0,
                10.0,
                lerp(0.0, 34.0, up_high) - 22.0 * seg(b, out + 1.0, out + 1.2),
            ),
        );
        let away = Throw::new(hand, (hand.0 - 110.0, hand.1 + 30.0, 6.0), 90.0);
        let at = if u > 0.0 {
            away.at(u)
        } else {
            moved(hand, (0.0, 0.0, 27.0))
        };
        let page = Place::facing(behind(at, -12.0), 0.2 + 9.0 * u);
        a_pick(fx, page, 1.15 * (1.0 - ei(u)), [66.0, 126.0, 240.0]);
        fist(fx, hand, 0.0);
    }
}

/// The sofa on its two squares, until two rounds are over. (Where the boards under it went apart, there are two armchairs.)
fn in_the_way(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    /// When it comes down.
    const DOWN: f64 = 0.6;
    let [from, a, z] = it.came.sq[..] else { return };
    if b < 0.0 {
        return;
    }
    let (a, z, gone) = (s.at(a), s.at(z), b - it.goes);
    if gone > 0.0 {
        let left = 1.0 - ei(seg(gone, 0.0, 0.35));
        let mid = along(a, z, 0.5);
        a_sofa(fx, up(mid, 0.0), 180.0, left, 0.0);
        cloud(fx, up(mid, 26.0), 96.0, 12, CREAM, seg(gone, 0.1, 1.2), it.id);
        return;
    }
    if (dist(a, z) - 100.0).abs() > 4.0 || (a.1 - z.1).abs() > 4.0 {
        a_sofa(fx, up(a, 0.0), 94.0, 1.0, 0.0);
        a_sofa(fx, up(z, 0.0), 94.0, 1.0, 0.0);
        return;
    }
    let to = along(a, z, 0.5);
    let u = seg(b, 0.0, DOWN);
    let side = if to.0 < s.at(from).0 { -1.0 } else { 1.0 };
    let fly = Throw::new(up(s.at(from), 2.0 * MID), up(to, 0.0), 120.0).in_view(s, 90.0);
    let bounce = 12.0 * hop(b, DOWN, DOWN + 0.35);
    let size = lerp(0.6, 1.0, eo((3.0 * u).min(1.0))) + 0.24 * bump(u);
    a_sofa(
        fx,
        moved(fly.at(u), (0.0, 0.0, bounce)),
        180.0,
        size,
        side * 0.5 * (1.0 - u) * (1.0 - u) - side * 0.18 * bump(u),
    );
    fx.stage(Moved::up(-11.0 * hop(b, DOWN, DOWN + 0.3)));
    fx.shock(to, 170.0, seg(b, DOWN, DOWN + 0.6), SMOKE);
    for x in [-70.0, 0.0, 70.0] {
        fx.dust(
            (to.0 + x, to.1 + 14.0),
            52.0,
            seg(b, DOWN, DOWN + 0.9),
            u64::from(it.id) + (x + 90.0) as u64,
        );
    }
}

/// A green sofa on floor point `at` (and its height), `wide`, at `size`, tilted by `roll` about its middle.
fn a_sofa(fx: &mut Fx, at: P3, wide: f64, size: f64, roll: f64) {
    if size < 0.05 {
        return;
    }
    let (c, z) = (dmath::cos(roll), dmath::sin(roll));
    // (it tilts about the middle of its body, 30 high)
    let to = |p: P3| {
        let (x, h) = (p.0 * size, (p.2 - 30.0) * size);
        (
            at.0 + x * c + h * z,
            at.1 + p.1 * size,
            at.2 + 30.0 * size + h * c - x * z,
        )
    };
    let mut t = Tool::new(Place::facing(moved(at, (0.0, 6.0, 0.0)), 0.0));
    let half = 0.5 * wide;
    let (light, dark) = (mix(SOFA, [226.0, 255.0, 170.0], 0.4), mix(SOFA, INK, 0.36));
    // a box: its top and its front
    let mut block = |x: (f64, f64), y: (f64, f64), h: (f64, f64), top: V3, front: V3| {
        t.side(
            &[
                to((x.0, y.1, h.0)),
                to((x.0, y.1, h.1)),
                to((x.1, y.1, h.1)),
                to((x.1, y.1, h.0)),
            ],
            front,
        )
        .side(
            &[
                to((x.0, y.0, h.1)),
                to((x.1, y.0, h.1)),
                to((x.1, y.1, h.1)),
                to((x.0, y.1, h.1)),
            ],
            top,
        );
    };
    for x in [-half + 10.0, half - 18.0] {
        block((x, x + 9.0), (22.0, 30.0), (0.0, 10.0), LEATHER, LEATHER);
    }
    // the back, the seat with its cushions, and the arms
    block((-half + 6.0, half - 6.0), (-38.0, -14.0), (8.0, 66.0), light, SOFA);
    block((-half + 10.0, half - 10.0), (-14.0, 28.0), (8.0, 26.0), SOFA, dark);
    let n = if wide > 120.0 { 2 } else { 1 };
    let each = (wide - 48.0) / f64::from(n);
    for i in 0..n {
        let x = -half + 24.0 + each * f64::from(i);
        block((x + 1.5, x + each - 1.5), (-13.0, 29.0), (24.0, 37.0), light, SOFA);
    }
    for x in [-half, half - 23.0] {
        block((x, x + 23.0), (-34.0, 32.0), (6.0, 50.0), light, SOFA);
    }
    // cushions against its back, and a spring that has come through
    for i in 0..n {
        let x = -half + 24.0 + each * (f64::from(i) + 0.5);
        let k = if i == 0 { 21.0 } else { 18.0 };
        let (cushion, off) = (
            [[255.0, 158.0, 62.0], [255.0, 224.0, 120.0]][(i % 2) as usize],
            if i == 0 { -10.0 } else { 12.0 },
        );
        t.side(
            &[
                to((x + off - k, -4.0, 37.0)),
                to((x + off - k - 3.0, -10.0, 37.0 + 1.7 * k)),
                to((x + off + k + 3.0, -10.0, 37.0 + 1.7 * k)),
                to((x + off + k, -4.0, 37.0)),
            ],
            cushion,
        );
    }
    let coil: Vec<P3> = (0..=10)
        .map(|i| {
            let v = f64::from(i) / 10.0;
            to((-0.06 * wide + 8.0 * wave(1.75 * v), 14.0, 36.0 + 34.0 * v))
        })
        .collect();
    fx.tool(t);
    let pts: Vec<(P3, f64)> = coil
        .into_iter()
        .map(|p| (moved(p, (0.0, 8.0, 0.0)), 2.6 * size))
        .collect();
    fx.pipe(&pts, STEEL, 0.4);
}
