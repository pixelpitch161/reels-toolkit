//! Drums, the wind-up monkey: the ball is its belly, with a round head on top, a key in its back and two cymbals. Its arms on
//! springs, a banana and its peel, a jack-in-the-box with one more monkey in it, and a stage in the dark.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => clap_trap(fx, s, p, b),
        Slot::Lv2 => banana(fx, s, p, b),
        Slot::Lv3 => box_flies(fx, s, p, b),
        Slot::Low => lights_out(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "peel" => peel_on_it(fx, s, it, b),
        "box" => jack_in_the_box(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if p.slot == Slot::Low {
        return in_the_dark(s, p, b, who);
    }
    if who == p.who {
        return clockwork(p, b);
    }
    match p.slot {
        Slot::Ability => clapped(s, p, b, who),
        Slot::Lv3 if p.foe() == Some(who) => bonked(b),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "peel" => slipping(s, it, b, who),
        "box" => tiptoe(s, it, b, who),
        _ => Body::SAME,
    }
}

// ---- the monkey

const FUR: V3 = [232.0, 122.0, 36.0];
const DARK_FUR: V3 = [160.0, 72.0, 28.0];
const SKIN: V3 = [240.0, 162.0, 100.0];
const FEZ: V3 = [212.0, 34.0, 48.0];
const CYMBAL: V3 = [255.0, 202.0, 58.0];
const STEEL: V3 = [196.0, 206.0, 226.0];
const BLACK: V3 = [26.0, 20.0, 34.0];
const BANANA: V3 = [255.0, 216.0, 40.0];
const PULP: V3 = [255.0, 246.0, 200.0];

/// Clockwork: from one side to the other with every half beat, in a jerk. -1 to 1.
fn ticks(b: f64) -> f64 {
    let n = (2.0 * b).floor();
    let side = if n.rem_euclid(2.0) < 0.5 { 1.0 } else { -1.0 };
    lerp(-side, side, spring((2.0 * b - n) / 0.7))
}

/// How it looks at you.
#[derive(Clone, Copy)]
struct Face {
    /// Where its pupils are in its eyes: to the right and up, -1 to 1.
    look: (f64, f64),
    /// How far its mouth is open, 0 to 1.
    mouth: f64,
}

impl Face {
    /// It grins at you.
    const GRINS: Face = Face {
        look: (0.0, -0.2),
        mouth: 0.0,
    };

    /// It laughs, up and down with every quarter of a beat.
    fn laughs(b: f64) -> Face {
        Face {
            look: (0.0, 0.3),
            mouth: 0.35 + 0.65 * wave(2.0 * b).abs(),
        }
    }
}

/// Its round head with its big ears and its red fez, the middle of it at `place`, `size` times 60 units wide.
fn head(fx: &mut Fx, place: Place, size: f64, face: Face) {
    if size < 0.1 {
        return;
    }
    let mut t = Tool::sized(place, size);
    for side in [-1.0, 1.0] {
        t.dot((33.0 * side, 3.0), 15.0, FUR)
            .dot((34.0 * side, 3.0), 9.0, [255.0, 160.0, 120.0]);
    }
    t.oval((0.0, 0.0), 33.0, 31.0, FUR)
        .slab(&[(-18.0, 22.0), (-13.0, 47.0), (13.0, 47.0), (18.0, 22.0)], FEZ)
        .oval((0.0, 47.0), 13.0, 4.5, mix(FEZ, WHITE, 0.3))
        .taper(&[(0.0, 49.0), (15.0, 46.0), (21.0, 34.0)], 2.6, 2.6, GOLD)
        .dot((21.0, 30.0), 6.0, GOLD)
        .oval((-11.0, 4.0), 15.0, 15.0, SKIN)
        .oval((11.0, 4.0), 15.0, 15.0, SKIN)
        .oval((0.0, -14.0), 25.0, 16.0, SKIN);
    for side in [-1.0, 1.0] {
        let eye = (11.5 * side, 6.5);
        t.dot(eye, 12.8, BLACK).flat().dot(eye, 11.0, WHITE).flat();
        t.dot((eye.0 + 4.5 * face.look.0, eye.1 + 4.5 * face.look.1), 5.2, BLACK);
    }
    // a wide mouth full of teeth
    let deep = 12.0 * face.mouth;
    let teeth = |top: f64, foot: f64| {
        [
            (-20.0, top + 4.0),
            (-9.0, top),
            (9.0, top),
            (20.0, top + 4.0),
            (15.0, foot + 3.0),
            (8.0, foot),
            (-8.0, foot),
            (-15.0, foot + 3.0),
        ]
    };
    t.oval((0.0, -17.0 - 0.6 * deep), 21.0, 7.5 + deep, [110.0, 16.0, 32.0]);
    t.slab(&teeth(-11.5, -21.5), WHITE).flat();
    if deep < 4.0 {
        t.rod((-16.0, -15.0), (16.0, -15.0), 1.1, BLACK);
    }
    fx.tool(t);
}

/// The wind-up monkey, whose belly is the ball of a Drums.
struct Monkey {
    /// The middle of its belly.
    mid: P3,
    /// How far it has popped out of it, 0 to 1.
    out: f64,
    /// How far it leans, radians.
    lean: f64,
    /// How high its head is over the middle of its belly.
    tall: f64,
    /// How far the key in its back has turned, in turns.
    key: f64,
    face: Face,
    /// Its hands with the cymbals beside its belly, to the right and up from the middle of that; none while they are somewhere
    /// else.
    hands: Option<[(f64, f64); 2]>,
}

/// Its hands as it waits for its turn to clap.
fn at_rest(b: f64) -> [(f64, f64); 2] {
    let k = 7.0 * ticks(b);
    [(-62.0 + k, 4.0), (62.0 - k, 4.0)]
}

/// Its hands `u` of the way to a clap.
fn claps(u: f64) -> [(f64, f64); 2] {
    [(-lerp(70.0, 11.0, u), 6.0), (lerp(70.0, 11.0, u), 6.0)]
}

impl Monkey {
    /// The one on the ball of fighter `who`, in beat `b`, when nothing special goes on.
    fn on(s: &Scene, who: usize, b: f64) -> Monkey {
        Monkey {
            mid: s.mid(who),
            out: 1.0,
            lean: 0.10 * ticks(b),
            // (its health bar is the collar round its neck; at the very back there is no room for one)
            tall: lerp(64.0, 92.0, seg(s.foot(who).1, 60.0, 130.0)),
            key: 0.25 * ((2.0 * b).floor() + spring((2.0 * b).rem_euclid(1.0) / 0.7)),
            face: Face::GRINS,
            hands: Some(at_rest(b)),
        }
    }

    /// The same, popping up as its turn starts and gone again at beat `z`.
    fn in_turn(s: &Scene, p: &Played, b: f64, z: f64) -> Monkey {
        let mut it = Monkey::on(s, p.who, b);
        it.out = spring(seg(b, -3.95, -3.3)) * (1.0 - ei(seg(b, z - 0.35, z)));
        it
    }

    /// Where the middle of its head is.
    fn head_at(&self) -> P3 {
        Place::facing(behind(self.mid, -30.0), self.lean).point((0.0, lerp(16.0, self.tall, self.out)))
    }

    /// Where its hand with a banana is, of which this much is `left`: beside it, and with `bite` the end of it in its mouth.
    fn eats(&self, side: f64, left: f64, bite: f64) -> (f64, f64) {
        let long = 1.15 * lerp(6.0, 52.0, left) - 8.0;
        let near = (side * (9.0 + 0.6 * long), self.tall - 18.0 - 0.8 * long);
        (lerp(66.0 * side, near.0, bite), lerp(40.0, near.1, bite))
    }

    fn draw(&self, fx: &mut Fx) {
        let k = self.out.clamp(0.0, 1.1);
        if k < 0.08 {
            return;
        }
        // behind the ball: the key in its back, and its tail
        let mut back = Tool::new(Place::facing(behind(self.mid, 30.0), self.lean));
        let (ux, uy) = (-0.86, 0.5);
        let p = |d: f64, e: f64| (d * ux - e * uy, d * uy + e * ux);
        let far = 24.0 + 26.0 * k;
        let w = 0.25 + 0.75 * wave(self.key).abs();
        back.rod(p(20.0, 0.0), p(far + 12.0, 0.0), 6.0, BRASS).metal();
        let ring = |side: f64, r: f64| -> Vec<(f64, f64)> {
            let at = |i: u32| {
                let a = f64::from(i) * dmath::TAU / 14.0;
                p(
                    far + 24.0 + (r + 2.0) * dmath::cos(a),
                    w * (15.0 * side + r * dmath::sin(a)),
                )
            };
            (0..14).map(at).collect()
        };
        for side in [-1.0, 1.0] {
            back.slab(&ring(side, 15.0), CYMBAL).metal();
            back.slab(&ring(side, 6.5), DARK_FUR);
        }
        let curl = [
            (26.0, -30.0),
            (58.0, -42.0),
            (84.0, -36.0),
            (95.0, -18.0),
            (85.0, -4.0),
            (73.0, -11.0),
            (78.0, -22.0),
        ];
        back.taper(&curl.map(|(x, y)| (x * k, y)), 6.0, 4.5, DARK_FUR);
        fx.tool(back);
        // its feet
        let mut feet = Tool::new(Place::facing(behind(self.mid, -34.0), 0.0));
        for side in [-1.0, 1.0] {
            feet.oval((20.0 * side, -43.0), 17.0 * k, 9.0 * k, DARK_FUR);
        }
        fx.tool(feet);
        let mut neck = Tool::new(Place::facing(behind(self.mid, 14.0), self.lean));
        neck.taper(
            &[(0.0, 24.0), (0.0, lerp(16.0, self.tall, self.out) - 14.0)],
            22.0,
            17.0,
            DARK_FUR,
        );
        fx.tool(neck);
        // its arms, a cymbal in every hand
        if let Some(hands) = self.hands {
            for (side, hand) in [-1.0, 1.0].into_iter().zip(hands) {
                let mut arm = Tool::new(Place::facing(behind(self.mid, -38.0), self.lean));
                let hand = (hand.0 * k.min(1.0), hand.1);
                arm.taper(
                    &[(35.0 * side, 18.0), (hand.0.abs().max(46.0) * side, 20.0), hand],
                    8.0,
                    7.0,
                    FUR,
                )
                .oval(hand, 12.0 * k, 30.0 * k, CYMBAL)
                .metal()
                .oval(
                    (hand.0 - 2.0 * side, hand.1),
                    5.0 * k,
                    10.0 * k,
                    mix(CYMBAL, WHITE, 0.45),
                );
                fx.tool(arm);
            }
        }
        let at = self.head_at();
        head(fx, Place::facing(at, self.lean), 0.3 + 0.7 * k, self.face);
    }
}

/// It walks in jerks, from one foot to the other.
fn clockwork(p: &Played, b: f64) -> Body {
    let k = there(b, -3.9, 1.6, 0.4);
    let walks = 5.0 + 4.0 * f64::from(u8::from(b < 0.0 && !p.steps.is_empty()));
    let press = 0.05 * k * bump((2.0 * b).rem_euclid(1.0));
    Body {
        roll: walks * k * ticks(b),
        squash: (1.0 - press, 1.0 + press),
        ..Body::SAME
    }
}

// ---- Clap trap

/// When its arms shoot out, have got hold, are wide apart, let go again, and when everybody is back home.
const OUT: f64 = -1.0;
const GRABS: f64 = -0.62;
const WIDE: f64 = -0.24;
const LETS_GO: f64 = 0.42;
const HOME: f64 = 1.15;

/// What a clap claps together.
struct Clap {
    /// Over which floor point.
    at: (f64, f64),
    /// Whom: from where, and from which side (-1 left, 1 right).
    whom: Vec<(usize, (f64, f64), f64)>,
    /// How far from the middle of it all each is as it claps.
    gap: f64,
    /// Whether the other hand holds a tent, or something that stays where it stands.
    tent: bool,
    thing: bool,
    /// Where the stage ends to the right.
    edge: f64,
}

impl Clap {
    fn of(s: &Scene, p: &Played) -> Option<Clap> {
        let told = p.told("clap")?;
        let (me, foe) = (s.at(p.at), *told.who.first()?);
        let home = s.at(*told.sq.first()?);
        let other = told.sq.get(1).map(|&q| s.at(q));
        // (straight before or behind it: to the side with more room)
        let side = |from: f64| match home.0 - from {
            d if d.abs() > 1.0 => d.signum(),
            _ if me.0 < 0.5 * s.geo.side() => 1.0,
            _ => -1.0,
        };
        let before = (me.0, (me.1 + 84.0).min(s.geo.front() + 24.0));
        Some(match (told.n as u32, other) {
            (2, Some(place)) => {
                let left = if home.0 <= place.0 { -1.0 } else { 1.0 };
                let second = told.who.get(1).copied().unwrap_or(foe);
                Clap {
                    at: before,
                    whom: vec![(foe, home, left), (second, place, -left)],
                    gap: 21.0,
                    tent: false,
                    thing: false,
                    edge: s.geo.side(),
                }
            }
            (1, Some(place)) => Clap {
                at: place,
                whom: vec![(foe, home, side(place.0))],
                gap: 48.0,
                tent: false,
                thing: true,
                edge: s.geo.side(),
            },
            _ => Clap {
                at: before,
                whom: vec![(foe, home, side(me.0))],
                gap: 21.0,
                tent: true,
                thing: false,
                edge: s.geo.side(),
            },
        })
    }

    /// How far apart its arms are on `side`: not over the edge of the stage.
    fn wide(&self, side: f64) -> f64 {
        let room = if side < 0.0 { self.at.0 } else { self.edge - self.at.0 };
        room.clamp(95.0, 165.0)
    }

    /// Where whatever is held on `side` is in beat `b`, coming from `home`.
    fn spot(&self, home: P3, side: f64, b: f64) -> P3 {
        let wide = (self.at.0 + self.wide(side) * side, self.at.1 - 12.0, 52.0);
        let shut = (self.at.0 + self.gap * side, self.at.1, 14.0);
        if b < WIDE {
            between(home, wide, eo(seg(b, GRABS, WIDE)))
        } else if b < LETS_GO {
            between(wide, shut, ei(seg(b, WIDE, 0.0)))
        } else {
            Throw::new(shut, home, 90.0).at(seg(b, LETS_GO, HOME))
        }
    }
}

/// How flat somebody is: a coin between its hands, a pancake as it lands again, and round.
fn coin(b: f64) -> Body {
    if b < 0.0 {
        let k = seg(b, WIDE, -0.02);
        return Body {
            squash: (1.0 + 0.12 * k, 1.0 - 0.08 * k),
            ..Body::SAME
        };
    }
    if b < HOME {
        let shakes = 0.05 * wave(6.0 * b) * (1.0 - seg(b, 0.0, LETS_GO));
        let turns = seg(b, LETS_GO, HOME);
        return Body {
            squash: (0.34 + shakes, 1.24 - shakes),
            roll: 360.0 * turns,
            ..Body::SAME
        };
    }
    let up = spring(seg(b, HOME + 0.35, HOME + 1.2));
    Body {
        squash: (lerp(1.42, 1.0, up), lerp(0.34, 1.0, up)),
        ..Body::SAME
    }
}

fn clapped(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(clap) = Clap::of(s, p) else { return Body::SAME };
    let Some(&(_, home, side)) = clap.whom.iter().find(|w| w.0 == who) else {
        return Body::SAME;
    };
    if !(GRABS..HOME + 1.2).contains(&b) {
        return Body::SAME;
    }
    let at = clap.spot(up(home, 0.0), side, b);
    coin(b).and(Body {
        by: (at.0 - home.0, at.1 - home.1, at.2),
        ring: if b < HOME { 0.0 } else { 1.0 },
        ..Body::SAME
    })
}

fn clap_trap(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let mut monkey = Monkey::in_turn(s, p, b, 2.6);
    let Some(clap) = Clap::of(s, p) else {
        monkey.draw(fx);
        return;
    };
    let age = b * s.beat;
    // its arms go in, and come out again on springs
    if (OUT - 0.2..HOME + 0.25).contains(&b) {
        monkey.hands = None;
        monkey.lean = 0.0;
    }
    if b >= 0.0 {
        monkey.face = Face::laughs(b);
        monkey.lean = 0.06 * wave(2.0 * b);
    } else if b > OUT {
        monkey.face = Face {
            look: (0.0, -0.8),
            mouth: seg(b, OUT, GRABS),
        };
    }
    monkey.draw(fx);
    // the tent out of the crowd, and back into it
    let first = clap.whom.first().map_or(1.0, |w| w.2);
    let camp = (
        (clap.at.0 - 130.0 * first).clamp(50.0, s.geo.side() - 50.0),
        (s.geo.front() + 70.0).max(clap.at.1 + 60.0),
        -56.0,
    );
    let in_hand = |b: f64| clap.spot(camp, -first, b);
    if clap.tent && b < HOME + 0.9 {
        // (squeezed between its hands, and springs open again as soon as it is let go)
        let flat = if b < -0.03 {
            1.0
        } else {
            lerp(0.46, 1.0, spring(seg(b, LETS_GO, LETS_GO + 0.5)))
        };
        let roll = 2.0 * dmath::PI * -first * seg(b, LETS_GO, HOME);
        let grows = spring(seg(b, -3.2, -2.6)) * (1.0 - ei(seg(b, HOME + 0.4, HOME + 0.9)));
        // (its door to the middle, where no hand is before it)
        tent(fx, in_hand(b), grows, -first * flat, roll, p.sn);
    }
    // two arms on springs, a big hand at the end of each
    let back = seg(b, LETS_GO, LETS_GO + 0.45);
    if (OUT..LETS_GO + 0.45).contains(&b) {
        let reach = |side: f64| -> P3 {
            let hers = clap.whom.iter().find(|w| w.2 == side);
            let (x, y, h) = match hers {
                Some(w) => {
                    let mid = if b < LETS_GO {
                        s.mid(w.0)
                    } else {
                        s.mid_at(w.0, p.one + LETS_GO * s.beat)
                    };
                    (mid.0, mid.1, mid.2)
                }
                None if clap.thing => (clap.at.0, clap.at.1, 48.0),
                None => {
                    let (x, y, h) = in_hand(b.min(LETS_GO));
                    (x, y, h + 40.0)
                }
            };
            let out = lerp(44.0, 34.0, ei(seg(b, WIDE, 0.0)));
            (x + out * side, y + 6.0, h)
        };
        for side in [-1.0, 1.0] {
            let from = (monkey.mid.0 + 36.0 * side, monkey.mid.1 + 6.0, monkey.mid.2 + 8.0);
            let to = between(from, reach(side), eo(seg(b, OUT, GRABS)) * (1.0 - ei(back)));
            let mitt = Mitt {
                at: to,
                side,
                shut: seg(b, GRABS - 0.08, GRABS),
                flat: eo(seg(b, WIDE - 0.05, WIDE + 0.08)),
            };
            // (short springs bend: its elbows go out as it claps)
            let bends = 58.0 * seg(b, WIDE, 0.0) * (1.0 - back);
            spring_arm(fx, from, mitt.wrist(), 10.0, bends * side);
            mitt.draw(fx);
        }
    }
    if b < 0.0 {
        return;
    }
    // (behind the two hands, so that you see what is between them)
    let at = (clap.at.0, clap.at.1 - 16.0, 56.0);
    fx.blow(at, None, GOLD, 1.6, age, p.sn.into());
    fx.shock(clap.at, 190.0, seg(age, 0.0, 0.45), GOLD);
    if let Some(u) = after(b, 0.0, 0.7) {
        for (i, wide) in [(0u32, 1.0), (1, 0.6)] {
            fx.ring3(
                at,
                (40.0 + 130.0 * eo(u)) * wide,
                13.0,
                [GOLD, WHITE][i as usize],
                1.0 - u,
            );
        }
    }
    for &(who, home, _) in &clap.whom {
        fx.dust(home, 60.0, seg(b, HOME, HOME + 0.8), u64::from(p.sn) + who as u64);
    }
}

/// A coiled spring from one point to another, `wide` to either side and bent by `bends` to the right (or to the left, below 0).
/// It goes behind whoever stands on its way.
fn spring_arm(fx: &mut Fx, from: P3, to: P3, wide: f64, bends: f64) {
    let (dx, dy, dh) = (to.0 - from.0, to.1 - from.1, to.2 - from.2);
    let long = (dx * dx + dy * dy + dh * dh).sqrt();
    if long < 14.0 {
        return;
    }
    let place = Place::axis(behind(between(from, to, 0.5), 40.0), (dx, dy, dh));
    // (sideways on the screen, as far as that is across the arm)
    let bow = bends * place.y.0;
    let mut t = Tool::new(place);
    let n = ((long + bow.abs()) / 11.0).round().clamp(8.0, 22.0) as u32;
    let pts: Vec<(f64, f64)> = (0..=n)
        .map(|i| {
            let u = f64::from(i) / f64::from(n);
            let ends = if i == 0 || i == n { 0.0 } else { 1.0 };
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            (long * (u - 0.5), wide * side * ends + bow * 4.0 * u * (1.0 - u))
        })
        .collect();
    t.taper(&pts, 4.4, 4.4, STEEL).metal();
    fx.tool(t);
}

/// One of its two big hands, at the end of a spring.
struct Mitt {
    /// Its palm.
    at: P3,
    /// On which arm it is: -1 the left one on the screen, 1 the right one.
    side: f64,
    /// How far its fingers are shut round something on its inner side, 0 to 1.
    shut: f64,
    /// 0 as it grabs, its fingers to the inside; 1 as it claps, its fingers up and its wrist low and outside.
    flat: f64,
}

impl Mitt {
    /// A point of it between the one while it grabs and the one while it claps: to the inside and up from its palm.
    fn p(&self, grabs: (f64, f64), claps: (f64, f64)) -> (f64, f64) {
        (
            -self.side * lerp(grabs.0, claps.0, self.flat),
            lerp(grabs.1, claps.1, self.flat),
        )
    }

    fn place(&self) -> Place {
        Place::facing(behind(self.at, -50.0), 0.0)
    }

    /// Where the spring is fixed to it.
    fn wrist(&self) -> P3 {
        behind(self.place().point(self.p((-26.0, 0.0), (-19.0, -40.0))), 50.0)
    }

    fn draw(&self, fx: &mut Fx) {
        let mut t = Tool::new(self.place());
        // its wrist, with a brass ring round it
        t.taper(
            &[
                self.p((0.0, 0.0), (0.0, -10.0)),
                self.p((-14.0, 0.0), (-11.0, -28.0)),
                self.p((-23.0, 0.0), (-17.0, -39.0)),
            ],
            15.0,
            11.0,
            FUR,
        )
        .rod(
            self.p((-21.0, -13.0), (-28.0, -29.0)),
            self.p((-21.0, 13.0), (-4.0, -39.0)),
            6.0,
            CYMBAL,
        )
        .metal();
        // three fingers with a dark line between them, and a thumb
        let shut = self.shut;
        let fingers = [
            ((17.0, 31.0), (-9.0, 4.0), (-15.0, 28.0), (-17.0, 45.0)),
            ((2.0, 35.0), (0.0, 10.0), (-1.0, 34.0), (0.0, 58.0)),
            ((-13.0, 29.0), (9.0, 4.0), (12.0, 28.0), (16.0, 47.0)),
        ];
        for ((y, long), root, mid, tip) in fingers {
            t.taper(
                &[
                    self.p((4.0, 0.8 * y), root),
                    self.p((0.62 * long, y * lerp(1.7, 1.1, shut)), mid),
                    self.p((long, y * lerp(2.0, 0.85, shut)), tip),
                ],
                8.5,
                7.0,
                FUR,
            );
        }
        t.oval(
            (0.0, self.p((0.0, 0.0), (0.0, -8.0)).1),
            19.0,
            lerp(20.0, 23.0, self.flat),
            FUR,
        );
        for (y, foot, top) in [(9.0, (-6.0, 6.0), (-8.5, 38.0)), (-6.0, (6.0, 6.0), (7.5, 38.0))] {
            t.rod(
                self.p((8.0, 0.9 * y), foot),
                self.p((28.0, y * lerp(1.9, 0.95, shut)), top),
                1.6,
                mix(FUR, INK, 0.75),
            )
            .flat();
        }
        t.taper(
            &[
                self.p((-6.0, 10.0), (1.0, -20.0)),
                self.p((4.0, 27.0), (14.0, -9.0)),
                self.p((lerp(12.0, 18.0, shut), lerp(38.0, 30.0, shut)), (20.0, 9.0)),
            ],
            8.5,
            7.0,
            mix(FUR, WHITE, 0.16),
        );
        fx.tool(t);
    }
}

/// A tent from the camp of the festival at `at`, `size` of its size and `wide` of its width, turned by `roll`: its open front with
/// the flaps tied back (to the left, and to the right with a `wide` below 0), one long side, and a small flag on top.
fn tent(fx: &mut Fx, at: P3, size: f64, wide: f64, roll: f64, seed: u32) {
    if size < 0.1 {
        return;
    }
    let cloth: V3 = [[255.0, 84.0, 160.0], [40.0, 200.0, 214.0], [140.0, 214.0, 60.0]][(seed / 2 % 3) as usize];
    let light = mix(cloth, WHITE, 0.45);
    let mut t = Tool::sized(Place::facing(behind(up((at.0, at.1), at.2 + 44.0), -4.0), roll), size);
    // (squeezed, it is a little taller)
    let p = |x: f64, y: f64| (x * wide, y * lerp(1.18, 1.0, wide.abs().min(1.0)) - 46.0);
    let (top, far) = (p(-14.0, 84.0), p(38.0, 90.0));
    let wood = [120.0, 90.0, 60.0];
    // its pole with the flag
    t.rod(p(-14.0, 80.0), p(-14.0, 112.0), 2.6, wood)
        .slab(&[p(-13.0, 112.0), p(16.0, 103.0), p(-13.0, 94.0)], GOLD)
        .flat();
    // the long side, in broad stripes
    t.slab(&[top, far, p(78.0, 8.0), p(28.0, 0.0)], mix(cloth, INK, 0.22));
    for k in [0.2, 0.62] {
        let edge = |k: f64| (p(-14.0 + 52.0 * k, 84.0 + 6.0 * k), p(28.0 + 50.0 * k, 8.0 * k));
        let ((a, b), (c, d)) = (edge(k), edge(k + 0.2));
        t.slab(&[a, c, d, b], mix(light, INK, 0.1));
    }
    // the front, dark inside, with a flap to either side
    t.slab(&[p(-62.0, 0.0), top, p(28.0, 0.0)], cloth)
        .slab(&[p(-46.0, 0.0), p(-14.0, 70.0), p(14.0, 0.0)], [46.0, 24.0, 58.0])
        .flat()
        .slab(&[p(-46.0, 0.0), p(-14.0, 72.0), p(-38.0, 24.0), p(-37.0, 0.0)], light)
        .slab(&[p(14.0, 0.0), p(-14.0, 72.0), p(7.0, 24.0), p(5.0, 0.0)], light);
    // pegs
    for x in [-62.0, 28.0, 78.0] {
        let foot = if x > 50.0 { 8.0 } else { 0.0 };
        t.rod(p(x, foot + 2.0), p(x + 5.0 * x.signum(), foot - 7.0), 2.6, wood);
    }
    fx.tool(t);
}

// ---- MONKEY BUSINESS

/// When it throws the peel.
const THROWS: f64 = -0.75;

/// It eats a banana, a bite on every beat, and throws the peel.
fn banana(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let mut monkey = Monkey::in_turn(s, p, b, 2.2);
    let Some(foe) = p.foe() else {
        monkey.draw(fx);
        return;
    };
    // (from the square it plays on, so that the banana doesn't change hands while it walks there)
    let (me, to) = (s.at(p.at), s.foot(foe));
    let side = if to.0 >= me.0 { 1.0 } else { -1.0 };
    let bites = [-3.0, -2.0, -1.0];
    let bite = bites.iter().map(|&t| hop(b, t - 0.35, t)).fold(0.0, f64::max);
    let munches = bites.iter().any(|&t| b >= t && b < t + 0.5);
    monkey.face = Face {
        look: (if b < THROWS { 0.0 } else { 0.9 * side }, -0.3),
        mouth: if munches { 0.5 * wave(4.0 * b).abs() } else { bite },
    };
    if b >= 0.0 {
        monkey.face = Face::laughs(b);
    }
    // the hand with the banana goes to its mouth, and then swings
    let swing = seg(b, -0.95, THROWS);
    let eaten = bites.iter().filter(|&&t| b >= t).count() as f64 / 3.0;
    let hand = if b < THROWS - 0.2 {
        monkey.eats(side, 1.0 - eaten, bite)
    } else {
        (side * lerp(50.0, 88.0, swing), lerp(74.0, 40.0, swing))
    };
    let holds = there(b, -3.8, THROWS, 0.2) > 0.0 && b < THROWS;
    if holds {
        // (both cymbals rest while it eats)
        let other = [(-62.0, 4.0), (62.0, 4.0)];
        monkey.hands = None;
        monkey.draw(fx);
        for (i, rest) in other.into_iter().enumerate() {
            let its = if i == 0 { -1.0 } else { 1.0 };
            let mut arm = Tool::new(Place::facing(behind(monkey.mid, -38.0), monkey.lean));
            if its == side {
                arm.taper(&[(35.0 * its, 14.0), (58.0 * its, 16.0), hand], 8.0, 8.0, FUR)
                    .dot(hand, 11.0, FUR);
                fx.tool(arm);
            } else {
                arm.taper(&[(35.0 * its, 18.0), (54.0 * its, 18.0), rest], 8.0, 7.0, FUR)
                    .oval(rest, 12.0, 30.0, CYMBAL)
                    .metal();
                fx.tool(arm);
            }
        }
        let at = Place::facing(behind(monkey.mid, -56.0), monkey.lean).point(hand);
        let grows = spring(seg(b, -3.8, -3.45));
        a_banana(
            fx,
            at,
            -lerp(0.1, 0.64, bite) * side,
            1.15 * grows,
            1.0 - eaten,
            seg(b, -3.45, -3.2),
        );
        for (i, &t) in bites.iter().enumerate() {
            let head = monkey.head_at();
            let crumbs = up((head.0, head.1 + 12.0), head.2 - 14.0);
            fx.chips(
                crumbs,
                None,
                (b - t) * s.beat,
                0.5,
                5,
                150.0,
                PULP,
                u64::from(p.sn) + i as u64,
            );
        }
        return;
    }
    monkey.draw(fx);
    if (THROWS..0.0).contains(&b) {
        let from = Place::facing(behind(monkey.mid, -56.0), 0.0).point(hand);
        let fly = Throw::new(from, s.top(foe), 170.0).in_view(s, 40.0);
        let u = seg(b, THROWS, 0.0);
        fx.trail(&fly.trail(u, 0.35), 26.0, BANANA, 0.5);
        peel(fx, fly.at(u), 1.25, 9.0 * u * side, 0.9 + 0.2 * wave(3.0 * u), 0.0);
    }
}

/// A banana in its peel at `at`, leaning by `roll`: `left` of it is still there, and its peel is `open` round it.
fn a_banana(fx: &mut Fx, at: P3, roll: f64, size: f64, left: f64, open: f64) {
    if size < 0.1 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), size);
    // the pulp, what is left of it, out of the peel
    if left > 0.05 {
        let top = lerp(6.0, 52.0, left);
        t.taper(&[(0.0, 0.0), (2.0, 0.5 * top), (0.0, top)], 10.5, 8.0, PULP);
    }
    t.taper(&[(-3.0, -30.0), (0.0, -14.0), (0.0, 6.0)], 6.0, 11.5, BANANA)
        .dot((-4.0, -33.0), 5.0, [120.0, 90.0, 30.0]);
    // its flaps hang down to the sides
    for (x, y) in [(-32.0, -10.0), (30.0, -12.0), (-12.0, -20.0), (13.0, -20.0)] {
        let tip = (x * open, lerp(40.0, y, open));
        t.taper(
            &[(0.12 * x, 6.0), (0.75 * x * open, lerp(26.0, 12.0, open)), tip],
            7.5,
            4.5,
            BANANA,
        );
    }
    fx.tool(t);
}

