//! Each special's own sight on the page (design 5.6, Appendix B) in light, a lights-out's dark, the marks specials
//! leave, and the banner that names a special as it fires.
//!
//! - Marks stay to the end of the match (SV2), each by its special's form: a burn where shots scorched the page (two,
//!   three and many shots, a beam, a wave, every ball, a fan), a crack where something heavy landed (a crash, a giant),
//!   a ring of ink for the rest. They lie on the page as on paper, bitten notes and all; cover written over one later
//!   hides it.
//! - The sights are light, added over the page and the balls as the shots are ([`sights`]), and light the page round
//!   them ([`lights`]: all but a cover's, which is fog and gives none): a beam a wide trail of the fighter's colour
//!   with a white core from the shooter to its head, the fighter's glyph there; a wave a band of light sweeping the
//!   enemy side from the middle line, its crest white, reaching each ball on its hit, lights strung down it; a big ring
//!   three such waves going out in rings from where it lands, lights riding the first; a crash its spot lit through the
//!   aim bar, a cross of light, then the fighter's shot (the Voice's MIC DROP a microphone), big, falling onto it, and
//!   on the one sparks and rings of light going out to its splash; every ball the fighter's shot falling onto each
//!   ball; a freeze a ring of cold light and crystals of ice flying off each ball it froze; a cover a bank of fog in
//!   the air over each wall it writes, lit as the page is, which then rises in the relief ([`super::relief`]); a shield
//!   a dome of glass drawn up round each ball of its side by a hoop of light, and a flash on the one; a trap a ring of
//!   light snapping shut on each ball it caught. A giant's (bigger, and its crack), a fan's and a swarm's shots, a
//!   chain's links and the rest's are their shots' ([`super::shots`]); what a shield, a trap, a freeze and a shrink
//!   leave on a ball is the ball's ([`super::balls`]). Not all of it is light: a cover's fog, a freeze's crystals, a
//!   shield's glass and the shots a special drops are solid, mixed in over what lies there.
//! - A shot a special drops falls as it looks from straight above, where the camera is ([`Fall`]): it stays over the
//!   spot it lands on, big and near the camera at first, and comes down to its size there, faster and faster, the
//!   shadow it casts sliding in under it, tightening and darkening, and a ring of light closing on it. So it needs room
//!   on the screen round its spot alone, where a fall down the screen would come out from behind the top bar. In the
//!   air it is nearer the camera than the balls and what they wear, so it is drawn over them with the other shots
//!   ([`drops`]): over the dome too that it is about to break.
//! - A shield and a cover bring something to their own side and fire their fighter's shot as well, and the follow cam
//!   goes with the shot: from the one on it mostly has their side out of its frame. So their domes and their fog come
//!   in through the aim bar, while it still has them in it ([`comes`]).
//! - A lights-out dims the room ([`dim`]): coming in over three beats from its aim and going out over three from two
//!   beats after its one, never a flash. The world dims its ambient, key and side lights by it
//!   ([`super::lit::World::dim`]), the shooter's glow and light with them, and the glass balls a little less, so the
//!   fighters still read in the dark; the shots, the sights and the hits keep their light.
//! - The banner names the special through its aim bar: an ink panel with the words outlined in cream and the fighter's
//!   colour lit on its outer edge, on its side's edge of the safe zone under the top bar, fading in and out over an
//!   eighth.

use bf_barfight::kit::{Form, Trick};
use bf_barfight::page::{PAGE_H, PAGE_W};
use bf_barfight::world::StatusKind;
use bf_barfight::{Mark, Match, Play, Side, Turn};
use bf_core::dmath;
use bf_core::grid::Grid;
use bf_core::rng::Generator;

use super::balls::{self, PageBall, drawn_r, glassy};
use super::camera::to_page;
use super::hud::{SEE, layer, shaded};
use super::lit::{self, Emitter, HB, World, glass_lamp, lamp, lifted, vnoise};
use super::looks::{self, ICE, INK_COL, Pose, WHITE_HOT, capsule, light_posed, light_ring, shine};
use super::shots::{CLEAR, Settled, THIN, TRAIL_BACK, form_of, head_glow, head_px, span, sparks, trick_of};
use super::{Draw, ShotLook, lengths, point_along, shatter, skin, way_flown};
use crate::bold::px;
use crate::boxlook::text::OUTLINE;
use crate::camera::V3;
use crate::config::{BAYER, H, SAFE, W, ease, lerp};
use crate::font;
use crate::img::{Img, Rgb8};
use crate::raster::Glow;
use crate::ui::{DrawLog, Kind};

/// A burn's scorch.
pub(crate) const SCORCH: V3 = [125.0, 88.0, 56.0];
/// A cover's fog: where the light falls on it, and in its own shade.
const FOG: [V3; 2] = [[246.0, 245.0, 242.0], [164.0, 172.0, 198.0]];
/// Where the banner's top stands, under the top bar and its beat dots.
const BANNER_Y: i32 = 172;
/// The widest the banner's words may run, in pixels.
const BANNER_ROOM: usize = 280;
/// The banner's room round its words, and the width of its colour edge, in pixels.
const BANNER_PAD: (i32, i32) = (10, 8);
const BANNER_EDGE: i32 = 5;

/// How a special's mark looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MarkKind {
    Burn,
    Crack,
    InkRing,
}

impl MarkKind {
    /// The mark a special of the form `form` leaves.
    fn of(form: Option<Form>) -> MarkKind {
        match form {
            Some(
                Form::TwoShots
                | Form::ThreeShots
                | Form::ManyShots
                | Form::Beam
                | Form::Wave
                | Form::EveryBall
                | Form::Fan,
            ) => MarkKind::Burn,
            Some(Form::Crash | Form::Giant) => MarkKind::Crack,
            _ => MarkKind::InkRing,
        }
    }
}

/// The marks specials left on the page by the picture's time, each coming in over an eighth, on the page as its steps
/// left it (`page`): a mark lies on the page as over paper, on bitten notes as on whole ones, and cover a later turn
/// wrote over it hides it ([`Settled::shows`]).
/// (the turns `shown` have a show that draws theirs)
pub(crate) fn marks(img: &mut Rgb8, d: &Draw, page: &Settled, shown: &[usize]) {
    let (m, p) = (d.m(), d.p);
    let eighth = d.bar() / 8.0;
    let aimed = m.turns.iter().enumerate().take_while(|(_, turn)| turn.t_aim <= p);
    for (k, turn) in aimed.filter(|(k, _)| !shown.contains(k)) {
        let kind = MarkKind::of(form_of(turn));
        let mut under = Under { img, page, turn: k };
        for (j, mk) in turn.marks.iter().enumerate().filter(|(_, mk)| mk.t <= p) {
            let mut rng = Generator::from_seq(&[m.seed, 0x3A2C, u64::from(turn.n), j as u64]);
            mark(&mut under, d, mk, kind, &mut rng, ease((p - mk.t) / eighth));
        }
    }
}

