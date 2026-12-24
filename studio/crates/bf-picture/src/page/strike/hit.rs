//! What every hit has in common, whatever threw it, drawn once for every turn ([`land`]), on two clocks (the better
//! version, r02 3.4 and 3.5). While the picture stands still on the one, the blow itself plays: an impact star stands
//! between striker and struck, under the ball, in two drawings; the ball is pressed flat against it, white, and
//! trembles; the blow's colour lies on the paper. As the picture lets go the ball is knocked back and swings to rest, the
//! star flies off in rays, a hard ring runs out over the page and the paper shivers under it, dust rolls off. What the
//! ball loses, its drink and its glass, is [`super::litter`]'s: no show can switch that off.
//!
//! How big all this is goes by how much of a ball the blow takes ([`Size`]) and by the special that dealt it, which has
//! one frame of ink behind its star. A hit on a ball of the shooter's own side is red all through; one on a dome is ice
//! ([`on_dome`]); a note that is torn throws ink ([`tears`]); the one that pops a ball bursts it ([`burst_open`]). An
//! [`Act`](super::Act) says how much of each part its hits have ([`Hit`]): all of it, less of it, or none where the show
//! draws the whole of it itself.

use bf_core::dmath;

use super::air::{INK, WHITE, heats, mix};
use super::burst::{self, Star};
use super::fx::{DUST, FRIENDLY, Fx, Pose, SCRAP, torn, up};
use super::geom::{P, PI, TAU, dist, ei, eo, off, polar, rnd, seg, sin};
use super::scene::{Blow, On, Shot, Size};
use super::{LOW, MID, Place, Strike};
use crate::camera::V3;
use crate::config::ss;
use bf_barfight::HitKind;
use bf_barfight::kit::Level;

/// How a show's hits look: how much of each part of the shared hit they have (1 is the shared hit's own).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// The impact star's size.
    pub star: f64,
    /// The light on the page and the shock ring.
    pub light: f64,
    /// How many chips fly off a note that the shot tears. (What a ball loses, its glass and its drink, always flies.)
    pub chips: f64,
    /// How much dust it throws up.
    pub dust: f64,
    /// How far the struck ball is pressed, knocked back and whitened.
    pub jolt: f64,
    /// Its colour, where it is not the shooter's side's.
    pub col: Option<V3>,
}

impl Hit {
    /// All of it.
    pub const FULL: Hit = Hit {
        star: 1.0,
        light: 1.0,
        chips: 1.0,
        dust: 1.0,
        jolt: 1.0,
        col: None,
    };
    /// Less of it, for a show whose own impact fills the place: no star, half the light, all of the ball's jolt.
    pub const SOFT: Hit = Hit {
        star: 0.0,
        light: 0.5,
        chips: 0.6,
        dust: 0.6,
        jolt: 1.0,
        col: None,
    };
    /// Only the ball's jolt.
    pub const JOLT: Hit = Hit {
        star: 0.0,
        light: 0.0,
        chips: 0.0,
        dust: 0.0,
        jolt: 1.0,
        col: None,
    };
    /// None of it: the show draws its hits whole.
    pub const NONE: Hit = Hit { jolt: 0.0, ..Hit::JOLT };

    /// The same in the colour `col`.
    pub const fn in_col(mut self, col: V3) -> Hit {
        self.col = Some(col);
        self
    }
}

/// The colour a blow of the strike `s` is drawn in: red for one on its own side, else `own`, else the side's.
pub fn colour(s: &Strike, b: &Blow, own: Option<V3>) -> V3 {
    if b.friendly { FRIENDLY } else { own.unwrap_or(s.col) }
}

/// How long the shared hit shows after it lands, seconds.
pub(super) const LASTS_S: f64 = 1.1;

