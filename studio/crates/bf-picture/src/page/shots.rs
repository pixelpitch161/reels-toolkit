//! Shots on the page (design 5.4, 5.5): the bites they take out of it, the cover they write, and the shots themselves
//! in flight.
//!
//! - Every bite the record holds goes on the page from its time on ([`super::bites`]): within its chipped edge the
//!   cover's ink is gone and the paper under it shows, scorched, with a dark torn rim; round the edge the paper is
//!   scorched a little way out and the ink singed. On bare paper a bite leaves its scorch the same. The bites of a
//!   turn that land on one eighth tear as one, with one edge. Where a bite opens the page, the rims older bites tore
//!   there go with it. Bites stay to the end of the match.
//! - Written cover appears over an eighth, growing to its size in ink. Each turn's bites go on the page before its
//!   writes, as the engine applies them, so a new wall is whole (fresh ink over the scorched paper) and a later bite
//!   tears through it again.
//! - The lit page takes the paper's colours from here ([`Settled::scorch`]) and its ink's singe ([`Settled::singe`]);
//!   the ink itself, printed, written and bitten, stands in the cover's relief ([`super::relief`]). The mini-map
//!   draws the page flat ([`Page::settle`], [`Settled::ink`]).
//! - A shot flies each of the turn's ways ([`super::leaves`]) in its fighter's look ([`ShotLook`]), in light (look
//!   spike 2's `shots_at` and `render`): its glyph at the head, white-hot inside and the fighter's colour
//!   ([`lifted`]) at its rim ([`looks::light_glyph`]); behind it its trail, the way's last 90 points up to behind the
//!   head drawn as its look's [`Trail`] in capsules of light ([`light_trail`]), thickening toward the head. A burst of
//!   hits flies one glyph an eighth apart, each landing on its own hit's eighth. Once its way is done a head rests at
//!   its end and fades from 0.05 s to 0.5 s, and the trail with the last head. Each head lights the page round it and
//!   glows; so does each hit that lands, for half a second, throwing out nine sparks over 0.6 s ([`sparks`],
//!   [`lights`]).

use bf_barfight::kit::{Form, Landing, Trick};
use bf_barfight::page::CoverPiece;
use bf_barfight::{Match, Play, Turn};
use bf_core::dmath;

use super::balls::drawn_r;
use super::bites::{self, Bites, Tear};
use super::lit::{Emitter, HB, hash2, lifted};
use super::looks::{self, Glyph, INK_COL, Pose, ShotLook, Trail, WHITE_HOT, capsule, light_glyph, light_ring};
use super::paper::{Lens, Paper};
use super::{Draw, INK, Leaves, lands_as, lengths, point_along, way_flown};
use crate::bold::px;
use crate::camera::V3;
use crate::config::{H, W, ease, ss};
use crate::img::{Img, Rgb8};
use crate::raster::Glow;
use crate::scene::R_BALL;

/// What a screen pixel of the page has become by the picture's time: whether cover was written over it, and by which
/// turn (the last that wrote there); how much of the ink there bites have taken away since, from 0 to 255 (in between
/// where a torn edge runs through the pixel); and once a bite has reached it (`burnt`), the paper there as the bites
/// have scorched it, before light, how far toward [`bites::RIM`] their torn rims take it (`rim`), and how far toward
/// [`bites::SINGED_INK`] they have singed the ink there (`singe`).
#[derive(Clone, Copy, Debug, Default)]
struct Spot {
    written: bool,
    taken: u8,
    turn: u16,
    burnt: bool,
    paper: [f32; 3],
    rim: f32,
    singe: f32,
}

impl Spot {
    /// The paper as the bites left it: scorched, with the rims torn there.
    fn paper(&self) -> [f64; 3] {
        let rim = f64::from(self.rim);
        std::array::from_fn(|k| {
            let p = f64::from(self.paper[k]);
            p + (bites::RIM[k] - p) * rim
        })
    }
}

/// A step of the page's story: a tear (the bites a turn lands on one eighth, [`Bites::tear`]), or a turn's written
/// piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Tear(usize),
    Write { turn: usize, k: usize },
}

/// The page's tears and written cover, in the order the engine applies them.
pub(crate) struct Page {
    steps: Vec<Step>,
}

impl Page {
    /// The tears of the match's bites (`bites`, of the match `m`) and the cover its shots wrote, turn by turn: each
    /// turn's tears, then its writes.
    pub(crate) fn new(m: &Match, bites: &Bites) -> Page {
        let (mut steps, mut j) = (Vec::new(), 0);
        for (k, turn) in m.turns.iter().enumerate() {
            while j < bites.len() && bites.tear(j).turn == k {
                steps.push(Step::Tear(j));
                j += 1;
            }
            steps.extend((0..turn.writes.len()).map(|i| Step::Write { turn: k, k: i }));
        }
        Page { steps }
    }

    /// The bites and the written cover the page's steps left by the picture's time, flat on `img` (the printed page
    /// through the camera), each screen pixel as the steps that touched it left it ([`paint`]): bitten ink taken away
    /// and the paper there scorched with its rims, the ink round it singed; written cover fresh ink over whatever was
    /// bitten under it, and a later tear biting that in turn. What it settled ([`Page::settled`]), with the cover still
    /// being written. (The mini-map's page.)
    pub(crate) fn settle<'m>(&self, img: &mut Rgb8, d: &Draw<'m>) -> Settled<'m> {
        let settled = self.settled(d);
        if let Some(lens) = d.pic.paper.lens(d.view).filter(|_| !settled.state.is_empty()) {
            let (pixels, _) = img.data.as_chunks_mut::<3>();
            for (i, (px, spot)) in pixels.iter_mut().zip(&settled.state).enumerate() {
                if spot.written || spot.burnt {
                    *px = paint(*px, spot, (i % W, i / W), &d.pic.paper, &lens);
                }
            }
        }
        settled
    }

    /// What the page's steps left on the screen by the picture's time: a tear takes the ink within its edge away and
    /// scorches the paper and singes the ink round it ([`burn`]), written cover is fresh ink over whatever was bitten
    /// under it ([`write`]), and a later tear bites that in turn. With the cover still being written.
    pub(crate) fn settled<'m>(&self, d: &Draw<'m>) -> Settled<'m> {
        let (m, p, eighth) = (d.pic.m.as_ref(), d.p, d.bar() / 8.0);
        let (bites, paper) = (&d.pic.scene.bites, &d.pic.paper);
        let lens = paper.lens(d.view);
        let mut state: Vec<Spot> = Vec::new();
        let mut writing = Vec::new();
        for &step in &self.steps {
            match step {
                Step::Tear(j) => {
                    let tear = bites.tear(j);
                    if let Some(lens) = lens.as_ref().filter(|_| tear.t() <= p) {
                        burn(&mut state, tear, d, lens);
                    }
                }
                Step::Write { turn, k } => {
                    let w = &m.turns[turn].writes[k];
                    if w.t + eighth <= p {
                        write(&mut state, d, &w.piece, turn);
                    } else if w.t <= p {
                        writing.push(w);
                    }
                }
            }
        }
        Settled { state, writing }
    }
}