/// The screen frame as the marks of the turn `turn` draw on it: each pixel takes as much of a mark as shows there
/// ([`Settled::shows`]).
struct Under<'a> {
    img: &'a mut Rgb8,
    page: &'a Settled,
    turn: usize,
}

impl px::Surface for Under<'_> {
    fn size(&self) -> (usize, usize) {
        px::Surface::size(&*self.img)
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        let k = self.page.shows(x, y, self.turn);
        if k > 0.0 {
            self.img.mix(x, y, col, a * k);
        }
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        let k = self.page.shows(x, y, self.turn);
        if k > 0.0 {
            self.img.add(x, y, col, a * k);
        }
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        let s = self.page.shows(x, y, self.turn);
        if s > 0.0 {
            self.img.dim(x, y, 1.0 - (1.0 - k) * s);
        }
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        let s = self.page.shows(x, y, self.turn);
        if s > 0.0 {
            self.img.grey(x, y, k * s);
        }
    }
}

/// The mark `mk` at strength `a`, its shape from `rng`.
fn mark<S: px::Surface + ?Sized>(img: &mut S, d: &Draw, mk: &Mark, kind: MarkKind, rng: &mut Generator, a: f64) {
    let (c, z) = (d.at(mk.x, mk.y), d.z());
    let r = mk.r * z;
    match kind {
        MarkKind::Burn => {
            for (k, strength) in [(1.0, 0.3), (0.55, 0.3)] {
                let blot: Vec<(f64, f64)> = (0..14)
                    .map(|i| {
                        let th = f64::from(i) * dmath::TAU / 14.0;
                        let rr = r * k * (0.72 + 0.33 * rng.random());
                        (c.0 + rr * dmath::cos(th), c.1 + rr * dmath::sin(th))
                    })
                    .collect();
                px::poly(img, &blot, SCORCH, strength * a);
            }
        }
        MarkKind::Crack => {
            px::disc(img, c, 0.16 * r, INK_COL, a);
            for k in 0..5 {
                let base = f64::from(k) * dmath::TAU / 5.0 + 0.8 * rng.random();
                let mut line = vec![c];
                for i in 1..=3 {
                    let rr = r * f64::from(i) / 3.0 * (0.85 + 0.3 * rng.random());
                    let th = base + (rng.random() - 0.5) * 0.5;
                    line.push((c.0 + rr * dmath::cos(th), c.1 + rr * dmath::sin(th)));
                }
                px::polyline(img, &line, (1.4 * z).max(1.0), INK_COL, a);
            }
        }
        MarkKind::InkRing => {
            let a0 = rng.random() * dmath::TAU;
            let w = (0.1 * r).clamp(1.2, 3.0);
            px::arc(img, c, r, w, a0, a0 + 0.88 * dmath::TAU, INK_COL, 0.85 * a);
            px::arc(
                img,
                c,
                0.93 * r,
                (0.5 * w).max(1.0),
                a0 + 0.6,
                a0 + 0.6 + 0.45 * dmath::TAU,
                INK_COL,
                0.5 * a,
            );
        }
    }
}

/// The turn `k`'s special's own sight at the picture's time, but for the shots it drops ([`drops`]), drawn over `arr`
/// (0 to 255 a channel before the clip) by its form (for a copy, the form it fired back), in its side's colour
/// [`lifted`]: see the module. It is light, added; a cover's fog, a freeze's crystals and a shield's glass domes are
/// solid, mixed in over what lies there.
pub(crate) fn sights(arr: &mut Img<f32>, w: &World, k: usize) {
    let d = w.d;
    let turn = &d.m().turns[k];
    let col = lifted(d.color(turn.side));
    match form_of(turn) {
        Some(Form::Beam) => beam(arr, d, k, col),
        Some(Form::Wave) => wave(arr, d, turn, col),
        Some(Form::Crash) => crash(arr, d, k, col),
        Some(Form::BigRing) => rings(arr, d, turn, col),
        Some(Form::Freeze) => ice(arr, w, turn),
        Some(Form::Cover) => fog(arr, w, turn),
        Some(Form::Shield) => domes(arr, w, turn, col),
        Some(Form::Trap) => snaps(arr, d, turn, col),
        _ => {}
    }
}

