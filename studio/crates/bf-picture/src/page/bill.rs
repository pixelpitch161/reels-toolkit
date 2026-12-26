//! The fight bill (r10 3.1 and 3.8, the better version's Task "the screen"): the first thing anybody sees of a Bar
//! Fight. A torn page of music lies on the counter with both sides' colours spilled over it up to a double bar line
//! that leans a little, BAR FIGHT over its upper edge in red poster letters, both teams' balls big on it with their
//! names over them, numbered in turn order along a dotted line, and VS on a splat of red where they meet.
//!
//! - It stands clean and complete on frame 0, the video's cover ([`Bill::show`]). Through bar 1 the music plays it:
//!   each ball jumps on its note, wet ink runs out from it and the line is inked on to the next; then the two sides pull
//!   back and go for each other: glass bangs on glass as VS slams on beat 3, and once more on beat 4 ([`lunge`]).
//! - A quarter of a beat after beat 4 it is torn along its bar line ([`Bill::tear`]): the halves fly apart, and the
//!   balls drop to their places on the page. It has gone when turn 1 starts to aim, on bar 2's one.
//! - The video's last bar is the next fight's bill, still empty ([`Bill::next`]): two dotted circles with a question
//!   mark in each. Over its last beat the inks run out, the balls drop on and the title falls, to hit on frame 0: the
//!   video does not end, it starts the next fight.
//! - Each side's record, its wins and losses, stands on a slip under its name ([`Record`]), where the fight file has them.
//! - A fight somebody asked for has their comment on a slip of paper over its foot ([`Asked`]), so whoever sees it knows
//!   that asking works.
//!
//! What does not move is painted once and kept ([`Painted`]); the rest is drawn on the finished frame.

use std::sync::OnceLock;

use bf_barfight::time::ko_turns;
use bf_barfight::{Match, Side};
use bf_core::dmath;
use bf_core::roster::team_name;

use super::cards::{FILLS_AT, OpeningTimes};
use super::glass::Drink;
use super::letters::{Poster, TITLE_RED};
use super::lit::vnoise;
use super::paint::{self, CREAM, Glass, INK, Ink, Layer, Letters, PAPER, RED, Stand, disc, dither, fat, mix, over};
use super::paper::clef_strokes;
use super::photo::ask;
use super::{BarArt, BarPicture, RequestArt, balls, camera};
use crate::bold::opening;
use crate::bold::px::{self, Surface};
use crate::camera::V3;
use crate::config::{SAFE, W, ease, lerp, ss};
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

/// The bill's edges: its left, top, right and foot; where four balls a side need its foot; how many degrees it lies
/// turned with the clock, about which point.
const EDGES: [f64; 4] = [7.0, 120.0, 353.0, 470.0];
const LONG_FOOT: f64 = 490.0;
const LIES: (f64, (f64, f64)) = (1.2, (180.0, 300.0));
/// The part of the frame the kept pictures of it take, with its shadow.
const REACH: [i32; 4] = [0, 96, W as i32, 532];
/// The staves printed on it: the rows of their first lines, how far their five lines are apart, how strong their ink
/// and the clefs' is, and the column of a clef's stem.
const STAVES: ([f64; 3], f64, f64, f64, f64) = ([150.0, 280.0, 410.0], 10.0, 0.52, 0.55, 27.0);
/// The double bar line the two colours meet at: its column on the row 330, and how far it leans back for a row down.
const SEAM: (f64, f64, f64) = (179.0, 330.0, -0.05);
/// The paper left bare along the bar line, and how much more or less where the ink ran.
const BARE: (f64, f64) = (9.0, 8.0);
/// The cream of the paper's torn edges.
const TORN: V3 = [250.0, 238.0, 210.0];
/// The light on the bill: full within the first radius round its middle, down by the third over the second, and warm.
const LIGHT: ((f64, f64), (f64, f64, f64), V3) = ((180.0, 290.0), (110.0, 190.0, 0.42), [1.05, 1.0, 0.92]);

