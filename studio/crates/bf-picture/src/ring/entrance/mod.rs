//! The Main Event, "The entrance" (2026-12-23, `docs/studio/2026-12-23-main-event-entrance-design.md`): each fighter owns
//! half of the building. Their entrance and their way down to the ring, their cloth, their boards and their crowd, and
//! their half burns brighter while they are ahead.
//!
//! The camera of this arena stands still ([`home`]), so everything that does not move is painted once for a fight.
#![allow(dead_code)]

mod cloth;
mod gates;
mod hall;
mod letters;
mod mood;
mod people;
mod px;
mod show;
mod signs;

use bf_core::dmath;

use super::PictureCtx;
use super::state::BallState;
use super::venue::{Kind, Mood};
use crate::camera::{Cam, V3};
use crate::config::{H, W};
use crate::bold::shared::{BannerAt, banner_words};
use crate::img::{Img, Rgb8};
use crate::raster::Frame;
use crate::scene::{self, AP};
use crate::title::TitleCard;
use crate::ui::{AbilityRow, DrawLog, Fighter, Hud, HudPlan, Kind as NoteKind};
use hall::{Hall, Held, Kit, Now};
use mood::Look;
use people::{Heat, Seat, Stir};
use px::{Px, Smoke, WI, light_of, ramp_of, tinted};
use show::Jet;
use signs::{Drop, Says};

pub(super) use hall::{DIST, PITCH, SY, TARGET};
pub(crate) use letters::{name_letter, name_letter_w, name_step};
pub(crate) use signs::sign_lean;

/// The rows a hit's number may stand in: under the signs, down to the foot of the safe zone.
pub(crate) const NUMBER_ROOM: (f64, f64) = (signs::FACE.1 as f64 + 2.0, 498.0);

/// Where the names and the health bars are.
pub(super) fn plan() -> HudPlan {
    signs::plan()
}

/// The light of this arena: what the ring is lit with, and what the finished picture goes through.
pub(super) struct Light {
    pub amb: V3,
    pub sky: V3,
    pub spot: V3,
    pub beam: f64,
    pub beam_tint: V3,
}

/// The light of the Main Event in `mood`.
pub(super) fn light(mood: Mood) -> Light {
    let look = Look::of(mood);
    Light {
        amb: look.amb,
        sky: [0.08, 0.06, 0.12],
        spot: look.spot,
        beam: 0.6,
        beam_tint: look.beam,
    }
}

/// The bloom's threshold and strength, and the grade's contrast and saturation.
pub(super) const BLOOM: (f64, f64) = (214.0, 0.24);
pub(super) const GRADE: (f64, f64) = (0.10, 1.10);