/// The light the turn `k`'s special's sight gives at the picture's time, at its own strength
/// ([`super::lit::World::new`] makes it as strong as the mood's `glow_k`), as a shot's does ([`super::shots::lights`]):
/// a beam's head a light over it and a glow round it, as a shot's head, with two lights along it and glows every 40
/// pixels; a wave four lights strung down its crest; a big ring three lights riding its first ring; each shot a special
/// drops a light over its spot, coming down and growing stronger with it, and an every ball's a glow round it too, as a
/// shot's head (a crash's is so big that a glow would wash its colour out); a crash on the one a flash of light over
/// its spot and its glow; a freeze a cold light over each ball it froze while its ice bursts; a shield a light over
/// each ball its dome goes up round, as strong as the hoop that draws it up is wide, and its flash's; a trap a light
/// over each ball it snaps shut on, fading with the snap. A cover gives none: its fog is lit, it is no light. The
/// heads' lights go to `heads`, the rest to `emitters`, the glows to `glows`.
pub(crate) fn lights(d: &Draw, k: usize, heads: &mut Vec<Emitter>, emitters: &mut Vec<Emitter>, glows: &mut Vec<Glow>) {
    let turn = &d.m().turns[k];
    let col = lifted(d.color(turn.side));
    let z = d.z();
    // a light over the page point (x, y) at the height h, its colour `col` over 255 times `k` and `lift` more
    let light = |x: f64, y: f64, h: f64, k: f64, lift: f64, r: f64| Emitter {
        at: [x, y, h],
        rgb: col.map(|c| c / 255.0 * k + lift),
        r,
    };
    for fall in falls(d, k) {
        let ((x, y), near) = (fall.to, 1.0 - fall.up);
        heads.push(light(
            x,
            y,
            HB + HIGH * fall.up,
            0.35 * near,
            0.08 * near,
            3.0 * fall.size,
        ));
        if form_of(turn) == Some(Form::EveryBall) {
            let (c, size) = fall.seen(d);
            glows.push(head_glow(c, size, col, fall.shows()));
        }
    }
    match form_of(turn) {
        Some(Form::Beam) => {
            let Some((from, to, a)) = beam_now(d, k) else {
                return;
            };
            heads.push(light(to[0], to[1], HB, 0.35 * a, 0.08 * a, 45.0));
            for f in [1.0 / 3.0, 2.0 / 3.0] {
                let (x, y) = (from[0] + (to[0] - from[0]) * f, from[1] + (to[1] - from[1]) * f);
                emitters.push(light(x, y, HB, 0.2 * a, 0.0, 40.0));
            }
            let look = d.pic.scene.looks[turn.side.index()];
            let (p0, p1) = (d.at(from[0], from[1]), d.at(to[0], to[1]));
            glows.push(head_glow(p1, head_px(look.size, z), col, a));
            let long = dmath::hypot(p1.0 - p0.0, p1.1 - p0.1);
            let w = (12.0 * z).max(4.0);
            let mut s = 40.0;
            while s < long {
                let f = s / long;
                glows.push(Glow {
                    x: p0.0 + (p1.0 - p0.0) * f,
                    y: p0.1 + (p1.1 - p0.1) * f,
                    r: 1.1 * w,
                    col,
                    inten: 0.12 * a,
                });
                s += 40.0;
            }
        }
        Some(Form::Wave) => {
            if let Some((front, _, a)) = wave_now(d, turn) {
                let phase = d.p / d.bar() * dmath::TAU;
                for y in [80.0, 240.0, 400.0, 560.0] {
                    let x = front + 7.0 * dmath::sin(dmath::TAU * y / 52.0 + phase);
                    emitters.push(light(x, y, HB / 2.0, 0.3 * a, 0.0, 70.0));
                }
            }
        }
        Some(Form::Crash) => {
            let Some((x, y, reach)) = crash_spot(turn) else {
                return;
            };
            let age = d.p - turn.t_one;
            if (0.0..CRASH_LIGHT_S).contains(&age) {
                let k = (1.0 - age / CRASH_LIGHT_S) * (1.0 - age / CRASH_LIGHT_S);
                emitters.push(light(x, y, HB, 0.45 * k, 0.2 * k, 0.8 * reach));
            }
            if (0.0..CRASH_FLASH_S).contains(&age) {
                let c = d.at(x, y);
                glows.push(Glow {
                    x: c.0,
                    y: c.1,
                    r: 0.6 * reach * z,
                    col: col.map(|v| v * 0.7 + 70.0),
                    inten: 0.35 * (1.0 - age / CRASH_FLASH_S),
                });
            }
        }
        Some(Form::BigRing) => {
            if let Some((mk, u, _)) = rings_now(d, turn).next().filter(|&(_, _, q)| q == 0) {
                let rad = mk.r * (0.15 + 0.85 * ease(u));
                for j in 0..3 {
                    let a = 0.5 + f64::from(j) * dmath::TAU / 3.0;
                    let (x, y) = (mk.x + rad * dmath::cos(a), mk.y + rad * dmath::sin(a));
                    emitters.push(light(x, y, HB / 2.0, 0.22 * (1.0 - u), 0.0, 45.0));
                }
            }
        }
        Some(Form::Shield) => {
            // as wide as the hoop is, then the flash
            let hoop = 2.0 * (comes(d, turn) * (1.0 - comes(d, turn))).sqrt();
            for (b, t) in given(d, turn, StatusKind::Shield) {
                let k = if d.p < t {
                    hoop
                } else {
                    (1.0 - (d.p - t) / (d.bar() / 8.0)).max(0.0)
                };
                if k > 0.0 {
                    emitters.push(light(b.at.0, b.at.1, HB, 0.25 * k, 0.0, 50.0));
                }
            }
        }
        Some(Form::Trap) => {
            for (b, u) in fresh(d, turn, StatusKind::Pending) {
                emitters.push(light(b.at.0, b.at.1, HB, 0.25 * (1.0 - u * u), 0.0, 50.0));
            }
        }
        Some(Form::Freeze) => {
            for (b, u) in fresh(d, turn, StatusKind::Frozen) {
                emitters.push(Emitter {
                    at: [b.at.0, b.at.1, HB],
                    rgb: ICE.map(|c| c / 255.0 * 0.35 * (1.0 - u)),
                    r: 55.0,
                });
            }
        }
        _ => {}
    }
}

/// How long a crash's flash lights the page round its spot after the one, and how long it glows (seconds).
const CRASH_LIGHT_S: f64 = 0.6;
const CRASH_FLASH_S: f64 = 0.25;
/// The shot a crash drops ([`Fall`]), as it lands and as it starts to fall: how far it reaches from its middle (page
/// units; as it lands about as far as a ball, whatever its fighter shoots).
const CRASH: (f64, f64) = (22.0, 36.0);
/// Each shot an every ball drops, the same: how many times as big as its fighter shoots it. With four balls a side a
/// ball may stand so near the top bar that the shot falling onto it still reaches above row 168
/// ([`super::hud::UNDER_DOTS`]) in the last half of its fall: 41 of 2,292 did, 10 because the ball itself reaches above
/// it, 31 by up to about 8 pixels of the shot's own size, all beside the beat dots and under no panel. That is
/// accepted: a shot small enough at first to keep below the row would hardly come down at all.
const DROP: (f64, f64) = (1.0, 1.9);
/// How high over a ball's middle a shot starts to fall, for its light on the page (page units).
const HIGH: f64 = 160.0;
/// What a falling shot casts on the page, as it lands and as it starts to fall: how far away from the lamp its shadow
/// lies and how far to each side its edge softens (pixels at zoom 1), and how strong it is, a share of a full shadow.
const CAST: [(f64, f64, f64); 2] = [(2.0, 2.0, 0.9), (42.0, 9.0, 0.45)];
/// The ring of light closing on a falling shot: how many times as far out as the shot reaches it is as it lands and as
/// it starts to fall, and how strong it is.
const CLOSING: (f64, f64, f64) = (1.1, 2.1, 0.8);

/// How dark a lights-out has the room at the picture's time, 0 to 1 (the darkest of those still on the page): coming
/// in over the three beats from its aim and going out over the three from two beats after its one, each eased (no
/// step steeper than an ease's), so the dark never flashes. The world dims its lights by it ([`super::lit::lamp`]).
/// (the turns `shown` have a show: how dark it is in them is the show's to say)
pub(crate) fn dim(d: &Draw, shown: &[usize]) -> f64 {
    let (m, p, beat) = (d.m(), d.p, d.bar() / 4.0);
    d.turns()
        .filter(|k| !shown.contains(k))
        .map(|k| &m.turns[k])
        .filter(|turn| trick_of(m, turn) == Some(Trick::LightsOut))
        .map(|turn| comes(d, turn) * (1.0 - ease((p - (turn.t_one + 2.0 * beat)) / (3.0 * beat))))
        .fold(0.0, f64::max)
}

/// How much of what the turn's special brings in through its aim bar is there at the picture's time, 0 to 1: a
/// lights-out's dark ([`dim`]), a shield's domes ([`domes`]) and a cover's fog ([`fog`]) come in over the three beats
/// from its aim, eased.
fn comes(d: &Draw, turn: &Turn) -> f64 {
    ease((d.p - turn.t_aim) / (3.0 * (d.bar() / 4.0)))
}

/// When a cover's fog has lifted ([`fog`]), in bars `bar` long: two beats after its turn's one.
fn lifts(turn: &Turn, bar: f64) -> f64 {
    turn.t_one + bar / 2.0
}

/// What a turn puts on its own side ([`own_side`]): the page point it is on, and from when until when its sight shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Put {
    pub(crate) at: (f64, f64),
    pub(crate) from: f64,
    pub(crate) to: f64,
}