/// By how much of a ball the blow takes ([`Size`]): the impact star's radius when something flew at the ball, and how
/// many spikes it has; how far the ring runs out; how far the ball is knocked; how many puffs of dust roll off. Lengths
/// are in balls.
const STARS: [f64; 3] = [0.85, 1.25, 1.75];
const SPIKES: [usize; 3] = [7, 9, 11];
const RINGS: [f64; 3] = [2.2, 3.3, 4.6];
const KNOCKS: [f64; 3] = [0.15, 0.35, 0.50];
const PUFFS: [u64; 3] = [1, 2, 4];
/// How far a star's middle lies from the ball it strikes: the bigger it is the farther out, so the ball is never hidden.
const BESIDE: (f64, f64) = (0.66, 0.42);
/// A star round a ball that was hit from above: its size from the plain one's, and its spikes.
const ROUND: (f64, f64, usize) = (1.25, 0.72, 13);
/// The star at the touch of the blow that pops a ball, and of the match's last one.
const POPS: (f64, f64) = (1.35, 1.75);
/// How much smaller each of several blows at once is, so their stars never hide who stands between them: of two, of
/// more.
const SHARED: (f64, f64) = (0.80, 0.66);
/// How long the ring runs, seconds: a blow's, a pop's, the last pop's; and how far a pop's and the last one's runs.
const RUNS: (f64, f64, f64) = (0.30, 0.36, 0.62);
const POP_RINGS: (f64, f64) = (5.2, 18.0);
/// Later blows of a turn have a thinner ring: the first one had the picture stand still for it.
const LATER: f64 = 0.7;
/// How strong the blow's colour lies on the paper, and from when to when it goes, seconds.
const TINT: (f64, f64, f64) = (0.62, 0.05, 0.45);
/// How long the ball that struck its own side's and the one it struck are ringed in red, seconds, and how long the ring
/// is there and gone.
const BLINKS: (f64, f64) = (0.62, 0.0834);
/// The note that joins a chord on a ball: how much later each of its rings starts, how long it runs and how far, and how
/// long the ball trembles and how far (seconds, balls).
const CHORD: (f64, f64, f64, f64, f64) = (0.06, 0.34, 2.5, 0.20, 0.09);
/// How far out its first ring stands on the very frame of the note, balls: clear of the glass, or the ball hides half of
/// it.
const RINGS_FROM: f64 = 1.2;
/// The frame of ink behind a special's star and behind the last pop's: how long, seconds; and for each how far out, in
/// pixels of the screen, and how many rays. It goes by the screen, not by the ball: however near the camera is, the
/// whole picture darkens by less than what would be a flash (8 levels, the last pop's 18).
const NIGHT_S: f64 = 0.034;
const NIGHT: (f64, u32) = (84.0, 22);
const LAST_NIGHT: (f64, u32) = (118.0, 24);
/// From where on, of the star's radius, its rays show.
const NIGHT_FROM: f64 = 0.7;
/// The heats of the match's last pop: the winners' gold.
const GOLD: [V3; 3] = [[206.0, 120.0, 8.0], [255.0, 206.0, 70.0], WHITE];
/// The heats of a blow on a dome: ice.
const ICE: [V3; 3] = [[56.0, 146.0, 214.0], [168.0, 226.0, 255.0], WHITE];
/// The heats of what a note throws off: ink and white.
const BLACK: [V3; 3] = [[74.0, 62.0, 84.0], [206.0, 196.0, 198.0], WHITE];
/// What a note that a shot tears through throws off: the radius of its star of ink, balls, how many chips of ink and
/// scraps of paper, and how long they fly, seconds.
const TORN: (f64, f64, f64, f64) = (0.72, 7.0, 4.0, 0.6);
/// How far a dome's rim stands from its ball's middle: over the whole mat.
pub(crate) const DOME: f64 = 1.80;

