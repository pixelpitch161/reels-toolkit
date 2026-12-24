//! Contrabass, the elephant: A big gentle elephant that never looks where it is going, or where it sits down.

use super::prelude::*;

pub static ART: Art = Art {
    play,
    stay: knotted,
    body,
    held: whacked,
};

/// Its skin in three tones, the inside of its ears, its tusks and toenails.
const SKIN: V3 = [134.0, 150.0, 196.0];
const DARK: V3 = [92.0, 104.0, 150.0];
const PALE: V3 = [178.0, 192.0, 226.0];
const PINK: V3 = [244.0, 152.0, 180.0];
const IVORY: V3 = [255.0, 246.0, 214.0];
/// The lamp for going backwards.
const LAMP: V3 = [255.0, 150.0, 24.0];

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => backing_track(fx, s, p, b),
        Slot::Lv2 => slap_bass(fx, s, p, b),
        Slot::Lv3 => never_forgets(fx, s, p, b),
        Slot::Low => the_elephant(fx, s, p, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => backed_onto(s, p, b, who),
        Slot::Lv2 => on_the_seesaw(s, p, b, who),
        Slot::Lv3 => swatted(s, p, b, who),
        Slot::Low => trampled(s, p, b, who),
    }
}

// ---- the elephant

/// What its head does: how far its ears stand out (0: laid back along its neck, 1: spread wide), the points of its trunk
/// from between its tusks on, and where it looks, its eyes open so far.
struct Face<'t> {
    ears: f64,
    trunk: &'t [P3],
    look: P3,
    open: f64,
}

/// Two big ears that grow from `(ahead, right, up)` and the other side of its head, `k` of their size.
fn ears(c: &mut Critter, (a, r, h): P3, k: f64, open: f64) {
    const RIM: [(f64, f64); 10] = [
        (0.0, 0.34),
        (0.2, 0.68),
        (0.52, 0.84),
        (0.86, 0.7),
        (1.04, 0.28),
        (1.0, -0.22),
        (0.82, -0.7),
        (0.56, -1.0),
        (0.3, -0.86),
        (0.06, -0.36),
    ];
    let mean = RIM.iter().fold((0.0, 0.0), |m, q| (m.0 + 0.1 * q.0, m.1 + 0.1 * q.1));
    let (co, si) = (dmath::cos(open * dmath::PI / 2.0), dmath::sin(open * dmath::PI / 2.0));
    for side in [-1.0, 1.0] {
        let ear = |k1: f64, out: f64| -> Vec<P3> {
            (RIM.iter())
                .map(|&(u, v)| {
                    let (u, v) = (lerp(mean.0, u, k1), lerp(mean.1, v, k1));
                    // (it is bent back a little at its rim)
                    let out = (out - 7.0 * u * u) * k;
                    (
                        a - 46.0 * k * u * co + out * si,
                        side * (r + 46.0 * k * u * si + out * co),
                        h + 40.0 * k * v,
                    )
                })
                .collect()
        };
        c.plate(&ear(1.0, 0.0), SKIN).plate(&ear(0.7, 4.0), PINK);
    }
}

/// A trunk through `pts` with its wrinkles, `r0` thick where it grows and `r1` at its end.
fn trunk(c: &mut Critter, pts: &[P3], (r0, r1): (f64, f64), col: V3) {
    let line = smooth(pts, 3);
    let n = (line.len() - 1) as f64;
    for (i, l) in line.windows(2).enumerate() {
        let r = |i: f64| lerp(r0, r1, i / n);
        c.limb(l[0], l[1], r(i as f64), r(i as f64 + 1.0), col)
            .nearer(0.6 * i as f64);
    }
}

/// The points of a curve through `pts`, `n` for each stretch.
fn smooth(pts: &[P3], n: usize) -> Vec<P3> {
    let at = |i: isize| pts[i.clamp(0, pts.len() as isize - 1) as usize];
    let mut all = vec![pts[0]];
    for i in 0..pts.len() as isize - 1 {
        let (p, q, r, t) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 1..=n {
            let u = k as f64 / n as f64;
            let of = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * (2.0 * b
                    + (c - a) * u
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u
                    + (3.0 * b - a - 3.0 * c + d) * u * u * u)
            };
            all.push((of(p.0, q.0, r.0, t.0), of(p.1, q.1, r.1, t.1), of(p.2, q.2, r.2, t.2)));
        }
    }
    all
}

/// Its head round the point that `c` counts from now, `k` of its size.
fn head(c: &mut Critter, k: f64, face: &Face, b: f64) {
    ears(c, (-6.0 * k, 17.0 * k, 6.0 * k), k, face.ears);
    c.ball((0.0, 0.0, 0.0), 25.0 * k, SKIN)
        .ball((5.0 * k, 0.0, 13.0 * k), 17.0 * k, SKIN)
        .nearer(0.5);
    for side in [-1.0, 1.0] {
        c.bend(
            &[
                (17.0 * k, 11.0 * k * side, -11.0 * k),
                (30.0 * k, 14.0 * k * side, -17.0 * k),
                (40.0 * k, 13.0 * k * side, -9.0 * k),
            ],
            4.6 * k,
            2.0 * k,
            IVORY,
        );
    }
    trunk(c, face.trunk, (12.0 * k, 6.0 * k), SKIN);
    let open = if (b + 1.1).rem_euclid(4.3) < 0.16 {
        0.0
    } else {
        face.open
    };
    c.eyes_open((18.0 * k, 12.5 * k, 9.0 * k), 6.4 * k, face.look, open);
}

/// Two thick legs with their toenails, at `a` ahead, `high`.
fn legs(c: &mut Critter, a: f64, side: f64, high: f64, r: f64, (run, much): (f64, f64)) {
    for (k, side) in [-side, side].into_iter().enumerate() {
        let u = run + 0.5 * k as f64;
        let step = 0.6 * high * much * wave(u);
        let lift = 0.42 * high * much * wave(u + 0.25).max(0.0);
        let foot = (a + step, side, 0.72 * r + lift);
        c.limb((a, 0.9 * side, high), foot, 1.12 * r, r, SKIN).nearer(-6.0);
        for toe in [-0.62, 0.0, 0.62] {
            c.patch(
                (
                    foot.0 + r * (0.95 - 0.35 * toe * toe),
                    side + r * toe,
                    foot.2 - 0.35 * r,
                ),
                0.24 * r,
                IVORY,
            )
            .nearer(3.0);
        }
    }
}

// ---- Backing track

/// Where it is and what it does at beat `b` of its reverse.
struct Reverse {
    /// How much of an elephant it is.
    there: f64,
    /// Under the middle of its ball: a floor point, and how high that ball is over where it usually is.
    foot: (f64, f64),
    high: f64,
    /// Which way its behind goes.
    way: f64,
    /// How far behind the ball's middle its behind is, and how high over the floor.
    rump: (f64, f64),
    /// How much it sits.
    sits: f64,
    /// How it waddles.
    roll: f64,
    /// How far it has walked, in squares.
    steps: f64,
    walks: f64,
}

/// When it gets up again.
const UP: f64 = 0.85;

fn reverse(s: &Scene, p: &Played, b: f64) -> Option<Reverse> {
    let sits = p.told("sits")?;
    let &[at, on] = sits.sq.as_slice() else { return None };
    let (at, on) = (s.at(at), s.at(on));
    let comes = free(p).max(-3.95);
    let there = spring(seg(b, comes, comes + 0.5)) * (1.0 - ei(seg(b, 1.45, 1.8)));
    // Its way: every step backwards, and in the end towards whoever is there.
    let mut from = s.at(p.from);
    let mut way = None;
    let mut steps = 0.0;
    let mut walks: f64 = 0.0;
    for &((a, z), q) in &p.steps {
        let to = s.at(q);
        let goes = angle(from, to);
        way = Some(way.map_or(goes, |w| turned(w, goes, seg(b, a - 0.2, a + 0.15))));
        steps += seg(b, a, z);
        walks = walks.max(hop(b, a, z).sqrt());
        from = to;
    }
    let goes = angle(at, on);
    let way = way.map_or(goes, |w| turned(w, goes, seg(b, -0.9, -0.5)));
    // It lifts its behind, and there it goes.
    let back = eo(seg(b, -0.34, 0.0)) * (1.0 - ei(seg(b, UP, UP + 0.45)));
    let far = dist(at, on);
    let by = back * (far - 62.0).max(0.0);
    let lifts = 34.0 * hop(b, -0.4, 0.0) + 22.0 * hop(b, UP - 0.1, UP + 0.45);
    let foot = s.foot(p.who);
    let wiggle = 9.0 * wave(3.0 * b) * there_and_back(b, -0.9, -0.35);
    Some(Reverse {
        there,
        foot: polar(foot, way, by),
        high: 21.0 * there + 3.0 * walks + lifts + 16.0 * back,
        way,
        rump: (
            lerp(37.0, 50.0, back),
            lerp(61.0, 40.0, back) + 26.0 * hop(b, -0.42, -0.04) - 9.0 * hop(b, -0.02, 0.3),
        ),
        sits: back,
        roll: 5.0 * wave(0.5 * steps) * walks + wiggle,
        steps,
        walks,
    })
}