/// What the turn `turn` of the match `m` puts on its own side's balls, for the mini-map to give way to
/// ([`super::minimap::Fade`]): a dome on each ball it shields, going up from its aim, its flash gone an eighth after
/// its status ([`domes`]); a cover's fog, from its aim until it has lifted ([`fog`]), on each wall it writes and on
/// each ball of its side still standing, which has one in front of it; and HP given back to a ball, for the beat from
/// its status ([`balls::states`]).
pub(crate) fn own_side(m: &Match, turn: &Turn) -> Vec<Put> {
    let bar = m.clock.bar;
    let mut out: Vec<Put> = (turn.status.iter())
        .filter_map(|st| {
            let (from, to) = match st.what {
                StatusKind::Shield => (turn.t_aim, st.t + bar / 8.0),
                StatusKind::Healed(_) => (st.t, st.t + bar / 4.0),
                _ => return None,
            };
            let b = m.balls.get(st.ball)?;
            Some(Put {
                at: (b.x, b.y),
                from,
                to,
            })
        })
        .collect();
    if form_of(turn) == Some(Form::Cover) {
        let gone = |i: usize| {
            let mut hits = m.turns.iter().flat_map(|turn| &turn.hits);
            hits.any(|h| h.ball == i && h.popped && h.t < turn.t_one)
        };
        let covered = (m.balls.iter().enumerate())
            .filter(|&(i, b)| b.side == turn.side && !gone(i))
            .map(|(_, b)| (b.x, b.y));
        let walls = turn.writes.iter().map(|w| (w.piece.x, w.piece.y));
        out.extend(covered.chain(walls).map(|at| Put {
            at,
            from: turn.t_aim,
            to: lifts(turn, bar),
        }));
    }
    out
}

/// A beam's line at the picture's time: where it leaves and where its head is (page points) and how much of it shows,
/// from when it leaves until the turn ends, fading over the turn's last eighth.
pub(crate) fn beam_now(d: &Draw, k: usize) -> Option<([f64; 2], [f64; 2], f64)> {
    let turn = &d.m().turns[k];
    let (trace, &leaves) = (turn.traces.first()?, d.pic.scene.ways[k].first()?);
    let pts = &trace.path.pts;
    let along = lengths(pts);
    let s = way_flown(trace, &along, leaves, turn.t_one, d.bar(), d.p)?;
    let a = ((turn.t_end - d.p) / (d.bar() / 8.0)).clamp(0.0, 1.0);
    (a > 0.0).then(|| (pts[0], point_along(pts, &along, s), a))
}

/// A beam in light ([`beam_now`]): from the rim of the ball it leaves to behind its head, a wide trail in three layers
/// (a halo of the fighter's colour 0.9 of its width round, a body 0.45 and a white-hot core 0.16; the width is
/// `12 z` pixels, 4 at the least), ending [`TRAIL_BACK`] head sizes behind the head and thinning over the [`CLEAR`]
/// before that, as a shot's trail does, so the head's glyph stands clear (carried ruling R77); a flare where it leaves;
/// and its head the fighter's glyph, drawn as a shot's head ([`Pose::of_shot`], [`head_px`]).
fn beam(arr: &mut Img<f32>, d: &Draw, k: usize, col: V3) {
    let Some((from, to, a)) = beam_now(d, k) else {
        return;
    };
    let z = d.z();
    let look = d.pic.scene.looks[d.m().turns[k].side.index()];
    let (p0, p1) = (d.at(from[0], from[1]), d.at(to[0], to[1]));
    let size = head_px(look.size, z);
    let w = (12.0 * z).max(4.0);
    let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
    let long = dmath::hypot(dx, dy);
    let heading = if long > 0.0 { dmath::atan2(dy, dx) } else { 0.0 };
    if long > 0.0 {
        let dir = (dx / long, dy / long);
        let at = |s: f64| (p0.0 + dir.0 * s, p0.1 + dir.1 * s);
        let (start, stop) = (0.9 * drawn_r(z), long - TRAIL_BACK * size);
        if stop > start {
            let from = ((stop - CLEAR * size - start) / (stop - start)).max(0.0);
            for (r, c, kk) in [(0.9 * w, col, 0.3), (0.45 * w, col, 0.55), (0.16 * w, WHITE_HOT, 0.95)] {
                looks::taper(arr, at(start), at(stop), r, from, THIN, c, kk * a);
            }
        }
        let rim = at(0.9 * drawn_r(z));
        light_ring(arr, rim, 0.0, 0.7 * w, col, 0.5 * a);
        light_ring(arr, rim, 0.0, 0.3 * w, WHITE_HOT, 0.6 * a);
    }
    light_posed(arr, look.glyph, Pose::of_shot(look, p1, size, heading, d.p), col, a);
}

/// Where a front keyed at (time, x) is at `t`: straight between its keys, at its first before them and its last after.
fn front_at(keys: &[(f64, f64)], t: f64) -> f64 {
    let k = keys.partition_point(|&(kt, _)| kt <= t);
    match (k.checked_sub(1).map(|j| keys[j]), keys.get(k)) {
        (Some((t0, x0)), Some(&(t1, x1))) => x0 + (x1 - x0) * (t - t0) / (t1 - t0),
        (Some((_, x)), None) => x,
        (None, Some(&(_, x))) => x,
        (None, None) => f64::NAN,
    }
}

/// A wave at the picture's time: its front across the page (x), which way it sweeps (1 rightward, -1 leftward) and how
/// much of it shows; from the middle line an eighth before the one, its front reaching each ball it hits on its hit
/// and the page's far edge two eighths after the last, fading over the eighth after.
fn wave_now(d: &Draw, turn: &Turn) -> Option<(f64, f64, f64)> {
    let eighth = d.bar() / 8.0;
    let dir = if turn.side == Side::A { 1.0 } else { -1.0 };
    let mut keys = vec![(turn.t_one - eighth, PAGE_W / 2.0)];
    for h in turn.hits.iter().filter(|h| h.t >= turn.t_one) {
        let &(t0, x0) = keys.last().expect("a key");
        if h.t > t0 {
            keys.push((h.t, if dir > 0.0 { h.x.max(x0) } else { h.x.min(x0) }));
        }
    }
    let end = keys.last().expect("a key").0 + 2.0 * eighth;
    keys.push((end, if dir > 0.0 { PAGE_W } else { 0.0 }));
    let p = d.p;
    if p < keys[0].0 || p >= end + eighth {
        return None;
    }
    Some((front_at(&keys, p), dir, 1.0 - ((p - end) / eighth).clamp(0.0, 1.0)))
}