/// How the balls stand on the bill, by how many a side has.
struct Plan {
    /// A ball's glass's radius and its ring's width.
    r: f64,
    ring: f64,
    /// Side A's column and side B's.
    columns: [f64; 2],
    /// The rows: the opening side's balls' and the other side's.
    rows: [&'static [f64]; 2],
    /// VS's middle.
    vs: (f64, f64),
}

/// The plans for one ball a side to four. One a side: the opening side's ball stands over the other's, which has VS's
/// middle a little nearer its own side ([`Bill::new`] mirrors the plan where side B opens).
const PLANS: [Plan; 4] = [
    Plan {
        r: 54.0,
        ring: 9.0,
        columns: [92.0, 266.0],
        rows: [&[272.0], &[398.0]],
        vs: (196.0, 322.0),
    },
    Plan {
        r: 45.0,
        ring: 7.0,
        columns: [84.0, 276.0],
        rows: [&[262.0, 392.0], &[262.0, 392.0]],
        vs: (180.0, 327.0),
    },
    Plan {
        r: 36.0,
        ring: 5.0,
        columns: [84.0, 276.0],
        rows: [&[240.0, 329.0, 418.0], &[240.0, 329.0, 418.0]],
        vs: (180.0, 331.0),
    },
    Plan {
        r: 26.0,
        ring: 4.0,
        columns: [84.0, 276.0],
        rows: [&[228.0, 299.0, 370.0, 441.0], &[228.0, 299.0, 370.0, 441.0]],
        vs: (180.0, 334.0),
    },
];
/// The same with somebody's comment on the bill's foot, by how many balls a side has: a ball's glass's radius, the rows
/// (one a side: the opening side's ball's and the other's), and VS's row.
const WITH_COMMENT: [(f64, &[f64], f64); 4] = [
    (45.0, &[256.0, 370.0], 306.0),
    (38.0, &[246.0, 354.0], 302.0),
    (28.0, &[228.0, 300.0, 372.0], 300.0),
    (21.0, &[224.0, 281.0, 338.0, 395.0], 308.0),
];
/// The slip with the comment: its box, how far in its letters stand, the rows of its three lines from its top, and how
/// many letters a line holds.
const ASKED: ([i32; 4], i32, [i32; 3], usize) = ([20, 436, 296, 498], 10, [7, 24, 41], 21);
/// What it says where nobody wrote more than a name.
const ASKED_ONLY: &str = "ASKED FOR THIS FIGHT";

/// The slip with a side's record: its height, how far under the name it hangs, how much wider than its letters it is, and
/// the inks of the wins, the dash, the losses and a side's NEW. The lowest the bill's foot goes to make room for it, and
/// the lowest a ball stands over somebody's comment.
const RECORD: (i32, f64, i32) = (20, 7.0, 12);
const RECORD_INKS: [V3; 4] = [[14.0, 122.0, 52.0], INK, [198.0, 20.0, 26.0], [168.0, 92.0, 0.0]];
const LOWEST: (f64, f64) = (512.0, 434.0);

/// The title, and its middle.
const TITLE: Poster = Poster {
    size: 66.0,
    wide: 0.80,
    gap: 3,
    arc: 0.0,
    depth: 4,
    turn: -0.045,
    tones: TITLE_RED,
};
const TITLE_AT: (f64, f64) = (180.0, 132.0);
/// The names: the row of their top; the least room between the two; how far down a second line of big letters goes,
/// and with it all that stands under the names.
const NAMES_Y: f64 = 170.0;
const NAMES_APART: i32 = 12;
const SECOND_LINE: f64 = 22.0;
/// VS: its letters' size, its splat's radius and how far the splat opens when it slams.
const VS_SIZE: u32 = 8;
const SPLAT_R: f64 = 43.0;
const OPENED: f64 = 1.38;
/// How the two sides go for each other, on VS and on the beat after it ([`lunge`]): how far a ball comes, by how many a side has
/// (as far as the glass of the other side, coming too); how long before the beat it pulls back, how long before it strikes,
/// and how far back it goes, a share of that way; and how long it takes home again. Times in beats.
const LUNGE: [f64; 4] = [42.0, 41.0, 54.0, 62.0];
const PULLS: (f64, f64, f64) = (0.45, 0.14, 0.30);
const HOME: f64 = 0.24;
/// How high a ball jumps on its own note, in pixels, and for how long, in beats.
const JUMPS: (f64, f64) = (15.0, 0.42);
/// What flies where they bang: how far out of VS's middle it starts and how far it comes, how many drops a side, and for how
/// long, in beats.
const BANG: ((f64, f64), u64, f64) = ((46.0, 128.0), 9, 0.42);
/// The splat's red and its shadow's.
const SPLAT: (V3, V3) = ([198.0, 20.0, 26.0], [60.0, 8.0, 14.0]);
/// A number's box, and how far out from its ball's middle it stands, of the ball's whole reach, across and up.
const NUMBER: ((usize, usize), (f64, f64)) = ((17, 20), (0.80, 0.74));
/// The empty bill's two circles: their middles, their radius, how many dots each has and the question marks' size.
const EMPTY: ([(f64, f64); 2], f64, u32, u32) = ([(96.0, 290.0), (264.0, 290.0)], 68.0, 34, 13);

/// How far over its place on the photo the ask's mat lies on the empty bill, and in how many beats it slides away as
/// the bill fills up.
const ASK_UP: i32 = 16;
const ASK_GOES: f64 = 0.35;

/// How the tearing goes, in beats: how long the halves fly, and when after the tear the balls start to drop and how
/// long they take.
const HALVES_FLY: f64 = 0.7;
/// How bright the page is that the halves bare, as they begin to fly, and over how many rows that shadow ends: the lamp comes
/// to it as they go, for so much lit paper bared in a frame or two would be a flash.
const SHADED: (f64, f64) = (0.55, 30.0);
const BALLS_DROP: (f64, f64) = (0.04, 0.55);
/// From when until when in its fall a ball's glass fills with its side's soda.
const POURED: (f64, f64) = (0.25, 0.85);
/// How many beats after the tear the balls have all landed and the halves have gone.
pub(super) const TORN_AFTER: f64 = 0.7;
/// How many seconds the next bill takes to push the last picture up and out.
const PUSHED_IN: f64 = 0.42;
/// How bright it is as it comes, how bright while it lies there empty, and in how many seconds the lamp comes to it: it is a
/// bright sheet after a dark picture. Over the last beat it rises to the light of frame 0.
const LAMP_COMES: (f64, f64, f64) = (0.42, 0.80, 0.9);
/// What is left of each channel where there is no light at all: cream paper that only darkens turns olive.
const SHADE: V3 = [0.22, 0.0, 0.34];
/// How much of the last beat the inks take to run over it, and in how many steps their way is kept ([`Painted::runs`]).
const RUNS: (f64, usize) = (0.72, 32);

/// A ball on the bill.
struct Spot {
    /// The ball, and its side.
    ball: usize,
    side: Side,
    /// Its middle.
    at: (f64, f64),
    /// Whether its number stands under its middle (VS is over it).
    low: bool,
    /// When the music plays its note.
    note: f64,
}

/// A side's name as the bill writes it: its lines, each with the size of its letters, the middle of its top and its
/// row.
struct Name {
    lines: Vec<(String, u32, (f64, f64))>,
}

/// A side's record on its slip: its wins and losses in words ("7-2", or NEW), and where the slip hangs, the middle of its
/// top.
struct Record {
    words: String,
    at: (f64, f64),
}

/// The fight bill of one match.
pub(super) struct Bill {
    /// The balls in turn order.
    spots: Vec<Spot>,
    r: f64,
    ring: f64,
    vs_at: (f64, f64),
    /// When the music plays VS.
    vs: f64,
    names: [Name; 2],
    records: Vec<Record>,
    inks: [Ink; 2],
    asked: Option<Asked>,
    foot: f64,
    /// Whether the balls wear their numbers.
    numbered: bool,
    painted: OnceLock<Painted>,
    /// The last frame before the last bar, which the next bill pushes out of the picture.
    before: OnceLock<Rgb8>,
}

/// What of the bill is painted once.
struct Painted {
    /// The bill with both colours on it, and still bare: with its edge and its shadow.
    full: Layer,
    bare: Layer,
    /// For each pixel of them how far the ink of its side has to run to reach it, and how much further or less it
    /// runs there.
    way: Vec<(f32, f32)>,
    /// How far the inks have run ([`Bill::run_out`]) where they cover none of the paper, one [`RUNS`] step of it more, and so
    /// on to all of it.
    runs: Vec<f32>,
    /// The title and the names, and the boxes they take.
    words: Layer,
    words_on: Vec<([i32; 4], String)>,
    /// The splat under VS, opened.
    splat: Img<u8>,
    /// The two halves it is torn into, with all that is printed on it.
    halves: [Layer; 2],
}

impl Painted {
    /// How far the inks have run where they cover the part `part` (0 to 1) of the paper that they will: so they take as much
    /// more of it in every frame, wherever the balls lie.
    fn ran(&self, part: f64) -> f64 {
        let at = part.clamp(0.0, 1.0) * RUNS.1 as f64;
        let i = (at as usize).min(RUNS.1 - 1);
        lerp(f64::from(self.runs[i]), f64::from(self.runs[i + 1]), at - i as f64)
    }
}

impl Bill {
    /// The bill of the match `m` drawn with `art`.
    pub(super) fn new(m: &Match, art: &BarArt) -> Bill {
        let team = |side: Side| {
            let mut balls: Vec<usize> = (0..m.balls.len()).filter(|&i| m.balls[i].side == side).collect();
            balls.sort_by_key(|&i| m.balls[i].idx);
            balls
        };
        let teams = [team(Side::A), team(Side::B)];
        let n = teams[0].len().max(teams[1].len()).clamp(1, PLANS.len());
        let plan = &PLANS[n - 1];
        let times = OpeningTimes::straight(u8::try_from(n).unwrap_or(u8::MAX), m.clock.bar);
        let given = art.opening.as_ref();
        let note = |k: usize| given.and_then(|o| o.notes.get(k)).or(times.notes.get(k)).copied();
        let titled = [0, 1].map(|s| team_name(&opening::clean(&art.names[s], 40), teams[s].len()));
        let light = Ink::of(art.colors);
        let (names, down) = named([&titled[0], &titled[1]], plan.columns);
        // one a side: where side B opens the plan is seen in a mirror, so the opening side's ball stands on top
        let mirrored = n == 1 && m.opener == Side::B;
        let flip = |x: f64| if mirrored { W as f64 - x } else { x };
        let asked = art.request.as_ref().and_then(Asked::of);
        let (with_r, with_rows, with_vs) = WITH_COMMENT[n - 1];
        let (r, vs_y) = if asked.is_some() {
            (with_r, with_vs)
        } else {
            (plan.r, plan.vs.1)
        };
        let records = Record::of(art.request.as_ref(), &names);
        let mut vs_at = (flip(plan.vs.0), vs_y + down);
        let mut spots: Vec<Spot> = (0..2 * n)
            .filter_map(|k| {
                let side = if k % 2 == 0 { m.opener } else { m.opener.other() };
                let ball = *teams[side.index()].get(k / 2)?;
                let row = match (&asked, n) {
                    (Some(_), 1) => with_rows[k],
                    (Some(_), _) => with_rows[k / 2],
                    _ => plan.rows[k % 2][k / 2],
                };
                let x = if n == 1 {
                    flip(plan.columns[k])
                } else {
                    plan.columns[side.index()]
                };
                Some(Spot {
                    ball,
                    side,
                    at: (x, row + down),
                    low: n == 1 && k == 1,
                    note: note(k).unwrap_or(times.vs),
                })
            })
            .collect();
        let mut foot = if n == 4 { LONG_FOOT } else { EDGES[3] } + down;
        let mut r = r;
        if let Some(hang) = records.iter().map(|rec| rec.at.1).reduce(f64::max) {
            // the balls go down until the slips are clear of them and their numbers, and closer together where the paper
            // ends
            let whole = r + 4.0 + plan.ring;
            let ((_, high), (_, up)) = NUMBER;
            let over = whole.max(up * whole + high as f64 / 2.0 + 2.0);
            let rows = |f: fn(f64, f64) -> f64, from: f64| spots.iter().map(|s| s.at.1).fold(from, f);
            let (top, last) = (rows(f64::min, f64::INFINITY) - over, rows(f64::max, 0.0) + whole);
            let more = (hang + f64::from(RECORD.0) + 3.0 - top).max(0.0);
            let lowest = if asked.is_some() {
                LOWEST.1
            } else {
                LOWEST.0 - (foot - last)
            };
            let k = ((lowest - top - more) / (last - top)).min(1.0);
            let moved = |y: f64| top + more + (y - top) * k;
            vs_at.1 = moved(vs_at.1);
            for spot in &mut spots {
                spot.at.1 = moved(spot.at.1);
            }
            r = (whole * k - 4.0 - plan.ring).floor();
            foot = (foot + more).min(LOWEST.0);
        }
        Bill {
            spots,
            r,
            ring: plan.ring,
            vs_at,
            vs: given.map_or(times.vs, |o| o.vs),
            names,
            records,
            inks: light,
            asked,
            foot,
            numbered: ko_turns(&m.clock).len() > 1,
            painted: OnceLock::new(),
            before: OnceLock::new(),
        }
    }