/// How much something is there between beats `a` and `z`: in and out softly.
fn there_and_back(b: f64, a: f64, z: f64) -> f64 {
    there(b, a, z, 0.15)
}

fn backed_onto(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(it) = reverse(s, p, b) else { return Body::SAME };
    let mid = s.foot(who);
    if who == p.who {
        return Body {
            by: (it.foot.0 - mid.0, it.foot.1 - mid.1, it.high),
            roll: it.roll,
            ..Body::SAME
        };
    }
    let Some(sits) = p.told("sits") else { return Body::SAME };
    let on = s.at(sits.sq[1]);
    match sits.who.iter().position(|&v| v == who) {
        // It looks up at what is coming, and is a plate. Then it pops round again.
        Some(0) => {
            let looks = there_and_back(b, -0.8, 0.0);
            let flat = seg(b, -0.03, 0.02) * (1.0 - spring(seg(b, UP + 0.2, UP + 0.95)));
            Body {
                roll: -12.0 * looks * dmath::cos(it.way).signum(),
                squash: (1.0 + 0.62 * flat + 0.07 * looks, 1.0 - 0.74 * flat - 0.1 * looks),
                ..Body::SAME
            }
        }
        // Squeezed aside.
        Some(_) => {
            let k = seg(b, -0.04, 0.05) * (1.0 - spring(seg(b, UP, UP + 0.7)));
            let away = angle(on, mid);
            let to = polar((0.0, 0.0), away, 17.0 * k);
            Body {
                by: (to.0, to.1, 26.0 * hop(b, 0.0, 0.4)),
                roll: 16.0 * k * dmath::cos(away).signum(),
                squash: (1.0 - 0.24 * k, 1.0 + 0.16 * k),
                ..Body::SAME
            }
        }
        // The floor shakes.
        None => Body::up(15.0 * hop(b, 0.02, 0.32)),
    }
}

fn backing_track(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(it) = reverse(s, p, b) else { return };
    let Some(sits) = p.told("sits") else { return };
    let on = s.at(sits.sq[1]);
    let seed = p.sn;
    if it.there > 0.02 {
        let k = it.there;
        let run = (0.5 * it.steps, it.walks);
        let ball = it.high + MID;
        // Its behind: two big cheeks, a tail, two legs, and the lamp.
        let lit = [-3.0, -2.0, -1.0]
            .iter()
            .filter_map(|&at| after(b, at - 0.04, 0.5))
            .last();
        let near = 0.5 * dmath::sin(it.way);
        let mut c = Critter::new(behind(up(it.foot, 0.0), -30.0 * near - 14.0), it.way, k);
        c.leaning(it.roll.to_radians(), 0.0);
        let (a, h) = it.rump;
        // (when it sits, they spread)
        let wide = 1.0 + 0.3 * it.sits;
        c.limb((0.35 * a, 0.0, ball - 4.0), (a, 0.0, h + 2.0), 37.0, 41.0, SKIN);
        for side in [-1.0, 1.0] {
            c.ball((a + 14.0 - 8.0 * it.sits, 19.0 * wide * side, h - 5.0), 29.0, SKIN)
                .nearer(4.0);
        }
        if it.sits < 0.5 {
            legs(&mut c, a + 4.0, 21.0, 36.0, 15.5, run);
        }
        let swing = 0.9 * wave(b) + 0.4 * it.roll / 9.0;
        c.bend(
            &[
                (a + 33.0, 0.0, h + 27.0),
                (a + 48.0, 5.0 * swing, h + 14.0),
                (a + 50.0, 14.0 * swing, h - 8.0),
            ],
            4.8,
            3.2,
            SKIN,
        )
        .nearer(18.0)
        .ball((a + 50.0, 16.0 * swing, h - 15.0), 6.6, DARK)
        .nearer(20.0);
        let lamp = (a - 2.0, 0.0, h + 46.0);
        c.ball((lamp.0, 0.0, lamp.2 - 4.0), 10.5, [70.0, 66.0, 92.0])
            .nearer(6.0);
        let on_now = lit.map_or(0.0, |u| 1.0 - ei(u));
        c.ball(lamp, 9.5, mix([190.0, 92.0, 30.0], [255.0, 226.0, 120.0], on_now))
            .nearer(8.0);
        let bulb = c.spot(lamp);
        c.draw(fx);
        if let Some(u) = lit {
            fx.glow(bulb, 44.0, LAMP, 0.9 * (1.0 - u));
            fx.lit(bulb, LAMP, 2.2 * (1.0 - u), 150.0);
            // beep
            for side in [-1.0f64, 1.0] {
                let mid = dmath::PI / 2.0 + side * 0.95;
                for ring in [0.0, 1.0] {
                    let r = 20.0 + 13.0 * ring + 16.0 * eo(u);
                    let (from, to) = (mid - 0.42, mid + 0.42);
                    let arc: Vec<P3> = (0..=6)
                        .map(|j| {
                            let q = polar((0.0, 0.0), lerp(from, to, f64::from(j) / 6.0), r);
                            Place::facing(bulb, 0.0).point(q)
                        })
                        .collect();
                    fx.trail(&arc, 5.0, LAMP, 1.0 - u);
                }
            }
        }
        // Its front: it looks the other way, of course.
        let mut c = Critter::new(behind(up(it.foot, 0.0), 30.0 * near - 14.0), it.way + dmath::PI, k);
        c.leaning(it.roll.to_radians(), 0.0);
        let up_ = 12.0 * it.sits;
        legs(&mut c, 22.0 + 10.0 * it.sits, 19.0, 40.0, 14.0, (run.0 + 0.25, run.1));
        c.limb(
            (26.0, 0.0, ball + 2.0),
            (42.0, 0.0, ball + 12.0 + up_),
            28.0,
            24.0,
            SKIN,
        );
        let nod = 0.07 * wave(b) - 0.25 * it.sits;
        c.from((62.0, 0.0, ball + 22.0 + up_), 0.0, nod);
        let sway = 6.0 * wave(0.5 * b);
        let curl = [
            (20.0, 0.0, -4.0),
            (37.0, 0.4 * sway, -14.0),
            (41.0, sway, -36.0),
            (52.0, 1.3 * sway, -46.0),
        ];
        let toot = [
            (20.0, 0.0, -4.0),
            (42.0, 0.0, -8.0),
            (54.0, 0.0, 12.0),
            (46.0, 0.0, 32.0),
        ];
        let t = it.sits;
        let pts: Vec<P3> = curl.iter().zip(&toot).map(|(p, q)| between(*p, *q, t)).collect();
        let ahead = polar(it.foot, it.way + dmath::PI, 400.0);
        head(
            &mut c,
            0.95,
            &Face {
                ears: 0.5 + 0.1 * wave(b) + 0.3 * it.sits,
                trunk: &pts,
                look: up(ahead, 60.0),
                open: if it.sits > 0.5 { 0.35 } else { 1.0 },
            },
            b,
        );
        c.draw(fx);
    }
    // It comes, and turns up, in a puff.
    for at in [free(p).max(-3.95) + 0.05, 1.6] {
        if let Some(u) = after(b, at, 0.6) {
            cloud(fx, up(it.foot, 50.0), 74.0, 8, PALE, u, seed + at as u32);
        }
    }
    // Its shadow, and it sits.
    let k = seg(b, -0.7, -0.05);
    if k > 0.0 && b < 0.0 {
        fx.scorch(on, 58.0 * eo(k), 0.5 * k, u64::from(seed));
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(up(on, 24.0), None, PALE, 1.25, age, u64::from(seed));
        fx.shock(on, 190.0, seg(b, 0.0, 0.6), WHITE);
        fx.dust(on, 120.0, seg(b, 0.0, 0.9), u64::from(seed) + 3);
    }
}

// ---- SLAP BASS

/// The seesaw and the two that fly over it.
struct Seesaw {
    /// Its squares, the near end first, and which way it lies.
    row: Vec<Sq>,
    way: f64,
    /// How much it tips, and how long it is.
    tips: f64,
    long: f64,
    /// The way of the Contrabass up into the air and down on the near end.
    jump: Throw,
}