/// A wave in light ([`wave_now`]), all a little wavy: a band of the fighter's colour 44 units deep behind its front,
/// brighter toward it; its crest a line of white-hot light; and a halo of its colour running a little ahead of it.
fn wave(arr: &mut Img<f32>, d: &Draw, turn: &Turn, col: V3) {
    let Some((front, dir, a)) = wave_now(d, turn) else {
        return;
    };
    let (z, phase) = (d.z(), d.p / d.bar() * dmath::TAU);
    let (deep, crest, ahead) = (44.0 * z, (1.6 * z).max(1.0), 5.0 * z.max(0.5));
    for y in 0..H {
        let (_, py) = to_page(d.view, 0.5, y as f64 + 0.5);
        if !(0.0..PAGE_H).contains(&py) {
            continue;
        }
        let (sf, _) = d.at(front + 7.0 * dmath::sin(dmath::TAU * py / 52.0 + phase), py);
        let (lo, hi) = if dir > 0.0 {
            (sf - deep, sf + 3.0 * ahead)
        } else {
            (sf - 3.0 * ahead, sf + deep)
        };
        let (xa, xb) = (lo.floor().max(0.0), hi.ceil().min(W as f64 - 1.0));
        if xa > xb {
            continue;
        }
        for x in xa as usize..=xb as usize {
            // how far ahead of the front the pixel lies (behind it, less than 0)
            let off = (x as f64 + 0.5 - sf) * dir;
            let mut glow = 0.0;
            if (-deep..0.0).contains(&off) {
                let u = 1.0 + off / deep;
                glow += 0.05 + 0.3 * u * u;
            }
            if off > 0.0 {
                glow += 0.45 * dmath::exp(-(off / ahead) * (off / ahead));
            }
            let hot = (1.0 - off.abs() / crest).clamp(0.0, 1.0);
            let px = arr.px_mut(x, y);
            for c in 0..3 {
                px[c] += ((col[c] * glow + WHITE_HOT[c] * 0.9 * hot) * a) as f32;
            }
        }
    }
}

/// A shot a special drops onto the page, at the picture's time, as the camera sees it from straight above: over the
/// point it lands on all the way, big while it is high, near the camera, and down to its size there as it lands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fall {
    /// What falls.
    pub(crate) look: ShotLook,
    /// The page point it lands on: a ball's middle, which from above is the ball's top, or the bare page.
    pub(crate) to: (f64, f64),
    /// How far through its fall it is, 0 to 1.
    pub(crate) u: f64,
    /// How high it still is, 1 to 0, falling faster and faster.
    up: f64,
    /// How far it reaches from its middle (page units).
    size: f64,
}

impl Fall {
    /// The fall onto the page point `to` that ends at `t1`, over the two eighths (`eighth` long) before it, of a shot
    /// that looks like `look` and is `size.0` page units big as it lands and `size.1` as it starts. None before it, and
    /// none from `t1` on: the hit stop holds the picture at exactly `t1`, and there the hit shows and the shot is gone,
    /// so it is the time that ends the fall, not how far through it the shot is (which may round to just under 1).
    pub(crate) fn at(p: f64, t1: f64, eighth: f64, to: (f64, f64), look: ShotLook, size: (f64, f64)) -> Option<Fall> {
        let t0 = t1 - 2.0 * eighth;
        (t0 <= p && p < t1).then(|| {
            let u = ((p - t0) / (2.0 * eighth)).clamp(0.0, 1.0);
            let up = 1.0 - u * u;
            Fall {
                look,
                to,
                u,
                up,
                size: lerp(size.0, size.1, up),
            }
        })
    }

    /// Where the middle of its glyph is on the screen, and how big that is drawn (pixels, [`head_px`]).
    pub(crate) fn seen(&self, d: &Draw) -> ((f64, f64), f64) {
        (d.at(self.to.0, self.to.1), head_px(self.size, d.z()))
    }

    /// How much of it shows, 0 to 1: it comes in over the first 0.45 of its fall, eased.
    fn shows(&self) -> f64 {
        ease(self.u / 0.45)
    }
}

/// The shots the turn `k`'s special drops, at the picture's time ([`Fall`]): an every ball's the fighter's shot onto
/// each ball it hits, landing on its hit; a crash's what it drops ([`crash_look`]) onto its spot ([`crash_spot`]),
/// landing on the one. None for any other play.
pub(crate) fn falls(d: &Draw, k: usize) -> Vec<Fall> {
    let (turn, eighth) = (&d.m().turns[k], d.bar() / 8.0);
    match form_of(turn) {
        Some(Form::EveryBall) => {
            let look = d.pic.scene.looks[turn.side.index()];
            (turn.hits.iter().filter(|h| h.t >= turn.t_one))
                .filter_map(|h| {
                    let b = &d.m().balls[h.ball];
                    Fall::at(
                        d.p,
                        h.t,
                        eighth,
                        (b.x, b.y),
                        look,
                        (DROP.0 * look.size, DROP.1 * look.size),
                    )
                })
                .collect()
        }
        Some(Form::Crash) => (crash_spot(turn).into_iter())
            .filter_map(|(x, y, _)| Fall::at(d.p, turn.t_one, eighth, (x, y), crash_look(d, turn), CRASH))
            .collect(),
        _ => Vec::new(),
    }
}

/// The shots the turn `k`'s special drops at the picture's time ([`falls`]), drawn over `arr` (0 to 255 a channel
/// before the clip) in its side's colour [`lifted`] ([`falling`]). They are drawn with the other shots, once the balls
/// wear what they wear ([`super::lit::World::over_world`]).
pub(crate) fn drops(arr: &mut Img<f32>, w: &World, k: usize) {
    let col = lifted(w.d.color(w.d.m().turns[k].side));
    for fall in falls(w.d, k) {
        falling(arr, w, &fall, col);
    }
}

/// A falling shot ([`Fall`]): the shadow it casts on what lies under it ([`CAST`]), which slides in under it from the
/// side away from the lamp, tightening and darkening as the shot nears; a ring of light closing on it with the shot
/// ([`CLOSING`]); and its glyph in light as a big shot's ([`Pose::big`]), hiding nine tenths of what lies under it,
/// pointing down the screen if it faces its way.
fn falling(arr: &mut Img<f32>, w: &World, fall: &Fall, col: V3) {
    let (d, (c, size), k) = (w.d, fall.seen(w.d), fall.shows());
    let z = d.z().max(0.75);
    let pose = Pose {
        big: true,
        ..Pose::of_shot(fall.look, c, size, dmath::PI / 2.0, d.p)
    };
    let [low, high] = CAST;
    let (lx, ly) = shatter::lamp_way(w, fall.to);
    let push = lerp(low.0, high.0, fall.up) * z;
    let under = Pose {
        c: (c.0 - lx * push, c.1 - ly * push),
        ..pose
    };
    let soft = lerp(low.1, high.1, fall.up) * z;
    let strength = lerp(low.2, high.2, fall.up) * k;
    looks::shade_glyph(arr, fall.look.glyph, under, soft, lit::full_shadow(&w.mood), strength);
    let (rad, wide) = (size * lerp(CLOSING.0, CLOSING.1, fall.up), 1.6 * z);
    light_ring(arr, c, rad, wide.max(0.9), col, 0.8 * CLOSING.2 * k);
    light_ring(arr, c, rad, (0.4 * wide).max(0.5), WHITE_HOT, 0.6 * CLOSING.2 * k);
    light_posed(arr, fall.look.glyph, pose, col, k);
}