/// An empty peel at `at`: its four flaps `spread` to the sides (0 hang down) and lifted by `lift`.
fn peel(fx: &mut Fx, at: P3, size: f64, roll: f64, spread: f64, lift: f64) {
    let mut t = Tool::sized(Place::facing(at, roll), size);
    for (x, y) in [(-42.0, -9.0), (42.0, -9.0), (-22.0, -23.0), (22.0, -23.0)] {
        let mid = (0.55 * x * spread, 4.0 + 0.2 * y + 0.6 * lift);
        let tip = (x * spread, y - 14.0 * (1.0 - spread) + lift);
        t.taper(&[(0.0, 3.0), mid, tip], 9.5, 5.5, BANANA)
            .taper(
                &[(0.1 * x, 2.0), (mid.0, mid.1 + 1.0), (0.85 * tip.0, tip.1 + 2.0)],
                3.6,
                2.2,
                PULP,
            )
            .flat();
    }
    t.dot((0.0, 5.0), 10.0, BANANA)
        .dot((0.0, 13.0), 5.0, [120.0, 90.0, 30.0]);
    fx.tool(t);
}

/// When whoever has it under it starts to run, and when it comes down again, in beats after it has slipped.
const RUN_UP: f64 = -1.3;
const DOWN: f64 = 1.0;

