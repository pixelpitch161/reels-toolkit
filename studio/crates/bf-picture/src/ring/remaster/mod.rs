//! The remaster (2026-12-24, `docs/studio/2026-12-24-main-event-remaster-design.md`): the Main Event as it was before "The
//! entrance", the same picture part by part, drawn again and finished. The bowl round the ring, the round lamp boards, the
//! sparks from the posts, the health on a scoreboard under the ring, the names on slanted ribbons, the card that breaks.
//!
//! The camera of this arena stands still, so everything that does not move is painted once for a fight.

mod air;
mod boards;
mod card;
mod crowd;
mod hall;
mod letters;
mod mood;
mod panel;
mod score;
mod words;

use super::entrance::people::Heat;
use super::entrance::px::{Layer, Px, clamp01};
use super::state::BallState;
use super::venue::{Kind, Mood};
use super::{PictureCtx, still};
use crate::camera::{Cam, V3};
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::raster::Frame;
use crate::title::TitleCard;
use crate::ui::{AbilityRow, DrawLog, Fighter, Hud, HudPlan};
use hall::Kit;
use mood::Look;

pub(super) use hall::{DIST, PITCH, SY, TARGET};
pub(crate) use letters::{BLOCK_H, block_face, block_letter, block_size};

/// The dark line round everything.
const INK: Px = [22, 14, 30];

/// The bloom's threshold and strength, the grade's contrast and saturation, and how dark the picture's edges and its top
/// are.
pub(super) const BLOOM: (f64, f64) = (222.0, 0.24);
pub(super) const GRADE: (f64, f64) = (0.12, 1.12);
pub(super) const EDGE: (f64, f64) = (0.28, 0.22);

/// How long a special is felt in the hall.
const FLARE: f64 = 1.6;
/// Under this share of its HP a fighter is nearly out, and the hall goes dark.
const LOW: f64 = 0.25;

/// Where the names and the health bars are.
pub(super) fn plan() -> HudPlan {
    score::plan()
}

/// Whether the scoreboard has room for a fighter's name and for the name of its special.
pub fn score_holds(name: &str, special: &str) -> bool {
    score::holds(crate::names::hud(name), special)
}

/// The light of this arena: what the ring is lit with, and what the finished picture goes through.
pub(super) struct Light {
    pub amb: V3,
    pub spot: V3,
    pub beam: f64,
    pub beam_tint: V3,
    pub tint: V3,
}

/// The light of the remaster in `mood`.
pub(super) fn light(mood: Mood) -> Light {
    let look = Look::of(mood);
    Light {
        amb: look.amb,
        spot: look.spot,
        beam: 0.45,
        beam_tint: look.beam,
        tint: look.tint,
    }
}

/// The canvas in `mood` at `(sx, sz)`, without the fighters' own corners.
pub(super) fn print(mood: Mood, sx: f64, sz: f64) -> V3 {
    hall::plain(Look::of(mood), sx, sz)
}

/// A moment as the hall shows it.
struct Now {
    t: f64,
    beat: f64,
    /// Seconds since the K.O.; below zero before it, and again once the fighters go back.
    ko: f64,
    /// Seconds since FIGHT!.
    fought: f64,
    /// Each fighter's share of its HP.
    hp: [f64; 2],
    /// How hard each has just been hit, and how a special of theirs still lights the hall: 1 to 0.
    hit: [f64; 2],
    flare: [f64; 2],
    /// How dark the hall is near the end of the fight.
    low: f64,
    heat: Heat,
}

/// Everything of this arena that is made once for a fight.
pub(super) struct Remaster {
    kit: Kit,
    bowl: Rgb8,
    floor: Layer,
    boards: boards::Boards,
    canvas: Vec<[f32; 3]>,
    posts: [Layer; 4],
    crowd: crowd::Crowd,
    air: air::Air,
    score: score::Score,
    /// The specials: when, and whose.
    specials: Vec<(f64, usize)>,
    moves: Vec<words::Move>,
    words: words::Words,
    card: card::Card,
    /// From when one of them is nearly out.
    t_low: f64,
}

/// The card on its cover frame, before any fight exists: `card` with its opening, for the fighters `names` in their colours.
pub(super) fn cover(mood: Mood, card: TitleCard, names: &[String; 2], col: [V3; 2]) -> Rgb8 {
    let kit = Kit::new(Look::of(mood), card.cloth().0, names, col, 0);
    let own = card::Card::new(&kit, &card);
    let card = card.into_burst();
    let t = card.cover_frame() as f64 / f64::from(card.grid().fps);
    let (mut img, mut log) = (Rgb8::new(W, H, 3), DrawLog::new());
    // (nothing leaps on this frame)
    let now = card::Moment {
        t,
        spots: [((0.0, 0.0), 1.0); 2],
        turn: &|_, _, _| None,
    };
    own.draw(&kit, &card, &mut img, &mut log, &now);
    img
}