    fn painted(&self) -> &Painted {
        self.painted.get_or_init(|| self.paint())
    }

    /// A ball of the bill's own size, `k` times as big, `glow` brighter.
    fn glass<'a>(&self, pic: &'a BarPicture, spot: &Spot, k: f64, glow: f64) -> Glass<'a> {
        Glass {
            sprites: &pic.art.sprites[spot.side.index()],
            ink: self.inks[spot.side.index()],
            r: self.r * k,
            ring: (self.ring * k).round(),
            bright: 1.0 + 0.5 * glow,
            out: false,
        }
    }

    /// The bill through bar 1, until it is torn, at `t`: standing whole on frame 0, then played by the music.
    pub(super) fn show(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        let p = self.painted();
        let beat = pic.m.clock.bar / 4.0;
        let four = 3.0 * beat;
        let playing = t > 0.0;
        // how long ago the note `at` was played: never on the cover
        let since = |at: f64| if playing { t - at } else { -1.0 };
        let (uv, u4) = (since(self.vs), since(four));
        // VS swells before its beat, slams, opens its splat, and punches once more on beat 4
        let swell = 0.26 * beat;
        let grow = match uv {
            u if u4 >= 0.0 => 1.0 + 0.12 * dmath::exp(-u4 / 0.06) + 0.45 * dmath::exp(-u / 0.035),
            u if (-swell..0.0).contains(&u) && playing => 1.0 + 0.45 * dmath::pow((u + swell) / swell, 0.6),
            u if u >= 0.0 => 1.0 + 0.45 * dmath::exp(-u / 0.035),
            _ => 1.0,
        };
        let open = if uv >= 0.0 { lerp(1.0, OPENED, uv / 0.05) } else { 1.0 };
        // both sides go for each other on VS and on beat 4
        let goes = if playing {
            lunge((t - self.vs) / beat) + lunge((t - four) / beat)
        } else {
            0.0
        };
        let far = LUNGE[(self.spots.len() / 2).clamp(1, LUNGE.len()) - 1] * goes;
        // where each ball is off its place: that way, and up on its own note
        let off_by = |spot: &Spot| {
            let (dx, dy) = if self.spots.len() == 2 {
                (self.vs_at.0 - spot.at.0, self.vs_at.1 - spot.at.1)
            } else {
                (self.vs_at.0 - spot.at.0, 0.0)
            };
            let long = dmath::hypot(dx, dy).max(1.0);
            let u = since(spot.note) / (JUMPS.1 * beat);
            let up = if (0.0..1.0).contains(&u) {
                JUMPS.0 * dmath::sin(u * dmath::PI)
            } else {
                0.0
            };
            (far * dx / long, far * dy / long - up)
        };
        p.full.lay(img, (0, 0), 1.0);
        self.order(img, if playing { self.played(t) } else { f64::INFINITY });
        self.splat(img, open.min(OPENED), 1.0);
        for (i, spot) in self.spots.iter().enumerate() {
            let u = since(spot.note);
            let (k, glow) = struck(u);
            let ink = &self.inks[spot.side.index()];
            let whole = self.glass(pic, spot, 1.0, 0.0).reach();
            if (0.0..0.30).contains(&u) {
                // a ring of wet ink runs out from it, with drops
                let q = u / 0.30;
                let far = whole * (1.05 + 0.75 * q);
                let (m, n) = paint::ring(far, far + 7.0 * (1.0 - q) + 1.5);
                let at = (spot.at.0 as i32 - n, spot.at.1 as i32 - n);
                over(img, &m, at, ink.light, (1.0 - q) * 0.95);
                paint::drops(
                    img,
                    spot.at,
                    ink.col,
                    (far * 0.98, 4.0 * (1.0 - q) + 0.6),
                    10,
                    40 + i as u64,
                );
            }
            let (dx, dy) = off_by(spot);
            let high = (-dy).max(0.0) + 0.3 * far.abs();
            let off = (5.0 + high * 0.5 + (k - 1.0) * 12.0, 8.0 + high + (k - 1.0) * 20.0);
            let at = (spot.at.0 + dx, spot.at.1 + dy);
            self.glass(pic, spot, k, glow).draw(img, at, off, 0.5);
        }
        // what splashes out where glass bangs on glass
        for (n, u) in [uv, u4].into_iter().enumerate() {
            let ((from, to), drops, long) = BANG;
            let q = u / (long * beat);
            if (0.0..1.0).contains(&q) {
                for (i, ink) in self.inks.iter().enumerate() {
                    let out = lerp(from, to, 1.0 - (1.0 - q) * (1.0 - q));
                    let dice = 70 + 2 * n as u64 + i as u64;
                    paint::drops(img, self.vs_at, ink.light, (out, 6.5 * (1.0 - q) + 0.8), drops, dice);
                }
            }
        }
        self.letters(img, log, grow);
        p.words.lay(img, (0, 0), 1.0);
        for (on, word) in &p.words_on {
            note(log, *on, word);
        }
        for (i, spot) in self.spots.iter().enumerate() {
            let u = since(spot.note);
            let punch = if (0.0..0.3).contains(&u) {
                0.6 * dmath::exp(-u / 0.06)
            } else {
                0.0
            };
            self.number(img, log, spot, i, 1.0 + punch, off_by(spot));
        }
        // the title hit on frame 0, each note shakes it a little, VS hard
        let notes = self
            .spots
            .iter()
            .enumerate()
            .map(|(i, s)| (since(s.note), 1.6, i as u64));
        let (dx, dy) = [(since(0.0), 4.0, 0), (uv, 8.0, 2), (u4, 9.0, 3)]
            .into_iter()
            .chain(notes)
            .map(|(u, amp, dice)| paint::shake(u, amp, dice))
            .fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        paint::jolt(img, (dx.round() as i32, dy.round() as i32));
    }

    /// The bill torn along its bar line at `t`: its halves flying apart, and over them the balls dropping to their
    /// places on the page as the camera `view` shows it.
    pub(super) fn tear(&self, img: &mut Rgb8, pic: &BarPicture, t: f64, view: (f64, f64, f64)) {
        let beat = pic.m.clock.bar / 4.0;
        let u = (t - pic.screen.times.tears) / beat;
        let v = u / HALVES_FLY;
        if v < 1.0 {
            let (k, soft) = SHADED;
            dim(
                img,
                (EDGES[1] - soft / 2.0, self.foot + soft / 2.0),
                soft,
                lerp(k, 1.0, v),
            );
            for (half, way) in self.painted().halves.iter().zip([-1.0, 1.0]) {
                fly(img, half, way, v);
            }
        }
        let (from, long) = BALLS_DROP;
        let fall = ((u - from) / long).clamp(0.0, 1.0);
        let e = 1.0 - dmath::pow(1.0 - fall, 2.2);
        let up = dmath::sin(dmath::PI * e);
        for (i, spot) in self.spots.iter().enumerate() {
            let b = &pic.m.balls[spot.ball];
            let page = camera::to_screen(view, b.x, b.y);
            let at = (
                lerp(spot.at.0, page.0, e),
                lerp(spot.at.1, page.1, e) - 46.0 * up * (0.5 + 0.09 * i as f64),
            );
            let (off, dark) = ((4.0 + 10.0 * up, 6.0 + 22.0 * up), 0.5);
            let on_paper = self.glass(pic, spot, 1.0, 0.0);
            if fall <= 0.0 {
                on_paper.draw(img, at, off, dark);
                continue;
            }
            // in the air it is the page's own glass, and its soda shoots up in it: full, and still slopping, as it lands
            let r = lerp(on_paper.reach(), balls::drawn_r(view.2), e);
            paint::soft_disc(img, (at.0 + off.0, at.1 + off.1), r, 4.0, dark);
            let full = ease((fall - POURED.0) / (POURED.1 - POURED.0));
            let drink = Drink {
                tilt: 0.5 * (1.0 - fall) * if spot.side == Side::A { 1.0 } else { -1.0 },
                wave: lerp(3.5, 1.0, fall),
                bubbles: 9,
                ..Drink::still(full)
            };
            paint::page_glass(img, pic, spot.side, (at, r), drink, t);
        }
    }

    /// The next fight's bill at `u` seconds into the video's last bar, over the room as the opening shows it: it pushes
    /// the last picture up and out, lies there empty with its two question marks hopping, and over the last beat fills
    /// up into this video's own first frame.
    pub(super) fn next(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, u: f64) {
        let p = self.painted();
        let beat = pic.m.clock.bar / 4.0;
        let b = u / beat;
        let fill = b - FILLS_AT;
        let (comes, lies, long) = LAMP_COMES;
        let light = lerp(lerp(comes, lies, ss(0.0, long, u)), 1.0, fill.max(0.0));
        p.bare.lay(img, (0, 0), 1.0);
        if fill > 0.0 {
            self.run_out(img, p.ran(fill / RUNS.0));
        }
        dim(img, (0.0, img.h as f64), 1e-3, light);
        if fill > 0.0 {
            self.fill(img, log, pic, fill);
        } else {
            self.empty(img, log, b);
        }
        if u < PUSHED_IN {
            let before = self.before.get_or_init(|| pic.before_last_bar());
            // (slow at both ends: it is a bright sheet and comes over a dark picture)
            let up = (ss(0.0, PUSHED_IN, u) * img.h as f64).round() as usize;
            let new = std::mem::replace(img, before.clone());
            let cut = 3 * W * up;
            img.data.copy_within(cut.., 0);
            let end = img.data.len() - cut;
            img.data[end..].copy_from_slice(&new.data[..cut]);
            // nothing on a picture that slides can be read, nor is it meant to be
            log.clear();
        }
    }

    /// The empty bill's two places at beat `b` of the last bar: the left question mark hops on beat 2, the right one on
    /// beat 3.
    fn empty(&self, img: &mut Rgb8, log: &mut DrawLog, b: f64) {
        let (places, r, dots, size) = EMPTY;
        for (k, (x, y)) in places.into_iter().enumerate() {
            for i in 0..dots {
                let w = f64::from(i) / f64::from(dots) * 2.0 * dmath::PI + b * 0.12;
                let (m, n) = disc(2.9);
                let at = (x + r * dmath::cos(w), y + r * dmath::sin(w));
                over(img, &m, (at.0.round() as i32 - n, at.1.round() as i32 - n), INK, 1.0);
            }
            let hop = b - 1.0 - k as f64;
            let hop = if (0.0..0.5).contains(&hop) {
                9.0 * dmath::sin(hop / 0.5 * dmath::PI)
            } else {
                0.0
            };
            let mark = Letters {
                face: (RED, [150.0, 14.0, 20.0]),
                ink: 3,
                drop: Some(((3, 5), INK)),
                ..Letters::plain(size, RED)
            };
            let on = mark.write(img, "?", (x, y - hop), Stand::Middle, 1.0);
            note(log, on, "?");
        }
        let vs = (W as f64 / 2.0, places[0].1);
        self.splat_at(img, vs, 0.8, 1.0);
        vs_letters(img, log, vs, 6, 1.0);
        ask(img, log, ASK_UP, 0);
    }

    /// What comes onto the empty bill over the last beat, `fill` of it gone, as the inks run out over it from the balls'
    /// places ([`Bill::run_out`]): the balls drop into them, the words come and the title falls.
    fn fill(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, fill: f64) {
        if fill > 0.8 {
            self.order(img, f64::INFINITY);
        }
        self.splat(img, 1.0, 1.0);
        for (i, spot) in self.spots.iter().enumerate() {
            let v = ((fill - 0.06 * i as f64) / 0.42).min(1.0);
            if v > 0.0 {
                let up = 60.0 * (1.0 - v);
                let k = 1.0 + 1.1 * dmath::pow(1.0 - v, 1.6);
                let at = (spot.at.0, spot.at.1 - 0.6 * up);
                self.glass(pic, spot, k, 0.0)
                    .draw(img, at, (5.0 + 0.4 * up, 8.0 + up), 0.5);
            }
        }
        self.letters(img, log, 1.0);
        if fill > 0.72 {
            self.names(img);
            if let Some(asked) = &self.asked {
                asked.lay(img);
            }
            for (i, spot) in self.spots.iter().enumerate() {
                self.number(img, log, spot, i, 1.0, (0.0, 0.0));
            }
        }
        let v = ((fill - 0.62) / 0.38).min(1.0);
        if v > 0.0 {
            let title = Poster {
                size: TITLE.size * (1.0 + 1.3 * dmath::pow(1.0 - v, 1.2)),
                ..TITLE
            };
            let at = (TITLE_AT.0, TITLE_AT.1 - 20.0 * (1.0 - v));
            title.write(img, "BAR FIGHT", at, (2.2 * v).min(1.0));
        }
        let gone = fill / ASK_GOES;
        if gone < 1.0 {
            ask(img, log, ASK_UP, -((330.0 * gone * gone).round() as i32));
        }
    }

    /// How far along the turn order the music has played at `t`: 1.5 is halfway from the second ball to the third.
    fn played(&self, t: f64) -> f64 {
        let notes: Vec<f64> = self.spots.iter().map(|s| s.note).chain([self.vs]).collect();
        (notes.windows(2).enumerate())
            .filter(|(_, w)| t >= w[0])
            .map(|(i, w)| i as f64 + ((t - w[0]) / (w[1] - w[0]).max(1e-6)).min(1.0))
            .next_back()
            .unwrap_or(0.0)
    }

    /// The turn order: a dotted line from ball to ball, thin, and inked on a cream edge as far as `played`. It stops
    /// short of the balls and of VS.
    fn order<S: Surface + ?Sized>(&self, s: &mut S, played: f64) {
        let whole = self.r + 4.0 + self.ring + 3.0;
        for (i, two) in self.spots.windows(2).enumerate() {
            let (p, q) = (two[0].at, two[1].at);
            let long = dmath::hypot(q.0 - p.0, q.1 - p.1);
            let n = (long / 10.0).floor().max(1.0);
            for j in 0..=n as u32 {
                let k = f64::from(j) / n;
                let (x, y) = (lerp(p.0, q.0, k), lerp(p.1, q.1, k));
                let off = ((x - self.vs_at.0) / 60.0, (y - self.vs_at.1) / 40.0);
                if k * long < whole || (1.0 - k) * long < whole || off.0 * off.0 + off.1 * off.1 < 1.0 {
                    continue;
                }
                let on = i as f64 + k <= played;
                let (m, n) = disc(if on { 2.8 } else { 1.6 });
                let at = (x.round() as i32 - n, y.round() as i32 - n);
                if on {
                    over(s, &fat(&m, 1), (at.0 - 1, at.1 - 1), CREAM, 1.0);
                }
                over(s, &m, at, INK, if on { 1.0 } else { 0.55 });
            }
        }
    }

    /// The red splat under VS, `open` as big as it was thrown, at strength `a`.
    fn splat<S: Surface + ?Sized>(&self, s: &mut S, open: f64, a: f64) {
        self.splat_at(s, self.vs_at, open, a);
    }

    /// The splat with its middle at `c`.
    fn splat_at<S: Surface + ?Sized>(&self, s: &mut S, c: (f64, f64), open: f64, a: f64) {
        let kept;
        let m = if open >= OPENED {
            &self.painted().splat
        } else {
            kept = paint::grown(&self.painted().splat, open / OPENED);
            &kept
        };
        lay_splat(s, m, c, a);
    }

    /// VS's letters, `grow` times their size.
    fn letters<S: Surface + ?Sized>(&self, s: &mut S, log: &mut DrawLog, grow: f64) {
        vs_letters(s, log, self.vs_at, VS_SIZE, grow);
    }

    /// Ball `i`'s number in the turn order in its cream box on the ball's inner corner, `punch` times its size, `by` pixels
    /// off its place with its ball; none where only one turn can end the match, for then the order says who wins.
    fn number(&self, img: &mut Rgb8, log: &mut DrawLog, spot: &Spot, i: usize, punch: f64, by: (f64, f64)) {
        if !self.numbered {
            return;
        }
        let ((w, h), (across, up)) = NUMBER;
        let whole = self.r + 4.0 + self.ring;
        let inner = if spot.at.0 < W as f64 / 2.0 { 1.0 } else { -1.0 };
        let c = (
            spot.at.0 + inner * whole * across + by.0,
            spot.at.1 + if spot.low { whole * up } else { -whole * up } + by.1,
        );
        let card = paint::grown(&paint::slab(w, h, &[]), punch);
        let at = (
            (c.0 - card.w as f64 / 2.0).round() as i32,
            (c.1 - card.h as f64 / 2.0).round() as i32,
        );
        paint::shadow(img, &card, at, (2, 3), 1, 0.5);
        over(img, &fat(&card, 2), (at.0 - 2, at.1 - 2), INK, 1.0);
        over(img, &card, at, [255.0, 246.0, 224.0], 1.0);
        let digit = Letters {
            grow: punch,
            ..Letters::plain(2, INK)
        };
        let text = (i + 1).to_string();
        digit.write(img, &text, (c.0 + 0.5, c.1 + 0.5), Stand::Middle, 1.0);
        note(
            log,
            [at.0 - 2, at.1 - 2, at.0 + card.w as i32 + 2, at.1 + card.h as i32 + 2],
            &text,
        );
    }

    /// The names of the two sides, each over its balls.
    fn names<S: Surface + ?Sized>(&self, s: &mut S) -> Vec<([i32; 4], String)> {
        let mut on = Vec::new();
        for (name, ink) in self.names.iter().zip(&self.inks) {
            for (line, size, at) in &name.lines {
                let big = *size > 2;
                let letters = Letters {
                    face: ([255.0, 252.0, 240.0], ink.light),
                    ink: if big { 3 } else { 2 },
                    drop: Some(((0, if big { 3 } else { 2 }), INK)),
                    ..Letters::plain(*size, CREAM)
                };
                on.push((letters.write(s, line, *at, Stand::Top, 1.0), line.clone()));
            }
        }
        on
    }

    /// The inks as far as they have run out from the balls' places, `ran` of the way: over the bare bill.
    fn run_out(&self, img: &mut Rgb8, ran: f64) {
        let p = self.painted();
        let [x0, y0, x1, y1] = REACH;
        let ran = ran as f32;
        for (i, &(far, more)) in p.way.iter().enumerate() {
            let w = (x1 - x0) as usize;
            let (x, y) = (x0 + (i % w) as i32, y0 + (i / w) as i32);
            // how far behind the ink's edge the pixel is; the edge itself is darkest, as wet ink's is
            let d = ran * runs_to(more) - far;
            let ink = p.full.read(x, y);
            if d > 0.0 && ink[3] > 0.0 && y < y1 {
                let k = 1.0 - 0.40 * dmath::exp(f64::from(-d / 3.2)) as f32;
                let col = [ink[0], ink[1], ink[2]].map(|v| f64::from(v * k));
                img.mix(x, y, col, f64::from(ink[3]));
            }
        }
    }

    /// Paints what is kept.
    fn paint(&self) -> Painted {
        let (full, bare, way) = self.sheet();
        let mut words = Layer::new(REACH);
        let mut words_on = vec![(
            TITLE.write(&mut words, "BAR FIGHT", TITLE_AT, 1.0),
            "BAR FIGHT".to_string(),
        )];
        words_on.extend(self.names(&mut words));
        words_on.extend(self.records.iter().map(|rec| rec.lay(&mut words)));
        words_on.extend(self.asked.iter().flat_map(|asked| asked.lay(&mut words)));
        let splat = splat(SPLAT_R * OPENED, 33, 15, 9);
        // the halves carry all that is printed on the bill
        let mut whole = full.clone();
        self.order(&mut whole, f64::INFINITY);
        lay_splat(&mut whole, &splat, self.vs_at, 1.0);
        vs_letters(&mut whole, &mut DrawLog::new(), self.vs_at, VS_SIZE, 1.0);
        TITLE.write(&mut whole, "BAR FIGHT", TITLE_AT, 1.0);
        self.names(&mut whole);
        for rec in &self.records {
            rec.lay(&mut whole);
        }
        if let Some(asked) = &self.asked {
            asked.lay(&mut whole);
        }
        // (sorted, the pixels say how far the inks have to run for any part of them)
        let mut reached: Vec<f32> = (way.iter().filter(|(far, _)| far.is_finite()))
            .map(|&(far, more)| far / runs_to(more))
            .collect();
        reached.sort_by(f32::total_cmp);
        let runs = (0..RUNS.1).map(|i| reached.get(i * reached.len() / RUNS.1).copied().unwrap_or(1.0));
        let runs = runs.chain([1.0]).collect();
        Painted {
            runs,
            halves: [torn(&whole, -1.0), torn(&whole, 1.0)],
            full,
            bare,
            way,
            words,
            words_on,
            splat,
        }
    }

    /// The sheet itself, with both colours and bare, lying on the counter in its light with its edge and its shadow; and
    /// how far each pixel's ink has to run ([`Painted::way`]).
    fn sheet(&self) -> (Layer, Layer, Vec<(f32, f32)>) {
        let (deg, (ox, oy)) = LIES;
        let (c, s) = (dmath::cos(deg.to_radians()), dmath::sin(deg.to_radians()));
        let flat = |x: f64, y: f64| {
            let (dx, dy) = (x - ox, y - oy);
            (ox + dx * c + dy * s, oy - dx * s + dy * c)
        };
        let [x0, y0, x1, y1] = REACH;
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let clefs = clefs();
        // the paper's ragged shape
        let edge = |u: f64, v: f64| {
            let n = (vnoise(u / 9.0, v / 9.0, 41) - 0.5) * 7.0 + (vnoise(u / 3.0, v / 3.0, 42) - 0.5) * 4.0;
            (u - EDGES[0] - n)
                .min(EDGES[2] + n - u)
                .min(v - EDGES[1] - n)
                .min(self.foot + n - v)
        };
        let mut shape: Img<u8> = Img::new(w, h, 1);
        for y in 0..h {
            for x in 0..w {
                let (u, v) = flat(f64::from(x0) + x as f64, f64::from(y0) + y as f64);
                shape.row_mut(y)[x] = u8::from(edge(u, v) > 0.0);
            }
        }
        let mut lies = Layer::new(REACH);
        paint::shadow(&mut lies, &shape, (x0, y0), (3, 7), 5, 0.72);
        over(&mut lies, &fat(&shape, 1), (x0 - 1, y0 - 1), INK, 1.0);
        let (mut full, mut bare) = (lies.clone(), lies);
        let mut way = Vec::with_capacity(w * h);
        let flung = self.flung();
        for y in 0..h {
            for x in 0..w {
                let (sx, sy) = (x0 + x as i32, y0 + y as i32);
                let (u, v) = flat(f64::from(sx), f64::from(sy));
                if shape.row(y)[x] == 0 {
                    way.push((f32::INFINITY, 0.0));
                    continue;
                }
                let light = lamplight(f64::from(sx), f64::from(sy));
                let lay = |on: &mut Layer, col: V3| {
                    let col = [0, 1, 2].map(|k| dither(col[k] * light[k], sx, sy));
                    on.mix(sx, sy, col, 1.0);
                };
                if edge(u, v) < 2.0 {
                    lay(&mut full, TORN);
                    lay(&mut bare, TORN);
                    way.push((f32::INFINITY, 0.0));
                    continue;
                }
                let (big, small) = (
                    vnoise(u / 46.0, v / 46.0, 23) - 0.5,
                    vnoise(u / 11.0, v / 11.0, 24) - 0.5,
                );
                let fine = vnoise(u / 4.0, v / 4.0, 25) - 0.5;
                let paper = printed(u, v, &clefs);
                let line = bar_line(u, v);
                // the seam the colours meet at, and how far inside its own colour the pixel is
                let seam = seam(v) - 3.0 + 20.0 * big + 13.0 * small + 5.0 * fine;
                let bare_by = BARE.0 + BARE.1 * small;
                let side = usize::from(u > seam);
                let d = (u - seam).abs() - bare_by;
                let mut col = paper;
                if d > 0.0 {
                    col = spilled(paper, &self.inks[side], side, d, (u, v), small, (sx, sy));
                }
                if let Some(ink) = flung.iter().find(|f| f.holds(u, v)) {
                    col = ink.col;
                }
                lay(&mut full, if line { mix(col, INK, 0.94) } else { col });
                lay(&mut bare, if line { mix(paper, INK, 0.94) } else { paper });
                let near = (self.spots.iter())
                    .filter(|s| s.side.index() == side)
                    .map(|s| dmath::hypot(f64::from(sx) - s.at.0, f64::from(sy) - s.at.1))
                    .fold(f64::INFINITY, f64::min);
                way.push(((near - 26.0 * small) as f32, big as f32));
            }
        }
        (full, bare, way)
    }

    /// The drops each side's ink flung over the bar line onto the other's.
    fn flung(&self) -> Vec<Drop> {
        (0..52)
            .map(|k: u64| {
                let roll = |n: u64| px::rnd(0xB177 + k, n);
                let side = (k % 2) as usize;
                let y = lerp(EDGES[1] + 8.0, self.foot - 8.0, roll(0));
                let toward = if side == 0 { 1.0 } else { -1.0 };
                Drop {
                    at: (seam(y) + toward * (6.0 + roll(1) * roll(1) * 46.0), y),
                    r: 0.8 + roll(2) * roll(2) * 4.2,
                    col: self.inks[side].col.map(|c| c * 0.86),
                }
            })
            .collect()
    }
}