fn peel_on_it(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let (mid, top) = (s.mid(foe), s.top(foe));
    let seed = u64::from(it.id) * 7;
    let slip = it.all("slips").next().map(|t| t.b);
    // SPLAT, right on its head
    let age = b * s.beat;
    fx.blow(top, None, BANANA, 1.05, age, seed);
    fx.splash(top, age, 0.6, 9, 240.0, BANANA, seed);
    let under = up((mid.0, mid.1 + 34.0), (mid.2 - 40.0).max(5.0) + 3.0);
    let stuck = |b: f64| slip.is_none_or(|t| b < t) && b < it.goes;
    if stuck(b) && s.there(foe) {
        // it slides down over its front, and sticks underneath
        let u = eo(seg(b, 0.55, 1.15));
        let front = up((mid.0, mid.1 + 44.0 * bump(u.min(0.6))), 0.0);
        let at = (
            front.0,
            lerp(top.1, under.1, u),
            lerp(top.2 + 4.0, under.2, u) + 20.0 * bump(u) * 0.3,
        );
        if let Some(t) = slip {
            for i in 0..3u32 {
                let from = t + RUN_UP + 0.25 * f64::from(i);
                fx.dust(
                    (mid.0 - 34.0, mid.1 + 10.0),
                    44.0,
                    seg(b, from, from + 0.9),
                    seed + u64::from(i),
                );
            }
        }
        let hops = (mid.2 - MID).clamp(0.0, 12.0);
        let squeak = 0.06 * wave(2.0 * b) + 0.5 * hops / 12.0;
        let splat = 1.0 + 0.35 * hop(b, -0.01, 0.4);
        // (more of it is to be seen as it lies flat under it)
        peel(
            fx,
            at,
            1.2 * splat,
            0.0,
            lerp(0.62, 1.12, u) + squeak * 0.3,
            lerp(-16.0, 4.0, u) + 9.0 * squeak * u,
        );
        return;
    }
    let Some(t) = slip else {
        // it has dried up: brown, and off
        let u = seg(b, it.goes, it.goes + 0.9);
        if u < 1.0 {
            let mut old = Tool::sized(
                Place::facing(up((mid.0 + 60.0 * u, mid.1 + 50.0), 8.0 + 26.0 * bump(u)), 2.5 * u),
                1.0 - 0.7 * ei(u),
            );
            for (x, y) in [(-34.0, -6.0), (34.0, -6.0), (-18.0, -16.0), (18.0, -16.0)] {
                // (or whoever had it is out, and it is as fresh as ever)
                let col = if it.goes < 0.5 { BANANA } else { [128.0, 92.0, 44.0] };
                old.taper(&[(0.0, 3.0), (0.6 * x, 6.0), (x, y)], 8.0, 4.0, col);
            }
            fx.tool(old);
        }
        return;
    };
    // wheee: the peel shoots off to the front, up, and comes down on it last of all
    let on = b - t;
    let foot = s.foot_at(foe, it.from + (t - 0.02) * s.beat);
    let fly = Throw::new(
        up((foot.0, foot.1 + 34.0), 8.0),
        up((mid.0, mid.1), mid.2 + 52.0),
        210.0,
    )
    .in_view(s, 40.0);
    let u = seg(on, 0.0, 1.5);
    let gone = seg(on, 2.3, 2.8);
    if on < 2.8 {
        peel(
            fx,
            fly.at(u),
            lerp(1.2, 0.85, u) * (1.0 - ei(gone)),
            14.0 * u * (1.0 - seg(u, 0.9, 1.0)),
            lerp(1.0, 0.8, u),
            lerp(4.0, 0.0, u),
        );
    }
    if let Some(u) = after(on, 0.0, 0.7) {
        fx.streaks(up(foot, 26.0), 0.0, 120.0 * (1.0 - u), 18.0, BANANA, 1.0 - u);
        fx.dust(foot, 60.0, u, seed);
    }
    let age = (on - DOWN) * s.beat;
    if age >= 0.0 {
        let floor = up((mid.0, mid.1 + 20.0), 16.0);
        fx.blow(floor, None, WHITE, 1.15, age, seed + 3);
        fx.shock((mid.0, mid.1), 130.0, seg(age, 0.0, 0.4), BANANA);
        dizzy(
            fx,
            (mid.0, mid.1, mid.2 + 50.0),
            0.6 * on,
            there(on, 1.1, 2.9, 0.3),
            GOLD,
        );
    }
    // the monkey claps
    if (0.35..2.95).contains(&on) && s.there(it.by) {
        let mut monkey = Monkey::on(s, it.by, on);
        monkey.out = spring(seg(on, 0.35, 0.8)) * (1.0 - ei(seg(on, 2.6, 2.95)));
        monkey.face = Face::laughs(on);
        let claps_at = [1.5, 2.0, 2.5];
        let near = claps_at
            .iter()
            .map(|&c| hop(on, c - 0.25, c + 0.25))
            .fold(0.0, f64::max);
        monkey.hands = Some(claps(near));
        monkey.draw(fx);
        for c in claps_at {
            let (x, y, h) = monkey.mid;
            fx.star((x, y + 40.0, h + 34.0), 24.0, GOLD, (on - c) * s.beat, seed);
        }
    }
}