/// What the page's steps left on the screen by the picture's time ([`Page::settled`]), and the cover still being
/// written.
pub(crate) struct Settled<'m> {
    /// Each screen pixel's [`Spot`], row by row; empty where no step touched the page.
    state: Vec<Spot>,
    writing: Vec<&'m bf_barfight::Write>,
}

impl Settled<'_> {
    /// How much of a mark the turn `turn` left shows at the screen pixel (`x`, `y`), from 0 to 1: a mark lies on the
    /// page like its print, so cover a later turn wrote over it hides it, but for as much of that ink as bites took
    /// away since. Everywhere else all of it.
    pub(crate) fn shows(&self, x: i32, y: i32, turn: usize) -> f64 {
        let i = usize::try_from(y)
            .ok()
            .zip(usize::try_from(x).ok())
            .map(|(y, x)| y * W + x);
        match i.and_then(|i| self.state.get(i)) {
            Some(spot) if spot.written && usize::from(spot.turn) > turn => f64::from(spot.taken) / 255.0,
            _ => 1.0,
        }
    }

    /// The cover being written now, flat on `img` over all: growing to its size in ink over an eighth.
    pub(crate) fn ink(self, img: &mut Rgb8, d: &Draw) {
        let (p, eighth) = (d.p, d.bar() / 8.0);
        for w in self.writing {
            let u = ease((p - w.t) / eighth);
            ink_piece(img, d, &w.piece, 0.6 + 0.4 * u, u);
        }
    }

    /// The paper as the bites left it, on `img` (the bare page through the camera, 360 x 640): each pixel a bite
    /// reached scorched, with the torn rims there; the ink over it stands in the cover's relief.
    pub(crate) fn scorch(&self, img: &mut Rgb8) {
        let (pixels, _) = img.data.as_chunks_mut::<3>();
        for (px, spot) in pixels.iter_mut().zip(&self.state).filter(|(_, spot)| spot.burnt) {
            *px = spot.paper().map(|c| (c + 0.5).clamp(0.0, 255.0) as u8);
        }
    }

    /// How far the bites have singed the ink toward [`bites::SINGED_INK`] at the screen pixel (`x`, `y`), from 0 to 1.
    pub(crate) fn singe(&self, x: usize, y: usize) -> f64 {
        self.state.get(y * W + x).map_or(0.0, |spot| f64::from(spot.singe))
    }
}

/// The screen pixels from (`x0`, `y0`) to (`x1`, `y1`) cut to the screen, as the first and last column and row; `None`
/// where that is nothing.
pub(crate) fn span(x0: f64, y0: f64, x1: f64, y1: f64) -> Option<(usize, usize, usize, usize)> {
    if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
        return None;
    }
    let (xa, ya) = (x0.floor().max(0.0), y0.floor().max(0.0));
    let (xb, yb) = (x1.ceil().min(W as f64 - 1.0), y1.ceil().min(H as f64 - 1.0));
    (xb >= xa && yb >= ya).then_some((xa as usize, ya as usize, xb as usize, yb as usize))
}

/// Tears `tear` into the screen's page `state`, the camera seeing the bare page through `lens`: each pixel whose
/// middle lies within the scorch's reach of the tear's edge has its paper scorched ([`bites::burn`]; the bare page
/// where no bite reached it before) and its ink singed ([`bites::singe`]), and as much of its ink taken away as lies
/// within the edge (all of it a half pixel inside, none a half pixel outside), the most any bite took. The tear bites
/// away the rims torn before where it opens the page, and tears its own as far as the page was whole (not bitten open
/// since it was last written, [`bites::torn`]).
fn burn(state: &mut Vec<Spot>, tear: Tear, d: &Draw, lens: &Lens) {
    let (z, paper) = (d.z(), &d.pic.paper);
    tear.on_screen(d.view, bites::BURN.max(0.5 / z), |sx, sy, x, y, e, b| {
        if state.is_empty() {
            *state = vec![Spot::default(); W * H];
        }
        let spot = &mut state[sy * W + sx];
        if !spot.burnt {
            spot.burnt = true;
            spot.paper = paper.bare_at(lens, sx, sy);
        }
        let whole = 1.0 - f64::from(spot.taken) / 255.0;
        let hole = (0.5 - e * z).clamp(0.0, 1.0);
        spot.taken = spot.taken.max((hole * 255.0).round() as u8);
        let k = bites::burn(e, b, x, y);
        for (c, s) in spot.paper.iter_mut().zip(bites::SCORCH) {
            *c = (f64::from(*c) + (s - f64::from(*c)) * k) as f32;
        }
        let (rim, torn) = (f64::from(spot.rim) * (1.0 - hole), bites::torn(e) * whole);
        spot.rim = (1.0 - (1.0 - rim) * (1.0 - torn)) as f32;
        spot.singe = (1.0 - (1.0 - f64::from(spot.singe)) * (1.0 - bites::singe(e))) as f32;
    });
}

