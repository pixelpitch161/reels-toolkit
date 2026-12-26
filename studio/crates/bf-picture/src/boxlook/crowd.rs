//! Crowd figures: [`Person`], [`CrowdNow`], [`crowd_rows`], [`side_tone`], and the people in the frame. Each person
//! is drawn by Boxing's own drawing of one person of its original arena's crowd (`ring::arena::person`: the body,
//! the head, the rim light, the arms, the phone, the flashbulb), from inputs the kit works out the way
//! `PictureCtx::arena`'s `Item::Person` arm does (the head's size by its depth, the hop on the beat, the body's
//! colour lit by the rig's spill and the attack lights, the phones, the flashbulbs).

use bf_core::dmath;
use bf_core::py;
use bf_core::rng::Generator;

use super::{Floor, Kit, Shot};
use crate::camera::V3;
use crate::config::{H, W};
use crate::np;
use crate::raster::Frame;
use crate::ring::arena::{PersonDraw, person};
use crate::scene::{CROWD_COLS, STAND_R0};

/// The period of a phone's twinkle (`ring::arena`'s `WP = 61.0 / 137`: a whole number of cycles in 61 s).
const WP: f64 = 61.0 / 137.0;
/// The spacing of people in a row, world units (`scene::crowd`'s `0.40`).
const SPACING: f64 = 0.40;
/// How far a person may stand from their place along the row, world units: `scene::crowd`'s `±0.035` radians at
/// the radius of its front row (`STAND_R0 + 0.42`).
const JITTER: f64 = 0.035 * (STAND_R0 + 0.42);
/// How far above where a person stands their head is, in world units per unit of height (`scene::crowd`'s heads,
/// `CROWD_P + [0, 0.55 CROWD_HT, 0]`).
const HEAD: f64 = 0.55;
/// How much nearer than its head a person is sorted in the painter, world units (`PictureCtx::arena`'s `d - 0.3`).
const SORT_NEARER: f64 = 0.3;
/// The most places [`crowd_rows`] stands in one row (about 1,640 world units of row): a longer row is cut to this
/// many places.
pub const MAX_ROW_PLACES: usize = 4096;

/// A crowd figure, drawn as Boxing draws a person in its stands: an ellipse body, a head, a rim light on the head,
/// a phone held up, a flashbulb, the hop on the beat, arms thrown up. Its size follows the camera (a head is
/// 0.15 world units across, as Boxing's).
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    /// Where it stands, floor point (the head is 0.55 `ht` world units above).
    pub at: (f64, f64, f64),
    /// Its shirt (an index into `scene::CROWD_COLS`, taken modulo its length). Boxing also hops every other
    /// person by it (`(beat + shirt) % 2`).
    pub shirt: usize,
    /// Its tone (a multiplier: Boxing tints each side's half of the crowd by that side's colour; [`side_tone`]).
    pub tone: V3,
    /// Its phase, 0..1.
    pub ph: f64,
    /// Its height (Boxing: 0.92 to 1.1).
    pub ht: f64,
}

/// What the crowd does this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrowdNow {
    /// The winner's glow 0..1 (more people hop and hold phones up; Boxing's `win_k`).
    pub wk: f64,
    /// Arms up 0..1 (every third person; Boxing's final stretch).
    pub arms: f64,
    /// Everyone hops on the beat (Boxing's final stretch); otherwise every other person.
    pub all_hop: bool,
    /// A burst of flashbulbs: the time of the last flash and how many in the last 0.1 s (Boxing's `FLASH_T`).
    pub flash: Option<(f64, usize)>,
    /// How much the rig's point lights light the people (`0.8 / (1 + (d / r)^2)` each, added to the spill), 0..1
    /// (clamped; not a number is 0). 0 (the default) is Boxing's crowd, lit by spill, tone and flares only; a game
    /// with coloured lamps over its crowd (a festival's cans) raises it. [`side_tone`] already stands for
    /// [`super::Kit::rig`]'s two side lights.
    pub points: f64,
}