/// It takes a run, slips, goes over twice and is down on its head.
fn slipping(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    // the splat on its head
    let splat = hop(b, -0.02, 0.45);
    let hit = Body {
        squash: (1.0 + 0.16 * splat, 1.0 - 0.22 * splat),
        ..Body::SAME
    };
    let Some(t) = it.all("slips").next().map(|t| t.b) else {
        return hit;
    };
    let on = b - t;
    if on < RUN_UP || on > 2.8 {
        return hit;
    }
    if on < 0.0 {
        // it leans far back like a bull before it runs, and off it goes
        let back = eo(seg(on, RUN_UP, -0.5));
        let runs = ei(seg(on, -0.45, 0.0));
        let ready = back * (1.0 - runs);
        return Body {
            by: (-64.0 * ready + 46.0 * runs, 0.0, 0.0),
            roll: -34.0 * ready + 22.0 * runs + 3.0 * ready * wave(4.0 * on),
            squash: (1.0 + 0.16 * ready, 1.0 - 0.18 * ready),
            ..Body::SAME
        };
    }
    let u = seg(on, 0.0, DOWN);
    let high = (headroom(s, up(s.foot(who), 0.0)) - 2.0 * MID).clamp(70.0, 160.0);
    if u < 1.0 {
        return Body {
            by: (lerp(46.0, 0.0, u), 0.0, 4.0 * high * u * (1.0 - u)),
            roll: lerp(22.0, -900.0, u),
            squash: (0.94, 1.08),
            ..Body::SAME
        };
    }
    // on its head, and then over and up again
    let flat = 1.0 - spring(seg(on, DOWN + 0.1, DOWN + 0.9));
    let over = eo(seg(on, 2.1, 2.7));
    Body {
        by: (0.0, 0.0, 26.0 * hop(on, 2.1, 2.7)),
        roll: -180.0 - 180.0 * over,
        squash: (1.0 + 0.5 * flat, 1.0 - 0.62 * flat),
        ..Body::SAME
    }
}