/// It takes off, and the enemy comes down.
const TAKES_OFF: f64 = -1.0;
const COMES_DOWN: f64 = 1.0;

impl Seesaw {
    fn of(s: &Scene, p: &Played) -> Option<Seesaw> {
        let row = p.told("plank")?.sq.clone();
        let (&near, &end) = (row.first()?, row.last()?);
        let long = Geo::SQ * row.len() as f64;
        let from = p.steps.last().map_or(p.from, |step| step.1);
        Some(Seesaw {
            way: angle(s.at(near), s.at(end)),
            tips: 78.0 / long,
            long,
            jump: Throw::new(up(s.at(from), 0.0), up(s.at(near), 0.0), 185.0).in_view(s, 56.0),
            row,
        })
    }

    /// How much of the way to its full height its near end is up.
    fn high(&self) -> f64 {
        self.long * dmath::sin(self.tips)
    }

    /// The Contrabass's height in its jump.
    fn flies(&self, b: f64) -> P3 {
        self.jump.at(seg(b, TAKES_OFF, 0.0))
    }

    /// The plank as it lies at beat `b`: its near end up, then slapped down, and in the end it is floor again.
    fn plank(&self, s: &Scene, b: f64) -> Plate {
        let up_ = eo(seg(b, -3.05, -2.05));
        let tips = if b < 0.0 {
            // (it goes down under its feet as it lands)
            let near = self.high().min(if b > -0.5 { self.flies(b).2.max(0.0) } else { 1e9 });
            dmath::asin(((self.high() - 2.0 * near) / self.long).clamp(-1.0, 1.0)) * up_
        } else {
            let swings = 1.0 + 0.16 * dmath::sin(13.0 * b) * dmath::exp(-3.4 * b);
            self.tips * swings
        };
        let down = ei(seg(b, 1.15, 1.6));
        let lies = 0.5 * self.long * dmath::sin(self.tips);
        (Plate::of(s, &self.row).tipped(self.way, tips * (1.0 - down))).up(lies * up_ * (1.0 - down))
    }

    /// How far it is from being floor.
    fn is_up(&self, b: f64) -> bool {
        (-3.05..1.6).contains(&b)
    }
}

/// The way of who flies: from the far end up over the stage, on somebody's head if there is one, and down.
fn sails(s: &Scene, p: &Played, saw: &Seesaw, b: f64) -> Option<P3> {
    let (plank, lands) = (p.told("plank")?, p.told("lands")?);
    let sq = *saw.row.get(plank.n as usize)?;
    let at = s.at(sq);
    let from = saw.plank(s, 0.0).at((at.0, at.1, 0.0));
    let to = s.at(lands.sq[0]);
    let lift = 100.0 * lands.n;
    let Some(&on) = lands.sq.get(1) else {
        // down behind the Contrabass, and one little bounce
        let u = seg(b, 0.0, COMES_DOWN);
        let fly = Throw::new(from, up(to, 0.0), lift).in_view(s, 50.0);
        let hops = 34.0 * hop(b, COMES_DOWN, COMES_DOWN + 0.35);
        let at = fly.at(u);
        return Some((at.0, at.1, at.2 + hops));
    };
    let head = up(s.at(on), 74.0);
    if b < COMES_DOWN {
        return Some(
            Throw::new(from, head, lift)
                .in_view(s, 50.0)
                .at(seg(b, 0.0, COMES_DOWN)),
        );
    }
    Some(Throw::new(head, up(to, 0.0), 40.0).at(seg(b, COMES_DOWN, COMES_DOWN + 0.4)))
}

fn on_the_seesaw(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let (Some(saw), Some(plank)) = (Seesaw::of(s, p), p.told("plank")) else {
        return Body::SAME;
    };
    let foot = s.foot(who);
    let mid = s.mid(who);
    let to = |at: P3| (at.0 - mid.0, at.1 - mid.1, at.2 + MID - mid.2);
    let on = |q: &&Sq| dist(s.at(**q), foot) < 60.0;
    if who == p.who {
        if b < TAKES_OFF {
            // (it may still be on its way over it)
            let ride = match saw.row.iter().find(on) {
                Some(_) if saw.is_up(b) => saw.plank(s, b).rides(s, who, foot),
                _ => Body::SAME,
            };
            let ducks = hop(b, -1.45, -0.98);
            return ride.and(Body {
                squash: (1.0 + 0.16 * ducks, 1.0 - 0.24 * ducks),
                ..Body::SAME
            });
        }
        if b < 0.0 {
            return Body {
                by: to(saw.flies(b)),
                roll: 9.0 * wave(1.5 * b),
                ..Body::SAME
            };
        }
        let near = s.at(saw.row[0]);
        let ride = if saw.is_up(b) {
            saw.plank(s, b).rides(s, who, near)
        } else {
            Body::SAME
        };
        let flat = hop(b, -0.02, 0.4);
        return ride.and(Body {
            squash: (1.0 + 0.3 * flat, 1.0 - 0.36 * flat),
            ring: if saw.is_up(b) { 0.0 } else { 1.0 },
            ..Body::SAME
        });
    }
    if plank.who.first() == Some(&who) && b >= 0.0 {
        let Some(at) = sails(s, p, &saw, b) else {
            return Body::SAME;
        };
        let ends = COMES_DOWN + 0.4;
        if b >= ends {
            return Body::SAME;
        }
        let flat = hop(b, COMES_DOWN - 0.02, COMES_DOWN + 0.25);
        return Body {
            by: to(at),
            roll: 540.0 * seg(b, 0.0, COMES_DOWN) + 180.0 * eo(seg(b, COMES_DOWN, ends)),
            squash: (
                1.0 + 0.2 * flat - 0.18 * hop(b, 0.0, 0.4),
                1.0 - 0.26 * flat + 0.24 * hop(b, 0.0, 0.4),
            ),
            ..Body::SAME
        };
    }
    let friend = p.told("lands").and_then(|l| l.who.get(1).copied());
    let bonk = if friend == Some(who) {
        let u = b - COMES_DOWN;
        let k = seg(u, -0.02, 0.05) * (1.0 - spring(seg(u, 0.1, 0.9)));
        Body {
            squash: (1.0 + 0.34 * k, 1.0 - 0.42 * k),
            ..Body::SAME
        }
    } else {
        Body::SAME
    };
    match saw.row.iter().find(on) {
        // Along for the ride: a hop as it tips.
        Some(q) if saw.is_up(b) => {
            let i = saw.row.iter().position(|r| r == q).unwrap_or(0) as f64;
            let ride = saw.plank(s, b).rides(s, who, foot);
            ride.and(Body::up(14.0 * i * hop(b, 0.0, 0.5))).and(bonk)
        }
        _ => bonk.and(Body::up(12.0 * hop(b, 0.02, 0.3))),
    }
}

/// Its ears on the ball of fighter `who`, that beat as wings do (`open`: 1 is level), and its trunk before it, `k` of them there;
/// it looks `way`, and toots with its trunk up by `trunk_up`.
fn ears_on(fx: &mut Fx, s: &Scene, who: usize, (way, k): (f64, f64), open: f64, trunk_up: f64, b: f64) {
    const HANGS: [(f64, f64); 7] = [
        (0.0, -22.0),
        (4.0, -39.0),
        (13.0, -53.0),
        (27.0, -60.0),
        (41.0, -57.0),
        (49.0, -46.0),
        (47.0, -34.0),
    ];
    const TOOTS: [(f64, f64); 7] = [
        (0.0, -22.0),
        (24.0, -33.0),
        (47.0, -28.0),
        (59.0, -10.0),
        (57.0, 14.0),
        (47.0, 34.0),
        (48.0, 54.0),
    ];
    if k <= 0.02 {
        return;
    }
    let turn = (1.5 * dmath::cos(way)).clamp(-1.0, 1.0);
    let side = if turn < 0.0 { -1.0 } else { 1.0 };
    face(fx, s, who, turn, k, 1.1 * (open - 0.72));
    let pts: Trunk = std::array::from_fn(|i| {
        let (p, q) = (HANGS[i], TOOTS[i]);
        let sway = 0.6 * i as f64 * wave(0.5 * b - 0.08 * i as f64);
        let at = (lerp(p.0, q.0, trunk_up) + sway, lerp(p.1, q.1, trunk_up));
        on_face(s, who, (11.0 * turn + side * at.0, at.1))
    });
    hose(fx, s, who, &pts, k.min(1.0), &[]);
}