impl Remaster {
    /// The hall for the fight of `p`, with its cloth cut from the patterns of `card`.
    pub(super) fn new(p: &PictureCtx, card: &TitleCard) -> Option<Remaster> {
        let v = p.venue.as_ref().filter(|v| v.kind == Kind::Remaster)?;
        let kit = Kit::new(Look::of(v.mood), card.cloth().0, &p.names, p.col, p.win);
        let fx = p.opening.as_ref();
        // the first one who asked sits on the side of the fighter they back
        let first = fx.and_then(|fx| fx.pick()).unwrap_or(0);
        let crowd = crowd::Crowd::new(&kit, fx.map_or(&[], |fx| fx.handles()), first);
        let specials: Vec<(f64, usize)> = p.status.iter().map(|(t, k, _)| (*t, *k)).collect();
        let g = &p.show.grid;
        let ask: Vec<String> = (p.show.cap_comment.first())
            .map_or_else(Vec::new, |c| c.lines.iter().map(|l| l.replace('*', "")).collect());
        let (floor, boards) = hall::floor(&kit);
        // the first blow after which one of them has less than a quarter left
        let t_low = (p.ev_t.iter())
            .copied()
            .filter(|t| (g.t_fight..p.t_ko).contains(t))
            .find(|t| (0..2).any(|k| p.hp_at(k, t + 1e-6) / 100.0 < LOW))
            .unwrap_or(p.t_ko);
        Some(Remaster {
            bowl: hall::bowl(&kit),
            floor,
            boards,
            canvas: hall::canvas(&kit),
            posts: hall::posts(&kit),
            air: air::Air::new(&kit, &crowd, &specials, p.t_ko, g.dur),
            crowd,
            score: score::Score::new(&kit, card),
            specials,
            moves: words::Move::all(p, &kit, card),
            words: words::Words::new(p, &kit, &ask),
            card: card::Card::new(&kit, card),
            t_low,
            kit,
        })
    }

    /// What the hall shows at `t`.
    fn now(&self, p: &PictureCtx, t: f64) -> Now {
        let g = &p.show.grid;
        let ko = if t < g.t_glide { t - p.t_ko } else { -1.0 };
        let since = |k: usize| {
            (self.specials.iter())
                .filter(|m| m.1 == k && m.0 <= t && t < m.0 + FLARE)
                .map(|m| t - m.0)
                .fold(f64::INFINITY, f64::min)
        };
        let since = [since(0), since(1)];
        let last = since[0].min(since[1]);
        let mut energy: f64 = 0.26 + 0.3 * p.arena_fx.fin(t);
        if last < FLARE {
            energy = energy.max(0.75 - 0.3 * last / FLARE);
        }
        if ko >= 0.0 {
            energy = (1.0 - ko / 12.0).max(0.5);
        }
        Now {
            t,
            beat: g.beat,
            ko,
            fought: t - g.t_fight,
            hp: [0, 1].map(|k| p.hp_at(k, t) / 100.0),
            hit: still::hits(p, t),
            flare: since.map(|u| if u < FLARE { 1.0 - u / FLARE } else { 0.0 }),
            low: clamp01((t - self.t_low) / 0.5) * clamp01(1.0 - (t - p.t_ko) / 0.6),
            heat: Heat {
                beat: t / g.beat,
                energy,
                laugh: still::laugh(p, t),
                bow: p.crowd_bow(t),
            },
        }
    }

    /// Everything round the ring at `t`, as `cam` sees it.
    pub(super) fn back(&self, p: &PictureCtx, cam: &Cam, t: f64, fs: &[BallState; 2]) -> Rgb8 {
        let now = self.now(p, t);
        let kit = &self.kit;
        let stir = still::stir(p, t, fs);
        let mut img = self.bowl.clone();
        self.crowd.draw(&mut img, kit, &now, false, &stir);
        air::dim(&mut img, 0, 0.45 * now.low);
        self.air.house(&mut img, kit, &now, false);
        self.air.cameras(&mut img, t, false);
        self.floor.lay(&mut img, (0, 0));
        self.boards.draw(&mut img, kit, &now);
        self.crowd.draw(&mut img, kit, &now, true, &stir);
        air::dim(&mut img, 505, 0.4 * now.low);
        self.air.house(&mut img, kit, &now, true);
        self.air.cameras(&mut img, t, true);
        still::seen(&kit.cam, p, cam, t, &img)
    }