/// A drop of ink on the bill.
struct Drop {
    at: (f64, f64),
    r: f64,
    col: V3,
}

impl Drop {
    fn holds(&self, u: f64, v: f64) -> bool {
        let (x, y) = (u - self.at.0, v - self.at.1);
        x * x + y * y <= self.r * self.r
    }
}

/// How a ball struck by its note `u` seconds ago looks: how many times its size it is, and how much it glows.
fn struck(u: f64) -> (f64, f64) {
    if (0.0..0.34).contains(&u) {
        (1.0 + 0.26 * dmath::exp(-u / 0.075), (1.0 - u / 0.16).max(0.0))
    } else {
        (1.0, 0.0)
    }
}

/// How far a ball that goes for the other side is on its way `u` beats after the beat it bangs on: below 0 while it pulls
/// back, 1 as it bangs, 0 at home.
fn lunge(u: f64) -> f64 {
    let (pulls, strikes, back) = PULLS;
    if u < -strikes {
        -back * ss(-pulls, -strikes - 0.06, u)
    } else if u < 0.0 {
        let q = 1.0 + u / strikes;
        lerp(-back, 1.0, q * q)
    } else {
        1.0 - ease(u / HOME)
    }
}

/// The column of the double bar line on the bill's row `v`.
fn seam(v: f64) -> f64 {
    let (x, row, lean) = SEAM;
    x + (v - row) * lean
}