/// Places people in rows as Boxing's stands do (`scene::crowd`): 0.40 world units apart in a row, every other row
/// offset by half, a small seeded jitter along the row (Boxing's `±0.035` radians at its front row), one in ten left
/// out, shirts, phases and heights (0.92 to 1.1) from `bf_core::rng::Generator::new(seed)`, drawn in Boxing's order.
/// Rows run along x from `x0` to `x1` (as many places as fit, the first a quarter of a place in); row `j` stands
/// at `y0 + j * dy`, height `h0 + j * dh` (floor units); `tone(x)` gives the tone of a person standing at floor x.
///
/// A row whose length `x1 - x0` is not a finite number (an endless `x1` or `x0`) is refused: nobody stands in it. A
/// finite row longer than [`MAX_ROW_PLACES`] places is clamped: only its first [`MAX_ROW_PLACES`] places, from `x0`,
/// are stood in.
#[allow(clippy::too_many_arguments)] // the interface's signature
pub fn crowd_rows(
    seed: u64,
    x0: f64,
    x1: f64,
    y0: f64,
    dy: f64,
    h0: f64,
    dh: f64,
    rows: usize,
    floor: &Floor,
    tone: &dyn Fn(f64) -> V3,
) -> Vec<Person> {
    let mut rng = Generator::new(seed);
    let sp = SPACING / floor.scale();
    // as many places as fit in the row (none for an empty or reversed row, or one that is not a number; none for an
    // endless one; at most MAX_ROW_PLACES)
    let long = x1 - x0;
    if !long.is_finite() {
        return Vec::new();
    }
    let n = ((long / sp) as usize).min(MAX_ROW_PLACES);
    let mut out = Vec::new();
    for row in 0..rows {
        let (y, h) = (y0 + row as f64 * dy, h0 + row as f64 * dh);
        for k in 0..n {
            let x = x0 + (k as f64 + 0.25 + 0.5 * (row % 2) as f64) * sp + rng.uniform(-JITTER, JITTER) / floor.scale();
            if rng.random() < 0.10 {
                continue;
            }
            let shirt = rng.integers(CROWD_COLS.len() as u64) as usize;
            let ph = rng.random();
            let ht = rng.uniform(0.92, 1.1);
            out.push(Person {
                at: (x, y, h),
                shirt,
                tone: tone(x),
                ph,
                ht,
            });
        }
    }
    out
}

/// Boxing's crowd tone for a person standing at floor x (`CROWD_TINT`): each side's half of the crowd tinted by
/// that side's colour, `0.78 + 0.42 side / max(side)`, left of world x -1.5 by `sides[0]`, right of +1.5 by
/// `sides[1]`, `[1, 0.92, 1]` between (`PictureCtx::arena`'s `tone`). The same sides as [`Kit::rig`]'s side lights:
/// the crowd on each side takes its light's colour.
pub fn side_tone(sides: [[u8; 3]; 2], floor: &Floor, x: f64) -> V3 {
    let wx = floor.to_world(x, 0.0, 0.0)[0];
    let tone = |side: [u8; 3]| -> V3 {
        let c = side.map(f64::from);
        let top = np::maximum(np::maximum(c[0], c[1]), c[2]).max(1.0);
        c.map(|v| 0.78 + 0.42 * (v / top))
    };
    if wx < -1.5 {
        tone(sides[0])
    } else if wx > 1.5 {
        tone(sides[1])
    } else {
        [1.0, 0.92, 1.0]
    }
}

/// The people as this frame sees them, worked out once (as `PictureCtx::arena` before its painter): each head's
/// world point, camera depth and screen point, the attack lights' tint on it, and the beat.
pub(super) struct Crowd {
    /// Each person's head's camera depth.
    depth: Vec<f64>,
    sp: Vec<(f64, f64)>,
    tint: Vec<V3>,
    /// The rig's point lights on each head ([`point_light`]).
    lamps: Vec<V3>,
    on_b: bool,
    beat_j: i64,
}

/// The light the rig's point lights ([`super::Rig::points`]: its side lights, a game's cans and lamps) give a head
/// at world point `head`: each light's colour x `0.8 / (1 + (d / r)^2)`, `d` its distance, `r` its radius: the
/// falloff and the `0.8` of the surfaces' point light (Boxing's canvas), the facing term taken as 1 (a head is lit
/// from any side). A light whose radius is not above 0 gives none. Kit-only: Boxing's crowd takes no point light (its
/// side lights reach it through the tone). The attack lights ([`Shot::flares`]) are not here: they reach the people
/// through their tint, as in Boxing.
fn point_light(points: &[(V3, V3, f64)], head: V3) -> V3 {
    let mut lit = [0.0; 3];
    for &(lp, lc, r) in points {
        if r.is_nan() || r <= 0.0 {
            continue;
        }
        let d = [lp[0] - head[0], lp[1] - head[1], lp[2] - head[2]];
        let q = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() / r;
        let w = 0.8 / (1.0 + q * q);
        for c in 0..3 {
            lit[c] += w * lc[c];
        }
    }
    lit
}

impl Crowd {
    /// The painter's key of person `j`: its head's depth less 0.3 world units, as Boxing sorts its people.
    pub fn sort_depth(&self, j: usize) -> f64 {
        self.depth[j] - SORT_NEARER
    }
}

