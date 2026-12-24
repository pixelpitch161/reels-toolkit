//! What the light does over a match: whom the lamp stands over and what it makes of the room, a pure function of the
//! record and the picture's time ([`Lamp::at`]).
//!
//! - The lamp stands over whoever plays. It goes to the shooter as their turn starts (over the last beat of the turn
//!   before), stays while they aim, goes with the shot over the last two beats to the ball it hits, and stays there
//!   until the next shooter is called. What it stands over lies in a cone with an edge that can be seen
//!   ([`Cone`]), measured on the screen; the rest of the page stays readable, a step darker.
//! - The hit knocks it: it swings along the shot's way and comes to rest within two beats.
//! - Each half of the neon tube along the counter's edge brightens while its side plays, and a light runs along it from
//!   its end while the side aims, arriving in the middle on the one.
//! - A special takes the room down round its shooter and turns the lamp to the side's colour, and opens on its one.
//!   The last three turns are the last orders: the night turns red and the pool closes in. At the K.O. the lamp swings
//!   low over the last ball, and the loser's half of the tube goes out; then it settles over the winner, whose glass
//!   throws a slow star of light round it ([`Star`]).
//! - While the fight bill lies on the counter (the video's first and last bars) the lamp hangs over it, its pool wide.
//!
//! Every change but the K.O.'s stutter is a ramp, never a cut: nothing flashes.

use bf_barfight::{Hit, Play, Turn};
use bf_core::dmath;

use super::mood::Mood;
use super::{BarPicture, Draw, camera, cards};
use crate::config::{ease, lerp, ss};

/// The cone the lamp's shade throws round whom it stands over: what lies in it is as light as the pool makes it, what
/// lies outside gets less of the lamp, and that cooler; of the night's own light it need not lose as much.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cone {
    /// Its middle, a page point.
    pub at: (f64, f64),
    /// Its radius, and how wide its edge is, in pixels of the 360 wide frame.
    pub r: f64,
    pub soft: f64,
    /// How much of the lamp's light is left outside it, how much of the night's own (inside, all of it), and how much of
    /// the lamp's there is inside.
    pub dark: f64,
    pub night: f64,
    pub gain: f64,
}

/// The star of light the winner's glass throws on the page round it: seven rays that turn slowly.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Star {
    /// The middle of the winner's ball, a page point.
    at: (f64, f64),
    /// How strong it is, 0 to 1, and how far it has turned (radians).
    k: f64,
    turned: f64,
}

impl Star {
    /// How much of a ray there is at the page point (`x`, `y`), 0 to 1.
    pub(super) fn ray(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.at.0, y - self.at.1);
        let far = (dx * dx + dy * dy).sqrt();
        let (rays, from, fades) = STAR;
        if far < from || far > 5.0 * fades {
            return 0.0;
        }
        let wave = 0.5 + 0.5 * dmath::cos(rays * (dmath::atan2(dy, dx) - self.turned));
        self.k * ss(0.50, 0.80, wave) * dmath::exp(-far / fades)
    }
}

/// The light of the place at one moment.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lamp {
    /// The picture's mood as it is now: the night, the lamp's colour, how it hangs, its pool, the sides' lights.
    pub mood: Mood,
    /// Where the pool is aimed, a page point.
    pub aim: (f64, f64),
    /// The cone round whom it stands over.
    pub cone: Cone,
    /// How bright each half of the neon tube is, side A's and side B's.
    pub tubes: [f64; 2],
    /// The light running along the tube while a side aims: the side, and how far it has come from the tube's end to its
    /// middle, 0 to 1.
    pub run: Option<(usize, f64)>,
    /// How bright the light behind the bottles is.
    pub bottles: f64,
    /// How strong the red lamp over the bottles is, 0 to 1: it is lit for the last orders.
    pub red: f64,
    /// The winner's star, from when the lamp comes to it.
    pub star: Option<Star>,
}

/// What the light is like at a moment, but for where it stands: what one moment's is mixed into another's from
/// ([`State::to`]).
#[derive(Clone, Copy)]
struct State {
    amb: [f64; 3],
    key: [f64; 3],
    off: [f64; 3],
    pool: (f64, f64),
    spill: f64,
    /// The cone: its radius, its edge, what it leaves outside of the lamp's light and of the night's, what it gives inside.
    cone: [f64; 5],
    sides: [f64; 2],
    tubes: [f64; 2],
    bottles: f64,
    /// How far the pool's aim goes from the page's middle toward whom the lamp stands over.
    lean: f64,
}