fn slap_bass(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(saw), Some(plank)) = (Seesaw::of(s, p), p.told("plank")) else {
        return;
    };
    let near = s.at(saw.row[0]);
    let seed = p.sn;
    if saw.is_up(b) {
        // a log under its middle
        let lies = saw.plank(s, b);
        let mid = lies.mid();
        let rises = eo(seg(b, -3.05, -2.05)) * (1.0 - ei(seg(b, 1.15, 1.6)));
        let across = |k: f64| up(polar(mid, saw.way + dmath::PI / 2.0, k), 17.0 * rises - 6.0);
        Hole::of(s, &saw.row).draw(fx);
        if rises > 0.3 {
            fx.pipe(
                &[(across(-62.0), 15.0), (across(0.0), 15.0), (across(62.0), 15.0)],
                WOOD,
                0.0,
            );
            fx.pipe(
                &[(across(60.0), 10.5), (across(63.5), 10.5)],
                [238.0, 200.0, 146.0],
                0.0,
            );
        }
        let foe = plank.who.first().copied();
        let lies = match foe.filter(|_| b < 0.0).zip(saw.row.get(plank.n as usize)) {
            Some((v, &q)) => lies.ring(s, v, s.at(q)),
            None => lies.ring(s, p.who, near),
        };
        lies.draw(fx);
    }
    // Its ears come out, and it flies with them.
    let comes = free(p).max(-3.7);
    let k = spring(seg(b, comes, comes + 0.5)) * (1.0 - ei(seg(b, 1.7, 2.0)));
    let beats = if b < TAKES_OFF {
        0.72 + 0.1 * wave(b)
    } else {
        0.95 + 0.5 * wave(3.0 * b)
    };
    let open = if b > 0.0 {
        lerp(0.35, 0.75, spring(seg(b, 0.05, 0.7)))
    } else {
        beats
    };
    let toots = seg(b, TAKES_OFF - 0.2, TAKES_OFF) * (1.0 - seg(b, 0.5, 0.8));
    ears_on(fx, s, p.who, (saw.way, k), open, toots, b);
    // Slap.
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(up(near, 16.0), None, [255.0, 240.0, 170.0], 1.3, age, u64::from(seed));
        fx.shock(near, 170.0, seg(b, 0.0, 0.5), WHITE);
        fx.dust(near, 110.0, seg(b, 0.0, 0.8), u64::from(seed) + 5);
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            let at = polar(near, saw.way + side * dmath::PI / 2.0, 48.0);
            fx.chips(
                up(at, 12.0),
                Some(saw.way + side * 1.4),
                age,
                0.7,
                5,
                260.0,
                CRUMB,
                u64::from(seed) + i as u64,
            );
        }
    }
    let Some(&foe) = plank.who.first() else { return };
    let Some(lands) = p.told("lands") else { return };
    // Up it goes.
    if let Some(u) = after(b, 0.0, COMES_DOWN) {
        let way: Vec<P3> = (0..=8)
            .filter_map(|i| sails(s, p, &saw, (b - 0.34 * (1.0 - f64::from(i) / 8.0)).max(0.0)))
            .map(|at| (at.0, at.1, at.2 + MID))
            .collect();
        fx.trail(&way, 40.0, s.color(foe), 0.75 * (1.0 - 0.6 * u));
    }
    if b >= COMES_DOWN {
        let age = (b - COMES_DOWN) * s.beat;
        match lands.who.get(1).zip(lands.sq.get(1)) {
            Some((&friend, &q)) => {
                fx.blow(up(s.at(q), 88.0), None, s.color(foe), 1.0, age, u64::from(seed) + 9);
                let k = there(b, COMES_DOWN + 0.1, COMES_DOWN + 1.2, 0.2);
                dizzy(fx, s.top(friend), 1.2 * (b - COMES_DOWN), k, GOLD);
            }
            None => {
                fx.dust(
                    s.at(lands.sq[0]),
                    90.0,
                    seg(b, COMES_DOWN, COMES_DOWN + 0.7),
                    u64::from(seed) + 9,
                );
            }
        }
    }
}

// ---- NEVER FORGETS

/// Its trunk: points from the middle of its face on, which a curve goes through.
type Trunk = [P3; 7];

/// Which way its head is turned while it only waits, from -1 (to our left) to 1: to the middle of the stage.
fn waits(s: &Scene, who: usize) -> f64 {
    ((0.5 * (s.geo.x0 + s.geo.x1()) - s.mid(who).0) / 40.0 + 0.5).clamp(-1.0, 1.0)
}

/// The same when it looks at fighter `foe`.
fn looks_at(s: &Scene, who: usize, foe: usize) -> f64 {
    ((s.mid(foe).0 - s.mid(who).0) / 60.0).clamp(-1.0, 1.0)
}

/// Point `(x, y)` of the page that has the middle of fighter `who`'s ball in its middle, in the world.
fn on_face(s: &Scene, who: usize, (x, y): (f64, f64)) -> P3 {
    let (mid, r) = s.ball(who).unwrap_or((s.mid(who), MID));
    Place::facing(mid, 0.0).point((x * r / MID, y * r / MID))
}

/// Where its trunk grows when its head is turned by `turn`.
fn root(turn: f64) -> (f64, f64) {
    (11.0 * turn, -22.0)
}

/// The trunk as it rests: down before its face, along the boards to the side it looks to, and up again.
fn rests(s: &Scene, who: usize, turn: f64, b: f64) -> Trunk {
    const REST: [(f64, f64); 7] = [
        (11.0, -22.0),
        (15.0, -46.0),
        (35.0, -63.0),
        (61.0, -67.0),
        (85.0, -61.0),
        (99.0, -44.0),
        (100.0, -23.0),
    ];
    let side = (2.0 * turn).clamp(-1.0, 1.0);
    std::array::from_fn(|i| {
        let (x, y) = REST[i];
        let u = i as f64 / 6.0;
        let sway = 5.0 * u * u * wave(0.5 * b - 0.15 * u);
        on_face(s, who, (side * (x + sway), y + 0.6 * sway))
    })
}

/// The trunk drawn back over its head for a slap.
fn drawn_back(s: &Scene, who: usize, turn: f64) -> Trunk {
    const BACK: [(f64, f64); 7] = [
        (11.0, -22.0),
        (44.0, -30.0),
        (66.0, 6.0),
        (50.0, 50.0),
        (8.0, 70.0),
        (-36.0, 64.0),
        (-64.0, 42.0),
    ];
    let side = (4.0 * turn).clamp(-1.0, 1.0);
    BACK.map(|(x, y)| on_face(s, who, (side * x, y)))
}

/// The trunk out as far as `to`.
fn reaches(s: &Scene, who: usize, turn: f64, to: P3) -> Trunk {
    let root = on_face(s, who, root(turn));
    let lift = 18.0 + 0.12 * dist((root.0, root.1), (to.0, to.1));
    [
        (0.0, 0.0),
        (0.13, 0.5),
        (0.31, 0.95),
        (0.5, 1.1),
        (0.7, 0.95),
        (0.88, 0.5),
        (1.0, 0.0),
    ]
    .map(|(u, h)| {
        let p = between(root, to, u);
        (p.0, p.1, p.2 + h * lift)
    })
}

fn between_all(p: &Trunk, q: &Trunk, u: f64) -> Trunk {
    std::array::from_fn(|i| between(p[i], q[i], u))
}

/// A line on a page, with how far along it each of its points is.
struct Line {
    pts: Vec<(f64, f64)>,
    far: Vec<f64>,
}

impl Line {
    fn through(pts: Vec<(f64, f64)>) -> Line {
        let mut far = vec![0.0];
        for w in pts.windows(2) {
            far.push(far[far.len() - 1] + dist(w[0], w[1]));
        }
        Line { pts, far }
    }

    fn long(&self) -> f64 {
        self.far.last().copied().unwrap_or(0.0)
    }

    /// The point `d` along it, and which way it runs there. (It goes straight on past its ends.)
    fn at(&self, d: f64) -> ((f64, f64), f64) {
        let last = self.pts.len().saturating_sub(2);
        let i = self.far.partition_point(|&f| f <= d).saturating_sub(1).min(last);
        let (p, q) = (self.pts[i], self.pts[i + 1]);
        let long = (self.far[i + 1] - self.far[i]).max(1e-6);
        // (its way turns evenly from one point to the next)
        let way = |i: usize| angle(self.pts[i.saturating_sub(1)], self.pts[(i + 1).min(last + 1)]);
        let u = (d - self.far[i]) / long;
        (along(p, q, u), turned(way(i), way(i + 1), u.clamp(0.0, 1.0)))
    }
}

/// A knot in its trunk: how far it is tied (0: not at all, 1), how much room it has (it keeps that when it has come undone), and
/// the colour of who tied it.
struct Knot {
    tied: f64,
    room: f64,
    col: V3,
}