impl Kit {
    /// The shot's people's heads (`heads = CROWD_P + [0, 0.55 CROWD_HT, 0]`, their depth and screen points), the
    /// attack lights' tint on them (`FL.tint(heads, tc)`, from [`Shot::flares`] at its clock) and the beat
    /// (`PictureCtx::arena`'s `beat_j` and `on_b` on the kit's grid).
    pub(super) fn crowd(&self, shot: &Shot<'_>) -> Crowd {
        let view = &shot.view;
        let floor = view.floor();
        let heads: Vec<V3> = shot
            .people
            .iter()
            .map(|q| {
                let w = floor.to_world(q.at.0, q.at.1, q.at.2);
                [w[0] + 0.0, w[1] + HEAD * q.ht, w[2] + 0.0]
            })
            .collect();
        let tint = match shot.flares {
            Some((fl, tc)) if !heads.is_empty() => fl.tint(&heads, tc, 1.0),
            _ => vec![[0.0; 3]; heads.len()],
        };
        let lamps = heads.iter().map(|&h| point_light(&shot.rig.points, h)).collect();
        let depth = heads.iter().map(|&h| view.world_depth(h)).collect();
        let sp = view.wp(&heads);
        let g = &self.grid;
        let t = shot.t;
        let beat = np::f64_to_i64(t / g.beat);
        let ph_b = py::fmod_py(t, g.beat);
        Crowd {
            depth,
            sp,
            tint,
            lamps,
            on_b: ph_b < 0.12 || ph_b > g.beat - 0.04,
            beat_j: beat + i64::from(ph_b > g.beat - 0.04),
        }
    }

    /// Person `j` of the shot as Boxing would draw them (`PictureCtx::arena`'s `Item::Person` arm), or `None` when
    /// they are behind the camera or off the screen. The head's radius `0.15 f / depth`; the hop on the beat
    /// (every other person, those under the winner's glow, or everyone with `all_hop`, 2 px for a large head then);
    /// the body `CROWD_COLS[shirt] x tone x (spill + points x lamps) x (1 + 0.9 tint)` clipped, `spill` the rig's,
    /// `points` [`CrowdNow::points`], `lamps` the rig's point lights on the head ([`point_light`]; kit-only: with
    /// `points` 0, Boxing's crowd, the body is `spill` alone); arms up with
    /// [`CrowdNow::arms`] for every third person; a phone up for `ph < 0.07 + 0.45 wk`, twinkling; a flashbulb from
    /// [`CrowdNow::flash`]. The crowd never ducks or laughs here.
    pub(super) fn pose(&self, shot: &Shot<'_>, c: &Crowd, j: usize) -> Option<PersonDraw> {
        let q = &shot.people[j];
        let now = &shot.crowd;
        let view = &shot.view;
        let (x, mut y) = c.sp[j];
        let d = c.depth[j];
        // behind the camera (Boxing's camera never turns its back on its crowd; the kit's may)
        if d.partial_cmp(&view.near()) != Some(std::cmp::Ordering::Greater) {
            return None;
        }
        let rh = 0.15 * view.px_per_world(d);
        let even = py::imod_py(c.beat_j + q.shirt as i64, 2) == 0;
        let (wk, on_b) = (now.wk, c.on_b);
        let hop = (even && on_b) || (wk > 0.3 && q.ph < wk && on_b) || (now.all_hop && on_b);
        if hop {
            y -= if now.all_hop && rh >= 1.4 { 2.0 } else { 1.0 };
        }
        // off the screen, as Boxing's `if not (-6 < x < W + 6 and -6 < y < H + 10): continue`; a head with no size
        let on_screen = -6.0 < x && x < W as f64 + 6.0 && -6.0 < y && y < H as f64 + 10.0;
        if !on_screen || rh.is_nan() || rh < 0.0 {
            return None;
        }
        let spill = shot.rig.spill;
        let shirt = CROWD_COLS[q.shirt % CROWD_COLS.len()];
        let (tint, lamps) = (c.tint[j], c.lamps[j]);
        // 0 (the default, or not a number) adds nothing: Boxing's `spill` alone
        let points = if now.points > 0.0 { now.points.min(1.0) } else { 0.0 };
        let body: V3 = std::array::from_fn(|k| {
            let lit = 1.0 + 0.9 * tint[k];
            let light = if points > 0.0 { spill + points * lamps[k] } else { spill };
            np::clip(shirt[k] * q.tone[k] * light * lit, 0.0, 255.0)
        });
        let ph = q.ph;
        let phone =
            (ph < 0.07 + 0.45 * wk).then(|| 0.65 + 0.35 * dmath::sin(2.0 * dmath::PI * (shot.t / WP + ph * 11.0)));
        let flash = now.flash.is_some_and(|(last, n)| {
            let roll = np::f64_to_i64(ph * 997.0) + np::f64_to_i64(last * 100.0);
            py::imod_py(roll, 47) < 1 + n as i64
        });
        Some(PersonDraw {
            x,
            y,
            rh,
            body,
            sway: None,
            arms: now.arms,
            raise: j.is_multiple_of(3),
            phone,
            flash,
        })
    }

    /// Draws person `j` on the frame's picture with Boxing's `ring::arena::person` (no depth: as Boxing's crowd,
    /// the painter's order puts them over what is behind and under what is in front).
    pub(super) fn draw_person(&self, fr: &mut Frame, shot: &Shot<'_>, c: &Crowd, j: usize) {
        if let Some(p) = self.pose(shot, c, j) {
            person(&mut fr.pil, &p);
        }
    }
}