/// The screen pixel `px` at (`x`, `y`) as `spot` says its page has become, flat, the camera seeing the bare page
/// through `lens`. Written cover is ink, and where bitten since, the paper as far as its ink was taken. Where the page
/// printed cover, as much of the ink it shows ([`coverage`]) is taken away as was bitten: what is drawn over it stays
/// and the ink under that goes. Where a bite reached, the paper and the ink are as the bites left them, scorched, torn
/// and singed.
fn paint(px: [u8; 3], spot: &Spot, (x, y): (usize, usize), paper: &Paper, lens: &Lens) -> [u8; 3] {
    if !spot.burnt {
        // written, and no bite since
        return INK;
    }
    let left = 1.0 - f64::from(spot.taken) / 255.0;
    let share = if spot.written {
        left
    } else {
        f64::from(coverage(px, paper.bare_at(lens, x, y))) * left
    };
    let (under, singe) = (spot.paper(), f64::from(spot.singe));
    std::array::from_fn(|k| {
        let ink = f64::from(INK[k]) + (bites::SINGED_INK[k] - f64::from(INK[k])) * singe;
        (under[k] + (ink - under[k]) * share + 0.5).clamp(0.0, 255.0) as u8
    })
}

/// How much of the cover's ink the printed page's pixel `px` shows over the bare page's `bare` there, 0 to 1: how far
/// along from the bare page to the ink it lies.
fn coverage(px: [u8; 3], bare: [f32; 3]) -> f32 {
    let (mut along, mut span) = (0.0, 0.0);
    for k in 0..3 {
        let e = bare[k] - f32::from(INK[k]);
        along += (bare[k] - f32::from(px[k])) * e;
        span += e * e;
    }
    if span > 1.0 {
        (along / span).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The screen pixels the piece holds through the camera, grown `k` times about its anchor, each by its page point
/// under its middle.
fn piece_pixels(d: &Draw, piece: &CoverPiece, k: f64, mut each: impl FnMut(usize, usize)) {
    let (cx, cy) = d.at(piece.x, piece.y);
    let reach = super::paper::reach(piece) * k * d.z() + 1.0;
    let Some((x0, y0, x1, y1)) = span(cx - reach, cy - reach, cx + reach, cy + reach) else {
        return;
    };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (px, py) = super::camera::to_page(d.view, x as f64 + 0.5, y as f64 + 0.5);
            let (ux, uy) = (piece.x + (px - piece.x) / k, piece.y + (py - piece.y) / k);
            if piece.contains(ux, uy) {
                each(x, y);
            }
        }
    }
}

/// Writes the piece the turn `turn` wrote into the screen's page `state`: fresh ink, whatever was bitten there before
/// (the paper under it keeps its scorch and its rims).
fn write(state: &mut Vec<Spot>, d: &Draw, piece: &CoverPiece, turn: usize) {
    if state.is_empty() {
        *state = vec![Spot::default(); W * H];
    }
    let turn = u16::try_from(turn).unwrap_or(u16::MAX);
    piece_pixels(d, piece, 1.0, |x, y| {
        let spot = &mut state[y * W + x];
        spot.written = true;
        spot.taken = 0;
        spot.turn = turn;
        spot.singe = 0.0;
    });
}

/// Inks the piece on `img`, grown `k` times about its anchor, at strength `a`: cover being written.
fn ink_piece(img: &mut Rgb8, d: &Draw, piece: &CoverPiece, k: f64, a: f64) {
    if a <= 0.0 {
        return;
    }
    piece_pixels(d, piece, k, |x, y| {
        px::Surface::mix(img, x as i32, y as i32, INK_COL, a);
    });
}

/// The special the turn fired, by its kit: `None` for any other play.
pub(crate) fn special_of(m: &Match, turn: &Turn) -> Option<&'static bf_barfight::kit::Special> {
    let Play::Special { level, .. } = &turn.play else {
        return None;
    };
    let kit = bf_barfight::kit::kit(&m.names[turn.side.index()])?;
    kit.specials.iter().find(|s| s.level == *level)
}

/// The turn's special's form (for a copy, the form it fired back): `None` for any other play.
pub(crate) fn form_of(turn: &Turn) -> Option<Form> {
    match &turn.play {
        Play::Special { form, .. } => Some(*form),
        _ => None,
    }
}

/// The rule the turn's trick bent: `None` for any other play (a copy fires what it copied, not a trick).
pub(crate) fn trick_of(m: &Match, turn: &Turn) -> Option<Trick> {
    (form_of(turn) == Some(Form::Trick))
        .then(|| special_of(m, turn).and_then(|s| s.trick))
        .flatten()
}

/// Whether the turn fired its fighter's normal attack: a shot, an opening shot, or the shot a shield or a cover fires.
fn fires_attack(turn: &Turn) -> bool {
    matches!(
        turn.play,
        Play::Shot
            | Play::Open
            | Play::Special {
                form: Form::Shield | Form::Cover,
                ..
            }
    )
}

/// How big the turn's shots fly next to the fighter's own: a giant three times, the small pieces of a swarm, many shots
/// and a slip-through smaller, a fan's five a little smaller; a way from a hit (a chain's jump, a split's piece) at
/// three quarters.
fn scale(m: &Match, turn: &Turn, from_hit: bool) -> f64 {
    let base = match form_of(turn) {
        Some(Form::Giant) => 3.0,
        Some(Form::Swarm | Form::ManyShots) => 0.6,
        Some(Form::Fan) => 0.75,
        Some(Form::Trick) if trick_of(m, turn) == Some(Trick::SlipThrough) => 0.55,
        _ => 1.0,
    };
    if from_hit { base * 0.75 } else { base }
}

/// How big a shot's head `size` page units big is drawn through a view at the zoom `z`, in pixels: as big as the zoom
/// makes it, but never smaller than through [`HEAD_Z`] (carried ruling R77).
pub(crate) fn head_px(size: f64, z: f64) -> f64 {
    size * z.max(HEAD_Z)
}

/// How many times bigger than the zoom makes it a head is drawn through a view at the zoom `z` ([`head_px`]): 1 from
/// [`HEAD_Z`] up.
fn grown(z: f64) -> f64 {
    z.max(HEAD_Z) / z
}