/// The shared hit of the blow `b` as much as `hit` says, from its landing on.
///
/// While the picture stands still on it ([`Blow::held`]) the star stands in its two drawings, the ball is pressed and
/// white; then the ball is let go, and with it go the ring, the dust and (whatever `hit` says) the drink and the glass
/// it loses ([`super::litter`]). Its times are the video's.
pub fn land(fx: &mut Fx, s: &Strike, b: &Blow, hit: &Hit) {
    if !b.landed() || !(0.0..LASTS_S).contains(&b.now) {
        return;
    }
    // (what the rules add to a turn is no show's to leave out: a chord's note, what flies on of a popped ball, a shot
    // thrown back)
    let added = matches!(b.kind, HitKind::Chord(_) | HitKind::FlyOn(_) | HitKind::ThrownBack);
    let hit = if added { &Hit::FULL } else { hit };
    if b.shielded {
        on_dome(fx, s, b, hit);
        return;
    }
    let size = b.size as usize;
    let k = shared(s, b) * special(s);
    let seed = seed_of(s, b);
    let heat = match b.kind {
        _ if b.last => GOLD,
        // (it left the dome that threw it back in ice)
        HitKind::ThrownBack => ICE,
        _ => heats(colour(s, b, hit.col)),
    };
    let free = b.now - b.held;
    if let HitKind::Chord(notes) = b.kind {
        chord(fx, b, notes, hit, &heat);
        if b.popped || b.shell {
            rings(fx, s, b, k, &heat, free);
            burst_open(fx, b, free, seed);
        }
        return;
    }
    // (what comes later in the bar has no standstill: its star starts on its second drawing)
    let t = if b.held > 0.0 { b.now } else { b.now + burst::DRAWN[0] };
    let bursts = b.popped || b.shell;
    let plain = match (bursts, b.last) {
        (true, true) => POPS.1,
        (true, false) => POPS.0,
        _ => STARS[size],
    } * k;
    let (star, touch) = if b.above {
        (ROUND.0 + ROUND.1 * plain, b.at)
    } else {
        (plain, polar(b.at, b.way, -(BESIDE.0 + BESIDE.1 * plain)))
    };
    let first = b.i == 0 && b.held > 0.0;
    if hit.star > 0.0 {
        if first && b.now < NIGHT_S && (s.level.is_some() || b.last) {
            let night = if b.last { LAST_NIGHT } else { NIGHT };
            fx.night(touch, night, NIGHT_FROM * star, &heat, seed + 40);
        }
        fx.burst(
            LOW,
            Star {
                at: touch,
                r: star * hit.star,
                heat,
                spikes: if b.above { ROUND.2 } else { SPIKES[size] },
                way: b.way,
                t,
                round: b.above,
                cut: None,
                seed,
            },
        );
    }
    if hit.light > 0.0 {
        let glow = TINT.0 * hit.light.min(1.4) * (1.0 - ss(TINT.1, TINT.2, b.now));
        let near = if b.above { 1.2 } else { 0.6 };
        fx.tint(
            touch,
            (near, near + 1.5 + 1.3 * plain),
            mix(heat[1], heat[0], 0.35),
            glow,
        );
        fx.flash(up(touch, 1.9), heat[1], 0.9 * hit.light, 1.5 + plain, b.now);
        if free > 0.0 {
            rings(fx, s, b, k * hit.light.min(1.4).sqrt(), &heat, free);
            runs_on(fx, s, b, &heat, free);
        }
    }
    if hit.dust > 0.0 {
        dust(fx, b, touch, hit.dust, seed);
    }
    if bursts {
        burst_open(fx, b, free, seed);
    }
    if b.friendly && b.now < BLINKS.0 && (b.now / BLINKS.1) as i64 % 2 == 0 {
        for (at, w) in [(b.at, 0.17), (s.me, 0.12)] {
            fx.light()
                .ring(at, 1.9, w + 0.08, INK, 1.0)
                .ring(at, 1.9, w, FRIENDLY, 1.0);
        }
    }
    if b.friendly && b.i == 0 {
        // (the one that hit its own side's makes itself small for two beats)
        let small = 0.10 * ss(0.0, 0.1, b.now) * (1.0 - ss(1.6 * s.beat, 2.0 * s.beat, b.now));
        fx.pose(
            s.who,
            Pose {
                size: 1.0 - small,
                ..Pose::REST
            },
        );
    }
    // (a glass that has burst is not knocked any more: the next one comes, [`crate::page::spares`])
    if hit.jolt > 0.0 && (!bursts || free < 0.0) {
        fx.pose(b.ball, jolt(b, k.min(1.25) * hit.jolt));
    }
}

/// How far out the ring of a blow of the size `size` runs, balls: that of one that bursts a glass, or that is the match's
/// last, runs farther.
pub(crate) fn ring_reach(size: Size, bursts: bool, last: bool) -> f64 {
    match (bursts, last) {
        (true, true) => POP_RINGS.1,
        (true, false) => POP_RINGS.0,
        _ => RINGS[size as usize],
    }
}