/// How thick the trunk is `u` of the way along it.
fn thick(u: f64) -> f64 {
    let left = 1.0 - u.clamp(0.0, 1.0);
    7.0 + 7.5 * left * left
}

/// Draws the trunk through `pts` of fighter `who`, `out` (0 to 1) of it grown out, with `knots` in it, the first of them the
/// nearest to its tip. Gives back where its tip is, and where each knot is.
fn hose(fx: &mut Fx, s: &Scene, who: usize, pts: &Trunk, out: f64, knots: &[Knot]) -> (P3, Vec<P3>) {
    // It is all on one page, before whoever is between its two ends.
    let (mid, ball) = s.ball(who).unwrap_or((s.mid(who), MID));
    let k = ball / MID;
    let tip = pts[6];
    let near = (0.5 * ((tip.1 + tip.2) - (mid.1 + mid.2)) + 8.0).max(28.0 * k);
    let page = Place::facing(behind(mid, -near), 0.0);
    let whole = s.geo.whole();
    let view = s.geo.view((whole.0, whole.1, 1.0), (0.0, 0.0));
    let o = view.to_screen(page.at.0, page.at.1, page.at.2);
    let px = k * view.px_per_unit(page.at.0, page.at.1, page.at.2);
    if px < 1e-3 {
        return (tip, vec![tip; knots.len()]);
    }
    let line = Line::through(
        smooth(pts, 6)
            .into_iter()
            .map(|p| {
                let q = view.to_screen(p.0, p.1, p.2);
                ((q.0 - o.0) / px, (o.1 - q.1) / px)
            })
            .collect(),
    );
    let long = (out * line.long()).max(1.0);
    // The way it takes, with a loop for every knot; what comes after the top of a loop goes over what came before.
    const R: f64 = 17.0;
    // (the first and the last point: where the knot begins and ends, half of the room that it takes)
    const LOOP: [P3; 11] = [
        (-1.5, 0.0, 0.0),
        (-0.8, 0.0, 0.0),
        (0.15, 0.4, 0.0),
        (0.92, 1.15, 0.0),
        (0.82, 2.0, 0.0),
        (0.0, 2.4, 0.0),
        (-0.82, 2.0, 0.0),
        (-0.92, 1.15, 0.0),
        (-0.15, 0.4, 0.0),
        (0.8, 0.0, 0.0),
        (1.5, 0.0, 0.0),
    ];
    let side = ((pts[4].0 - pts[0].0) / (20.0 * k)).clamp(-1.0, 1.0);
    // The more of them there are, the tighter it is: thinner, and each of them smaller, with less room, and nearer to its tip.
    let many = knots.iter().map(|k| k.room).sum::<f64>().max(1.0);
    let tight = seg(many, 1.0, 5.0);
    let fat = |u: f64| thick(u) * lerp(1.0, 0.64, tight);
    let tail = 15.0 + 17.0 * (3.0 - many).clamp(0.0, 2.0);
    // (and they all fit on it, also when it only reaches to somebody right beside it)
    const LEAST: f64 = 0.85;
    let room = (long - tail - 4.0).max(8.0) / many;
    let r = (133.0 / (many * lerp(3.0, 2.2, tight)))
        .min(R)
        .min(room / (2.0 * LEAST));
    let half = (0.5 * room / r).clamp(LEAST, lerp(1.5, 1.1, seg(many, 1.0, 2.0)));
    let mut turn = LOOP;
    (turn[0].0, turn[10].0) = (-half, half);
    let shape = smooth(&turn, 3);
    let at = |i: usize| long - tail - (2 * i + 1) as f64 * half * r;
    let smooth_from = knots
        .iter()
        .rposition(|k| k.tied > 0.02)
        .map_or(long, |i| at(i) - (half + 0.1) * r);
    let mut strands: Vec<Vec<((f64, f64), f64)>> = vec![Vec::new()];
    let plain = |strand: &mut Vec<((f64, f64), f64)>, from: f64, to: f64| {
        let n = ((to - from) / 5.0).ceil().max(1.0);
        for i in 0..=n as u32 {
            let d = lerp(from, to, f64::from(i) / n);
            strand.push((line.at(d).0, d / long));
        }
    };
    let mut from = 0.0;
    let world = |p: (f64, f64)| page.point((k * p.0, k * p.1));
    let mut ties = vec![page.at; knots.len()];
    for (i, knot) in knots.iter().enumerate().rev().filter(|(_, k)| k.tied > 0.02) {
        let mid = at(i);
        if mid - half * r > from {
            let last = strands.len() - 1;
            plain(&mut strands[last], from, mid - half * r);
        }
        from = mid + half * r;
        let over = side * if i % 2 == 0 { 1.0 } else { -1.0 };
        let (foot, way) = line.at(mid);
        for (j, q) in shape.iter().enumerate() {
            let even = lerp(-half, half, j as f64 / (shape.len() - 1) as f64);
            let d = mid + r * lerp(even, q.0, knot.tied);
            // (a loop is as round where the trunk bends)
            let own = knot.tied * (1.0 - seg((even / half).abs(), 0.6, 1.0));
            let p = along(line.at(d).0, polar(foot, way, d - mid), own);
            let p = polar(p, way + dmath::PI / 2.0, over * r * knot.tied * q.1);
            let last = strands.len() - 1;
            strands[last].push((p, d / long));
            if j == shape.len() / 2 {
                strands.push(vec![(p, d / long)]);
            }
        }
        ties[i] = world(polar(foot, way + dmath::PI / 2.0, 0.35 * over * r * knot.tied));
    }
    if long > from {
        let last = strands.len() - 1;
        plain(&mut strands[last], from, long);
    }
    let mut t = Tool::sized(page, k);
    let dark = SKIN.map(|v| 0.34 * v);
    for (i, strand) in strands.iter().enumerate() {
        let pts: Vec<(f64, f64)> = strand.iter().map(|q| q.0).collect();
        let (Some(a), Some(z)) = (strand.first(), strand.last()) else {
            continue;
        };
        let (r0, r1) = (fat(a.1), fat(z.1));
        if pts.len() > 3 {
            t.taper(&pts[1..], r0 + 1.7, r1 + 1.7, dark).flat();
        }
        t.taper(&pts, r0, r1, SKIN);
        // its wrinkles, down to the first knot
        let line = Line::through(pts);
        let far = if i == 0 { line.long().min(smooth_from) } else { 0.0 };
        let n = (far / 21.0).floor();
        for i in 1..n as u32 {
            let d = far * f64::from(i) / n;
            let (p, way) = line.at(d);
            let r = fat(d / long);
            let foot = if side < 0.0 { -r } else { r };
            let on = |a: f64, c: f64| polar(polar(p, way, a), way - dmath::PI / 2.0, c * foot);
            t.taper(&[on(0.0, 0.85), on(1.6, 0.3), on(1.2, -0.3)], 1.1, 1.1, DARK)
                .flat();
        }
    }
    // the open end of it
    let end = strands
        .last()
        .and_then(|l| Some((l.get(l.len().checked_sub(2)?)?.0, l.last()?.0)));
    let (tip, way) = end.map_or(((0.0, 0.0), 0.0), |(p, q)| (q, angle(p, q)));
    let round = |k: f64, c: f64| -> Vec<(f64, f64)> {
        (0..12)
            .map(|i| {
                let a = f64::from(i) * dmath::TAU / 12.0;
                let p = polar(tip, way, 3.0 + 4.2 * k * dmath::cos(a));
                polar(p, way + dmath::PI / 2.0, c * k * dmath::sin(a))
            })
            .collect()
    };
    let r = fat(1.0);
    t.slab(&round(1.5, r + 2.4), dark).flat();
    t.slab(&round(1.2, r + 1.6), PALE).flat();
    t.slab(&round(0.75, r + 0.6), [150.0, 74.0, 112.0]).flat();
    fx.tool(t);
    // a bow round every knot
    for (knot, p) in knots.iter().zip(&ties).filter(|(k, _)| k.tied > 0.02) {
        bow(fx, behind(*p, -6.0), k * knot.tied * lerp(1.0, 0.62, tight), knot.col);
    }
    (world(tip), ties)
}

/// A bow of ribbon at `at`, `k` of its size.
fn bow(fx: &mut Fx, at: P3, k: f64, col: V3) {
    let mut t = Tool::sized(Place::facing(at, -0.12), k);
    let (light, deep) = (mix(col, WHITE, 0.25), mix(col, INK, 0.35));
    for x in [-1.0, 1.0] {
        t.taper(&[(2.0 * x, -2.0), (8.0 * x, -13.0)], 2.6, 3.4, deep).flat();
        t.slab(
            &[
                (0.0, 2.5),
                (10.0 * x, 9.5),
                (15.0 * x, 6.0),
                (15.0 * x, -4.0),
                (10.0 * x, -7.0),
                (0.0, -2.5),
            ],
            light,
        );
    }
    t.dot((0.0, 0.0), 4.2, deep).flat().dot((0.0, 0.4), 2.8, light).flat();
    fx.tool(t);
}