// ---- POP GOES THE...

/// When it throws the box, and how long that then takes from the head to its place.
const THROWN: f64 = -0.9;
const BOUNCES: f64 = 0.6;
/// The how manieth note is Pop: the rules' own.
const POP: usize = 5;
/// How long before that the lid flies open.
const BURSTS: f64 = 0.3;

const BOX_RED: V3 = [230.0, 42.0, 50.0];
const BOX_YELLOW: V3 = [255.0, 210.0, 50.0];

/// How the box looks.
struct Jack {
    /// The middle of its foot.
    at: P3,
    size: f64,
    roll: f64,
    /// Its width and its height.
    squash: (f64, f64),
    /// How far its crank has turned, turns.
    crank: f64,
    /// How many of the lamps on it are lit.
    lit: usize,
    /// How far its lid is open, 0 to 1.
    lid: f64,
    /// Whether two eyes look out of it.
    eyes: bool,
}

impl Jack {
    fn at(at: P3) -> Jack {
        Jack {
            at,
            size: 1.0,
            roll: 0.0,
            squash: (1.0, 1.0),
            crank: 0.0,
            lit: 0,
            lid: 0.0,
            eyes: false,
        }
    }

    fn draw(&self, fx: &mut Fx) {
        if self.size < 0.08 {
            return;
        }
        let (w, h) = (46.0 * self.squash.0, 74.0 * self.squash.1);
        let mid = up((self.at.0, self.at.1), self.at.2 + 0.5 * h);
        let mut t = Tool::sized(Place::facing(mid, self.roll), self.size);
        let y = |v: f64| h * (v - 0.5);
        // the crank on its right, behind its edge
        let a = dmath::TAU * self.crank;
        let hub = (w + 9.0, y(0.45));
        let knob = (hub.0 + 5.0 + 8.0 * dmath::sin(a), hub.1 + 25.0 * dmath::cos(a));
        t.rod((w - 2.0, y(0.45)), hub, 5.0, STEEL)
            .metal()
            .rod(hub, knob, 5.0, STEEL)
            .metal()
            .dot((knob.0 + 4.0, knob.1), 9.0, BOX_RED);
        // the lid stands open behind it, or lies on it
        if self.lid > 0.0 {
            let up = self.lid.min(1.0);
            t.slab(
                &[
                    (-w - 3.0, y(1.0)),
                    (-w + 2.0 - 8.0 * up, y(1.0) + 12.0 + 46.0 * up),
                    (w - 2.0 + 8.0 * up, y(1.0) + 12.0 + 46.0 * up),
                    (w + 3.0, y(1.0)),
                ],
                mix(BOX_RED, INK, 0.25),
            );
            t.slab(
                &[
                    (-w, y(1.0)),
                    (-w + 4.0, y(1.0) + 9.0 + 6.0 * up),
                    (w - 4.0, y(1.0) + 9.0 + 6.0 * up),
                    (w, y(1.0)),
                ],
                BLACK,
            );
            if self.eyes {
                for side in [-1.0, 1.0] {
                    t.dot((16.0 * side, y(1.0) + 13.0), 14.0, WHITE).flat().dot(
                        (16.0 * side - 4.0, y(1.0) + 15.0),
                        6.5,
                        BLACK,
                    );
                }
            }
        }
        // its front: yellow, a red diamond, red corners
        t.slab(&[(-w, y(0.0)), (-w, y(1.0)), (w, y(1.0)), (w, y(0.0))], BOX_YELLOW)
            .slab(
                &[
                    (-0.86 * w, y(0.42)),
                    (0.0, y(0.78)),
                    (0.86 * w, y(0.42)),
                    (0.0, y(0.06)),
                ],
                BOX_RED,
            )
            .rod((-w, y(0.0) + 3.0), (w, y(0.0) + 3.0), 5.0, BOX_RED)
            .rod((-w, y(0.97)), (w, y(0.97)), 6.0, BOX_RED);
        if self.lid <= 0.0 {
            t.slab(
                &[
                    (-w - 4.0, y(1.0)),
                    (-w + 5.0, y(1.0) + 15.0),
                    (w - 5.0, y(1.0) + 15.0),
                    (w + 4.0, y(1.0)),
                ],
                mix(BOX_RED, WHITE, 0.15),
            );
        }
        // five lamps, one for every note, the last one red
        for i in 0..POP {
            let at = (w * (-0.76 + 0.38 * i as f64), y(0.42));
            let last = i + 1 == POP;
            let on = i < self.lit;
            let col = match (on, last) {
                (true, true) => [255.0, 70.0, 70.0],
                (true, false) => [70.0, 255.0, 100.0],
                (false, true) => [90.0, 16.0, 26.0],
                (false, false) => [44.0, 30.0, 52.0],
            };
            t.dot(at, 8.6, col);
        }
        fx.tool(t);
    }
}