/// Whether the double bar line, a thin one and a thick one, is printed at the bill's point (`u`, `v`): worn in places.
fn bar_line(u: f64, v: f64) -> bool {
    let d = u - seam(v);
    let on = (d > -7.0 && d < -4.0) || (d > 0.0 && d < 8.0);
    on && vnoise(u / 3.0, v / 3.0, 12) > 0.12
}

/// The bare paper's colour at the bill's point (`u`, `v`), with its staves and its clefs.
fn printed(u: f64, v: f64, clefs: &Img<u8>) -> V3 {
    let (tops, gap, staff, clef, _) = STAVES;
    let tone = (0.965 + 0.07 * vnoise(u / 42.0, v / 42.0, 3)) * (0.985 + 0.03 * vnoise(u / 5.0, v / 5.0, 4));
    let speck = if px::rnd((v.floor() * 401.0 + u.floor()) as u64, 5) > 0.985 {
        0.93
    } else {
        1.0
    };
    let mut col = PAPER.map(|c| c * tone * speck);
    let on_staff = |top: &f64| {
        let k = ((v - top) / gap).round();
        (0.0..=4.0).contains(&k) && (v - top - k * gap).abs() < 0.5
    };
    if (10.0..350.0).contains(&u) && tops.iter().any(on_staff) {
        col = mix(col, INK, staff);
    }
    let (x, y) = (u.round().max(0.0) as usize, v.round().max(0.0) as usize);
    if x < clefs.w && y < clefs.h && clefs.row(y)[x] != 0 {
        col = mix(col, INK, clef);
    }
    col
}