/// Its two big ears behind the ball of fighter `who`, `up` how far they stand up, and its tusks before it; `k` of them there,
/// its head turned by `turn`.
fn face(fx: &mut Fx, s: &Scene, who: usize, turn: f64, k: f64, up: f64) {
    if k <= 0.02 {
        return;
    }
    const EAR: [(f64, f64); 12] = [
        (18.0, 26.0),
        (30.0, 42.0),
        (46.0, 51.0),
        (64.0, 50.0),
        (79.0, 39.0),
        (86.0, 20.0),
        (85.0, -2.0),
        (77.0, -22.0),
        (64.0, -36.0),
        (52.0, -39.0),
        (42.0, -29.0),
        (30.0, -18.0),
    ];
    let (mid, r) = s.ball(who).unwrap_or((s.mid(who), MID));
    let k = k * r / MID;
    let dark = |c: V3| c.map(|v| 0.34 * v);
    let mut t = Tool::sized(Place::facing(behind(mid, 26.0), 0.0), k);
    for x in [-1.0, 1.0] {
        // (the ear on the side it is turned to is seen narrower)
        let wide = 0.94 - 0.16 * turn * x - 0.1 * up.abs();
        let ear = |k: f64| -> Vec<(f64, f64)> {
            EAR.iter()
                .map(|&(u, v)| {
                    let (u, v) = (lerp(57.0, u, k), lerp(6.0, v, k));
                    let far = u - 26.0;
                    (x * (26.0 + wide * far), v + 0.5 * up * far)
                })
                .collect()
        };
        t.slab(&ear(1.0), SKIN);
        t.slab(&ear(0.74), dark(SKIN)).flat();
        t.slab(&ear(0.68), PINK);
    }
    fx.tool(t);
    let mut t = Tool::sized(Place::facing(behind(mid, -24.0), 0.0), k);
    for x in [-1.0, 1.0] {
        let tusk = [(15.0, -20.0), (22.0, -36.0), (35.0, -42.0), (48.0, -33.0)].map(|(u, v)| (x * u + 5.0 * turn, v));
        t.taper(&tusk, 5.4, 1.8, IVORY);
    }
    fx.tool(t);
}

/// From which beat on its trunk is free again, if it had knots in it.
fn free(p: &Played) -> f64 {
    p.told("free").map_or(-9.0, |t| t.n + 0.2)
}

/// Where the trunk slaps fighter `foe`: on the cheek that is nearer.
fn cheek(s: &Scene, who: usize, foe: usize) -> P3 {
    let at = s.side(foe, s.foot(who)).0;
    (at.0, at.1, at.2 + 14.0)
}

fn swatted(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let k = hop(b, -0.7, 0.05);
        let to = p.foe().map_or(0.0, |v| s.foot(v).0 - s.foot(who).0);
        return Body {
            roll: -10.0 * k * to.signum(),
            ..Body::SAME
        };
    }
    match p.told("swats").filter(|t| t.who.first() == Some(&who)) {
        Some(t) => slapped(b - t.b, s.foot(who).0 - s.foot(p.who).0),
        None => Body::SAME,
    }
}

/// Slapped `u` beats ago, from the side that it is `off` from: its head flies round, and it wobbles.
fn slapped(u: f64, off: f64) -> Body {
    let k = seg(u, -0.02, 0.05) * dmath::exp(-2.6 * u.max(0.0)) * (1.0 - seg(u, 1.2, 1.6));
    Body {
        by: (20.0 * off.signum() * k, 0.0, 16.0 * hop(u, 0.0, 0.3)),
        roll: 62.0 * off.signum() * k * dmath::cos(7.0 * u.max(0.0)),
        squash: (1.0 - 0.22 * hop(u, -0.02, 0.25), 1.0 + 0.16 * hop(u, -0.02, 0.25)),
        ..Body::SAME
    }
}

/// Up to the slap; what comes after it is the knots' ([`knotted`]).
fn never_forgets(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("swats").and_then(|t| t.who.first().copied()) else {
        return;
    };
    let comes = free(p).max(-2.7);
    if !(comes..0.0).contains(&b) {
        return;
    }
    let to = cheek(s, p.who, foe);
    let out = eo(seg(b, comes + 0.3, comes + 0.9));
    let back = ei(seg(b, -1.1, -0.45));
    let slap = ei(seg(b, -0.24, 0.0));
    let turn = lerp(waits(s, p.who), looks_at(s, p.who, foe), eo(seg(b, -1.4, -0.6)));
    face(
        fx,
        s,
        p.who,
        turn,
        spring(seg(b, comes, comes + 0.5)),
        0.3 * back - 0.2 * slap,
    );
    let line = between_all(&rests(s, p.who, turn, b), &drawn_back(s, p.who, turn), back);
    let line = between_all(&line, &reaches(s, p.who, turn, to), slap);
    let (tip, _) = hose(fx, s, p.who, &line, out, &[]);
    if slap > 0.05 {
        let way = angle(s.foot(p.who), (to.0, to.1));
        fx.streaks(tip, way, 90.0 * slap, 24.0, PALE, slap);
    }
}

/// The trunk with its knots, for as long as it remembers.
fn knotted(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&first) = it.came.who.first() else { return };
    if !s.there(it.by) {
        return;
    }
    let ends = it.goes + 0.32;
    let out = 1.0 - ei(seg(b, it.goes + 0.12, ends));
    if out <= 0.0 {
        return;
    }
    // Who tied each knot, when, and when it comes undone.
    let undone: Vec<&Told> = it.all("undone").collect();
    let tied = std::iter::once((1.1, first)).chain(it.all("ties").filter_map(|t| Some((t.b, *t.who.first()?))));
    let knots: Vec<(f64, usize, f64)> = tied
        .enumerate()
        .map(|(i, (at, who))| (at, who, undone.get(i).map_or(it.goes, |t| t.b - 0.3)))
        .collect();
    // It has a close look at the one it has slapped, and later it turns to everybody that it whacks.
    let shoots = |t: &Told| ei(seg(b, t.b - 0.26, t.b)) * (1.0 - eo(seg(b, t.b + 0.06, t.b + 0.24)));
    let mut turn = lerp(waits(s, it.by), looks_at(s, it.by, first), 1.0 - eo(seg(b, 0.8, 1.2)));
    for t in &undone {
        if let Some(&foe) = t.who.first() {
            let k = shoots(t).max(hop(b, t.b - 0.4, t.b + 0.4));
            turn = lerp(turn, looks_at(s, it.by, foe), k);
        }
    }
    let mut line = rests(s, it.by, turn, b);
    if b < 1.2 {
        let to = cheek(s, it.by, first);
        let off = 24.0 * eo(seg(b, 0.12, 0.35));
        let near = polar((to.0, to.1), angle(s.foot(first), s.foot(it.by)), off);
        let looks = (
            near.0 + 7.0 * wave(1.2 * b) * seg(b, 0.2, 0.4),
            near.1,
            to.2 + 16.0 * seg(b, 0.12, 0.35) + 9.0 * wave(1.7 * b) * seg(b, 0.2, 0.4),
        );
        line = between_all(&line, &reaches(s, it.by, turn, looks), 1.0 - eo(seg(b, 0.75, 1.15)));
    }
    // Every hit makes it tighter, and angry.
    let angry = it.last("ties", b).map_or(0.0, |t| 1.0 - seg(b, t.b + 0.1, t.b + 0.8));
    if angry > 0.0 {
        for (i, p) in line.iter_mut().enumerate().skip(1) {
            p.0 += 2.4 * i as f64 * angry * wave(8.0 * b + 0.2 * i as f64);
        }
    }
    // Pop, and out it shoots.
    for t in &undone {
        let Some(&foe) = t.who.first() else { continue };
        let k = shoots(t);
        if k > 0.0 {
            line = between_all(&line, &reaches(s, it.by, turn, cheek(s, it.by, foe)), k);
        }
    }
    face(fx, s, it.by, turn, out, 0.05 * wave(0.5 * b) + 0.35 * angry);
    let ties: Vec<Knot> = (knots.iter())
        .map(|&(at, who, opens)| Knot {
            tied: spring(seg(b, at, at + 0.35)) * (1.0 - eo(seg(b, opens, opens + 0.12))),
            room: eo(seg(b, at, at + 0.35)),
            col: s.color(who),
        })
        .collect();
    let (tip, ties) = hose(fx, s, it.by, &line, out, &ties);
    for (i, (&(_, who, opens), &p)) in knots.iter().zip(&ties).enumerate() {
        if let Some(u) = after(b, opens, 0.5).filter(|_| i < undone.len()) {
            fx.star(p, 26.0, s.color(who), u * 0.5 * s.beat, u64::from(it.id) + i as u64);
            fx.puff(p, 20.0, WHITE, u, u64::from(it.id) + 40 + i as u64);
        }
    }
    for t in it.all("ties") {
        // a snort
        if let Some(u) = after(b, t.b + 0.1, 0.6) {
            for side in [-1.0, 1.0] {
                let far = 16.0 + 34.0 * eo(u);
                fx.puff(
                    (tip.0 + side * far, tip.1 + 6.0, tip.2 - 8.0 + 6.0 * u),
                    15.0,
                    WHITE,
                    u,
                    u64::from(it.id) + 9,
                );
            }
        }
    }
    // The slap, and the whacks.
    let slaps =
        std::iter::once((0.0, first, 1.15)).chain(undone.iter().filter_map(|t| Some((t.b, *t.who.first()?, 0.85))));
    for (i, (at, foe, size)) in slaps.enumerate() {
        let age = (b - at) * s.beat;
        if (0.0..1.0).contains(&age) {
            let (on, way) = (cheek(s, it.by, foe), angle(s.foot(it.by), s.foot(foe)));
            fx.blow(on, Some(way), PINK, size, age, u64::from(it.id) + 100 + i as u64);
        }
    }
    if let Some(u) = after(b, 0.1, 1.2) {
        dizzy(fx, s.top(first), 1.3 * u, there(u, 0.0, 1.0, 0.15), GOLD);
    }
}