/// The pool's cone while a side aims: about 4.4 ball radii of the ball it stands over (r02 3.8), measured on the screen.
const AIM_CONE: [f64; 5] = [105.0, 16.0, 0.82, 0.82, 1.25];
/// The cone on the one of a hit of the least force and of the most: the harder the blow, the closer and the darker
/// round it.
const HIT_CONE: [[f64; 5]; 2] = [[112.0, 26.0, 0.88, 0.88, 1.25], [98.0, 28.0, 0.76, 0.82, 1.34]];
/// How much of the night's own light the darkest cones leave outside them, a special's and the K.O.'s: the paper and the
/// glasses there stay readable in violet, however little of the lamp they get.
const NIGHT: f64 = 0.95;
/// What a cone opens to once the blow has had its effect, and when it starts to and how long it takes (seconds after the
/// turn's last hit, r02 3.8).
const OPEN_CONE: (f64, f64) = (150.0, 0.94);
const OPENS: (f64, f64) = (0.16, 0.55);
/// The most HP a blow is measured by: one that takes this much, or pops a ball, has all the force the light shows.
const FULL_BLOW: f64 = 120.0;
/// How bright the tube's halves are, the side that plays and the other: at its aim, on its one, and with nobody playing.
const TUBES: [(f64, f64); 3] = [(1.15, 0.55), (1.35, 0.60), (0.85, 0.85)];
/// How far the hit knocks the lamp (page units), how fast the swing dies and how long one swing takes (beats).
const KNOCK: (f64, f64, f64) = (9.0, 0.7, 0.9);
/// How far the lamp's aim and the lamp itself sway (page units): once every two bars.
const SWAY: (f64, f64) = (3.0, 8.0);
/// How much more light the bottles have on every other beat, and the playing side's half of the tube on each.
const BREATH: (f64, f64) = (0.16, 0.10);
/// The winner's star: its rays, how far from the ball's middle they start, and over what length they fade (page units);
/// and how many bars it takes to turn round once.
const STAR: (f64, f64, f64) = (7.0, 25.0, 115.0);
const STAR_TURNS: f64 = 16.0;
/// How many of the last turns are the last orders.
const LAST_ORDERS: usize = 3;
/// The bottles' light: as a rule, and while a special holds the room down.
const BOTTLES: (f64, f64) = (0.74, 0.42);

impl State {
    /// The light with nobody playing, from the picture's mood.
    fn rest(m: &Mood) -> State {
        State {
            amb: m.amb,
            key: m.key,
            off: m.key_off,
            pool: m.pool,
            spill: m.spill,
            cone: [AIM_CONE[0], AIM_CONE[1], 1.0, 1.0, 1.0],
            sides: m.side_k,
            tubes: [TUBES[2].0; 2],
            bottles: BOTTLES.0,
            lean: 0.32,
        }
    }

    /// The light while the side `s` aims.
    fn aims(m: &Mood, s: usize) -> State {
        State {
            cone: AIM_CONE,
            tubes: halves(TUBES[0], s),
            ..State::rest(m)
        }
    }

    /// The light on the one of a hit of the side `s`, of the force `force` (0 to 1).
    fn hits(m: &Mood, s: usize, force: f64) -> State {
        let [soft, hard] = HIT_CONE;
        State {
            off: [-75.0, -60.0, 215.0],
            pool: (77.0, 236.0),
            cone: std::array::from_fn(|i| lerp(soft[i], hard[i], force)),
            tubes: halves(TUBES[1], s),
            lean: 0.60,
            ..State::rest(m)
        }
    }

    /// The light while the side `s` aims a special in its colour `col`: the room goes down round the shooter.
    fn aims_special(s: usize, col: [f64; 3]) -> State {
        let tint = tinted(col);
        State {
            amb: [0.155, 0.095, 0.33],
            key: tint.map(|c| 0.62 * c),
            off: [-20.0, -30.0, 130.0],
            pool: (60.0, 200.0),
            spill: 0.06,
            cone: [92.0, 16.0, 0.52, NIGHT, 1.30],
            sides: halves((0.55, 0.16), s),
            tubes: halves((1.7, 0.18), s),
            bottles: BOTTLES.1,
            lean: 0.32,
        }
    }