/// The clefs of the bill's staves as a mask of the frame's rows, a few columns wide.
fn clefs() -> Img<u8> {
    let (tops, gap, _, _, stem) = STAVES;
    let mut m: Img<u8> = Img::new(56, 640, 1);
    for top in tops {
        for [x, y, half] in clef_strokes() {
            let (cx, cy, r) = (stem + x * gap, top + 3.0 * gap + y * gap, (half * gap).max(0.8));
            for py in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
                for px in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                    let near = dmath::hypot(f64::from(px) - cx, f64::from(py) - cy) <= r;
                    if near && px >= 0 && (px as usize) < m.w && py >= 0 && (py as usize) < m.h {
                        m.row_mut(py as usize)[px as usize] = 1;
                    }
                }
            }
        }
    }
    m
}

/// The colour of the paper `paper` under the spilled ink `ink` of the side `side`, `d` pixels inside its edge, at the
/// bill's point `at`: the page shows through it, it gathers at its wet edge, and it lies in clouds. `small` is the
/// noise its edge runs by, `on` the frame's pixel.
fn spilled(paper: V3, ink: &Ink, side: usize, d: f64, at: (f64, f64), small: f64, on: (i32, i32)) -> V3 {
    let cloud = vnoise(at.0 / 60.0, at.1 / 60.0, 33 + side as u64) - 0.5;
    let bloom = 1.06 * (0.90 + 0.22 * cloud + 0.10 * small) * (1.0 - 0.40 * dmath::exp(-d / 3.2));
    let stripe = ink.stripe(on.0, on.1);
    let share = ink.col.map(|c| c / 255.0);
    // a dark ink would swallow the page: more of its own colour lies on top
    let own = if 0.3 * share[0] + 0.59 * share[1] + 0.11 * share[2] > 0.5 {
        0.10
    } else {
        0.20
    };
    let wet = [0, 1, 2].map(|k| (paper[k] * (share[k] * bloom).min(1.1) + ink.col[k] * own) * stripe);
    // its very edge is a little soft
    mix(paper, wet, (d / 1.2).min(1.0))
}

/// How far from the balls' places an ink that has run all its way is, where it runs `more` further or less than elsewhere.
fn runs_to(more: f32) -> f32 {
    320.0 + 60.0 * more
}

/// Dims the frame to `k` of its light between the rows `rows`, less and less over the last `soft` of them at either end; what
/// is dark there is the room's violet ([`SHADE`]).
fn dim(img: &mut Rgb8, rows: (f64, f64), soft: f64, k: f64) {
    for y in 0..img.h {
        let into = (y as f64 + 0.5 - rows.0).min(rows.1 - y as f64 - 0.5) / soft;
        let k = lerp(1.0, k, into.clamp(0.0, 1.0));
        if k < 1.0 {
            let light = SHADE.map(|c| lerp(c, 1.0, k));
            for px in img.row_mut(y).as_chunks_mut::<3>().0 {
                *px = [0, 1, 2].map(|c| (f64::from(px[c]) * light[c]).round() as u8);
            }
        }
    }
}

/// How much of its light the bill has at the frame's point (`x`, `y`), a channel each.
fn lamplight(x: f64, y: f64) -> V3 {
    let ((cx, cy), (whole, far, down), warm) = LIGHT;
    let q = dmath::hypot(x - cx, (y - cy) * 0.9);
    let k = 1.06 - down * ((q - whole) / far).clamp(0.0, 1.0);
    warm.map(|c| c * k)
}

/// A splat of ink as a mask: `spikes` spikes of its own round a blob, and `drops` drops flung off it, `dice` its own.
fn splat(r: f64, dice: u64, spikes: u64, drops: u64) -> Img<u8> {
    let n = (r * 2.0) as i32;
    let side = (2 * n + 1) as usize;
    let roll = |k: u64| px::rnd(dice, k);
    let turn = 2.0 * dmath::PI;
    let spikes: Vec<(f64, f64, f64)> = (0..spikes)
        .map(|k| {
            (
                roll(3 * k) * turn,
                0.08 + 0.16 * roll(3 * k + 1),
                r * (0.15 + 0.55 * roll(3 * k + 2)),
            )
        })
        .collect();
    let drops: Vec<(f64, f64, f64)> = (0..drops)
        .map(|k| {
            let (way, off, size) = (roll(900 + 3 * k) * turn, roll(901 + 3 * k), roll(902 + 3 * k));
            let far = r * (1.05 + 0.8 * off);
            (far * dmath::cos(way), far * dmath::sin(way), r * (0.03 + 0.09 * size))
        })
        .collect();
    let mut m: Img<u8> = Img::new(side, side, 1);
    for (i, o) in m.data.iter_mut().enumerate() {
        let (x, y) = ((i % side) as f64 - f64::from(n), (i / side) as f64 - f64::from(n));
        let (d, way) = (dmath::hypot(x, y), dmath::atan2(y, x));
        let far = (spikes.iter())
            .map(|&(a, wide, long)| {
                let off = (way - a + 1.5 * turn).rem_euclid(turn) - 0.5 * turn;
                0.72 * r + long * dmath::pow((1.0 - off.abs() / wide).max(0.0), 1.3)
            })
            .fold(0.72 * r, f64::max);
        let dropped = |&(dx, dy, q): &(f64, f64, f64)| (x - dx) * (x - dx) + (y - dy) * (y - dy) <= q * q + 0.6;
        *o = u8::from(d <= far || drops.iter().any(dropped));
    }
    m
}