fn whacked(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if who == it.by {
        let k: f64 = it.all("ties").map(|t| hop(b, t.b, t.b + 0.4)).sum();
        let pops: f64 = it.all("undone").map(|t| hop(b, t.b - 0.3, t.b + 0.1)).sum();
        return Body {
            squash: (1.0 + 0.1 * k + 0.08 * pops, 1.0 - 0.12 * k + 0.05 * pops),
            ..Body::SAME
        };
    }
    let whacks = it
        .all("undone")
        .filter(|t| t.who.first() == Some(&who) && t.b <= b + 0.05);
    match whacks.last() {
        Some(t) => slapped(b - t.b, s.foot(who).0 - s.foot(it.by).0),
        None => Body::SAME,
    }
}

// ---- THE ELEPHANT

/// How big it is: twice as high as a ball.
const HUGE: f64 = 1.5;

/// Its run: the points it comes past, from where it stood on, and the beat it gets to each.
struct Bolt {
    pts: Vec<(f64, (f64, f64))>,
}

impl Bolt {
    fn of(s: &Scene, p: &Played) -> Option<Bolt> {
        let run = p.told("run")?;
        let pts = run.sq.iter().enumerate();
        let pts: Vec<_> = pts.map(|(i, &q)| (0.5 * (i as f64 - run.n), s.at(q))).collect();
        (pts.len() > 1).then_some(Bolt { pts })
    }

    fn goes(&self) -> f64 {
        self.pts[0].0
    }

    fn ends(&self) -> f64 {
        self.pts[self.pts.len() - 1].0
    }

    /// Where it is at beat `b`, which way it goes, and how far it has come, in squares.
    fn at(&self, b: f64) -> ((f64, f64), f64, f64) {
        let b = b.clamp(self.goes(), self.ends());
        let i = self.pts.windows(2).position(|w| b <= w[1].0).unwrap_or(0);
        let ((a, p), (z, q)) = (self.pts[i], self.pts[i + 1]);
        let u = seg(b, a, z);
        let mut way = angle(p, q);
        if i > 0 {
            way = turned(angle(self.pts[i - 1].1, p), way, 0.5 + 1.6 * u);
        }
        if let Some(&(_, r)) = self.pts.get(i + 2) {
            way = turned(way, angle(q, r), (1.6 * (u - 0.7)).max(0.0));
        }
        (along(p, q, u), way, i as f64 + u)
    }
}

/// When it is the elephant, and when it is a ball again.
fn is_huge(p: &Played, run: &Bolt) -> (f64, f64) {
    ((run.goes() - 0.42).max(free(p)), run.ends() + 0.35)
}

/// The square that jumps under its feet at the end of every step: how high.
fn jumps(b: f64, lands: f64) -> f64 {
    24.0 * hop(b, lands - 0.02, lands + 0.36)
}

fn trampled(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(run) = Bolt::of(s, p) else { return Body::SAME };
    let (from, to) = is_huge(p, &run);
    if who == p.who {
        if (from..to).contains(&b) {
            return Body::HIDDEN;
        }
        if b >= run.goes() && b < from {
            // (its trunk isn't free yet: it sets off as it is)
            let (at, foot) = (run.at(b).0, s.foot(who));
            return Body {
                by: (at.0 - foot.0, at.1 - foot.1, 20.0 * bump(run.at(b).2.rem_euclid(1.0))),
                ..Body::SAME
            };
        }
        // It stands still, and then the fright goes right through it.
        let fright = seg(b, from - 0.32, from - 0.2) * f64::from(u8::from(b < from));
        let lands = seg(b, to, to + 0.4);
        return Body {
            by: (
                2.4 * wave(12.0 * b) * fright,
                0.0,
                16.0 * hop(b, from - 0.36, from - 0.12),
            ),
            squash: (
                1.0 - 0.1 * fright + 0.2 * (1.0 - spring(lands)) * f64::from(u8::from(b >= to)),
                1.0 + 0.16 * fright - 0.24 * (1.0 - spring(lands)) * f64::from(u8::from(b >= to)),
            ),
            ..Body::SAME
        };
    }
    let foot = s.foot(who);
    let under = (run.pts.iter().skip(1))
        .filter(|(_, q)| dist(*q, foot) < 8.0)
        .map(|&(at, _)| jumps(b, at))
        .fold(0.0, f64::max);
    let mut hits = p.all("tramples").filter(|t| t.who.first() == Some(&who)).map(|t| t.b);
    let Some(first) = hits.next() else {
        // The floor shakes with its every step.
        let near = run
            .pts
            .iter()
            .skip(1)
            .map(|&(at, q)| hop(b, at, at + 0.3) * (1.0 - dist(q, foot) / 330.0).max(0.0));
        return Body::up(under.max(20.0 * near.fold(0.0, f64::max)));
    };
    // Flat as a rug, until it is all over.
    let last = hits.next().unwrap_or(first);
    let flat = seg(b, first - 0.06, first + 0.03) * (1.0 - spring(seg(b, last + 0.95, last + 1.6)));
    let peeks = hop(b, first + 0.55, last - 0.1);
    Body {
        by: (0.0, 0.0, under + 26.0 * hop(b, last + 0.95, last + 1.4)),
        squash: (1.0 + 0.6 * flat - 0.25 * peeks, 1.0 - 0.68 * flat + 0.25 * peeks),
        ..Body::SAME
    }
}