/// The ring that runs out over the page from the ball the blow `b` struck, `free` seconds after it was let go, `k`
/// times as far as the blow's size says; a big blow's has a second one in it, a burst glass's is its own colour, and the
/// paper shivers under it.
fn rings(fx: &mut Fx, s: &Strike, b: &Blow, k: f64, heat: &[V3; 3], free: f64) {
    let own = heats(b.glass);
    let bursts = b.popped || b.shell;
    let reach = ring_reach(b.size, bursts, b.last);
    let (runs, reach, wide, heat, inner) = match (bursts, b.last) {
        (true, true) => (RUNS.2, reach, (3.0, 8.0), heat, Some((0.60, 0.10, 3.4))),
        (true, false) => (RUNS.1, reach, (1.6, 5.0), &own, Some((0.60, 0.10, 3.4))),
        _ => {
            let big = b.size == Size::Big;
            let wide = (1.4, if big { 5.75 } else { 4.6 });
            (RUNS.0, reach * k, wide, heat, big.then_some((0.62, 0.12, 3.0)))
        }
    };
    let thin = if b.held > 0.0 { 1.0 } else { LATER };
    let u = free / runs;
    if u >= 1.0 {
        return;
    }
    // (how wide, in the paintings' pixels: 26 to a ball)
    let px = |w: f64| w * thin / 26.0;
    let at = |far: f64, u: f64| 1.25 + (far - 1.25).max(0.0) * eo(u);
    let out = at(reach, u);
    if let Some((share, late, w)) = inner.filter(|i| u > i.1) {
        let v = (u - late) / (1.0 - late);
        let keep = 1.0 - 0.9 * ss(0.5, 1.0, u);
        fx.wave(
            b.at,
            at(share * reach, v),
            px(1.0 + w * (1.0 - u)),
            &own_or(heat, &own, bursts),
            keep,
        );
    }
    fx.wave(
        b.at,
        out,
        px(wide.0 + wide.1 * (1.0 - u)),
        heat,
        1.0 - 0.9 * ss(0.55, 1.0, u),
    );
    let shiver = if b.last { 0.30 } else { 0.17 };
    if b.size > Size::Small || s.level.is_some() {
        fx.ripple(b.at, out + 0.35, 0.7, 1.5, shiver * thin * (1.0 - u));
    }
}

/// The ring of the blow `b` running on, thin, to the balls its blast reaches: it is at the farthest of them as it strikes
/// them, `free` seconds after the ball it left was let go.
fn runs_on(fx: &mut Fx, s: &Strike, b: &Blow, heat: &[V3; 3], free: f64) {
    let blast = |o: &&Blow| matches!(o.kind, HitKind::Ring | HitKind::Splash);
    let due = |o: &&Blow| blast(o) && o.slot > b.slot;
    let Some(slot) = s.blows.iter().filter(due).map(|o| o.slot).min() else {
        return;
    };
    // (of a burst only its last shot has it)
    let later = |o: &Blow| !blast(&o) && o.slot < slot && (o.slot, o.i) > (b.slot, b.i);
    if blast(&b) || s.blows.iter().any(later) {
        return;
    }
    let far = (s.blows.iter().filter(due))
        .map(|o| dist(o.at, b.at) - 1.0)
        .fold(0.0, f64::max);
    let long = (slot - b.slot) as f64 * 0.5 * s.beat - b.held;
    let u = free / long.max(0.05);
    if u < 1.0 {
        fx.wave(b.at, 1.25 + (far - 1.25).max(0.0) * u, 3.0 / 26.0, heat, 0.9 - 0.3 * u);
    }
}