/// Lays the splat `m` with its middle at `c`, on its own shadow, at strength `a`.
fn lay_splat<S: Surface + ?Sized>(s: &mut S, m: &Img<u8>, c: (f64, f64), a: f64) {
    let at = (
        c.0.round() as i32 - (m.w / 2) as i32,
        c.1.round() as i32 - (m.h / 2) as i32,
    );
    let (red, dark) = SPLAT;
    over(s, m, (at.0 + 2, at.1 + 4), dark, 0.8 * a);
    for y in 0..m.h {
        for (x, _) in m.row(y).iter().enumerate().filter(|&(_, &on)| on != 0) {
            let k = 0.88 + 0.22 * vnoise(x as f64 / 5.0, y as f64 / 5.0, 3);
            s.mix(at.0 + x as i32, at.1 + y as i32, red.map(|c| c * k), a);
        }
    }
}

/// VS in letters of `size` pixels a pixel with its middle at `c`, `grow` times that, filed in `log`.
fn vs_letters<S: Surface + ?Sized>(s: &mut S, log: &mut DrawLog, c: (f64, f64), size: u32, grow: f64) {
    let letters = Letters {
        tall: false,
        size,
        face: ([255.0, 252.0, 238.0], [255.0, 216.0, 154.0]),
        ink: 3,
        drop: Some(((3, 5), INK)),
        turn: -6.0,
        grow,
    };
    let on = letters.write(s, "VS", c, Stand::Middle, 1.0);
    note(log, on, "VS");
}

/// The half of the whole bill `whole` on the side `way` (-1 left, 1 right) of its torn bar line, with a torn edge of
/// bare paper along it and its own shadow.
fn torn(whole: &Layer, way: f64) -> Layer {
    let [x0, y0, x1, y1] = REACH;
    let rip = |x: i32, y: i32| {
        let (x, y) = (f64::from(x), f64::from(y));
        let ragged = (vnoise(x / 9.0, y / 9.0, 9) - 0.5) * 16.0 + (vnoise(x / 3.0, y / 3.0, 10) - 0.5) * 6.0;
        x - seam(y) - ragged
    };
    let mut shape: Img<u8> = Img::new((x1 - x0) as usize, (y1 - y0) as usize, 1);
    for y in y0..y1 {
        for x in x0..x1 {
            let on = whole.read(x, y)[3] > 0.99 && rip(x, y) * way > 0.0;
            shape.row_mut((y - y0) as usize)[(x - x0) as usize] = u8::from(on);
        }
    }
    let mut half = Layer::new(REACH);
    paint::shadow(&mut half, &shape, (x0, y0), (4, 14), 7, 0.6);
    for y in y0..y1 {
        for x in x0..x1 {
            if shape.row((y - y0) as usize)[(x - x0) as usize] != 0 {
                let p = whole.read(x, y);
                let edge = rip(x, y).abs() < 4.5;
                let col = if edge {
                    [250.0, 240.0, 216.0]
                } else {
                    [p[0], p[1], p[2]].map(f64::from)
                };
                half.mix(x, y, col, 1.0);
            }
        }
    }
    half
}

/// Lays a torn half of the bill on the frame, `v` of its flight gone, flung to the side `way` and turning about its
/// foot.
fn fly(img: &mut Rgb8, half: &Layer, way: f64, v: f64) {
    let by = (
        // (nearly as fast at first as at last, and just out as it ends: so much paper leaving in one frame would be a
        // flash)
        way * (10.0 + 230.0 * dmath::pow(v, 1.2)),
        if way < 0.0 { -26.0 * v } else { 15.6 * v },
    );
    let about = (W as f64 / 2.0 + 90.0 * way, 560.0);
    half.lay_turned(img, about, by, (way * 13.0 * v).to_radians(), 1.0);
}

/// The sides' `names` over their `columns`, and how far down they push what stands under them. Both are in 21 pixel
/// letters, as long as the two have room beside each other in the safe zone: side A's from its left edge at the
/// furthest, side B's up to its right. Where they have none, a name of two words goes on two lines; and where that does
/// not help, the longer name is in 14 pixel letters, on two lines, and last both are.
fn named(names: [&str; 2], columns: [f64; 2]) -> ([Name; 2], f64) {
    let one = |name: &str| vec![name.to_string()];
    let long = usize::from(opening::width(names[1], 3) > opening::width(names[0], 3));
    let two = names.map(broken);
    let ways = [
        ([one(names[0]), one(names[1])], [3, 3]),
        (pick(long, two[long].clone(), one(names[1 - long])), [3, 3]),
        ([two[0].clone(), two[1].clone()], [3, 3]),
        (pick(long, two[long].clone(), one(names[1 - long])), sizes(long)),
        ([two[0].clone(), two[1].clone()], sizes(long)),
        ([two[0].clone(), two[1].clone()], [2, 2]),
    ];
    let widest = |lines: &[String], size: u32| lines.iter().map(|l| opening::width(l, size)).max().unwrap_or(0);
    let room = SAFE.2 - SAFE.0 - 2 * 3;
    let fits = |(lines, size): &&([Vec<String>; 2], [u32; 2])| {
        widest(&lines[0], size[0]) + widest(&lines[1], size[1]) + NAMES_APART <= room
    };
    let last = ways.len() - 1;
    let (lines, size) = ways.iter().find(fits).unwrap_or(&ways[last]);
    // two lines of big letters push the balls down; two of small ones fit in the room of one of big ones and a little
    let down = if [0, 1].iter().any(|&s| lines[s].len() > 1 && size[s] == 3) {
        SECOND_LINE
    } else {
        0.0
    };
    let names = [0, 1].map(|s| {
        let half = f64::from(widest(&lines[s], size[s])) / 2.0 + 3.0;
        let x = if s == 0 {
            columns[0].max(f64::from(SAFE.0) + half)
        } else {
            columns[1].min(f64::from(SAFE.2) - half)
        };
        let step = if size[s] == 3 { 25.0 } else { 18.0 };
        // a lone line stands on the lower one's row where the other name has two
        let tall = step * (lines[s].len() - 1) as f64 + 7.0 * f64::from(size[s]);
        let top = match (down > 0.0, lines[s].len()) {
            (true, 1) => NAMES_Y + 25.0 + 21.0 - tall,
            (false, 2) => NAMES_Y - 6.0,
            (false, _) => NAMES_Y + (21.0 - tall) / 2.0,
            _ => NAMES_Y,
        };
        let line = |(i, line): (usize, &String)| (line.clone(), size[s], (x, top + step * i as f64));
        Name {
            lines: lines[s].iter().enumerate().map(line).collect(),
        }
    });
    (names, down)
}

/// The longer name's lines in its place and the other's in the other.
fn pick(long: usize, longer: Vec<String>, other: Vec<String>) -> [Vec<String>; 2] {
    if long == 0 { [longer, other] } else { [other, longer] }
}

/// The longer name's letters small, the other's big.
fn sizes(long: usize) -> [u32; 2] {
    if long == 0 { [2, 3] } else { [3, 2] }
}

/// A name on two lines, broken at the space that leaves them the shortest (SUB-CONTRABASS SAX, too long for that, in
/// the middle of its first word, as it is said); a name of one word on one.
fn broken(name: &str) -> Vec<String> {
    const LONGEST: &str = "SUB-CONTRA";
    let cut = match name.strip_prefix(LONGEST) {
        Some(_) => Some((LONGEST.len(), LONGEST.len())),
        None => (name.match_indices(' '))
            .map(|(at, _)| (at, at + 1))
            .min_by_key(|&(a, b)| a.max(name.len() - b)),
    };
    match cut {
        Some((a, b)) => vec![name[..a].to_string(), name[b..].to_string()],
        None => vec![name.to_string()],
    }
}

impl Record {
    /// Both sides' records in the opening `fx`, each to hang under its side's name; none where it has none.
    fn of(fx: Option<&RequestArt>, names: &[Name; 2]) -> Vec<Record> {
        let Some(words) = fx.and_then(|fx| Some([fx.record(0)?, fx.record(1)?])) else {
            return Vec::new();
        };
        // both on one row, under the name that ends lower
        let ends = |name: &Name| {
            name.lines
                .last()
                .map_or(NAMES_Y, |(_, size, at)| at.1 + 7.0 * f64::from(*size))
        };
        let y = ends(&names[0]).max(ends(&names[1])) + RECORD.1;
        (words.into_iter().zip(names))
            .map(|(words, name)| Record {
                words,
                at: (name.lines.first().map_or(0.0, |l| l.2.0), y),
            })
            .collect()
    }