    /// The light on the one of a special of the side `s` in its colour `col`.
    fn hits_special(s: usize, col: [f64; 3]) -> State {
        let tint = tinted(col);
        State {
            amb: [0.20, 0.12, 0.36],
            key: tint.map(|c| 0.94 * c),
            off: [-70.0, -55.0, 150.0],
            pool: (60.0, 240.0),
            spill: 0.10,
            cone: [104.0, 24.0, 0.68, NIGHT, 1.30],
            sides: halves((0.65, 0.25), s),
            tubes: halves((1.9, 0.35), s),
            bottles: 0.6,
            lean: 0.60,
        }
    }

    /// `self` in the last orders: the night turns red and the pool closes in.
    fn last_orders(self) -> State {
        State {
            amb: [0.24, 0.075, 0.20],
            key: [0.80, 0.50, 0.27],
            pool: (self.pool.0 * 0.78, self.pool.1 * 0.86),
            spill: 0.07,
            ..self
        }
    }

    /// The light after the K.O. that the side `s` won: the lamp hangs low, the loser's half of the tube is dead.
    fn knocked_out(s: usize) -> State {
        State {
            amb: [0.16, 0.105, 0.36],
            key: [0.84, 0.60, 0.44],
            off: [75.0, -75.0, 110.0],
            pool: (70.0, 300.0),
            spill: 0.10,
            cone: [112.0, 40.0, 0.64, NIGHT, 1.29],
            sides: halves((0.95, 0.02), s),
            tubes: halves((2.1, 0.04), s),
            bottles: 0.6,
            lean: 1.0,
        }
    }

    /// The light over the winner, a ball of the side `s`.
    fn over_winner(m: &Mood, s: usize) -> State {
        State {
            key: [0.76, 0.64, 0.37],
            off: [-20.0, -35.0, 260.0],
            pool: (76.0, 260.0),
            spill: 0.10,
            cone: [128.0, 30.0, 0.76, 0.82, 1.25],
            sides: halves((0.70, 0.06), s),
            tubes: halves((1.5, 0.04), s),
            lean: 1.0,
            ..State::rest(m)
        }
    }

    /// The light over the bill, before the match and after it.
    fn bill(m: &Mood) -> State {
        State {
            amb: [0.18, 0.135, 0.31],
            key: [0.72, 0.63, 0.385],
            pool: (120.0, 294.0),
            spill: 0.12,
            tubes: [1.25; 2],
            lean: 1.0,
            ..State::rest(m)
        }
    }

    /// The light `k` of the way from this to `to`.
    fn to(self, to: State, k: f64) -> State {
        if k <= 0.0 {
            return self;
        }
        let of = |a: f64, b: f64| lerp(a, b, k);
        State {
            amb: std::array::from_fn(|i| of(self.amb[i], to.amb[i])),
            key: std::array::from_fn(|i| of(self.key[i], to.key[i])),
            off: std::array::from_fn(|i| of(self.off[i], to.off[i])),
            pool: (of(self.pool.0, to.pool.0), of(self.pool.1, to.pool.1)),
            spill: of(self.spill, to.spill),
            cone: std::array::from_fn(|i| of(self.cone[i], to.cone[i])),
            sides: std::array::from_fn(|i| of(self.sides[i], to.sides[i])),
            tubes: std::array::from_fn(|i| of(self.tubes[i], to.tubes[i])),
            bottles: of(self.bottles, to.bottles),
            lean: of(self.lean, to.lean),
        }
    }
}

/// What the side `s` has (`its`) and what the other has (`other`), side A's first.
fn halves((its, other): (f64, f64), s: usize) -> [f64; 2] {
    if s == 0 { [its, other] } else { [other, its] }
}

/// The lamp's colour as it takes on a side's colour `col` (0 to 255 a channel), its brightest channel 1: warm still, so
/// the paper stays paper.
fn tinted(col: [f64; 3]) -> [f64; 3] {
    let top = col[0].max(col[1]).max(col[2]).max(1.0);
    let warm = [1.0, 0.85, 0.60];
    let mixed: [f64; 3] = std::array::from_fn(|c| lerp(warm[c], col[c] / top, 0.6));
    let top = mixed[0].max(mixed[1]).max(mixed[2]);
    mixed.map(|c| c / top)
}