/// The note that joins a chord on its ball as the blow `b`, the second or the third (`notes`) there: nothing flew at the
/// ball, it rings in its glass. Its rings run out, one for each note, its drink jumps ([`super::litter`]) and it trembles;
/// it has no star.
fn chord(fx: &mut Fx, b: &Blow, notes: u8, hit: &Hit, heat: &[V3; 3]) {
    let (late, runs, far, shakes, wide) = CHORD;
    if hit.light > 0.0 {
        for i in 0..notes.clamp(2, 3) {
            let u = (b.now - late * f64::from(i)) / runs;
            if (0.0..1.0).contains(&u) {
                let w = (1.2 + 4.0 * (1.0 - u)) / 26.0;
                let r = RINGS_FROM + (far - RINGS_FROM) * eo(u);
                fx.wave(b.at, r, w, heat, 1.0 - 0.9 * ss(0.55, 1.0, u));
            }
        }
        let glow = 0.7 * TINT.0 * hit.light.min(1.4) * (1.0 - ss(TINT.1, TINT.2, b.now));
        fx.tint(b.at, (0.9, far), mix(heat[1], heat[0], 0.35), glow);
        fx.flash(up(b.at, 1.9), heat[1], 0.5 * hit.light, far, b.now);
    }
    if hit.jolt > 0.0 && !b.popped && !b.shell && b.now < shakes {
        let k = 1.0 - b.now / shakes;
        fx.pose(
            b.ball,
            Pose {
                off: (wide * k * sin(TAU * 15.0 * b.now), 0.0),
                white: 0.4 * k,
                ..Pose::REST
            },
        );
    }
}

/// The heats of a second ring: the burst glass's own, else the blow's.
fn own_or(heat: &[V3; 3], own: &[V3; 3], bursts: bool) -> [V3; 3] {
    if bursts { *own } else { *heat }
}

/// The dust the blow `b` knocks out of the paper, `k` as much as its size says: rolling off to both sides of where it
/// touched, `touch`; all round a ball hit from above.
fn dust(fx: &mut Fx, b: &Blow, touch: P, k: f64, seed: u64) {
    let u = (b.now - 0.03) / 0.55;
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let size = b.size as usize;
    let n = ((PUFFS[size] + if b.above { 2 } else { 0 }) as f64 * k).round() as u64;
    for i in 0..n {
        let (at, r) = if b.above {
            let a = TAU * i as f64 / n as f64 + 0.5;
            (polar(b.at, a, 1.25 + 0.75 * eo(u)), 0.26 + 0.30 * eo(u))
        } else {
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            let j = (i / 2) as f64;
            let a = b.way + PI / 2.0 * side - (0.45 + 0.5 * j) * side;
            let r = (0.30 + 0.36 * eo(u)) * if size == 2 { 1.15 } else { 1.0 };
            (polar(touch, a, 0.75 + 1.0 * eo(u) + 0.25 * j), r)
        };
        fx.puff(up(at, 0.4), r, DUST, u, seed + i);
    }
}

/// The glass the blow `b` bursts, `free` seconds after it is let go: a second star, in its own colour, where it stood, and
/// dust. (Its splinters, its drink and its instrument are [`super::litter`]'s.)
fn burst_open(fx: &mut Fx, b: &Blow, free: f64, seed: u64) {
    if free < 0.0 {
        return;
    }
    let (r, heat) = if b.last { (2.5, GOLD) } else { (1.9, heats(b.glass)) };
    fx.burst(
        LOW,
        Star {
            at: b.at,
            r,
            heat,
            spikes: ROUND.2,
            way: b.way,
            // (one frame of it whole, then its rays)
            t: if free < burst::DRAWN[0] {
                free
            } else {
                free + burst::DRAWN[1] - burst::DRAWN[0]
            },
            round: false,
            cut: None,
            seed: seed + 5,
        },
    );
    let n = if b.last { 6 } else { 4 };
    let u = free / 0.6;
    for i in 0..n {
        let a = TAU * i as f64 / n as f64 + 0.6;
        fx.puff(
            up(polar(b.at, a, 0.9 + 1.5 * eo(u)), 0.4),
            0.34 + 0.40 * eo(u),
            DUST,
            u,
            seed + 50 + i,
        );
    }
}