fn box_flies(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let mut monkey = Monkey::in_turn(s, p, b, 2.2);
    let Some((from, foe)) = p
        .told("box")
        .and_then(|t| Some((s.at(*t.sq.first()?), *t.who.first()?)))
    else {
        monkey.draw(fx);
        return;
    };
    let side = if s.foot(foe).0 >= from.0 { 1.0 } else { -1.0 };
    monkey.face.look = (0.8 * side, -0.4);
    if b >= 0.0 {
        monkey.face = Face::laughs(b);
    }
    // it holds it out to the side, and winds it up with every beat
    let hand = (74.0 * side, 0.0);
    let swing = 26.0 * hop(b, THROWN - 0.45, THROWN);
    if b < THROWN && b > -3.6 {
        monkey.hands = Some(if side > 0.0 {
            [(-62.0, 4.0), (60.0 - swing, -14.0)]
        } else {
            [(-60.0 + swing, -14.0), (62.0, 4.0)]
        });
    }
    monkey.draw(fx);
    let at = Place::facing(behind(monkey.mid, -46.0), 0.0).point((hand.0 - swing * side, hand.1 - 24.0));
    let grows = spring(seg(b, -3.7, -3.2));
    let shakes = bump((b + 0.05).rem_euclid(1.0) / 0.3) * f64::from(u8::from((b + 0.05).rem_euclid(1.0) < 0.3));
    if b > -3.7 && b < THROWN {
        Jack {
            size: grows * 0.95,
            crank: 0.5 * ((b + 4.0).floor() + spring((b + 4.0).fract() / 0.5)),
            squash: (1.0 + 0.10 * shakes, 1.0 - 0.10 * shakes),
            ..Jack::at(at)
        }
        .draw(fx);
    } else if (THROWN..0.0).contains(&b) {
        let u = seg(b, THROWN, 0.0);
        let fly = Throw::new(at, s.top(foe), 170.0).in_view(s, 80.0);
        fx.trail(
            &fly.trail(u, 0.3)
                .into_iter()
                .map(|q| moved(q, (0.0, 0.0, 36.0)))
                .collect::<Vec<_>>(),
            44.0,
            BOX_YELLOW,
            0.35,
        );
        Jack {
            roll: dmath::TAU * side * u,
            ..Jack::at(fly.at(u))
        }
        .draw(fx);
    }
}

/// BONK, the box on its head.
fn bonked(b: f64) -> Body {
    let k = hop(b, -0.02, 0.5);
    Body {
        squash: (1.0 + 0.34 * k, 1.0 - 0.42 * k),
        ..Body::SAME
    }
}

/// When it pops, in beats after it came.
fn pop_at(it: &Stay) -> Option<f64> {
    it.all("pop").next().map(|t| t.b)
}

fn jack_in_the_box(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let (Some(&q), Some(&foe)) = (it.came.sq.get(1), it.came.who.first()) else {
        return;
    };
    let (place, age, seed) = (s.at(q), b * s.beat, u64::from(it.id) * 5);
    // off its head, turning, and there it stands
    let head = s.top(foe);
    fx.blow(head, None, BOX_RED, 1.1, age, seed);
    if b < BOUNCES {
        let u = seg(b, 0.0, BOUNCES);
        let first = s.foot_at(foe, it.from);
        let fly = Throw::new(up(first, 2.0 * MID), up(place, 0.0), 95.0);
        Jack {
            roll: dmath::TAU * (place.0 - first.0).signum() * u,
            ..Jack::at(fly.at(u))
        }
        .draw(fx);
        return;
    }
    fx.dust(place, 62.0, seg(b, BOUNCES, BOUNCES + 0.8), seed);
    let pop = pop_at(it).filter(|&t| b > t - BURSTS);
    let last = it.last("note", b);
    let (many, since) = last.map_or((0.0, 9.0), |t| (t.n, b - t.b));
    // every note shakes it more, and from the third one on somebody looks out
    let lands = hop(b, BOUNCES - 0.01, BOUNCES + 0.4);
    let jolt = hop(since, 0.0, 0.45) * (0.10 + 0.05 * many) + 0.22 * lands;
    let nervous = if many >= 3.0 { 0.025 * many * wave(4.0 * b) } else { 0.0 };
    let gone = b - it.goes;
    let mut jack = Jack {
        crank: 0.25 * (many - 1.0 + spring(since / 0.5)).max(0.0),
        lit: many as usize,
        squash: (1.0 + jolt, 1.0 - 0.9 * jolt),
        roll: nervous,
        lid: if many >= 3.0 {
            0.24 + 0.14 * (many - 2.0) * spring(since / 0.4)
        } else {
            0.0
        },
        eyes: many >= 3.0,
        ..Jack::at(up(place, 0.0))
    };
    for t in it.all("note") {
        // one note of the tune, higher and higher
        if let Some(u) = after(b, t.b, 1.5) {
            let (x, y) = (place.0 + 14.0 * wave(0.8 * u), place.1 - 6.0);
            let col = if t.n >= 4.0 { FIRE } else { GOLD };
            fx.note(
                up((x, y), 104.0 + 14.0 * t.n + 60.0 * eo(u)),
                46.0 * bump(0.12 + 0.88 * u).max(0.05),
                col,
                0.3 * wave(u),
            );
        }
    }
    let Some(t) = pop else {
        if gone >= 0.0 {
            // (nobody is left for it)
            jack.size = 1.0 - ei(seg(gone, 0.0, 0.6));
            cloud(fx, up(place, 30.0), 60.0, 8, SMOKE, seg(gone, 0.4, 1.3), it.id);
        }
        jack.draw(fx);
        return;
    };
    // POP: out it comes on its spring, claps, and is pulled back in
    let on = b - t;
    let Some(victim) = it.all("pop").next().and_then(|t| t.who.first().copied()) else {
        return;
    };
    let shut = spring(seg(on, 1.15, 1.5));
    jack.lit = POP;
    jack.eyes = false;
    jack.lid = spring(seg(on, -BURSTS, -0.05)) * (1.0 - shut);
    jack.squash = (
        1.0 + 0.16 * hop(on, -BURSTS, 0.1) + 0.2 * hop(on, 1.1, 1.5),
        1.0 - 0.16 * hop(on, 1.1, 1.5),
    );
    jack.roll = 0.0;
    jack.size = 1.0 - ei(seg(on, 1.55, 1.9));
    jack.draw(fx);
    cloud(
        fx,
        up(place, 34.0),
        66.0,
        9,
        mix(BOX_YELLOW, WHITE, 0.4),
        seg(on, 1.5, 1.98),
        it.id,
    );
    let mouth = up((place.0, place.1), 72.0);
    fx.blow(mouth, None, BOX_YELLOW, 0.7, (on + BURSTS) * s.beat, seed + 1);
    let hit = s.mid(victim);
    let reach = eo(seg(on, -BURSTS + 0.02, 0.0)) * (1.0 - ei(seg(on, 0.62, 1.15)));
    if (-BURSTS..1.15).contains(&on) && s.there(victim) {
        // (its head is over the number, but at the very back the picture ends there)
        let tall = lerp(62.0, 112.0, seg(hit.1, 60.0, 130.0));
        let over = up((hit.0, hit.1 + 4.0), hit.2 + tall);
        let way = Throw::new(mouth, over, 60.0).in_view(s, 40.0);
        let now = way.at(reach);
        // the spring as long as the stage
        let long = dist((mouth.0, mouth.1), (now.0, now.1)).max((now.2 - mouth.2).abs());
        let coils = (long / 13.0).round().clamp(8.0, 34.0) as usize;
        let across = angle((mouth.0, mouth.1), (now.0, now.1)) + dmath::PI / 2.0;
        let pts: Vec<P3> = (0..=coils)
            .map(|i| {
                let u = i as f64 / coils as f64;
                let (x, y, h) = way.at(reach * u);
                let side = if i % 2 == 0 { 13.0 } else { -13.0 };
                let (dx, dy) = polar((0.0, 0.0), across, side);
                // (seen from the front: a spring that goes to the back swings to the side)
                (x + dx, y + 0.6 * dy, h + if dx.abs() < 6.0 { 0.0 } else { 0.4 * side })
            })
            .collect();
        for some in pts.chunks(8) {
            let start = some[0];
            let mut coil = Tool::new(Place::facing(behind(start, -30.0), 0.0));
            // (the page's own coordinates: to the right, and up the screen)
            const H: f64 = std::f64::consts::SQRT_2;
            let page = |p: &P3| (p.0 - start.0, ((p.2 - start.2) - (p.1 - start.1)) / H);
            let mut line: Vec<(f64, f64)> = some.iter().map(page).collect();
            if let Some(next) = pts.iter().skip_while(|p| *p != &some[some.len() - 1]).nth(1) {
                line.push(page(next));
            }
            if line.len() > 1 {
                coil.taper(&line, 5.0, 5.0, STEEL).metal();
                fx.tool(coil);
            }
        }
        let shake = 5.0 * wave(5.0 * on) * there(on, 0.0, 0.6, 0.1);
        springer(fx, (now.0 + shake, now.1, now.2), tall, ei(seg(on, -0.16, 0.0)), on);
    }
    if on >= 0.0 {
        let age = on * s.beat;
        let at = (hit.0, hit.1 + 20.0, hit.2 + 6.0);
        fx.blow(at, None, CYMBAL, 1.45, age, seed + 2);
        fx.shock((hit.0, hit.1), 190.0, seg(age, 0.0, 0.5), BOX_RED);
        if let Some(u) = after(on, 0.0, 0.8) {
            fx.ring3(at, 46.0 + 130.0 * eo(u), 14.0, CYMBAL, 1.0 - u);
            fx.ring3(at, 30.0 + 70.0 * eo(u), 9.0, WHITE, 1.0 - u);
        }
        dizzy(fx, s.top(victim), 0.6 * on, there(on, 0.7, 2.0, 0.25), GOLD);
    }
}