/// How long after its way is done a head rests at its end, fading from the first time to the second (seconds; look
/// spike 2's).
const LINGER: (f64, f64) = (0.05, 0.5);
/// How many of its way's points a trail keeps behind its head, the end's own among them (look spike 2's); a cable
/// keeps them all.
const KEEP: usize = 90;
/// How far behind its lead head a trail ends, a share of the shot's size, so its light runs up to the head's glyph and
/// leaves the glyph to be read. (A beam's light ends and thins as a trail does, [`super::specials`].)
pub(crate) const TRAIL_BACK: f64 = 0.75;
/// The least zoom a shot's head is drawn at (carried ruling R77): through a wider view it is drawn as big as through
/// this one, as a ball is never drawn under [`super::balls::FLOOR_R`], so each fighter's shape reads at the follow
/// cam's wide zooms (0.5 to 0.9) and not only at 1 ([`head_px`]). Its trail keeps the zoom's size, and ends as far
/// behind the head and thins over as much of it as the head is drawn bigger ([`flights`], [`fly`]).
pub(crate) const HEAD_Z: f64 = 0.85;
/// A trail thins toward its end over its last [`CLEAR`] head sizes, to [`THIN`] of its thickness at its very end, so
/// the head's glyph stands clear of its light (carried ruling R77; [`light_trail`]).
pub(crate) const CLEAR: f64 = 1.5;
pub(crate) const THIN: f64 = 0.2;
/// The size of shot look spike 2 drew its trails for, page units (TRUMPET's): a trail unit is a page unit for a shot
/// this big, and as much more for a bigger one.
pub(crate) const SPIKE_SIZE: f64 = 13.0;
/// A head's light on the page: its reach (page units), and its strength, a share of its side's colour over 255 and a
/// floor.
const HEAD_LIGHT: (f64, f64, f64) = (45.0, 0.35, 0.08);
/// A head's glow: its radius, a share of the shot's size on the screen, and its strength. Smaller and fainter than look
/// spike 2's (4.5 times 6 pixels at TRUMPET's 13, at half strength), which was drawn round a dot: round a glyph it
/// filled the glyph with white.
const HEAD_GLOW: (f64, f64) = (1.4, 0.2);
/// Each glow along a trail: its radius, a share of the shot's size on the screen (look spike 2's 2.4 times 6 pixels at
/// TRUMPET's 13); and how far apart they lie, trail units.
const TRAIL_GLOW: f64 = 1.1;
const TRAIL_GLOW_EVERY: f64 = 20.0;
/// How long a hit's sparks fly, seconds; how many it throws; the turn from one to the next (radians); and their
/// white (look spike 2's).
const SPARK_S: f64 = 0.6;
const SPARKS: u32 = 9;
const SPARK_STEP: f64 = 0.7;
const SPARK_WHITE: V3 = [255.0, 250.0, 230.0];
/// How long a hit lights the page round it, and how long it flashes (seconds); its light's reach (page units) and
/// strength, a share of its hitter's colour over 255 and a floor (look spike 2's).
const HIT_LIGHT_S: f64 = 0.5;
const HIT_FLASH_S: f64 = 0.2;
const HIT_LIGHT: (f64, f64, f64) = (55.0, 0.35, 0.15);

/// A way of the turn's shot at the picture's time, as its light draws it ([`flights`]).
struct Flight {
    look: ShotLook,
    trail: Trail,
    /// Its side's colour, [`lifted`].
    col: V3,
    /// How far its shot reaches from its middle, page units: its look's size at its form's scale ([`scale`]).
    size: f64,
    /// Its trail's points, oldest first: the way's last points up to [`TRAIL_BACK`] of its size as drawn ([`head_px`])
    /// behind its lead head and that end's own, each a page point and how far along the way it lies (page units); none
    /// while the lead head is nearer its way's start than that.
    pts: Vec<([f64; 2], f64)>,
    /// How much of its trail shows: all while its last head flies, fading once that head is done ([`LINGER`]).
    fade: f64,
    /// Its heads that show, the last of a burst first.
    heads: Vec<Head>,
}

/// A shot's head at the picture's time: its page point, which way its way runs there (radians clockwise from the
/// right) and how much of it shows (1 while it flies, fading once its way is done).
struct Head {
    at: [f64; 2],
    heading: f64,
    fade: f64,
}

/// The ways of the turn `k`'s shot at the picture's time ([`Flight`]): each whose lead head has left and whose last
/// head is not yet [`LINGER`] past its way's end. A beam is a line, drawn with its special: none for it.
fn flights(d: &Draw, k: usize) -> Vec<Flight> {
    let (m, p, bar) = (d.m(), d.p, d.bar());
    let turn = &m.turns[k];
    if form_of(turn) == Some(Form::Beam) {
        return Vec::new();
    }
    let look = d.pic.scene.looks[turn.side.index()];
    let col = lifted(d.color(turn.side));
    let eighth = bar / 8.0;
    let chained = lands_as(m, turn) == Some(Landing::Chain);
    let mut out = Vec::new();
    for (i, (trace, &leaves)) in turn.traces.iter().zip(&d.pic.scene.ways[k]).enumerate() {
        let from_hit = matches!(leaves, Leaves::Hit { .. });
        let trail = match look.trail {
            Trail::Cable | Trail::Zigzag => look.trail,
            _ if from_hit && chained => Trail::Chain,
            other => other,
        };
        let copies = if i == 0 && fires_attack(turn) {
            look.count.max(1)
        } else {
            1
        };
        let way = Way::new(trace, leaves, turn.t_one, bar);
        let Some(lead) = way.flown(p, 0.0) else {
            continue;
        };
        let size = look.size * scale(m, turn, from_hit);
        let end = lead - TRAIL_BACK * size * grown(d.z());
        // how long each head has rested at its way's end (0 while it flies, or before it leaves)
        let since = |shift: f64| way.done_at(shift).map_or(0.0, |t| (p - t).max(0.0));
        let last = since(f64::from(copies - 1) * eighth);
        if last > LINGER.1 {
            continue;
        }
        // the last of a burst first, so the first is drawn over the rest
        let heads = (0..copies)
            .rev()
            .filter_map(|c| {
                let shift = f64::from(c) * eighth;
                let s = way.flown(p, shift)?;
                let since = since(shift);
                (since <= LINGER.1).then(|| Head {
                    at: way.point(s),
                    heading: way.heading(s),
                    fade: 1.0 - ss(LINGER.0, LINGER.1, since),
                })
            })
            .collect();
        out.push(Flight {
            look,
            trail,
            col,
            size,
            pts: if end > 0.0 {
                way.trail(end, trail == Trail::Cable)
            } else {
                Vec::new()
            },
            fade: 1.0 - ss(LINGER.0, LINGER.1, last),
            heads,
        });
    }
    out
}