/// The blow `b` on a dome, which takes it whole: a star of ice where it touches the dome, cracks run over it while the
/// picture stands still, then it breaks ([`super::litter`] has its slabs), what was shot at it falls back, and the ball
/// under it only breathes.
fn on_dome(fx: &mut Fx, s: &Strike, b: &Blow, hit: &Hit) {
    let seed = seed_of(s, b);
    let free = b.now - b.held;
    let t = if b.held > 0.0 { b.now } else { b.now + burst::DRAWN[0] };
    let touch = if b.above { b.at } else { polar(b.at, b.way, -DOME) };
    if hit.star > 0.0 {
        fx.burst(
            LOW,
            Star {
                at: touch,
                r: if b.above { 2.4 } else { 1.25 } * shared(s, b) * special(s) * hit.star,
                heat: ICE,
                spikes: if b.above { ROUND.2 } else { SPIKES[1] },
                way: b.way,
                t,
                round: b.above,
                cut: Some((b.at, DOME)),
                seed,
            },
        );
    }
    if hit.light > 0.0 {
        let glow = 0.5 * TINT.0 * hit.light * (1.0 - ss(TINT.1, TINT.2, b.now));
        fx.tint(touch, (0.6, 2.8), ICE[1], glow);
        fx.flash(up(touch, 1.9), ICE[1], 0.6 * hit.light, 2.6, b.now);
        let u = free / RUNS.0;
        if (0.0..1.0).contains(&u) {
            let w = (1.4 + 4.6 * (1.0 - u)) / 26.0;
            fx.wave(b.at, 1.85 + 2.0 * eo(u), w, &ICE, 1.0 - 0.9 * ss(0.55, 1.0, u));
        }
    }
    if free > 0.0 && !b.above {
        fx.chips(up(touch, LOW), Some(b.way + PI), free, 0.6, 7, 6.0, s.col, seed + 9);
    }
    if hit.jolt > 0.0 {
        // (it breathes in the open air)
        let breath = 0.10 * dmath::exp(-free.max(0.0) / 0.2) * sin(TAU * free.max(0.0) / 0.4);
        fx.pose(
            b.ball,
            Pose {
                size: 1.0 + breath,
                ..Pose::REST
            },
        );
    }
}

/// What a shot that a note stops does to the note, as much as `hit` says: a star of ink and white behind it, chips of
/// ink and scraps of paper, no colour on the page: the note took it, and nobody is hurt. (Only in a record of the old
/// rules: today a shot tears through and flies on, [`tears`].)
pub(super) fn blocked(fx: &mut Fx, s: &Strike, shot: &Shot, hit: &Hit) {
    let held = if shot.i == 0 { s.held } else { 0.0 };
    let now = s.now - (s.age - shot.age);
    if shot.on != On::Note || shot.age < 0.0 || !(0.0..LASTS_S).contains(&now) {
        return;
    }
    let (p, way) = shot.at(1.0);
    let k = special(s);
    let seed = s.seed ^ (shot.i as u64 * 131 + 77);
    let free = now - held;
    if hit.star > 0.0 {
        fx.burst_behind(Star {
            at: polar(p, way, -0.35),
            r: 0.95 * 1.25 * k * hit.star,
            heat: BLACK,
            spikes: SPIKES[1],
            way,
            t: if held > 0.0 { now } else { now + burst::DRAWN[0] },
            round: false,
            cut: None,
            seed,
        });
    }
    if free <= 0.0 {
        return;
    }
    if hit.light > 0.0 {
        let u = free / RUNS.0;
        if u < 1.0 {
            let w = (1.4 + 3.0 * (1.0 - u)) / 26.0;
            fx.wave(p, 0.9 + 1.3 * k * eo(u), w, &BLACK, 1.0 - 0.9 * ss(0.55, 1.0, u));
            fx.ripple(p, 1.0 + 1.6 * eo(u), 0.7, 1.5, 0.12 * (1.0 - u));
        }
    }
    let back = Some(way + PI);
    fx.chips(
        up(p, 0.6),
        back,
        free,
        0.7,
        (12.0 * hit.chips).round() as u64,
        6.5,
        BLACK[0],
        seed + 2,
    );
    fx.scraps(
        up(p, 0.5),
        free,
        0.7,
        (5.0 * hit.dust).round() as u64,
        5.5,
        SCRAP,
        seed + 3,
    );
}