/// A crash's spot: the middle of its splash (its biggest mark) and how far it reaches, else its aim and its ring.
fn crash_spot(turn: &Turn) -> Option<(f64, f64, f64)> {
    let splash = (turn.marks.iter())
        .max_by(|a, b| a.r.total_cmp(&b.r))
        .map(|mk| (mk.x, mk.y, mk.r));
    splash.or(turn.aim.as_ref().map(|aim| (aim.x, aim.y, aim.ring)))
}

/// What a crash drops: a thing of its own where its words name one ([`looks::crash_glyph`]: the Voice's MIC DROP a
/// microphone), upright; else the shot itself.
fn crash_look(d: &Draw, turn: &Turn) -> ShotLook {
    let shot = d.pic.scene.looks[turn.side.index()];
    let own = match &turn.play {
        Play::Special { name, .. } => looks::crash_glyph(name),
        _ => None,
    };
    own.map_or(shot, |glyph| ShotLook {
        glyph,
        spin: 0.0,
        ..shot
    })
}

/// A crash in light ([`crash_spot`]): through the aim bar its spot marked with a cross of light (the fighter's colour
/// round a white-hot core) in a ring of light, pulsing on the beat, going out over the two eighths before the one as
/// what it drops ([`crash_look`]) nears ([`drops`] draws that, big, falling onto the spot); on the one sparks flying
/// out over the splash ([`sparks`]) and two rings of light going out to its reach ([`swell`]), an eighth apart.
fn crash(arr: &mut Img<f32>, d: &Draw, k: usize, col: V3) {
    let turn = &d.m().turns[k];
    let Some((x, y, reach)) = crash_spot(turn) else {
        return;
    };
    let (p, z, eighth) = (d.p, d.z(), d.bar() / 8.0);
    let c = d.at(x, y);
    if turn.t_aim <= p && p < turn.t_one {
        let near = falls(d, k).pop().map_or(0.0, |fall| ease(fall.u));
        let a = ((p - turn.t_aim) / eighth).min(1.0) * (0.7 + 0.3 * pulse(d)) * (1.0 - near);
        let (k, w) = (9.0 * z, (2.4 * z).max(1.5));
        for (p0, p1) in [
            ((c.0 - k, c.1 - k), (c.0 + k, c.1 + k)),
            ((c.0 - k, c.1 + k), (c.0 + k, c.1 - k)),
        ] {
            capsule(arr, p0, p1, w, col, 0.7 * a);
            capsule(arr, p0, p1, 0.4 * w, WHITE_HOT, 0.8 * a);
        }
        light_ring(arr, c, 1.6 * k, (0.12 * k).max(0.8), col, 0.5 * a);
    }
    let age = p - turn.t_one;
    let seed = d.m().seed ^ u64::from(turn.n).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xC2A5;
    sparks(arr, c, age, col, seed, (reach * z / 3.25).max(drawn_r(z)));
    for q in 0..2 {
        let u = (age - f64::from(q) * eighth) / (2.0 * eighth);
        if (0.0..1.0).contains(&u) {
            let rad = reach * (0.2 + 0.8 * ease(u)) * z;
            swell(arr, c, rad, (2.5 * z * (1.0 - u)).max(0.8), col, 1.0 - u);
        }
    }
}

/// How the music's beat pulses at the picture's time, as Boxing's beat glows do ([`Grid::beat_pulse`]): 1 on each beat,
/// falling away after it, swelling back over the 0.12 s before the next. (A charge left on a ball pulses with it too,
/// [`balls::states`].)
pub(crate) fn pulse(d: &Draw) -> f64 {
    Grid::new(d.m().clock.bpm).beat_pulse(d.p, 0.2, 0.12)
}