/// The light of the turn `k`'s shots at the picture's time ([`flights`]), and its hits' sparks, added to `arr`: each
/// way's trail ([`light_trail`]) up to behind its lead head, thinning over its last [`CLEAR`] head sizes as drawn; each
/// head its glyph in light at its look's size (at its form's scale) through the zoom, no smaller than through
/// [`HEAD_Z`] ([`head_px`], [`head`]); each hit's sparks for 0.6 s from its landing ([`sparks`]), in its hitter's
/// colour.
pub(crate) fn fly(arr: &mut Img<f32>, d: &Draw, k: usize) {
    let (m, z) = (d.m(), d.z());
    for f in flights(d, k) {
        // trail units: page units for a shot of the spike's size, whose head is SPIKE_SIZE of them big
        let unit = f.size / SPIKE_SIZE;
        let pts: Vec<(f64, f64, f64)> = (f.pts.iter())
            .map(|&([x, y], s)| {
                let (sx, sy) = d.at(x, y);
                (sx, sy, s / unit)
            })
            .collect();
        let clear = CLEAR * SPIKE_SIZE * grown(z);
        light_trail(arr, &pts, f.trail, unit * z, f.col, f.fade, clear);
        let size = head_px(f.size, z);
        for h in &f.heads {
            head(arr, f.look, d.at(h.at[0], h.at[1]), size, h.heading, d.p, f.col, h.fade);
        }
    }
    for (i, h) in m.turns[k].hits.iter().enumerate() {
        let age = d.p - h.t;
        if (0.0..SPARK_S).contains(&age) {
            let col = lifted(d.color(m.balls[h.by].side));
            sparks(arr, d.at(h.x, h.y), age, col, hit_seed(m, k, i), drawn_r(z));
        }
    }
}

/// A shot's head in light, added to `arr`: the glyph of the look `look` at the screen point `c`, `size` pixels big, at
/// the picture time `p`: spinning at its spin, else facing the way it flies (`heading`, radians clockwise from the
/// right) if its glyph faces its way, else upright; in `col` at strength `k`. (A special's own heads are drawn with it
/// too, [`super::specials::sights`].)
#[allow(clippy::too_many_arguments)] // a head's own numbers
pub(crate) fn head(
    arr: &mut Img<f32>,
    look: ShotLook,
    c: (f64, f64),
    size: f64,
    heading: f64,
    p: f64,
    col: V3,
    k: f64,
) {
    let g = look.glyph;
    if look.spin != 0.0 {
        light_glyph(arr, g, c, size, look.spin * dmath::TAU * p, col, k);
    } else if looks::faces_its_way(g) {
        looks::light_posed(arr, g, Pose::facing(c, size, heading), col, k);
    } else {
        light_glyph(arr, g, c, size, 0.0, col, k);
    }
}

/// The light the turn `k`'s shots and hits give at the picture's time, at its own strength ([`super::lit::World::new`]
/// makes it as strong as the mood's `glow_k`; look spike 2's but the head's glow): each head ([`flights`]) a light
/// [`HB`] over it, reaching 45 units, its colour over 255 times 0.35 and 0.08 more, as much as it shows, added to
/// `heads` (the paper eases it off, [`super::lit::BURN`]), and a glow round it 1.4 times its size as drawn
/// ([`head_px`]) in its colour made paler, a fifth as strong as it shows ([`HEAD_GLOW`]); along each trail a glow every
/// 20 trail units, 1.1 times the shot's size, as strong as 0.22 times how near the head it lies; each hit for half a
/// second a light [`HB`] over where it landed, reaching 55 units, its hitter's colour over 255 times 0.35 and 0.15
/// more, fading as `(1 - age / 0.5)^2`, added to `emitters`, and for a fifth of a second a flash 1.5 drawn ball radii
/// round and a white core 0.5 round, fading out. The glows go to `glows`.
pub(crate) fn lights(d: &Draw, k: usize, heads: &mut Vec<Emitter>, emitters: &mut Vec<Emitter>, glows: &mut Vec<Glow>) {
    let (m, z) = (d.m(), d.z());
    for f in flights(d, k) {
        let size = f.size * z;
        let drawn = head_px(f.size, z);
        for h in &f.heads {
            heads.push(Emitter {
                at: [h.at[0], h.at[1], HB],
                rgb: f.col.map(|c| (c / 255.0 * HEAD_LIGHT.1 + HEAD_LIGHT.2) * h.fade),
                r: HEAD_LIGHT.0,
            });
            let (x, y) = d.at(h.at[0], h.at[1]);
            glows.push(Glow {
                x,
                y,
                r: HEAD_GLOW.0 * drawn,
                col: f.col.map(|c| c * 0.8 + 50.0),
                inten: HEAD_GLOW.1 * h.fade,
            });
        }
        // the trail's glows, anchored to the way so they do not crawl
        let (Some(&(_, s0)), Some(&(_, s1))) = (f.pts.first(), f.pts.last()) else {
            continue;
        };
        // (a shot of no size leaves no trail, and its glows would lie no way apart, without end)
        if f.trail == Trail::None || s1 <= s0 || f.size <= 0.0 {
            continue;
        }
        let every = TRAIL_GLOW_EVERY * f.size / SPIKE_SIZE;
        let mut j = (s0 / every).floor() as i64 + 1;
        while (j as f64) * every <= s1 {
            let s = j as f64 * every;
            let [x, y] = along(&f.pts, s);
            let (x, y) = d.at(x, y);
            glows.push(Glow {
                x,
                y,
                r: TRAIL_GLOW * size,
                col: f.col,
                inten: 0.22 * (s - s0) / (s1 - s0) * f.fade,
            });
            j += 1;
        }
    }
    let rp = drawn_r(z);
    for h in &m.turns[k].hits {
        let age = d.p - h.t;
        let col = lifted(d.color(m.balls[h.by].side));
        if (0.0..HIT_LIGHT_S).contains(&age) {
            let k = (1.0 - age / HIT_LIGHT_S) * (1.0 - age / HIT_LIGHT_S);
            emitters.push(Emitter {
                at: [h.x, h.y, HB],
                rgb: col.map(|c| (c / 255.0 * HIT_LIGHT.1 + HIT_LIGHT.2) * k),
                r: HIT_LIGHT.0,
            });
        }
        if (0.0..HIT_FLASH_S).contains(&age) {
            let (x, y) = d.at(h.x, h.y);
            let kf = 1.0 - age / HIT_FLASH_S;
            // look spike 2's 0.9 and 0.3 of Boxing's world unit at the ball's size ([`R_BALL`]): 1.5 and 0.5 radii
            let ff = rp / R_BALL;
            glows.push(Glow {
                x,
                y,
                r: 0.9 * ff,
                col: col.map(|c| c * 0.7 + 70.0),
                inten: 0.40 * kf,
            });
            glows.push(Glow {
                x,
                y,
                r: 0.3 * ff,
                col: [255.0; 3],
                inten: 0.35 * kf,
            });
        }
    }
}