    /// Paints the slip in its place on `s`, and says where it is.
    fn lay<S: Surface + ?Sized>(&self, s: &mut S) -> ([i32; 4], String) {
        let (h, _, more) = RECORD;
        let slip = paint::slab((opening::width(&self.words, 2) + more) as usize, h as usize, &[3, 1, 1]);
        let (x0, y0) = (
            (self.at.0 - slip.w as f64 / 2.0).round() as i32,
            self.at.1.round() as i32,
        );
        paint::shadow(s, &slip, (x0, y0), (2, 3), 1, 0.5);
        over(s, &fat(&slip, 2), (x0 - 2, y0 - 2), INK, 1.0);
        over(s, &slip, (x0, y0), paint::SLIP, 1.0);
        let [won, dash, lost, new] = RECORD_INKS;
        let mut x = x0 + more / 2;
        let parts = match self.words.split_once('-') {
            Some((wins, losses)) => vec![(wins, won), ("-", dash), (losses, lost)],
            None => vec![(self.words.as_str(), new)],
        };
        for (part, ink) in parts {
            Letters::plain(2, ink).write(s, part, (f64::from(x), f64::from(y0 + 3)), Stand::Left, 1.0);
            x += opening::width(part, 2) + 2;
        }
        let on = [x0 - 2, y0 - 2, x0 + slip.w as i32 + 2, y0 + h + 2];
        (on, self.words.clone())
    }
}

/// The comment that asked for this fight, as its slip says it: who wrote it, and what, on two lines at the most.
struct Asked {
    who: String,
    said: Vec<String>,
}

impl Asked {
    /// The comment of the request `fx`; `None` where nobody asked.
    fn of(fx: &RequestArt) -> Option<Asked> {
        let ([x0, _, x1, _], pad, _, letters) = ASKED;
        let (who, _) = opening::fit(&opening::clean(fx.handle()?, 40), x1 - x0 - 2 * pad, &[2]);
        let said = if fx.comment().is_empty() {
            ASKED_ONLY
        } else {
            fx.comment()
        };
        Some(Asked {
            who,
            said: two_lines(said, letters),
        })
    }

    /// Paints the slip in its place on `s`, and says where its words are.
    fn lay<S: Surface + ?Sized>(&self, s: &mut S) -> Vec<([i32; 4], String)> {
        let ([x0, y0, x1, y1], pad, rows, _) = ASKED;
        let slip = paint::slab((x1 - x0) as usize, (y1 - y0) as usize, &[5, 3, 2, 1, 1]);
        paint::shadow(s, &slip, (x0, y0), (3, 6), 3, 0.6);
        over(s, &fat(&slip, 2), (x0 - 2, y0 - 2), INK, 1.0);
        for y in 0..slip.h as i32 {
            for (x, _) in slip.row(y as usize).iter().enumerate().filter(|&(_, &on)| on != 0) {
                let paper = 0.95 + 0.08 * vnoise(x as f64 / 6.0, f64::from(y) / 6.0, 5);
                s.mix(x0 + x as i32, y0 + y, paint::SLIP.map(|v| (v * paper).min(255.0)), 1.0);
            }
        }
        let lines = [(&self.who, RED)]
            .into_iter()
            .chain(self.said.iter().map(|line| (line, INK)));
        (lines.zip(rows))
            .map(|((line, col), row)| {
                let at = (f64::from(x0 + pad), f64::from(y0 + row));
                (
                    Letters::plain(2, col).write(s, line, at, Stand::Left, 1.0),
                    line.clone(),
                )
            })
            .collect()
    }
}

/// `words` on two lines of `letters` letters at the most, cut after the last whole word that fits with "...".
fn two_lines(words: &str, letters: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![String::new()];
    for word in words.split_whitespace() {
        let last = lines.len() - 1;
        let line = &lines[last];
        let room = if line.is_empty() { 0 } else { line.chars().count() + 1 };
        if room + word.chars().count() <= letters {
            if room > 0 {
                lines[last].push(' ');
            }
            lines[last].push_str(word);
        } else if last == 0 && room > 0 {
            lines.push(word.chars().take(letters).collect());
        } else {
            // no room for this one: what is there ends in "...", without its last words where that needs their room
            let line = &mut lines[last];
            while line.chars().count() + 3 > letters {
                let cut = line
                    .rfind(' ')
                    .unwrap_or_else(|| line.char_indices().nth(letters - 3).map_or(0, |(i, _)| i));
                line.truncate(cut);
            }
            line.push_str("...");
            break;
        }
    }
    lines
}

/// Files the word `word` in `log`, its letters with their ink on the box `on`.
fn note(log: &mut DrawLog, [x0, y0, x1, y1]: [i32; 4], word: &str) {
    log.note(x0, y0, x1, y1, Kind::Label, word);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A comment stands on two lines of 21 letters at the most, broken at its spaces, and one too long for that ends in
    /// "..." after a whole word.
    #[test]
    fn a_comment_fits_its_slip() {
        let on = |words: &str| two_lines(words, ASKED.3).join("|");
        assert_eq!(on("TUBA VS TRUMPET"), "TUBA VS TRUMPET");
        assert_eq!(
            on("3 TRUMPETS VS 3 TUBAS PLEASE MY DIRECTOR NEEDS IT"),
            "3 TRUMPETS VS 3 TUBAS|PLEASE MY DIRECTOR..."
        );
        assert_eq!(
            on("FLUTE VS CLARINET, WHO WINS THIS ONE??"),
            "FLUTE VS CLARINET,|WHO WINS THIS ONE??"
        );
        for words in [
            "PLEEEEEEEEEEEEEEEEEEEEEEEEEEEEASE",
            "A PLEEEEEEEEEEEEEEEEEEEEEEEEEEEEASE DO",
            "ONE TWO THREE FOUR FIVE SIX SEVEN EIGHT NINE",
        ] {
            let lines = two_lines(words, ASKED.3);
            assert!(
                lines.len() <= 2 && lines.iter().all(|l| l.chars().count() <= ASKED.3),
                "{lines:?}"
            );
        }
    }

    /// Both sides' records stand under their names: each whole on its slip inside the safe zone, on no other words and on
    /// no ball with its ring and number, from one ball a side to four, asked for and not; and a fight file without records
    /// has the bill it had.
    #[test]
    fn both_records_stand_under_the_names() {
        use super::super::tests::{MATCHES, art, request_art};
        use crate::config::safe_overshoot;
        for (k, asked) in [0, 2, 3, 13, 58].into_iter().flat_map(|k| [(k, false), (k, true)]) {
            let bill = |records: Option<Vec<[u32; 2]>>| {
                let mut a = if asked { request_art(30) } else { art(30) };
                let mut opening = bf_core::fightfile::Opening::default();
                if asked {
                    opening.requested_by = vec!["@bandkid_22".to_string()];
                    opening.comment = "flute vs clarinet, who wins this one??".to_string();
                }
                opening.records = records;
                a.request = Some(RequestArt::new(&opening, &a.names, a.colors.map(|c| c.map(f64::from))));
                Bill::new(&MATCHES[k], &a)
            };
            let with = bill(Some(vec![[12, 4], [0, 0]]));
            let words = with.paint();
            let find = |w: &str| {
                let of = words.words_on.iter().find(|(_, info)| info == w);
                of.unwrap_or_else(|| panic!("no {w} on the bill of {k}")).0
            };
            for slip in [find("12-4"), find("NEW")] {
                assert_eq!(safe_overshoot(slip[0], slip[1], slip[2], slip[3]), 0, "{k}: {slip:?}");
                for (b, info) in &words.words_on {
                    let meets = slip[0] < b[2] && b[0] < slip[2] && slip[1] < b[3] && b[1] < slip[3];
                    assert!(!meets || *b == slip, "{k}, asked {asked}: {slip:?} on {info} {b:?}");
                }
                for spot in &with.spots {
                    let near = (
                        spot.at.0.clamp(f64::from(slip[0]), f64::from(slip[2])),
                        spot.at.1.clamp(f64::from(slip[1]), f64::from(slip[3])),
                    );
                    let off = dmath::hypot(spot.at.0 - near.0, spot.at.1 - near.1);
                    assert!(
                        off > with.r + 4.0,
                        "{k}, asked {asked}: {slip:?} on the ball at {:?}",
                        spot.at
                    );
                }
            }
            let without = bill(None);
            assert!(without.records.is_empty() && without.r >= with.r && without.foot <= with.foot);
        }
    }
}