/// Whom the turn plays between, where they are at the time `t` (the lamp goes along with a ball that is knocked away): the
/// ball that shoots and the middle of the balls its shot hits, or of the one it aimed at where it hit none, page points;
/// `None` for a turn in which nobody shoots.
fn between(d: &Draw, turn: &Turn, t: f64) -> Option<((f64, f64), (f64, f64))> {
    let place = |b: usize| d.pic.scene.lives.place(b, t);
    let from = place(turn.ball?);
    let mut hit: Vec<usize> = (turn.hits.iter())
        .filter(|h| h.from_turn == turn.n)
        .map(|h| h.ball)
        .collect();
    hit.sort_unstable();
    hit.dedup();
    let to = match (&turn.aim, hit.len()) {
        (Some(aim), 0) => (aim.x, aim.y),
        (None, 0) => from,
        (_, n) => {
            let sum = (hit.iter().map(|&b| place(b))).fold((0.0, 0.0), |s, at| (s.0 + at.0, s.1 + at.1));
            (sum.0 / n as f64, sum.1 / n as f64)
        }
    };
    Some((from, to))
}

/// How hard the hit lands, 0 to 1: by the HP it takes; a popped ball counts as all of it.
pub(super) fn blow(h: &Hit) -> f64 {
    if h.popped { 1.0 } else { (h.damage / FULL_BLOW).min(1.0) }
}

/// How hard the turn's shot lands, 0 to 1: as its hardest hit.
fn force(turn: &Turn) -> f64 {
    (turn.hits.iter())
        .filter(|h| h.from_turn == turn.n)
        .map(blow)
        .fold(0.0, f64::max)
}

/// The point `k` of the way from `a` to `b`.
fn on_way(a: (f64, f64), b: (f64, f64), k: f64) -> (f64, f64) {
    (lerp(a.0, b.0, k), lerp(a.1, b.1, k))
}

impl Lamp {
    /// The light of the frame `d`.
    pub(crate) fn at(d: &Draw) -> Lamp {
        let base = &d.pic.art.mood;
        let (m, p, beat) = (d.m(), d.p, d.bar() / 4.0);
        let bill = bill_lies(d.pic, p);
        let seen = (d.view.0, d.view.1);
        let now = m.turns.iter().rposition(|turn| turn.t_aim <= p);
        // the turn that plays, and the one the lamp already goes to over the turn's last beat
        let (mut state, mut on) = match now {
            Some(k) => moment(d, base, k, p),
            None => (State::rest(base), seen),
        };
        let next = now.map_or(0, |k| k + 1);
        if let Some(turn) = m.turns.get(next) {
            let k = ease((p - (turn.t_aim - beat)) / (0.83 * beat));
            if k > 0.0 {
                let (to, at) = moment(d, base, next, turn.t_aim);
                (state, on) = (state.to(to, k), on_way(on, at, k));
            }
        }
        // the K.O. and the winner
        let mut star = None;
        if let (Some(t_ko), Some(side)) = (m.t_ko, m.winner) {
            let s = side.index();
            let k = ease((p - t_ko) / (0.6 * beat));
            if k > 0.0 {
                state = state.to(State::knocked_out(s), k);
                let last = (m.turns.iter().rev().flat_map(|turn| turn.hits.iter().rev()))
                    .find(|h| h.popped && h.t <= t_ko + 1e-6)
                    .map_or(on, |h| d.pic.scene.lives.place(h.ball, p));
                on = on_way(on, last, k);
            }
            if let Some(from) = cards::victory(m) {
                let k = ease((p - (from - beat)) / (1.5 * beat));
                let at = camera::winner(m).map_or(seen, |b| d.pic.scene.lives.place(b, p));
                (state, on) = (state.to(State::over_winner(base, s), k), on_way(on, at, k));
                let turned = dmath::TAU * (p - from) / (STAR_TURNS * d.bar());
                star = (k > 0.0).then_some(Star { at, k, turned });
            }
        }
        (state, on) = (state.to(State::bill(base), bill), on_way(on, seen, bill));
        let mut lamp = Lamp::of(base, state, on);
        lamp.star = star;
        lamp.run = now.and_then(|k| running(&m.turns[k], p));
        lamp.red = lasts(m.turns.len(), now, |k| m.turns[k].t_aim, p, beat);
        lamp.breathe(d, now);
        lamp.swing(d, now);
        lamp.stutter(d);
        lamp
    }

    /// The light in the state `s`, standing over the page point `on`.
    fn of(base: &Mood, s: State, on: (f64, f64)) -> Lamp {
        let middle = (bf_barfight::page::PAGE_W / 2.0, bf_barfight::page::PAGE_H / 2.0);
        let [r, soft, dark, night, gain] = s.cone;
        Lamp {
            mood: Mood {
                amb: s.amb,
                key: s.key,
                key_off: s.off,
                pool: s.pool,
                spill: s.spill,
                side_k: s.sides,
                ..*base
            },
            aim: on_way(middle, on, s.lean),
            cone: Cone {
                at: on,
                r,
                soft,
                dark,
                night,
                gain,
            },
            tubes: s.tubes,
            run: None,
            bottles: s.bottles,
            red: 0.0,
            star: None,
        }
    }