/// The seed of the turn `k`'s `i`th hit's sparks in the match `m`.
fn hit_seed(m: &Match, k: usize, i: usize) -> u64 {
    m.seed ^ ((k as u64) << 32) ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// The page point `s` page units along the trail `pts` (page points with how far along their way each lies, oldest
/// first): the first point before them, the last past them.
fn along(pts: &[([f64; 2], f64)], s: f64) -> [f64; 2] {
    let k = pts.partition_point(|&(_, a)| a <= s);
    match (k.checked_sub(1).map(|j| pts[j]), pts.get(k)) {
        (Some((p, a)), Some(&(q, b))) if b > a => {
            let u = (s - a) / (b - a);
            [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u]
        }
        (Some((p, _)), _) => p,
        (None, _) => pts.first().map_or([0.0; 2], |&(p, _)| p),
    }
}

/// A hit's sparks in light, added to `arr` (look spike 2's): `age` seconds after it landed on the screen point `at`,
/// for 0.6 s and never after, nine sparks flying out from it and fading, each a white capsule 0.8 pixels round in a
/// halo of `col` 1.8 round; they fly as far from it as Boxing's do from its ball, for a ball drawn `rp` pixels round.
/// Where they point turns with `seed`. Every time is in seconds, so a picture at any frame rate draws the same sparks
/// at the same time.
pub(crate) fn sparks(arr: &mut Img<f32>, at: (f64, f64), age: f64, col: V3, seed: u64, rp: f64) {
    if !((0.0..SPARK_S).contains(&age) && rp > 0.0) {
        return;
    }
    // Boxing's world unit at the ball's size: its ball is R_BALL of them round
    let ff = rp / R_BALL;
    let k = 1.0 - age / SPARK_S;
    let (r0, r1) = ((0.25 + 0.9 * (1.0 - k)) * ff, (0.55 + 1.4 * (1.0 - k)) * ff);
    let turn = hash2(0, 0, seed) * dmath::TAU;
    for a in 0..SPARKS {
        let ang = turn + f64::from(a) * SPARK_STEP;
        let (cos, sin) = (dmath::cos(ang), dmath::sin(ang));
        let (p0, p1) = ((at.0 + cos * r0, at.1 + sin * r0), (at.0 + cos * r1, at.1 + sin * r1));
        capsule(arr, p0, p1, 0.8, SPARK_WHITE, 0.9 * k);
        capsule(arr, p0, p1, 1.8, col, 0.35 * k);
    }
}

/// A way a shot flies, with its points' distances along it.
struct Way<'a> {
    trace: &'a bf_barfight::shot::Trace,
    leaves: Leaves,
    along: Vec<f64>,
    one: f64,
    bar: f64,
}