/// A big ring's rings at the picture's time: its mark (the biggest), and for each of its three rings still going out
/// (an eighth apart from the mark's time, each over a beat) how far it has gone (0 to 1) and which it is.
fn rings_now<'t>(d: &Draw, turn: &'t Turn) -> impl Iterator<Item = (&'t Mark, f64, u32)> + 't {
    let (p, eighth, beat) = (d.p, d.bar() / 8.0, d.bar() / 4.0);
    let mark = (turn.marks.iter()).max_by(|a, b| a.r.total_cmp(&b.r));
    (0..3_u32).filter_map(move |q| {
        let mk = mark?;
        let u = (p - mk.t - f64::from(q) * eighth) / beat;
        (0.0..1.0).contains(&u).then_some((mk, u, q))
    })
}

/// A big ring in light ([`rings_now`]): each ring of light going out from where it landed to the ring it leaves
/// ([`swell`]), fading as it goes.
fn rings(arr: &mut Img<f32>, d: &Draw, turn: &Turn, col: V3) {
    let z = d.z();
    for (mk, u, _) in rings_now(d, turn) {
        let rad = mk.r * (0.15 + 0.85 * ease(u)) * z;
        swell(arr, d.at(mk.x, mk.y), rad, (2.5 * z * (1.0 - u)).max(0.8), col, 1.0 - u);
    }
}

/// A ring of light going out round the screen point `c`, a wave as the wave special's is ([`wave`]), at strength `k`:
/// its front at the radius `rad`, a line of light `w` pixels to each side in `col` with a white-hot line in it; behind
/// it, for half its radius, a band of the colour, brighter toward it; and a little of it running ahead.
fn swell(arr: &mut Img<f32>, c: (f64, f64), rad: f64, w: f64, col: V3, k: f64) {
    let (deep, ahead) = ((0.5 * rad).max(4.0), (0.1 * rad).max(2.0));
    looks::around(arr, c, rad + 3.0 * ahead, |px, _, r| {
        let off = r - rad;
        let g = if off > 0.0 {
            0.3 * dmath::exp(-(off / ahead) * (off / ahead))
        } else {
            let u = (1.0 + off / deep).max(0.0);
            0.3 * u * u
        };
        shine(px, col, g * k);
    });
    light_ring(arr, c, rad, w, col, 0.85 * k);
    light_ring(arr, c, rad, 0.4 * w, WHITE_HOT, 0.6 * k);
}

/// The balls standing on the page ([`balls::on_page`]) that the turn puts the status `what` on, each as big as its
/// glass is drawn ([`balls::glass_r`]), and when it does.
fn given(d: &Draw, turn: &Turn, what: StatusKind) -> Vec<(PageBall, f64)> {
    let standing = balls::on_page(d);
    (turn.status.iter())
        .filter(|st| st.what == what)
        .filter_map(|st| {
            let b = standing.iter().find(|b| b.ball == st.ball)?;
            let r = balls::glass_r(d, b);
            Some((PageBall { r, ..*b }, st.t))
        })
        .collect()
}

/// A turn's statuses `what` ([`given`]) over the eighth from each: each ball, and how far through the eighth it is (0
/// to 1).
fn fresh(d: &Draw, turn: &Turn, what: StatusKind) -> Vec<(PageBall, f64)> {
    (given(d, turn, what).into_iter())
        .map(|(b, t)| (b, (d.p - t) / (d.bar() / 8.0)))
        .filter(|(_, u)| (0.0..1.0).contains(u))
        .collect()
}

/// A freeze in light: off each ball it froze ([`fresh`]), over the eighth from then, a ring of ice light going out with
/// eight crystals of ice ([`looks::crystal`]) flying from the ball, every other one smaller, fading; the ice on the
/// ball itself is the ball's ([`balls::states`]).
fn ice(arr: &mut Img<f32>, w: &World, turn: &Turn) {
    let (d, room) = (w.d, glass_lamp(w.dim));
    for (b, u) in fresh(d, turn, StatusKind::Frozen) {
        let (c, r) = (d.at(b.at.0, b.at.1), b.r);
        swell(
            arr,
            c,
            r * (1.0 + 1.6 * ease(u)),
            (0.1 * r * (1.0 - u)).max(0.8),
            ICE,
            1.0 - u,
        );
        for q in 0..8 {
            let a = f64::from(q) * dmath::TAU / 8.0 + 0.2;
            let way = (dmath::cos(a), dmath::sin(a));
            let big = if q % 2 == 0 { 1.0 } else { 0.65 };
            let out = r * (1.05 + 1.3 * big * ease(u));
            let foot = (c.0 + way.0 * out, c.1 + way.1 * out);
            looks::crystal(arr, foot, way, (0.55 * big * r, 0.14 * big * r), room, 1.0 - u * u);
        }
    }
}

/// A cover's fog in the air over each wall it writes, rolling in from its own side through the aim bar ([`comes`]) and
/// lifting over the second beat after the one, when the wall stands: [`PUFFS`] puffs round each wall, drifting,
/// together one bank ([`Puff`]), drawn as Boxing draws smoke, in flat dithered tones that a drifting noise breaks up,
/// lit from up on the left and blue in its own shade; mixed in over what lies under it, as lit in a lights-out as the
/// room is ([`lamp`]).
fn fog(arr: &mut Img<f32>, w: &World, turn: &Turn) {
    let d = w.d;
    let (p, beat) = (d.p, d.bar() / 4.0);
    let (come, gone) = (comes(d, turn), lifts(turn, d.bar()));
    if come <= 0.0 || p >= gone {
        return;
    }
    let env = come.min(1.0 - ease((p - (gone - beat)) / beat));
    let drift = (p - turn.t_aim) / (gone - turn.t_aim);
    let roll = if turn.side == Side::A { come - 1.0 } else { 1.0 - come } * ROLL;
    let mut bank = Vec::new();
    for (j, wall) in turn.writes.iter().enumerate() {
        let mut rng = Generator::from_seq(&[d.m().seed, 0xF06, u64::from(turn.n), j as u64]);
        let mut near = |k: f64| (rng.random() * 2.0 - 1.0) * k;
        for _ in 0..PUFFS {
            let (ox, oy) = (near(34.0), near(30.0));
            let (reach, way) = (26.0 + near(8.0), near(1.0));
            bank.push(Puff {
                x: wall.piece.x + ox + roll + 14.0 * way * drift,
                y: wall.piece.y + oy - 8.0 * drift,
                reach,
            });
        }
    }
    let (seed, room) = (d.m().seed ^ u64::from(turn.n), lamp(w.dim));
    // the pixels each wall's puffs reach, each pixel once
    let boxes: Vec<_> = bank.chunks(PUFFS).filter_map(|wall| reached(d, wall)).collect();
    for (j, &(x0, y0, x1, y1)) in boxes.iter().enumerate() {
        for sy in y0..=y1 {
            for sx in x0..=x1 {
                let done = |b: &(usize, usize, usize, usize)| (b.0..=b.2).contains(&sx) && (b.1..=b.3).contains(&sy);
                if boxes[..j].iter().any(done) {
                    continue;
                }
                let (x, y) = to_page(d.view, sx as f64 + 0.5, sy as f64 + 0.5);
                let (thick, lit) = lies(&bank, x, y);
                if thick <= 0.02 {
                    continue;
                }
                let n = 0.65 * vnoise(x / 13.0 - 1.5 * p, y / 13.0 + 0.6 * p, seed)
                    + 0.35 * vnoise(x / 5.0 - 2.5 * p, y / 5.0 + p, seed ^ 0xF);
                let dots = BAYER[sy % 4][sx % 4] - 0.5;
                let v = thick.min(1.2) * (0.4 + 1.1 * n) + 0.16 * dots;
                let step = (v * 3.2).floor().clamp(0.0, 3.0);
                if step < 1.0 {
                    continue;
                }
                let tone = ((lit + 0.5 * (n - 0.5) + 0.3 * dots) * 3.0).round().clamp(0.0, 3.0) / 3.0;
                let col: V3 = std::array::from_fn(|c| (FOG[1][c] + (FOG[0][c] - FOG[1][c]) * tone) * room);
                looks::blend(arr.px_mut(sx, sy), col, (0.25 + 0.2 * step) * env);
            }
        }
    }
}

/// How many puffs of fog lie round each wall a cover writes, and how far off they start to roll in (page units).
const PUFFS: usize = 9;
const ROLL: f64 = 40.0;

/// A puff of a bank of fog: its middle (a page point) and how far it reaches from there (page units).
struct Puff {
    x: f64,
    y: f64,
    reach: f64,
}

/// The screen pixels the puffs reach ([`span`]).
fn reached(d: &Draw, puffs: &[Puff]) -> Option<(usize, usize, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for q in puffs {
        let (a, b) = (d.at(q.x - q.reach, q.y - q.reach), d.at(q.x + q.reach, q.y + q.reach));
        (x0, y0, x1, y1) = (x0.min(a.0), y0.min(a.1), x1.max(b.0), y1.max(b.1));
    }
    span(x0, y0, x1, y1)
}

/// How thick the fog of the puffs `bank` lies over the page point (`x`, `y`), and how much its top there is turned to
/// the light, 0 to 1: up on the left, as everything on the page is lit. Each puff is a mound, `(1 - (d / reach)^2)^2`
/// thick.
fn lies(bank: &[Puff], x: f64, y: f64) -> (f64, f64) {
    let (mut thick, mut slope) = (0.0, 0.0);
    for q in bank {
        let (dx, dy) = ((x - q.x) / q.reach, (y - q.y) / q.reach);
        let u = 1.0 - dx * dx - dy * dy;
        if u > 0.0 {
            thick += u * u;
            // how steeply it rises away from the light
            slope += u * (-0.6 * dx - 0.8 * dy);
        }
    }
    (thick, (0.5 + 0.7 * slope).clamp(0.0, 1.0))
}

/// A shield's domes: on each ball it domes, the dome going up through the aim bar ([`comes`], [`balls::dome`]), whole
/// by the one, from which the ball wears it ([`balls::states`]); and over the eighth from then a flash, a ring of light
/// opening from the ball's rim out to the dome's ([`balls::DOME`] radii), the side's colour made pale ([`glassy`]) with
/// a white-hot ring in it, fading.
fn domes(arr: &mut Img<f32>, w: &World, turn: &Turn, col: V3) {
    let d = w.d;
    let (up, room) = (comes(d, turn), glass_lamp(w.dim));
    for (b, _) in given(d, turn, StatusKind::Shield).iter().filter(|(_, t)| d.p < *t) {
        balls::dome(arr, d.at(b.at.0, b.at.1), b.r, col, up, room);
    }
    for (b, u) in fresh(d, turn, StatusKind::Shield) {
        let (c, r) = (d.at(b.at.0, b.at.1), b.r);
        let rad = r * (1.0 + (balls::DOME - 1.0) * ease(u));
        light_ring(
            arr,
            c,
            rad,
            (0.15 * r * (1.0 - u)).max(0.8),
            glassy(col),
            0.9 * (1.0 - u),
        );
        light_ring(arr, c, rad, (0.05 * r).max(0.6), WHITE_HOT, 0.8 * (1.0 - u));
    }
}

/// A trap snapping shut in light: on each ball it caught, over the eighth from then, a ring of light in the fighter's
/// colour closing from 2.2 radii to 1.15, white-hot inside, with four teeth of light on it pointing in.
fn snaps(arr: &mut Img<f32>, d: &Draw, turn: &Turn, col: V3) {
    for (b, u) in fresh(d, turn, StatusKind::Pending) {
        let (c, r) = (d.at(b.at.0, b.at.1), b.r);
        let (rad, a) = (r * (2.2 - 1.05 * ease(u)), 1.0 - u * u);
        light_ring(arr, c, rad, (0.08 * r).max(0.8), col, 0.9 * a);
        light_ring(arr, c, rad, (0.03 * r).max(0.5), WHITE_HOT, 0.7 * a);
        for q in 0..4 {
            let ang = dmath::PI / 4.0 + f64::from(q) * dmath::TAU / 4.0 + 0.6 * u;
            let (cos, sin) = (dmath::cos(ang), dmath::sin(ang));
            let (p0, p1) = (
                (c.0 + cos * rad, c.1 + sin * rad),
                (c.0 + cos * (rad - 0.35 * r), c.1 + sin * (rad - 0.35 * r)),
            );
            capsule(arr, p0, p1, (0.07 * r).max(0.8), col, 0.8 * a);
            capsule(arr, p0, p1, (0.025 * r).max(0.4), WHITE_HOT, 0.8 * a);
        }
    }
}

/// The banner's words: the special's name (its curly apostrophe as the font's) on one line, or split at a space into
/// two, at the biggest of three and two font pixels a pixel that fits the room.
fn words(name: &str) -> (Vec<String>, u32) {
    let name = &name.replace('\u{2019}', "'");
    let wide = |s: &str, scale: u32| (s.chars().count() * font::ADV as usize).saturating_sub(1) * scale as usize;
    for scale in [3, 2] {
        if wide(name, scale) <= BANNER_ROOM {
            return (vec![name.to_string()], scale);
        }
        let split = (name.char_indices())
            .filter(|&(_, c)| c == ' ')
            .map(|(i, _)| (&name[..i], &name[i + 1..]))
            .min_by_key(|(a, b)| wide(a, scale).max(wide(b, scale)));
        if let Some((a, b)) = split.filter(|(a, b)| wide(a, scale).max(wide(b, scale)) <= BANNER_ROOM) {
            return (vec![a.to_string(), b.to_string()], scale);
        }
    }
    (vec![name.to_string()], 2)
}

/// The side banner naming the special whose aim bar it is, logged as a panel and its words as a label on it, as the
/// boxing HUD logs the words on its panels (a caption is a line of its own, which the safe-zone check names wherever
/// it lies over a panel).
pub(crate) fn banner(img: &mut Rgb8, log: &mut DrawLog, d: &Draw) {
    let (m, p) = (d.m(), d.p);
    let Some(turn) = m.turns.iter().find(|turn| turn.t_aim <= p && p < turn.t_one) else {
        return;
    };
    let Play::Special { name, .. } = &turn.play else {
        return;
    };
    let eighth = d.bar() / 8.0;
    let a = ease((p - turn.t_aim) / eighth).min(ease((turn.t_one - p) / eighth));
    if a <= 0.0 {
        return;
    }
    let (lines, scale) = words(name);
    let masks: Vec<Img<u8>> = lines.iter().map(|line| font::text_mask(line, scale)).collect();
    let n = masks.len() as i32;
    let text_w = masks.iter().map(|mk| mk.w as i32).max().unwrap_or(1);
    let (line_h, gap) = (7 * scale as i32, 2 * scale as i32);
    let text_h = line_h * n + gap * (n - 1);
    let (pad_x, pad_y) = BANNER_PAD;
    let (w, h) = (text_w + 2 * pad_x + BANNER_EDGE, text_h + 2 * pad_y);
    let y0 = BANNER_Y;
    let (x0, edge, tx0) = match turn.side {
        Side::A => (SAFE.0, SAFE.0 + 1, SAFE.0 + BANNER_EDGE + pad_x),
        Side::B => (SAFE.2 - w, SAFE.2 - 1 - BANNER_EDGE, SAFE.2 - w + pad_x),
    };
    let col = lifted(d.color(turn.side));
    let b = [x0, y0, x0 + w, y0 + h];
    layer(img, a, shaded(b), |img| {
        skin::ink_panel(img, b, SEE);
        skin::lit_edge(img, [edge, y0 + 1, edge + BANNER_EDGE, y0 + h - 1], col);
        for (i, mk) in masks.iter().enumerate() {
            let x = tx0 + (text_w - mk.w as i32) / 2;
            let y = y0 + pad_y + i as i32 * (line_h + gap);
            font::stamp(img, mk, x, y, skin::CREAM, Some(OUTLINE), true, 1.0);
        }
    });
    log.note(x0, y0, x0 + w, y0 + h, Kind::Panel, "special banner");
    log.note(tx0, y0 + pad_y, tx0 + text_w, y0 + pad_y + text_h, Kind::Label, name);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every special's name fits its banner inside the safe zone: on one line or two, at two or three font pixels a
    /// pixel.
    #[test]
    fn every_banner_fits() {
        for k in bf_barfight::kit::KITS.iter() {
            for sp in &k.specials {
                let (lines, scale) = words(sp.name);
                assert!(lines.len() <= 2 && scale >= 2, "{}", sp.name);
                let wide = lines.iter().map(|l| font::text_mask(l, scale).w).max().unwrap_or(0);
                assert!(wide <= BANNER_ROOM, "{}: {wide}", sp.name);
                let plate = wide as i32 + 2 * BANNER_PAD.0 + BANNER_EDGE;
                assert!(plate <= SAFE.2 - SAFE.0, "{}", sp.name);
            }
        }
    }
}