/// The monkey out of the box with its head at `at`: its cymbals are `shut` round whoever is `tall` floor units under it.
fn springer(fx: &mut Fx, at: P3, tall: f64, shut: f64, b: f64) {
    let page = |near: f64| Place::facing(behind(at, -near), 0.0);
    let mut coat = Tool::new(page(24.0));
    coat.oval((0.0, -30.0), 24.0, 14.0, BOX_RED)
        .rod((-20.0, -28.0), (20.0, -28.0), 3.5, BOX_YELLOW);
    fx.tool(coat);
    for side in [-1.0, 1.0] {
        let hand = (side * lerp(92.0, 34.0, shut), -20.0 - 0.7 * tall);
        let mut arm = Tool::new(page(58.0));
        arm.taper(
            &[(20.0 * side, -28.0), (side * lerp(70.0, 56.0, shut), -34.0), hand],
            8.0,
            7.5,
            FUR,
        )
        .oval(hand, 12.0, 40.0, CYMBAL)
        .metal()
        .oval((hand.0 + 4.0 * side, hand.1), 6.0, 13.0, mix(CYMBAL, WHITE, 0.4));
        fx.tool(arm);
    }
    let face = if b < 0.0 {
        Face {
            look: (0.0, -0.9),
            mouth: 1.0,
        }
    } else {
        Face::laughs(b)
    };
    head(fx, page(40.0), 1.05, face);
}

/// They go on tiptoe while it stands there, and whom it gets is as flat as a coin.
fn tiptoe(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if s.ring(who) == s.ring(it.by) {
        return Body::SAME;
    }
    if let Some(t) = it.all("pop").next().filter(|t| t.who.first() == Some(&who))
        && b >= t.b
    {
        let on = b - t.b;
        let k = if on < 0.62 {
            1.0
        } else {
            1.0 - spring(seg(on, 0.62, 1.5))
        };
        let shakes = 0.05 * wave(6.0 * on) * (1.0 - seg(on, 0.0, 0.62));
        return Body {
            squash: (1.0 - 0.62 * k + shakes, 1.0 + 0.24 * k - shakes),
            ..Body::SAME
        };
    }
    let steps = it.all("note").filter(|t| t.who.first() == Some(&who));
    steps.fold(Body::SAME, |all, t| {
        let up = there(b, t.b - 0.75, t.b + 0.35, 0.3);
        let start = hop(b, t.b, t.b + 0.4);
        all.and(Body {
            squash: (1.0 - 0.14 * up, 1.0 + 0.16 * up - 0.10 * start),
            ..Body::SAME
        })
    })
}

// ---- LIGHTS OUT

/// The first clap; when the monkey sneaks off and has arrived; when they jump, and are all on one heap.
const FIRST: f64 = -3.0;
const SNEAKS: (f64, f64) = (-2.5, -0.7);
const JUMPS: (f64, f64) = (-2.0, -1.5);
/// Until when they are still at it, and when everybody stands by itself again.
const STILL_AT_IT: f64 = 1.0;
const APART: f64 = 1.6;

/// How dark it is.
fn dark(b: f64) -> f64 {
    seg(b, FIRST + 0.02, FIRST + 0.12) * (1.0 - seg(b, -0.01, 0.05))
}

/// Who lies how in the heap: from its middle, and how far it is turned.
const HEAP: [(P3, f64); 4] = [
    ((-30.0, 6.0, 0.0), -100.0),
    ((30.0, 4.0, 6.0), 80.0),
    ((2.0, 0.0, 58.0), 190.0),
    ((0.0, 34.0, 22.0), 20.0),
];

fn in_the_dark(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("dark") else { return Body::SAME };
    let night = Body {
        ring: 1.0 - dark(b).ceil(),
        ..Body::SAME
    };
    if who == p.who {
        let hidden = b > FIRST + 0.1 && b < 0.0;
        return Body {
            hidden,
            ..night.and(clockwork(p, b))
        };
    }
    let Some(i) = told.who.iter().position(|&w| w == who) else {
        return Body {
            hidden: b > FIRST + 0.1 && b < 0.0,
            ..night
        };
    };
    if b < JUMPS.1 {
        return Body {
            hidden: b > FIRST + 0.1,
            ..night
        };
    }
    let Some(spot) = told.sq.first().map(|&q| s.at(q)) else {
        return night;
    };
    let foot = s.foot(who);
    let (off, roll) = HEAP[i % HEAP.len()];
    let off = if told.who.len() == 1 { (0.0, 0.0, 0.0) } else { off };
    // one heap, still at it, and then they fall off each other
    let k = 1.0 - eo(seg(b, STILL_AT_IT, APART));
    let wild = (1.0 - seg(b, 0.0, STILL_AT_IT)) * wave(3.0 * b + 0.3 * i as f64);
    Body {
        by: (
            k * (spot.0 + off.0 - foot.0) + 7.0 * wild,
            k * (spot.1 + off.1 - foot.1),
            k * off.2 + 40.0 * hop(b, STILL_AT_IT, APART) + 5.0 * wild.abs(),
        ),
        roll: roll * k + 12.0 * wild,
        squash: (1.0 + 0.10 * k, 1.0 - 0.12 * k),
        hidden: b < 0.0,
        ring: night.ring * (1.0 - k),
        ..Body::SAME
    }
}

/// Two white eyes in the dark, the middle between them at `at`, `open` and looking to the page's `look`.
fn eyes(fx: &mut Fx, at: P3, look: (f64, f64), open: f64, size: f64) {
    if open < 0.06 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, 0.0), size);
    for side in [-1.0, 1.0] {
        t.oval((14.0 * side, 0.0), 12.0, 16.0 * open, WHITE).hot();
        if open > 0.4 {
            t.dot((14.0 * side + 5.0 * look.0, 6.0 * look.1), 6.0, BLACK).flat();
        }
    }
    fx.tool(t);
}

/// Blinks now and then: how far open eyes are.
fn blinks(b: f64, seed: f64) -> f64 {
    1.0 - bump(((b + seed).rem_euclid(1.7) / 0.16).min(1.0))
}