/// A colour as the finished picture shows it, for what is drawn after the grade.
fn graded(c: V3) -> Px {
    let (contrast, sat) = GRADE;
    let x = c.map(|v| {
        let c = (v / 255.0).clamp(0.0, 1.0);
        c + contrast * (c * c * (3.0 - 2.0 * c) - c)
    });
    let grey = (x[0] + x[1] + x[2]) / 3.0;
    x.map(|v| ((grey + (v - grey) * sat).clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The colour of a pixel of a sprite.
fn u8s(p: &[u8]) -> Px {
    [p[0], p[1], p[2]]
}

/// The canvas of the Main Event in `mood` at `(sx, sz)`, without the fighters' own corners.
pub(super) fn print(mood: Mood, sx: f64, sz: f64) -> V3 {
    hall::print(Look::of(mood), sx, sz)
}

/// A fighter's special: when, whose, its name.
#[derive(Clone, Debug)]
struct Move {
    t: f64,
    k: usize,
    name: String,
}

/// How long a special lights its fighter's half up.
const FLARE: f64 = 1.6;
/// From when after the K.O. the whole hall is the winner's.
const WON: f64 = 1.3;
/// Under this share of its HP a fighter's half has tired lamps.
const LOW: f64 = 0.25;
/// No half of the hall is ever darker than this while the fight runs, so its crowd and its cloth always show.
const DARKEST: f64 = 0.5;

/// Everything of this arena that is made once for a fight.
pub(super) struct Entrance {
    kit: Kit,
    hall: Hall,
    /// The canvas as the camera at rest sees it, one colour a pixel.
    canvas: Vec<[f32; 3]>,
    moves: Vec<Move>,
    held: Vec<(usize, Held)>,
    /// The cloths with the specials' names, in time order.
    drops: Vec<Drop>,
}

impl Entrance {
    /// The hall for the fight of `p`, with its cloth cut from the patterns of `card`.
    pub(super) fn new(p: &PictureCtx, card: &TitleCard) -> Option<Entrance> {
        let v = p.venue.as_ref().filter(|v| v.kind == Kind::Main)?;
        let look = Look::of(v.mood);
        let own: [Px; 2] = p.col.map(|c| c.map(|v| v.clamp(0.0, 255.0) as u8));
        let (panels, balls) = card.cloth();
        let kit = Kit {
            look,
            cloth: [0, 1].map(|k| cloth::Cloth::new(k, &panels[k], &balls[k])),
            ramp: own.map(|c| ramp_of(tinted(c))),
            col: own,
            light: own.map(light_of),
            tint: own.map(tinted),
            win: p.win,
            names: [0, 1].map(|k| crate::names::drawn(&p.names[k]).to_uppercase()),
            smoke: [
                Smoke::new(3, [(40, 14, 1.0), (18, 7, 0.55), (7, 3, 0.25)]),
                Smoke::new(8, [(60, 7, 1.0), (22, 5, 0.55), (9, 3, 0.25)]),
                Smoke::new(5, [(9, 9, 1.0), (5, 5, 0.55), (3, 3, 0.25)]),
            ],
            cam: hall::home(),
        };
        let hall = Hall::new(&kit);
        let canvas = canvas_seen(&kit);
        let moves = (p.status.iter())
            .map(|(t, k, name)| Move {
                t: *t,
                k: *k,
                name: name.clone(),
            })
            .collect();
        let drops = drops(p, &kit, card);
        Some(Entrance {
            hall,
            canvas,
            moves,
            held: Vec::new(),
            drops,
            kit,
        })
    }

    /// Draws the two signs with what they say, and tells where the bars and the rows are.
    pub(super) fn signs(
        &self,
        p: &PictureCtx,
        img: &mut Rgb8,
        log: &mut DrawLog,
        t: f64,
        hud: &[Fighter; 2],
        rows: [&[AbilityRow]; 2],
    ) -> Hud {
        let power = self.now(p, t).power;
        let shake = if p.tipped(t) { (0, 0) } else { self.shake(&p.camera(t)) };
        let jolts = p.hud_jolts(t);
        let show = p.opening.as_ref().filter(|_| t < p.show.grid.t_glide);
        let plan = plan();
        log.note(6, signs::FACE.0, 354, signs::FACE.1, NoteKind::Panel, "fight hud");
        let shifts = jolts.map(|j| (shake.0 + j.0, shake.1 + j.1));
        let boxes = [0, 1].map(|k| {
            let says = Says {
                f: &hud[k],
                rows: rows[k],
                record: show.and_then(|fx| fx.record(k)),
                hop: crate::bold::opening::look::bounce(&p.show.grid, t),
                lit: p.looks[k].hud_name_lit(p, t),
                hp_x: p.hp_x,
                power: power[k],
                shift: shifts[k],
            };
            let own = |img: &mut Rgb8, part, at: &crate::ui::HudSide<'_>| p.looks[1 - k].foe_hud(p, img, part, at, t);
            signs::sign(&self.kit, self.hall.signs(), k, &says, img, log, &own)
        });
        Hud {
            top: signs::FACE.0,
            bars: [0, 1].map(|k| {
                let (b, s) = (plan.bars[k], shifts[k]);
                (b.0 + s.0, b.1 + s.0, b.2 + s.1, b.3 + s.1)
            }),
            rows: Some(boxes),
        }
    }

    /// The cloths with the specials' names, under their fighters' signs.
    pub(super) fn cloths(&self, p: &PictureCtx, img: &mut Rgb8, log: &mut DrawLog, t: f64) {
        for d in &self.drops {
            let Some((x, y, rows)) = d.at(t) else {
                continue;
            };
            let look = &p.looks[d.k];
            let play = look.bold_banner(p, &d.name, (t - d.t0).max(0.0)).filter(|_| p.bold);
            let shake = play.map_or(0, |q| q.shake.round() as i32);
            d.draw(img, t, shake);
            let (w, h) = (d.art.w as i32, d.art.h as i32);
            let (x0, y0, x1, y1) = (x + shake, y + rows - h, x + shake + w, y + rows);
            let edge = |x: i32| f64::from(x);
            let left = d.k == 0;
            if p.bold {
                let (out, inn) = if left { (x0, x1) } else { (x1, x0) };
                let col = p.col[d.k];
                look.bold_banner_over(
                    p,
                    img,
                    &BannerAt {
                        name: &d.name,
                        u: t - d.from,
                        hold: d.to - d.from,
                        left,
                        body: [(edge(out), edge(y0)), (edge(inn), edge(y0)), (edge(inn), edge(y1)), (edge(out), edge(y1))],
                        dot: (
                            edge(if left { x0 + cloth::PLATE_BALL } else { x1 - cloth::PLATE_BALL }),
                            edge(y0 + h / 2),
                        ),
                        dot_r: BALL_ON_CLOTH,
                        col,
                        deep: crate::bold::deep(col),
                    },
                );
            }
            if rows < h {
                continue;
            }
            if d.bare {
                // the words a look plays with, as it writes them on every banner
                let tw = letters::small_w(&d.name, 2);
                let tx = if w < tw + 46 {
                    x0 + (w - tw) / 2
                } else if left {
                    x0 + 32
                } else {
                    x1 - 32 - tw
                };
                banner_words(img, log, &d.name, play, 2, (tx, y0 + 8));
            } else {
                log.note(x0 + 2, y0 + 8, x1 - 2, y0 + 24, NoteKind::Caption, &d.name);
            }
        }
    }

    /// The canvas under `(sx, sz)`.
    pub(super) fn canvas(&self, sx: f64, sz: f64) -> V3 {
        let s = self.kit.cam.wp(&[scene::to_world(sx, sz, 0.0)])[0];
        let (x, y) = ((s.0 + 1e-6).round(), (s.1 + 1e-6).round());
        if (0.0..W as f64).contains(&x) && (0.0..H as f64).contains(&y) {
            let c = self.canvas[y as usize * W + x as usize];
            if c[0] >= 0.0 {
                return c.map(f64::from);
            }
        }
        hall::canvas(&self.kit, sx, sz)
    }

    /// How far the camera `cam` has shaken from its place, in whole pixels.
    fn shake(&self, cam: &Cam) -> (i32, i32) {
        let home = &self.kit.cam;
        ((cam.cx - home.cx).round() as i32, (cam.cy - home.cy).round() as i32)
    }

    /// How a fighter's own light has flared up by `t` for a special: 0 to 1.
    fn flare(&self, k: usize, t: f64) -> f64 {
        (self.moves.iter())
            .filter(|m| m.k == k && m.t <= t && t < m.t + FLARE)
            .map(|m| (1.0 - (t - m.t) / FLARE) * (0.30 + (t - m.t) / 0.16).min(1.0))
            .fold(0.0, f64::max)
    }

    /// What the hall shows at `t`.
    fn now(&self, p: &PictureCtx, t: f64) -> Now {
        let g = &p.show.grid;
        let hp = [0, 1].map(|k| p.hp_at(k, t) / 100.0);
        let flare = [0, 1].map(|k| self.flare(k, t));
        let mut hit = [0.0f64; 2];
        for i in p.events_between(t - 0.25, t, &["hit"]) {
            let e = p.event(i);
            if let Ok(on @ 0..2) = usize::try_from(e.i(3)) {
                hit[on] = hit[on].max(1.0 - (t - e.t) / 0.25);
            }
        }
        let ko = t - p.t_ko;
        let lead = hp[0] - hp[1];
        let mut now = Now {
            t,
            f: (t * 30.0 + 0.5).floor() as i64,
            beat: g.beat,
            ko,
            glide: t - g.t_glide,
            fight: g.t_fight <= t && ko < 0.0,
            early: t < g.t_fight,
            lead,
            hit,
            flare,
            power: [1.0; 2],
            heat: Heat::default(),
            won: ko >= WON && t < g.t_glide,
        };
        now.power = [0, 1].map(|k| self.power(k, &now, hp[k]));
        let laugh = (p.looks.iter().enumerate())
            .filter(|(k, _)| !p.fx_muted[*k])
            .filter_map(|(_, l)| l.crowd_laugh(p, t))
            .fold(0.0, f64::max);
        let energy = if (0.0..6.0).contains(&ko) {
            1.0 - 0.08 * ko
        } else {
            (0.36 + 0.34 * flare[0].max(flare[1]) + 0.3 * p.arena_fx.fin(t)).min(0.9)
        };
        now.heat = Heat {
            beat: t / g.beat,
            energy,
            laugh,
            bow: p.crowd_bow(t),
        };
        now
    }

    /// How brightly fighter `k`'s half burns: 1 is even. It follows who is ahead, jumps with a special, breathes when its
    /// fighter is nearly out, and goes out with the loser.
    fn power(&self, k: usize, now: &Now, hp: f64) -> f64 {
        let (t, ko) = (now.t, now.ko);
        if now.early {
            return 1.05;
        }
        let lost = k != self.kit.win;
        if now.glide >= 0.0 {
            return if lost { 0.14 + 0.91 * (now.glide / 0.8).min(1.0) } else { 1.05 };
        }
        if ko >= 0.0 {
            // the loser's lamps fail one after the other, then burn again for the winner
            const FAIL: [(f64, f64); 6] = [(0.06, 0.75), (0.14, 0.16), (0.20, 0.55), (1.3, 0.14), (1.36, 0.5), (1.42, 0.2)];
            return if !lost {
                1.45
            } else {
                (FAIL.iter().find(|f| ko < f.0)).map_or_else(|| (0.7 + (ko - 1.42) * 2.0).min(1.3), |f| f.1)
            };
        }
        let flare = now.flare[k];
        if hp < LOW {
            // tired lamps: they breathe with every other beat, they do not flash
            let u = t.rem_euclid(now.beat * 2.0);
            let breath = dmath::exp(-u / 0.22) * (0.4 + u / 0.08).min(1.0);
            return DARKEST + 0.06 * dmath::sin(t * 7.3) + 0.24 * breath + 0.6 * flare;
        }
        let ahead = if k == 0 { now.lead } else { -now.lead };
        (1.0 + 0.9 * (ahead * 1.3).clamp(-0.62, 0.55) + 0.45 * flare).max(DARKEST)
    }

    /// Everything round the ring at `t`, as `cam` sees it.
    pub(super) fn back(&self, p: &PictureCtx, cam: &Cam, t: f64, fs: &[BallState; 2]) -> Rgb8 {
        let now = self.now(p, t);
        let afx = &p.arena_fx;
        let balls: [Option<[f64; 2]>; 2] = std::array::from_fn(|k| (afx.on && fs[k].vis).then_some(fs[k].p));
        let stir = |s: &Seat| {
            let (up, lamp) = p.crowd_wave(t, (f64::from(s.x), f64::from(s.y)));
            Stir {
                up,
                lamp,
                duck: if afx.on { afx.duck(s.row, s.at, &balls, t) } else { 0.0 },
            }
        };
        let still = self.hall.draw(&self.kit, &now, &stir, &[], &|img| self.fires(img, &now, p));
        self.seen(p, cam, t, still)
    }

    /// The fountains over the entrances: at a special, at FIGHT!, when the fighters walk in, and for the winner.
    fn fires(&self, img: &mut Rgb8, now: &Now, p: &PictureCtx) {
        let g = &p.show.grid;
        let (t, ko, win) = (now.t, now.ko, self.kit.win);
        // whose, how long it has burned, how long it burns, how high
        let mut all: Vec<(usize, f64, f64, f64)> = Vec::new();
        if now.glide < 0.0 {
            for m in self.moves.iter().filter(|m| m.t <= t && t < m.t + 2.6) {
                // two specials at once: the later one's are smaller
                let other = |o: &&Move| o.k != m.k && o.t <= m.t && m.t < o.t + 1.2;
                let high = if self.moves.iter().any(|o| other(&o)) { 0.7 } else { 1.0 };
                if ko < 0.0 || m.k == win {
                    all.push((m.k, t - m.t, 1.15, high));
                }
            }
            for (t0, dur, high) in [(g.t_fight, 0.5, 0.8), (g.bar, 0.35, 0.7)] {
                if (0.0..2.0).contains(&(t - t0)) {
                    all.extend([0, 1].map(|k| (k, t - t0, dur, high)));
                }
            }
            if ko >= 0.0 {
                all.push((win, ko - 0.12, 4.6, 1.15));
                all.push((1 - win, ko - 1.45, 3.3, 1.15));
            }
        }
        // two big ones on the entrance's shoulders, two small ones at its feet
        const AT: [(f64, f64, f64, i64, f64); 4] =
            [(22.0, 90.0, 80.0, 300, 17.0), (150.0, 84.0, 80.0, 300, 17.0), (36.0, 214.0, 46.0, 140, 11.0), (124.0, 212.0, 46.0, 140, 11.0)];
        for (k, d, dur, strong) in all {
            for (i, (x, y, high, n, spread)) in AT.into_iter().enumerate() {
                let jet = Jet {
                    at: (if k == 0 { x } else { f64::from(WI - 1) - x }, y),
                    d: d - 0.05 * (i % 2) as f64,
                    dur,
                    k: if ko >= 0.0 { win } else { k },
                    seed: i as i64 * 7 + k as i64 * 31,
                    high: high * strong,
                    n,
                    spread,
                };
                show::fountain(&self.kit, img, &jet);
            }
        }
    }

    /// The still picture as the camera has it at this moment: shaken by whole pixels, or tipped over with the hall.
    fn seen(&self, p: &PictureCtx, cam: &Cam, t: f64, still: Rgb8) -> Rgb8 {
        if !p.tipped(t) {
            return px::shifted(&still, self.shake(cam));
        }
        // the picture hangs upright in the hall, through the middle of the ring
        let home = &self.kit.cam;
        let (n, o) = (home.view(), home.target);
        let mut out = Img::new(W, H, 3);
        let xs: Vec<f64> = (0..W).map(|x| x as f64).collect();
        for y in 0..H {
            let rays = cam.pixel_rays(&xs, &vec![y as f64; W]);
            for (x, d) in rays.iter().enumerate() {
                let along = crate::v3::dot(*d, n);
                let k = crate::v3::dot(crate::v3::sub(o, cam.pos), n) / if along == 0.0 { 1e-9 } else { along };
                let s = home.wp(&[crate::v3::add(cam.pos, crate::v3::scale(*d, k))])[0];
                let sx = s.0.round().clamp(0.0, (W - 1) as f64) as usize;
                let sy = s.1.round().clamp(0.0, (H - 1) as f64) as usize;
                out.px_mut(x, y).copy_from_slice(still.px(sx, sy));
            }
        }
        out
    }

    /// The beams over both halves, before the picture blooms.
    pub(super) fn beams(&self, p: &PictureCtx, img: &mut Img<f64>, cam: &Cam, t: f64) {
        let now = self.now(p, t);
        self.hall.beams(img, &self.kit, now.power, self.shake(cam));
    }

    /// Draws the corner post `corner` with its cushion, moved in the hall by `shift`.
    pub(super) fn post(&self, fr: &mut Frame, cam: &Cam, corner: usize, shift: V3) {
        let [sx, sz] = scene::CORNERS[corner];
        let foot = scene::to_world(sx, sz, 0.0);
        let at = |c: &Cam, by: V3| c.wp(&[crate::v3::add(foot, by)])[0];
        let (to, from) = (at(cam, shift), at(&self.kit.cam, [0.0; 3]));
        let l = &self.hall.posts[corner];
        let (x0, y0) = (l.x + (to.0 - from.0).round() as i32, l.y + (to.1 - from.1).round() as i32);
        let far = cam.depth(&[foot])[0] as f32;
        for y in 0..l.art.h {
            for x in 0..l.art.w {
                let p = l.art.px(x, y);
                let (i, j) = (x0 + x as i32, y0 + y as i32);
                if p[3] > 0 && (0..W as i32).contains(&i) && (0..H as i32).contains(&j) {
                    fr.pil.px_mut(i as usize, j as usize).copy_from_slice(&p[..3]);
                    fr.dep.data[j as usize * W + i as usize] = far;
                }
            }
        }
    }
}

/// The radius of the ball sewn on a special's cloth.
const BALL_ON_CLOTH: f64 = 9.0;

/// Every special's cloth. They come and go with the bold banners, and without the bold effects with the moves.
fn drops(p: &PictureCtx, kit: &Kit, card: &TitleCard) -> Vec<Drop> {
    let g = &p.show.grid;
    let ball = [0, 1].map(|k| card.ball_picture(k, 0.0, BALL_ON_CLOTH));
    // (the word K.O. takes their place)
    let end = |t: f64| t.min(p.t_ko + 0.1);
    let mut all: Vec<Drop> = if p.bold {
        (p.bold_fx.banners.iter())
            .map(|b| (b.who, b.t0, b.t_in, end(b.t1), &b.name))
            .collect::<Vec<_>>()
    } else {
        p.status.iter().map(|(t, k, name)| (*k, *t, *t, end(t + 1.75), name)).collect()
    }
    .into_iter()
    .filter(|(_, _, from, to, _)| *from >= g.t_fight && to - from > 0.3)
    .map(|(k, t0, from, to, name)| {
        // a name its look plays with is written as the look wants it
        let bare = p.bold && (0..8).any(|i| p.looks[k].bold_banner(p, name, f64::from(i) * 0.12).is_some_and(|q| q.hide > 0 || q.more.is_some()));
        let art = cloth::plate(kit.dye(k), (kit.light[k], kit.tint[k]), k, name, bare, &ball[k]);
        Drop {
            k,
            t0,
            from,
            to,
            name: name.clone(),
            art,
            low: false,
            bare,
        }
    })
    .collect();
    all.sort_by(|a, b| a.from.total_cmp(&b.from));
    // one that finds the other side's wide cloth hanging goes under it
    for i in 1..all.len() {
        let (before, now) = all.split_at_mut(i);
        let d = &mut now[0];
        let over = |o: &&Drop| o.k != d.k && o.to > d.from && !o.low && (o.art.w + d.art.w) as i32 > WI - 16;
        d.low = before.iter().any(|o| over(&o));
    }
    all
}

/// Where the word K.O. stands in the ring, from its left end to its foot, for what must stay clear of it.
const KO_AT: (f64, f64) = (180.0, 372.0);
const KO_BOX: (f64, f64, f64, f64) = (88.0, 270.0, 272.0, 380.0);

impl PictureCtx {
    /// How much of the dark that the ring falls into for a low-HP move of fighter `who` lies on a pixel: in the Main Event
    /// its own half of the hall stays lit, and the ring keeps most of its light.
    pub(crate) fn dark_share(&self, who: usize, x: usize, y: usize) -> f64 {
        let Some(e) = &self.entrance else { return 1.0 };
        if e.canvas[y * W + x][0] >= 0.0 {
            return 0.4;
        }
        let left = hall::part(x as i32, y as i32);
        if who == 0 { 1.0 - left } else { left }
    }

    /// The boxes of the Main Event's cloths that hang at `t`; `None` in every other arena.
    pub(crate) fn entrance_cloths(&self, t: f64) -> Option<Vec<(f64, f64, f64, f64)>> {
        let e = self.entrance.as_ref()?;
        let one = |d: &Drop| {
            let (x, y, _) = d.at(t)?;
            // (its whole place from its first moment, so nothing has to step aside twice)
            let b = [x, y, x + d.art.w as i32, y + d.art.h as i32].map(f64::from);
            Some((b[0], b[1], b[2], b[3]))
        };
        Some(e.drops.iter().filter_map(one).collect())
    }

    /// The box the Main Event's K.O. stands in; `None` in every other arena, which has it at the top of the picture.
    pub(crate) fn entrance_ko(&self) -> Option<(f64, f64, f64, f64)> {
        self.entrance.as_ref().map(|_| KO_BOX)
    }
}

/// The canvas under every pixel of the camera at rest; below 0 where there is none.
fn canvas_seen(kit: &Kit) -> Vec<[f32; 3]> {
    let xs: Vec<f64> = (0..W).map(|x| x as f64).collect();
    let mut out = Vec::with_capacity(W * H);
    for y in 0..H {
        let (gx, gz, _) = kit.cam.ground_hit(&xs, &vec![y as f64; W], 0.0);
        for x in 0..W {
            let (sx, sz) = scene::to_ring(gx[x], gz[x]);
            let on = sx.abs() <= AP && sz.abs() <= AP;
            out.push(if on { hall::canvas(kit, sx, sz).map(|v| v as f32) } else { [-1.0; 3] });
        }
    }
    out
}

const _: () = assert!(WI as usize == W);