fn the_elephant(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(run) = Bolt::of(s, p) else { return };
    let (goes, ends) = (run.goes(), run.ends());
    let (from, to) = is_huge(p, &run);
    let start = run.pts[0].1;
    mouse(fx, s, &run, b);
    // The squares jump under it.
    let told = p.told("run");
    for (i, &(at, q)) in run.pts.iter().enumerate().skip(1) {
        let h = jumps(b, at);
        let Some(sq) = told.and_then(|t| t.sq.get(i)).filter(|_| h > 0.5) else {
            continue;
        };
        let tips = 0.13 * (h / 24.0) * wave(1.4 * (b - at));
        Hole::of(s, &[*sq]).draw(fx);
        Plate::of(s, &[*sq]).up(h).tipped(run.at(at - 0.1).1, tips).draw(fx);
        fx.dust(q, 100.0, seg(b, at, at + 0.7), u64::from(p.sn) + i as u64);
    }
    for (i, hit) in p.all("tramples").enumerate() {
        let on = s.at(hit.sq[0]);
        let age = (b - hit.b) * s.beat;
        if age >= 0.0 {
            fx.blow(
                up(on, 26.0),
                None,
                [255.0, 236.0, 150.0],
                1.35,
                age,
                u64::from(p.sn) + 7 * i as u64,
            );
            fx.shock(on, 170.0, seg(b, hit.b, hit.b + 0.55), WHITE);
        }
    }
    if let Some(u) = after(b, from - 0.05, 0.6) {
        cloud(fx, up(start, 60.0), 120.0, 10, PALE, u, p.sn);
    }
    if let Some(u) = after(b, to - 0.1, 0.7) {
        cloud(fx, up(run.at(ends).0, 60.0), 120.0, 10, PALE, u, p.sn + 1);
    }
    if !(from..to).contains(&b) {
        return;
    }
    // Out of its skin, up on its hind legs, and off.
    let grown = spring(seg(b, from, from + 0.3)) * (1.0 - ei(seg(b, ends + 0.12, to)));
    let (foot, way, far) = run.at(b);
    let runs = seg(b, goes - 0.05, goes + 0.1) * (1.0 - seg(b, ends - 0.05, ends + 0.1));
    let rears = seg(b, from, from + 0.2) * (1.0 - eo(seg(b, goes - 0.02, goes + 0.22)));
    let bound = bump(far.rem_euclid(1.0)) * runs;
    let looks = polar(foot, way, 300.0);
    // (the square that jumps up under it carries it, and never stands before its feet)
    let carried = (run.pts.iter().skip(1))
        .map(|&(at, q)| jumps(b, at) * (1.0 - dist(foot, q) / 80.0).max(0.0))
        .fold(0.0, f64::max);
    let mut c = Critter::new(
        behind(up(foot, 26.0 * bound + carried), -22.0),
        way,
        HUGE * (0.45 + 0.55 * grown) * grown.min(1.0),
    );
    c.leaning(0.07 * wave(far) * runs, -0.62 * rears + 0.13 * wave(far + 0.2) * runs);
    let stride = (far, runs);
    legs(
        &mut c,
        27.0,
        19.0,
        42.0,
        14.5,
        (stride.0 + 0.3, stride.1.max(0.5 * rears)),
    );
    legs(&mut c, -27.0, 20.0, 42.0, 15.5, stride);
    c.limb((-22.0, 0.0, 62.0), (20.0, 0.0, 64.0), 38.0, 34.0, SKIN);
    for side in [-1.0, 1.0] {
        c.ball((-36.0, 17.0 * side, 56.0), 27.0, SKIN).nearer(3.0);
    }
    c.bend(
        &[
            (-60.0, 0.0, 82.0),
            (-78.0, 6.0 * wave(2.0 * far), 92.0),
            (-92.0, 12.0 * wave(2.0 * far), 86.0),
        ],
        4.6,
        3.0,
        SKIN,
    )
    .ball((-96.0, 13.0 * wave(2.0 * far), 86.0), 6.4, DARK);
    c.limb((26.0, 0.0, 72.0), (46.0, 0.0, 84.0), 27.0, 23.0, SKIN);
    c.from(
        (60.0, 0.0, 94.0),
        0.16 * wave(0.7 * far) * runs,
        -0.12 + 0.12 * wave(far),
    );
    let toot = 8.0 * wave(2.0 * b);
    head(
        &mut c,
        1.12,
        &Face {
            ears: 0.94 + 0.2 * wave(2.0 * far + 2.0 * b),
            trunk: &[
                (22.0, 0.0, -4.0),
                (46.0, 0.3 * toot, -4.0),
                (62.0, 0.6 * toot, 20.0),
                (58.0, toot, 48.0),
                (70.0, 1.2 * toot, 60.0),
            ],
            look: up(
                if rears > 0.3 { start } else { looks },
                if rears > 0.3 { 0.0 } else { 60.0 },
            ),
            open: 1.0,
        },
        0.0,
    );
    c.draw(fx);
}

/// The square nearest to the middle of the stage where nobody stands.
fn middle(s: &Scene) -> (f64, f64) {
    let mid = (0.5 * (s.geo.x0 + s.geo.x1()), s.geo.front() - 0.5 * s.geo.depth());
    let far = |q: (f64, f64)| {
        dist(q, mid)
            + if s.nearest(q, 70.0, |_| false).is_some() {
                500.0
            } else {
                0.0
            }
    };
    let all = s.geo.squares().map(|(c, r)| s.geo.tc(f64::from(c), f64::from(r)));
    all.min_by(|&p, &q| far(p).total_cmp(&far(q))).unwrap_or(mid)
}

/// The mouse: it trots in, stands still, trots after the elephant, and in the end sits in the middle and washes its
/// whiskers.
fn mouse(fx: &mut Fx, s: &Scene, run: &Bolt, b: f64) {
    const LEAVES: f64 = 1.7;
    let (goes, ends) = (run.goes(), run.ends());
    let start = run.pts[0].1;
    // From the nearer side of the stage, and up to its feet.
    let (x0, x1) = (s.geo.x0, s.geo.x1());
    let side = if start.0 - x0 < x1 - start.0 { 1.0 } else { -1.0 };
    let stops = (start.0 + 70.0 * side, start.1 + 24.0);
    let comes = (stops.0 + 150.0 * side, stops.1 + 44.0);
    let middle = middle(s);
    let gone = ends + 0.7 + LEAVES;
    let here = seg(b, goes - 1.9, goes - 1.7) * (1.0 - ei(seg(b, gone, gone + 0.3)));
    if here <= 0.0 {
        return;
    }
    let trot = |p, q, a: f64, z: f64| (along(p, q, seg(b, a, z)), angle(p, q), dist(p, q) * seg(b, a, z) / 30.0);
    let (at, way, runs, sits) = if b < goes - 0.75 {
        let (at, way, n) = trot(comes, stops, goes - 1.9, goes - 0.8);
        (at, way, (n, 1.0 - seg(b, goes - 0.9, goes - 0.78)), 0.0)
    } else if b < goes + 0.7 {
        (stops, angle(stops, start), (0.0, 0.0), 0.0)
    } else if b < ends + 0.3 {
        // two squares behind it, in its tracks
        let b1 = b - 0.95;
        let (at, way, far) = run.at(b1);
        if b1 < goes {
            let (at, way, n) = trot(stops, start, goes + 0.7, goes + 0.95);
            (at, way, (n, 1.0), 0.0)
        } else {
            (at, way, (2.0 * far, 1.0), 0.0)
        }
    } else {
        let b1 = ends + 0.3 - 0.95;
        let (p, _, _) = run.at(b1);
        let (at, way, n) = trot(p, middle, ends + 0.3, ends + 1.0);
        let there = seg(b, ends + 1.0, ends + 1.15);
        (at, turned(way, dmath::PI / 2.0 - 0.3, there), (n, 1.0 - there), there)
    };
    const WHITE_COAT: V3 = [250.0, 248.0, 255.0];
    const TAIL: V3 = [250.0, 160.0, 186.0];
    let bob = 5.0 * runs.1 * wave(runs.0).abs();
    let mut c = Critter::new(up(at, bob), way, 0.74 * here);
    let wash = sits * wave(3.0 * b);
    if sits < 0.5 {
        c.legs(&[(12.0, 8.0), (-12.0, 9.0)], 13.0, 3.6, runs, WHITE_COAT, TAIL)
            .limb((-13.0, 0.0, 21.0), (9.0, 0.0, 20.0), 16.0, 12.0, WHITE_COAT);
        c.from((22.0, 0.0, 29.0), 0.0, 0.0);
    } else {
        c.ball((0.0, 0.0, 17.0), 17.0, WHITE_COAT)
            .limb((0.0, 0.0, 22.0), (3.0, 0.0, 36.0), 13.0, 10.0, WHITE_COAT);
        c.from((7.0, 0.0, 48.0), 0.0, 0.1);
    }
    c.ball((0.0, 0.0, 0.0), 13.0, WHITE_COAT)
        .limb((8.0, 0.0, -2.0), (17.0, 0.0, -5.0), 8.0, 4.0, WHITE_COAT)
        .ball((20.5, 0.0, -4.5), 3.6, TAIL)
        .eyes(
            (9.0, 7.5, 4.5),
            4.6,
            up(if b < goes + 0.7 { start } else { middle }, 90.0),
            b,
        );
    for side in [-1.0, 1.0] {
        c.ball((-4.0, 12.0 * side, 13.0), 10.5, WHITE_COAT)
            .patch((-0.5, 12.5 * side, 13.0), 6.8, TAIL);
    }
    c.from((0.0, 0.0, 0.0), 0.0, 0.0);
    if sits >= 0.5 {
        // both paws at its whiskers
        for side in [-1.0, 1.0] {
            c.limb(
                (6.0, 9.0 * side, 27.0),
                (20.0, 6.0 * side, 41.0 + 5.0 * wash * side),
                4.0,
                3.6,
                WHITE_COAT,
            )
            .nearer(8.0);
        }
    }
    c.tail((-22.0, 0.0, 12.0), 40.0, 0.35, 0.8 * wave(1.5 * b), (3.4, 2.2), TAIL);
    c.draw(fx);
}