    /// Has the light move with the beat: the light behind the bottles comes up on every other beat and fades over it,
    /// and the half of the tube whose side plays flares a little on each.
    fn breathe(&mut self, d: &Draw, now: Option<usize>) {
        let m = d.m();
        let first = m.turns.first().map_or(0.0, |turn| turn.t_aim);
        let beat = (d.p - first) * 4.0 / d.bar();
        let since = |every: f64| beat.rem_euclid(every);
        self.bottles *= 0.92 + BREATH.0 * dmath::exp(-2.2 * since(2.0));
        if let Some(turn) = now.map(|k| &m.turns[k]).filter(|turn| turn.ball.is_some()) {
            self.tubes[turn.side.index()] += BREATH.1 * dmath::exp(-4.0 * since(1.0));
        }
    }

    /// Moves the lamp as it swings: it always sways a little, and each blow knocks it along its way.
    fn swing(&mut self, d: &Draw, now: Option<usize>) {
        let (m, p, bar) = (d.m(), d.p, d.bar());
        let beat = bar / 4.0;
        let turning = dmath::TAU * p / (2.0 * bar);
        let (sway, far) = (dmath::sin(turning), dmath::sin(turning + 1.0));
        self.aim.0 += SWAY.0 * sway;
        self.aim.1 += 0.5 * SWAY.0 * far;
        self.mood.key_off[0] += SWAY.1 * sway;
        self.mood.key_off[1] += 0.5 * SWAY.1 * far;
        let Some(turn) = now.map(|k| &m.turns[k]) else {
            return;
        };
        let Some((from, to)) = between(d, turn, p).filter(|_| p >= turn.t_one) else {
            return;
        };
        let (long, dies, swings) = KNOCK;
        let ko = m.t_ko.is_some_and(|t| p >= t);
        let (long, dies, swings) = if ko {
            (4.0 * long, 1.6, 2.0)
        } else {
            (long * lerp(0.5, 1.0, force(turn)), dies, swings)
        };
        let age = (p - m.t_ko.filter(|&t| p >= t).unwrap_or(turn.t_one)) / beat;
        let push = long * dmath::exp(-age / dies) * dmath::sin(dmath::TAU * age / swings);
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let way = (dx * dx + dy * dy).sqrt().max(1e-6);
        self.mood.key_off[0] += 2.0 * push * dx / way;
        self.mood.key_off[1] += 2.0 * push * dy / way;
        self.aim.0 += push * dx / way;
        self.aim.1 += push * dy / way;
    }

    /// The loser's half of the tube as it dies: from the K.O. it comes up three times, an eighth apart, each time weaker,
    /// and is out. Each comes and goes within the eighth, so the frame never flashes.
    fn stutter(&mut self, d: &Draw) {
        let (Some(t_ko), Some(side)) = (d.m().t_ko, d.m().winner) else {
            return;
        };
        let age = (d.p - t_ko) / (d.bar() / 8.0);
        if (0.0..3.0).contains(&age) {
            let (n, u) = (age.floor(), age - age.floor());
            let up = ease(u / 0.35) * (1.0 - ease((u - 0.35) / 0.5));
            self.tubes[1 - side.index()] = lerp(0.05, 0.9 - 0.25 * n, up);
        }
    }

    /// What the cone leaves at the page point (`x`, `y`) at the zoom `z`, of the lamp's light and of the night's own: two
    /// multipliers a channel (what lies outside the cone is cooler).
    pub(crate) fn cone(&self, x: f64, y: f64, z: f64) -> [[f64; 3]; 2] {
        let c = &self.cone;
        let out = ss(0.0, 1.0, (self.off(x, y, z) - c.r) / c.soft);
        // how much of the cone there is: none of its colours where it leaves everything
        let cut = out * (1.0 - c.dark).min(0.2) * 5.0;
        let tint: [f64; 3] = std::array::from_fn(|i| lerp(IN_CONE[i], OUT_OF_IT[i], cut));
        [(c.gain, c.dark), (1.0, c.night)].map(|(inside, left)| tint.map(|v| v * lerp(inside, left, out)))
    }