/// What a note throws off where a shot tore through it on its way `way`, at the page point `at` (balls) `age` seconds
/// ago, as much as `hit` says: a small star of ink, chips of it thrown on, scraps of the paper. The shot flies on.
pub(super) fn tears(fx: &mut Fx, at: P, way: f64, age: f64, hit: &Hit, seed: u64) {
    let (star, chips, scraps, long) = TORN;
    if !(0.0..long).contains(&age) {
        return;
    }
    if hit.star > 0.0 {
        fx.burst(
            LOW,
            Star {
                at,
                r: star * hit.star,
                heat: BLACK,
                spikes: SPIKES[0],
                way,
                t: age + burst::DRAWN[0],
                round: false,
                cut: None,
                seed,
            },
        );
    }
    let n = (chips * hit.chips).round() as u64;
    fx.chips(up(at, 0.6), Some(way), age, long, n, 7.5, BLACK[0], seed + 1);
    let n = (scraps * hit.dust).round() as u64;
    fx.scraps(up(at, 0.5), age, long, n, 5.0, SCRAP, seed + 2);
}

/// The blow's own number, for what chance decides.
fn seed_of(s: &Strike, b: &Blow) -> u64 {
    s.seed ^ (b.ball as u64 * 97 + b.i as u64 * 13)
}

/// How much smaller the blow `b` of the strike `s` is for the others that land with it.
fn shared(s: &Strike, b: &Blow) -> f64 {
    match s.blows.iter().filter(|o| o.slot == b.slot).count() {
        0 | 1 => 1.0,
        2 => SHARED.0,
        _ => SHARED.1,
    }
}

/// How many times as big as an ordinary attack's a special makes the shared hit.
fn special(s: &Strike) -> f64 {
    match s.level {
        None => 1.0,
        Some(Level::Lv2) => 1.1,
        Some(Level::Lv3) => 1.25,
        Some(Level::Low) => 1.45,
    }
}

/// The ball the blow `b` strikes, `k` as hard as its size says: while the picture stands still it is pressed flat
/// against what struck it and trembles, white; then it is let go: knocked the way it was driven, back over its place
/// and to rest within half a second, its instrument swinging. A blow from above presses it into its mat; let go it
/// leaps off it.
pub fn jolt(b: &Blow, k: f64) -> Pose {
    if !b.landed() {
        return Pose::REST;
    }
    // (the numbers a frame of the standstill, thirty a second: how far across it trembles, how white it is)
    const TREMBLE: [f64; 4] = [0.0, 0.092, -0.092, 0.069];
    const WHITES: [f64; 4] = [1.0, 0.62, 0.35, 0.20];
    let frame = ((b.now * 30.0 + 0.01).max(0.0) as usize).min(3);
    let white = if b.now < 4.0 / 30.0 {
        WHITES[frame] * k.min(1.0)
    } else {
        0.0
    };
    let turned = if b.way.rem_euclid(PI) < PI / 2.0 { 1.0 } else { -1.0 };
    let k = k.max(0.0);
    if b.now < b.held {
        let odd = if frame % 2 == 1 { 1.0 } else { -1.0 };
        let bursts = b.popped || b.shell;
        let shiver = TREMBLE[frame] * k.min(1.2) * if bursts { 1.25 } else { 1.0 };
        // (a glass about to burst stays white to the end of it)
        let white = if bursts { [1.0, 0.75, 0.75, 0.90][frame] } else { white };
        return if b.above {
            Pose {
                off: (0.67 * shiver, 0.0),
                size: 1.0 - 0.13 * k.min(1.2),
                roll: 5.0 * odd,
                white,
                ..Pose::REST
            }
        } else {
            Pose {
                off: off((0.0, 0.0), b.way, 0.135 * k.min(1.2), shiver),
                squash: -0.13 * k.min(1.3),
                way: b.way,
                roll: 5.7 * odd,
                white,
                ..Pose::REST
            }
        };
    }
    let free = b.now - b.held;
    let swing = 1.9 * dmath::exp(-free / 0.11) * sin(TAU * free / 0.36);
    let rocks = dmath::exp(-free / 0.2) * dmath::cos(TAU * free / 0.30);
    if b.above {
        return Pose {
            size: 1.0 + 0.20 * k * swing.min(0.0),
            lift: 1.1 * k * swing.max(0.0),
            roll: 17.0 * k * rocks,
            white,
            ..Pose::REST
        };
    }
    Pose {
        off: off((0.0, 0.0), b.way, KNOCKS[b.size as usize] * k * swing, 0.0),
        squash: 0.10 * k * swing,
        way: b.way,
        roll: 15.0 * k * turned * rocks,
        white,
        ..Pose::REST
    }
}