    /// The light in the air, before the picture blooms.
    pub(super) fn beams(&self, p: &PictureCtx, img: &mut Img<f64>, cam: &Cam, t: f64) {
        self.air
            .draw(img, &self.kit, &self.now(p, t), still::shake(&self.kit.cam, cam));
    }

    /// Draws the corner post `corner` with its cushion, moved in the hall by `shift`.
    pub(super) fn post(&self, fr: &mut Frame, cam: &Cam, corner: usize, shift: V3) {
        still::post(&self.kit.cam, &self.posts[corner], fr, cam, corner, shift);
    }

    /// The canvas under `(sx, sz)`.
    pub(super) fn canvas(&self, sx: f64, sz: f64) -> V3 {
        still::canvas(&self.kit.cam, &self.canvas, sx, sz).unwrap_or_else(|| hall::plain(self.kit.look, sx, sz))
    }

    /// What comes down for the winner.
    pub(super) fn fall(&self, p: &PictureCtx, img: &mut Rgb8, t: f64) {
        let ko = t - p.t_ko;
        if ko >= 0.0 {
            let there = clamp01((p.show.grid.t_glide - t) / 0.5);
            let paper = !p.looks[p.win].own_confetti();
            self.air.fall(img, &self.kit, ko, there, paper);
        }
    }

    /// Draws the scoreboard with what it says, and tells where the bars and the rows are.
    pub(super) fn score(
        &self,
        p: &PictureCtx,
        img: &mut Rgb8,
        log: &mut DrawLog,
        t: f64,
        hud: &[Fighter; 2],
        rows: [&[AbilityRow]; 2],
    ) -> Hud {
        let jolts = p.hud_jolts(t);
        let show = p.opening.as_ref().filter(|_| t < p.show.grid.t_glide);
        let says = [0, 1].map(|k| score::Says {
            f: &hud[k],
            rows: rows[k],
            record: show.and_then(|fx| fx.record(k)),
            hop: crate::bold::opening::look::bounce(&p.show.grid, t),
            lit: p.looks[k].hud_name_lit(p, t),
            hp_x: p.hp_x,
            shift: jolts[k],
        });
        self.score
            .draw(&self.kit, (img, log), &self.now(p, t), &says, &|img, part, at| {
                p.looks[1 - at.side].foe_hud(p, img, part, at, t)
            })
    }

    /// The names of the specials, the count, K.O., the winner and the question. `gap`: the letter of a word that a look has
    /// taken.
    pub(super) fn words(
        &self,
        p: &PictureCtx,
        img: &mut Rgb8,
        log: &mut DrawLog,
        t: f64,
        gap: &dyn Fn(&str) -> Option<usize>,
    ) {
        for m in &self.moves {
            m.draw(p, img, log, t);
        }
        self.words.big(p, (img, log), &self.now(p, t), gap("K.O."));
        let g = &p.show.grid;
        if let Some(c) = g.count.iter().rev().find(|c| c.0 <= t) {
            self.words.count(img, log, g, t, gap(c.1));
        }
    }

    /// The card, over everything.
    pub(super) fn card(&self, p: &PictureCtx, title: &TitleCard, img: &mut Rgb8, log: &mut DrawLog, t: f64) {
        let cam = p.camera(t);
        let now = card::Moment {
            t,
            spots: [0, 1].map(|k| p.ball_on_screen(&cam, &p.fighter(k, t))),
            turn: &|k, r, by| Some(p.sprite(k, r, p.view[k].0 + by, p.view[k].2)),
        };
        self.card.draw(&self.kit, title, img, log, &now);
    }

    /// Where letter `i` of the count that is up at `t` stands.
    pub(super) fn count_letter(&self, g: &bf_core::grid::Grid, t: f64, i: usize) -> Option<((f64, f64), f64)> {
        self.words.count_letter(g, t, i)
    }

    /// The box of the K.O.'s ribbon.
    pub(super) fn ko_box(&self) -> (f64, f64, f64, f64) {
        self.words.ko_box()
    }

    /// Where letter `i` of K.O. stands.
    pub(super) fn ko_letter(&self, i: usize) -> Option<((f64, f64), f64)> {
        self.words.ko_letter(i)
    }

    /// The boxes of the ribbons that are there at `t`.
    pub(super) fn ribbons(&self, t: f64) -> Vec<(f64, f64, f64, f64)> {
        self.moves.iter().filter_map(|m| m.place(t)).collect()
    }
}