    /// How much of the bright line on the cone's edge lies at the page point (`x`, `y`) at the zoom `z`, 0 to 1.
    pub(crate) fn rim(&self, x: f64, y: f64, z: f64) -> f64 {
        let c = &self.cone;
        let e = (self.off(x, y, z) - c.r - 0.5 * c.soft) / RIM.0;
        if e.abs() > 3.0 {
            return 0.0;
        }
        RIM.1 * dmath::exp(-e * e) * (1.0 - c.dark)
    }

    /// How far off the cone's middle the page point (`x`, `y`) lies, in pixels at the zoom `z`.
    fn off(&self, x: f64, y: f64, z: f64) -> f64 {
        let (dx, dy) = (x - self.cone.at.0, y - self.cone.at.1);
        (dx * dx + dy * dy).sqrt() * z
    }
}

/// The bright line on the cone's edge: how wide it is, in pixels, and how strong. It is light, not a ring somebody drew.
const RIM: (f64, f64) = (2.8, 0.6);
/// The colour of the light inside the cone and of what is left outside it.
const IN_CONE: [f64; 3] = [1.0, 0.985, 0.95];
const OUT_OF_IT: [f64; 3] = [1.02, 0.86, 0.93];

/// How much of the fight bill lies on the counter at the picture's time `p`, 0 to 1: all of it until it is torn (and
/// before the match, as in the video's last bar), none once its balls have landed on the page.
fn bill_lies(pic: &BarPicture, p: f64) -> f64 {
    let times = &pic.screen.times;
    1.0 - ease((p - times.tears) / (times.landed - times.tears))
}

/// The light of the turn `k` at the picture's time `p` (its aim's until its shot leaves), and whom the lamp stands over.
fn moment(d: &Draw, base: &Mood, k: usize, p: f64) -> (State, (f64, f64)) {
    let (m, beat) = (d.m(), d.bar() / 4.0);
    let turn = &m.turns[k];
    let s = turn.side.index();
    let late = lasts(m.turns.len(), Some(k), |k| m.turns[k].t_aim, p, beat);
    let red = |state: State| state.to(state.last_orders(), late);
    let Some((from, to)) = between(d, turn, p) else {
        // nobody shoots (a charge has popped the ball whose turn it was): the lamp stays where the turn before left it,
        // and the last orders' red stays with it
        let before = m.turns[..k].iter().rev().find_map(|turn| between(d, turn, p));
        let at = before.map_or((d.view.0, d.view.1), |(_, to)| to);
        return (red(State::rest(base)), at);
    };
    let col = d.color(turn.side);
    let (aims, hits) = match &turn.play {
        Play::Special { .. } => (State::aims_special(s, col), State::hits_special(s, col)),
        _ => (State::aims(base, s), State::hits(base, s, force(turn))),
    };
    // with the shot, over the last two beats before the one
    let u = ((p - (turn.t_one - 2.0 * beat)) / (2.0 * beat)).clamp(0.0, 1.0);
    let u = dmath::pow(u, 1.7);
    let mut state = aims.to(hits, u);
    // the cone opens once the last hit has had its effect
    let last = turn.hits.iter().map(|h| h.t).fold(turn.t_one, f64::max);
    let opened = ease((p - (last + OPENS.0)) / OPENS.1);
    if opened > 0.0 {
        state.cone[0] = lerp(state.cone[0], OPEN_CONE.0, opened);
        state.cone[2] = lerp(state.cone[2], OPEN_CONE.1, opened);
        state.cone[3] = lerp(state.cone[3], OPEN_CONE.1, opened);
        state.cone[4] = lerp(state.cone[4], 1.0, opened);
    }
    (red(state), on_way(from, to, u))
}

/// How far the last orders have come at the picture's time `p`, in the turn `now` of `n` turns, the turn `k` aiming at
/// `aims(k)`: none before the last three turns, all of them two beats (`beat` seconds long) into the first of them.
fn lasts(n: usize, now: Option<usize>, aims: impl Fn(usize) -> f64, p: f64, beat: f64) -> f64 {
    let Some(first) = n
        .checked_sub(LAST_ORDERS)
        .filter(|&first| now.is_some_and(|k| k >= first))
    else {
        return 0.0;
    };
    ease((p - aims(first)) / (2.0 * beat))
}

/// The light running along the tube while the turn's side aims: the side and how far it has come; `None` after its one
/// and in a turn in which nobody shoots.
fn running(turn: &Turn, p: f64) -> Option<(usize, f64)> {
    let u = (p - turn.t_aim) / (turn.t_one - turn.t_aim);
    (turn.ball.is_some() && (0.0..1.0).contains(&u)).then(|| (turn.side.index(), u))
}