fn lights_out(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("dark") else { return };
    let &[spot, corner] = told.sq.as_slice() else { return };
    let (spot, corner) = (s.at(spot), s.at(corner));
    let (night, seed) = (dark(b), u64::from(p.sn));
    fx.out.dark = fx.out.dark.max(night);
    if night > 0.0 {
        // the video wall goes out too
        let w = s.geo.wall();
        let (x0, x1, y) = (w.x0 - 60.0, w.x1 + 60.0, w.y + 5.0);
        let pane = vec![(x0, y, 0.0), (x1, y, 0.0), (x1, y, w.h1 + 40.0), (x0, y, w.h1 + 40.0)];
        fx.panes(
            (0.5 * (x0 + x1), y, 10.0),
            bf_picture::dive::air::Panes {
                edge: Vec::new(),
                panes: vec![(pane, [6.0, 4.0, 14.0], 0.94 * night)],
                glint: 0.0,
            },
        );
    }
    // CLAP, before and after
    let mut monkey = Monkey::on(s, p.who, b);
    let swings = |at: f64| ei(seg(b, at - 0.35, at)) * (1.0 - eo(seg(b, at + 0.15, at + 0.6)));
    monkey.out = spring(seg(b, -3.95, -3.55)) * (1.0 - ei(seg(b, 3.4, 3.8)));
    if b < 0.7 {
        monkey.lean = 0.0;
        monkey.hands = Some(claps(swings(FIRST).max(swings(0.0))));
    }
    if night < 0.5 {
        if b < 0.6 {
            monkey.face = Face {
                look: (0.0, 0.2),
                mouth: 0.6,
            };
            monkey.draw(fx);
        } else {
            sits_and_eats(fx, &mut monkey, b);
        }
    }
    for (at, foot) in [(FIRST, spot), (0.0, corner)] {
        let age = (b - at) * s.beat;
        let front = up((foot.0, foot.1 + 46.0), 60.0);
        fx.star(front, 74.0, CYMBAL, age, seed);
        if let Some(u) = after(b, at, 0.6) {
            fx.ring3(front, 30.0 + 120.0 * eo(u), 12.0, CYMBAL, 1.0 - u);
        }
        fx.flash(front, CYMBAL, 1.6, 150.0, age);
    }
    let foes = &told.who;
    if night > 0.0 {
        // the grin sneaks off, on tiptoe
        let u = seg(b, SNEAKS.0, SNEAKS.1);
        let way = along(spot, corner, u * u * (3.0 - 2.0 * u));
        let hops = if u > 0.0 && u < 1.0 {
            16.0 * wave(2.0 * b).abs()
        } else {
            0.0
        };
        let on = seg(b, FIRST + 0.25, FIRST + 0.35);
        let mut grin = Tool::sized(Place::facing(up((way.0, way.1), 96.0 + hops), 0.12 * wave(b)), 1.25);
        if on > 0.0 {
            let to = if u < 1.0 { (corner.0 - spot.0).signum() } else { 0.0 };
            for side in [-1.0, 1.0] {
                grin.oval((13.0 * side, 10.0), 10.0, 12.0, [255.0, 226.0, 90.0])
                    .hot()
                    .dot((13.0 * side + 4.0 * to, 10.0), 5.0, BLACK)
                    .flat();
            }
            grin.slab(
                &[(-22.0, -8.0), (-13.0, -20.0), (13.0, -20.0), (22.0, -8.0), (0.0, -13.0)],
                WHITE,
            )
            .hot();
            fx.tool(grin);
        }
        // and white eyes, that all go for the spot where it was
        for (i, &foe) in foes.iter().enumerate() {
            let (x, y, h) = s.mid(foe);
            let lit = seg(b, FIRST + 0.3 + 0.12 * i as f64, FIRST + 0.42 + 0.12 * i as f64);
            let gone = 1.0 - seg(b, JUMPS.1 - 0.05, JUMPS.1 + 0.02);
            let way = angle((x, y), spot);
            let look = if b < -2.35 {
                (wave(b + 0.3 * i as f64), 0.0)
            } else {
                (dmath::cos(way), -dmath::sin(way))
            };
            eyes(fx, (x, y, h + 10.0), look, lit * gone * blinks(b, i as f64), 1.15);
        }
        // its own side only watches
        let mut seen = foes.clone();
        seen.push(p.who);
        while let Some(mate) = s.nearest(spot, 1e6, |f| seen.contains(&f)).filter(|_| b < 0.0) {
            let (x, y, h) = s.mid(mate);
            let way = angle((x, y), if b < JUMPS.0 { corner } else { spot });
            let n = seen.len() as f64;
            let lit = seg(b, FIRST + 0.3 + 0.12 * n, FIRST + 0.42 + 0.12 * n);
            eyes(
                fx,
                (x, y, h + 10.0),
                (dmath::cos(way), -dmath::sin(way)),
                lit * blinks(b, n),
                0.95,
            );
            seen.push(mate);
        }
    }
    brawl(fx, s, spot, b, foes.len(), p.sn);
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(up((spot.0, spot.1 + 30.0), 70.0), None, FIRE, 1.3, age, seed + 9);
        fx.shock(spot, 200.0, seg(age, 0.0, 0.5), FIRE);
    }
    if let [foe] = foes.as_slice()
        && b >= 0.0
        && b < STILL_AT_IT + 0.7
    {
        // all alone it has got hold of a tent, or the other way round
        let (x, y, _) = s.mid(*foe);
        let off = seg(b, STILL_AT_IT, STILL_AT_IT + 0.7);
        let camp = (x + 160.0, s.geo.front() + 170.0, -90.0);
        let at = Throw::new((x, y + 40.0, 0.0), camp, 160.0).at(off);
        let wild = (1.0 - seg(b, 0.0, STILL_AT_IT)) * wave(3.0 * b);
        tent(
            fx,
            (at.0 + 8.0 * wild, at.1, at.2 - 6.0),
            1.05,
            1.0 + 0.12 * wild,
            0.30 + 0.22 * wild + 6.0 * off,
            p.sn,
        );
    }
}

/// It sits there and eats a banana, as if nothing had happened.
fn sits_and_eats(fx: &mut Fx, monkey: &mut Monkey, b: f64) {
    let bites = [1.0, 2.0, 3.0];
    let bite = bites.iter().map(|&t| hop(b, t - 0.35, t)).fold(0.0, f64::max);
    let munches = bites.iter().any(|&t| b >= t && b < t + 0.5);
    monkey.face = Face {
        look: (0.9 * wave(0.25 * b), 0.4),
        mouth: if munches { 0.5 * wave(4.0 * b).abs() } else { bite },
    };
    monkey.lean = 0.05 * ticks(b);
    monkey.hands = None;
    monkey.draw(fx);
    let eaten = bites.iter().filter(|&&t| b >= t).count() as f64 / 3.0;
    let hand = monkey.eats(1.0, 1.0 - eaten, bite);
    let mut arm = Tool::new(Place::facing(behind(monkey.mid, -38.0), monkey.lean));
    arm.taper(&[(35.0, 14.0), (58.0, 12.0), hand], 8.0, 8.0, FUR)
        .dot(hand, 11.0, FUR)
        .taper(&[(-35.0, 14.0), (-52.0, 0.0), (-40.0, -18.0)], 8.0, 8.0, FUR)
        .dot((-40.0, -18.0), 10.0, FUR);
    fx.tool(arm);
    let at = Place::facing(behind(monkey.mid, -56.0), monkey.lean).point(hand);
    let left = 1.0 - ei(seg(b, 3.4, 3.8));
    a_banana(
        fx,
        at,
        -lerp(0.1, 0.64, bite),
        1.15 * spring(seg(b, 0.6, 0.95)) * left,
        1.0 - eaten,
        seg(b, 0.8, 1.0),
    );
}

/// The racket on one spot in the dark: a rolling ball of dust with stars, sparks and a boot that flies out of it.
fn brawl(fx: &mut Fx, s: &Scene, spot: (f64, f64), b: f64, many: usize, seed: u32) {
    let k = there(b, JUMPS.1 - 0.1, STILL_AT_IT, 0.3);
    if k <= 0.0 {
        return;
    }
    let lit = 1.0 - dark(b);
    let col = mix([92.0, 86.0, 140.0], [226.0, 216.0, 236.0], lit);
    let wide = 52.0 + 10.0 * many.min(4) as f64;
    let left = 1.0 - 0.75 * lit;
    for i in 0..(16.0 * left).round() as u32 {
        let d = |n: u64| dice(seed, 700 + 10 * u64::from(i) + n);
        let u = (1.5 * b + d(1)).rem_euclid(1.0);
        let ang = dmath::TAU * (d(2) + 0.35 * b);
        let far = wide * (0.35 + 0.65 * d(3));
        let at = polar(spot, ang, far);
        fx.puff(
            up(at, 18.0 + 70.0 * d(4)),
            40.0 * k,
            col,
            0.12 + 0.7 * u,
            u64::from(seed + i),
        );
    }
    // a hit on every half beat
    for i in 0..5u32 {
        let t = JUMPS.1 + 0.25 * f64::from(i) + 0.05;
        let d = |n: u64| dice(seed, 900 + 10 * u64::from(i) + n);
        let at = up(polar(spot, dmath::TAU * d(1), 0.7 * wide), 50.0 + 60.0 * d(2));
        let age = (b - t) * s.beat;
        fx.star(
            (at.0, at.1 + 50.0, at.2),
            52.0,
            [GOLD, FIRE, WHITE][(i % 3) as usize],
            age,
            u64::from(seed + i),
        );
        fx.flash(at, [255.0, 220.0, 160.0], 1.7, 120.0, age);
        fx.embers(at, dmath::TAU * d(3), age, 0.5, 7, 300.0, GOLD, u64::from(seed + i));
        if let Some(u) = after(b, t, 0.7) {
            let out = polar(spot, dmath::TAU * d(4), wide + 60.0 * eo(u));
            little_star(
                fx,
                up(out, 60.0 + 70.0 * d(5) + 50.0 * u),
                17.0 * (1.0 - u),
                5.0 * u,
                GOLD,
            );
        }
    }
    if let Some(u) = after(b, -1.0, 1.4) {
        let side = if spot.0 > 0.5 * s.geo.side() { -1.0 } else { 1.0 };
        let fly = Throw::new(up(spot, 70.0), (spot.0 + 210.0 * side, spot.1 + 60.0, 6.0), 150.0).in_view(s, 30.0);
        boot(fx, fly.at(u), 11.0 * u * side);
    }
}

/// An old boot.
fn boot(fx: &mut Fx, at: P3, roll: f64) {
    const LEATHER: V3 = [170.0, 104.0, 52.0];
    let mut t = Tool::sized(Place::facing(at, roll), 1.1);
    t.slab(&[(-16.0, 26.0), (-15.0, -10.0), (6.0, -10.0), (8.0, 26.0)], LEATHER)
        .oval((10.0, -9.0), 19.0, 11.0, LEATHER)
        .slab(
            &[(-18.0, -22.0), (-18.0, -13.0), (30.0, -13.0), (30.0, -22.0)],
            [70.0, 44.0, 34.0],
        )
        .rod((-17.0, 25.0), (9.0, 25.0), 5.0, mix(LEATHER, WHITE, 0.4));
    fx.tool(t);
}