/// The ring of dust and torn paper a heavy thing throws up where it comes down at `at`, `r` balls out: for a show
/// whose weight lands on the bare page. `age` seconds after.
pub fn thud(fx: &mut Fx, at: P, r: f64, age: f64, seed: u64) {
    if !(0.0..LASTS_S).contains(&age) || !(0.0..=30.0).contains(&r) {
        return;
    }
    fx.shock(at, r, 0.2 + 0.8 * seg(age, 0.0, 0.45), mix(SCRAP, INK, 0.15));
    fx.dust(at, 0.62 * r, seg(age, -0.03, 0.7), seed);
    fx.scraps(up(at, 0.3), age, 0.9, (5.0 * r) as u64, 5.0 + 1.6 * r, SCRAP, seed + 1);
}

/// The wind-up every special shares: strength gathers in the shooter through the aim bar. On each beat a ring closes in
/// on it, sparks race in from all round, scraps of paper lift off the page and hang there, and the page takes the light
/// of `col`. `k` is how strong it is (about 0.6 for LV2, 0.8 for LV3, 1 for the LOW), `until` the beat it lets go.
pub fn charge(fx: &mut Fx, s: &Strike, col: V3, k: f64, until: f64) {
    let gone = seg(s.b, until, until + 0.35);
    let k = if k.is_finite() { k.clamp(0.0, 2.0) } else { 1.0 };
    if s.b >= until + 0.35 || s.b < -4.0 {
        return;
    }
    let grown = seg(s.b, -4.0, until);
    let left = 1.0 - gone;
    fx.pool(
        s.me,
        (2.2 + 2.2 * grown) * (0.8 + 0.4 * k),
        col,
        0.85 * k * (0.35 + 0.65 * grown) * left,
    );
    fx.lit(up(s.me, 2.6), col, 0.9 * k * grown * left, 3.6);
    let whole = s.b.floor();
    if s.b < until {
        // the beat's ring, closing fast and biting on the ball as the next one falls
        let u = s.b - whole;
        let r = 1.25 + (2.4 + 1.6 * k) * (1.0 - eo(u));
        fx.ring3(up(s.me, LOW), r, 0.14 + 0.2 * k * u, col, (0.35 + 1.3 * u).min(1.0));
    }
    for i in 0..(5.0 + 7.0 * k) as u64 {
        // sparks racing in, each on its own time
        let own = s.b * 1.6 + 3.0 * rnd(s.seed, i);
        let (n, u) = (own.floor() as i64 as u64, own - own.floor());
        let an = rnd(s.seed + n, 20 + i) * TAU;
        let (r0, r1) = (4.6 - 3.4 * ei(u), 4.6 - 3.4 * ei((u + 0.16).min(1.0)));
        if s.b < until && r0 - r1 > 0.05 {
            let (p, q) = (polar(s.me, an, r0 + 0.5), polar(s.me, an + 0.1, r1));
            fx.trail(MID + 0.4, &[p, q], 0.2 + 0.1 * k, mix(col, WHITE, 0.4), 1.0);
        }
    }
    for i in 0..(4.0 + 5.0 * k) as u64 {
        // scraps hanging in the air, let fall as it lets go
        let an = (i as f64 + 0.6 * rnd(s.seed, 40 + i)) * TAU / (4.0 + 5.0 * k).floor();
        let out = 1.7 + 1.5 * rnd(s.seed, 50 + i);
        let h = (0.2 + (1.2 + 2.6 * rnd(s.seed, 60 + i)) * eo(grown * 1.2)) * left;
        let bob = 0.14 * sin(s.t * 3.0 + i as f64 * 2.0);
        let r = 0.22 + 0.14 * rnd(s.seed, 70 + i);
        let place = Place::facing(up(polar(s.me, an, out + bob), h), s.t * 0.8 + i as f64);
        fx.tool(torn(place, r, SCRAP, s.seed + i));
    }
}