impl<'a> Way<'a> {
    fn new(trace: &'a bf_barfight::shot::Trace, leaves: Leaves, one: f64, bar: f64) -> Way<'a> {
        Way {
            trace,
            leaves,
            along: lengths(&trace.path.pts),
            one,
            bar,
        }
    }

    /// Its length.
    fn total(&self) -> f64 {
        self.along.last().copied().unwrap_or(0.0)
    }

    /// How far along its head is at `t`, the shot flying `shift` seconds late.
    fn flown(&self, t: f64, shift: f64) -> Option<f64> {
        way_flown(self.trace, &self.along, self.leaves, self.one + shift, self.bar, t)
    }

    /// When its head comes to rest at its end, the shot flying `shift` seconds late: the first time its head is there
    /// (its flight runs on one way, so the time is found by halving); `None` for a way with no points, or one it does
    /// not finish within 64 bars of the one.
    fn done_at(&self, shift: f64) -> Option<f64> {
        let total = self.total();
        let done = |t: f64| self.flown(t, shift).is_some_and(|s| s >= total);
        let mut lo = self.one + shift - 8.0 * self.bar;
        let mut hi = self.one + shift;
        let mut bars = 0;
        while !done(hi) {
            (lo, hi) = (hi, hi + self.bar);
            bars += 1;
            if bars > 64 {
                return None;
            }
        }
        if done(lo) {
            return Some(lo);
        }
        for _ in 0..64 {
            let mid = 0.5 * (lo + hi);
            if mid <= lo || mid >= hi {
                break;
            }
            if done(mid) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        Some(hi)
    }

    /// The point `s` along it.
    fn point(&self, s: f64) -> [f64; 2] {
        point_along(&self.trace.path.pts, &self.along, s)
    }

    /// Which way it runs at `s`, in radians clockwise from the right (0 where it does not run).
    fn heading(&self, s: f64) -> f64 {
        let total = self.total();
        let (a, b) = (self.point((s - 2.0).max(0.0)), self.point((s + 2.0).min(total)));
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        if dx == 0.0 && dy == 0.0 {
            0.0
        } else {
            dmath::atan2(dy, dx)
        }
    }

    /// Its trail ending `s` along it: the points of the way before `s` (its last [`KEEP`]` - 1`, or all of them where
    /// `all`) and the point at `s`, each with how far along it lies.
    fn trail(&self, s: f64, all: bool) -> Vec<([f64; 2], f64)> {
        let pts = &self.trace.path.pts;
        let n = self.along.partition_point(|&a| a < s);
        let from = if all { 0 } else { n.saturating_sub(KEEP - 1) };
        let mut out: Vec<([f64; 2], f64)> = (from..n).map(|i| (pts[i], self.along[i])).collect();
        out.push((self.point(s), s));
        out
    }
}

/// The trail `trail` in light, added to `arr` (look spike 2's `render`): through `pts` (screen points with how far
/// along their way each lies in trail units, oldest first, the end by the head last), `sc` screen pixels a trail
/// unit, in `col` as much as `fade`. A trail unit is a page unit for a shot of the spike's size (TRUMPET's 13), so
/// every trail is the spike's at TRUMPET's size and in proportion at any other. Each is made of capsules of light, a
/// halo 1.9 times its thickness in `col` round a white-hot core 0.6 times it, thickening and brightening toward the
/// head (`u`, 0 at the oldest point and 1 at the end by the head), but over its last `clear` trail units thinning to
/// [`THIN`] of it at its end, every mark drawn that much smaller, so the head's glyph stands clear of it (carried
/// ruling R77; 0 for none); its marks are anchored to the way, so they do not crawl as it flies:
///
/// - a line: the spike's, `0.5 + 5.5 u^2` thick;
/// - dashes: a thinner line, 9 on and 7 off;
/// - dots: a dot every 12; notes: a note head every 22, to one side and the other; sparks: a spark every 12, the same;
/// - smoke: a soft puff every 7, wider and dimmer the older it is;
/// - a wave: a thin line swinging 4 to each side every 20; a zigzag: a thin line 4 to one side and the other every 5;
/// - ripples: an arc of light every 14 bulging the way the shot flies, wider the older it is;
/// - a cable: an even line all the way back to where it left, its plug glowing there;
/// - a chain: a ring and a bar across in turn every 7;
/// - none: nothing.
#[allow(clippy::too_many_arguments)] // a trail's own numbers
pub(crate) fn light_trail(
    arr: &mut Img<f32>,
    pts: &[(f64, f64, f64)],
    trail: Trail,
    sc: f64,
    col: V3,
    fade: f64,
    clear: f64,
) {
    let n = pts.len();
    if n < 2 || !sc.is_finite() || sc <= 0.0 || fade <= 0.0 {
        return;
    }
    let (s0, s1) = (pts[0].2, pts[n - 1].2);
    let span = (s1 - s0).max(1e-9);
    let near = |s: f64| ((s - s0) / span).clamp(0.0, 1.0);
    // how much of its thickness it keeps at `s`: all of it, but over its last `clear` units thinning to THIN
    let thin = |s: f64| {
        if clear > 0.0 {
            THIN + (1.0 - THIN) * (1.0 - ss(s1 - clear, s1, s))
        } else {
            1.0
        }
    };
    // the marks every `step` trail units along it: where each lies, which way the trail runs there, how near the
    // head, its number along the way and how much of its size it keeps
    let marks = |step: f64| {
        let first = (s0 / step).floor() as i64 + 1;
        let last = (s1 / step).floor() as i64;
        (first..=last).map(move |i| {
            let s = i as f64 * step;
            let (c, dir) = at(pts, s);
            (c, dir, near(s), i, thin(s))
        })
    };
    let side = |c: (f64, f64), dir: (f64, f64), off: f64| (c.0 - dir.1 * off, c.1 + dir.0 * off);
    // a beam's look at `s` from its look by how near the head it lies, thinned
    let thinned = |look: fn(f64) -> (f64, f64, f64)| {
        move |s: f64| {
            let (thick, halo, core) = look(near(s));
            (thick * thin(s), halo, core)
        }
    };
    match trail {
        Trail::None => {}
        Trail::Line => beams(
            arr,
            pts,
            sc,
            col,
            fade,
            thinned(|u| (0.5 + 5.5 * u * u, 0.08 + 0.5 * u, 0.2 + 0.8 * u)),
            |_| true,
        ),
        Trail::Dashes => beams(
            arr,
            pts,
            sc,
            col,
            fade,
            thinned(|u| (0.4 + 2.4 * u * u, 0.12 + 0.6 * u, 0.3 + 0.9 * u)),
            |s| s.rem_euclid(16.0) < 9.0,
        ),
        Trail::Dots => {
            for (c, _, u, _, k) in marks(12.0) {
                let r = (0.8 + 2.2 * u) * sc * k;
                capsule(arr, c, c, 1.9 * r, col, (0.3 + 0.6 * u) * fade);
                capsule(arr, c, c, 0.6 * r, WHITE_HOT, (0.5 + 0.9 * u) * fade);
            }
        }
        Trail::Notes => {
            for (c, dir, u, i, k) in marks(22.0) {
                let off = if i.rem_euclid(2) == 0 { 4.0 } else { -4.0 } * sc;
                let size = (2.2 + 1.8 * u) * sc * k;
                light_glyph(
                    arr,
                    Glyph::NoteHead,
                    side(c, dir, off),
                    size,
                    0.0,
                    col,
                    (0.35 + 0.65 * u) * fade,
                );
            }
        }
        Trail::Sparks => {
            let pale = col.map(|v| v + (255.0 - v) * 0.5);
            for (c, dir, u, i, k) in marks(12.0) {
                let off = if i.rem_euclid(2) == 0 { 5.0 } else { -5.0 } * sc;
                let size = (1.6 + 2.8 * u) * sc * k;
                light_glyph(
                    arr,
                    Glyph::Spark,
                    side(c, dir, off),
                    size,
                    0.0,
                    pale,
                    (0.35 + 0.65 * u) * fade,
                );
            }
        }
        Trail::Smoke => {
            let smoke = col.map(|v| v * 0.4 + 0.6 * 212.0);
            for (c, _, u, _, k) in marks(7.0) {
                light_ring(arr, c, 0.0, (1.5 + 3.5 * (1.0 - u)) * sc * k, smoke, 0.32 * u * fade);
            }
        }
        Trail::Wave => {
            let wavy: Vec<(f64, f64, f64)> = (0..n)
                .map(|j| {
                    let (x, y, s) = pts[j];
                    let off = 4.0 * dmath::sin(dmath::TAU * s / 20.0) * near(s) * thin(s) * sc;
                    let (px, py) = side((x, y), runs(pts, j), off);
                    (px, py, s)
                })
                .collect();
            beams(
                arr,
                &wavy,
                sc,
                col,
                fade,
                thinned(|u| (0.35 + 1.4 * u * u, 0.12 + 0.6 * u, 0.3 + 0.9 * u)),
                |_| true,
            );
        }
        Trail::Zigzag => {
            let zig: Vec<(f64, f64, f64)> = std::iter::once(pts[0])
                .chain(marks(5.0).map(|(c, dir, _, i, k)| {
                    let off = if i.rem_euclid(2) == 0 { 4.0 } else { -4.0 } * sc * k;
                    let (x, y) = side(c, dir, off);
                    (x, y, i as f64 * 5.0)
                }))
                .chain(std::iter::once(pts[n - 1]))
                .collect();
            beams(
                arr,
                &zig,
                sc,
                col,
                fade,
                thinned(|u| (0.35 + 1.2 * u * u, 0.15 + 0.6 * u, 0.35 + 0.9 * u)),
                |_| true,
            );
        }
        Trail::Ripples => {
            for (c, dir, u, _, k) in marks(14.0) {
                let r = (3.0 + 7.0 * (1.0 - u)) * sc * k;
                let ahead = dmath::atan2(dir.1, dir.0);
                let arc: Vec<(f64, f64, f64)> = (0..=12)
                    .map(|q| {
                        let a = ahead - 0.9 + 1.8 * f64::from(q) / 12.0;
                        (c.0 + r * dmath::cos(a), c.1 + r * dmath::sin(a), 0.0)
                    })
                    .collect();
                let look = ((0.45 + 0.45 * u) * k, 0.2 + 0.5 * u, 0.35 + 0.8 * u);
                beams(arr, &arc, sc, col, fade, |_| look, |_| true);
            }
        }
        Trail::Cable => {
            beams(arr, pts, sc, col, fade, |s| (1.1 * thin(s), 0.35, 0.7), |_| true);
            if s0 < 1.0 {
                let c = (pts[0].0, pts[0].1);
                capsule(arr, c, c, 1.9 * 2.2 * sc, col, 0.6 * fade);
                capsule(arr, c, c, 0.6 * 2.2 * sc, WHITE_HOT, fade);
            }
        }
        Trail::Chain => {
            for (c, dir, u, i, k) in marks(7.0) {
                let a = (0.5 + 0.5 * u) * fade;
                if i.rem_euclid(2) == 0 {
                    light_ring(arr, c, 2.4 * sc * k, 0.55 * sc * k, col, 0.8 * a);
                    light_ring(arr, c, 2.4 * sc * k, 0.25 * sc * k, WHITE_HOT, 0.6 * a);
                } else {
                    let (p, q) = (side(c, dir, -2.4 * sc * k), side(c, dir, 2.4 * sc * k));
                    capsule(arr, p, q, 1.9 * 0.6 * sc * k, col, 0.6 * a);
                    capsule(arr, p, q, 0.6 * 0.6 * sc * k, WHITE_HOT, 0.9 * a);
                }
            }
        }
    }
}

/// Light along the polyline `pts` (screen points with how far along their way each lies, trail units), `sc` screen
/// pixels a trail unit, cut in pieces at most two trail units long: each piece a halo 1.9 times its thickness in `col`
/// and a white-hot core 0.6 times it, its thickness (trail units) and their strengths `look(s)` at its start `s`, as
/// much as `fade`; each piece's light weighted by its length over two trail units, so a trail is as bright whatever
/// its points' spacing (at TRUMPET's size and the path's 2 units, the spike's capsules exactly). A piece shows where
/// `keep` holds at its middle.
fn beams(
    arr: &mut Img<f32>,
    pts: &[(f64, f64, f64)],
    sc: f64,
    col: V3,
    fade: f64,
    look: impl Fn(f64) -> (f64, f64, f64),
    keep: impl Fn(f64) -> bool,
) {
    for ab in pts.windows(2) {
        let (a, b) = (ab[0], ab[1]);
        let long = dmath::hypot(b.0 - a.0, b.1 - a.1);
        if !long.is_finite() {
            continue;
        }
        let pieces = (long / (2.0 * sc)).ceil().clamp(1.0, 64.0) as u32;
        let w = long / f64::from(pieces) / (2.0 * sc);
        for q in 0..pieces {
            let (f0, f1) = (f64::from(q) / f64::from(pieces), f64::from(q + 1) / f64::from(pieces));
            let s = a.2 + (b.2 - a.2) * f0;
            if !keep(a.2 + (b.2 - a.2) * (f0 + f1) / 2.0) {
                continue;
            }
            let (thick, halo, core) = look(s);
            let p0 = (a.0 + (b.0 - a.0) * f0, a.1 + (b.1 - a.1) * f0);
            let p1 = (a.0 + (b.0 - a.0) * f1, a.1 + (b.1 - a.1) * f1);
            let r = thick * sc;
            capsule(arr, p0, p1, 1.9 * r, col, halo * fade * w);
            capsule(arr, p0, p1, 0.6 * r, WHITE_HOT, core * fade * w);
        }
    }
}

/// The trail `pts`'s point `s` trail units along it: where it is on the screen and which way the trail runs there (a
/// unit vector; the first segment's before it, the last's past it).
fn at(pts: &[(f64, f64, f64)], s: f64) -> ((f64, f64), (f64, f64)) {
    let k = pts.partition_point(|p| p.2 <= s).clamp(1, pts.len() - 1);
    let (a, b) = (pts[k - 1], pts[k]);
    let u = if b.2 > a.2 {
        ((s - a.2) / (b.2 - a.2)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dmath::hypot(dx, dy);
    let dir = if l > 0.0 { (dx / l, dy / l) } else { (0.0, 0.0) };
    ((a.0 + dx * u, a.1 + dy * u), dir)
}

/// Which way the trail `pts` runs at its `j`th point: a unit vector from the point before it to the point after it
/// (0 where they meet).
fn runs(pts: &[(f64, f64, f64)], j: usize) -> (f64, f64) {
    let (a, b) = (pts[j.saturating_sub(1)], pts[(j + 1).min(pts.len() - 1)]);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dmath::hypot(dx, dy);
    if l > 0.0 { (dx / l, dy / l) } else { (0.0, 0.0) }
}
