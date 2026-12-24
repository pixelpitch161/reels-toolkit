//! The arena around the ring: `led_colour` and `arena` of `kit/picture.py`, with its static draw lists. Tiers,
//! people (phones, flashbulbs) and LED boards go down in one painter pass, far to near.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::py::{self, py_max};

use super::PictureCtx;
use super::state::BallState;
use crate::camera::{Cam, V3};
use crate::config::{H, W};
use crate::lighting::{Lights, shade};
use crate::look::Look;
use crate::np;
use crate::pil;
use crate::raster::Frame;
use crate::scene::{CROWD_COLS, Scene};
use crate::v3;

/// `WP = 61.0 / 137`: the period of a phone's twinkle (a whole number of cycles in 61 s).
const WP: f64 = 61.0 / 137.0;
/// How far a head goes down when the whole crowd bows ([`Look::crowd_bow`]), in its own radii.
pub(super) const BOW: f64 = 4.4;

/// The static draw lists `kit/picture.py` derives from the scene: `STAND_N`, `STAND_C`, `STAND_A`, `BAR_N`,
/// `BAR_C` (the crowd's columns are read from the scene's people).
#[derive(Clone, Debug, PartialEq)]
pub struct DrawLists {
    pub stand_n: Vec<V3>,
    pub stand_c: Vec<V3>,
    pub stand_a: Vec<V3>,
    pub bar_n: Vec<V3>,
    pub bar_c: Vec<V3>,
}

impl DrawLists {
    pub(super) fn new(scene: &Scene) -> DrawLists {
        DrawLists {
            stand_n: scene.stands.iter().map(|s| s.n).collect(),
            stand_c: scene.stands.iter().map(|s| v3::mean(&s.q)).collect(),
            stand_a: scene.stands.iter().map(|s| s.col).collect(),
            bar_n: scene.barrier.iter().map(|b| b.n).collect(),
            bar_c: scene.barrier.iter().map(|b| v3::mean(&b.q)).collect(),
        }
    }
}

/// `FLASH_T`: when the crowd's flashbulbs go off: every hit of a kind its attacker's look lists, every ability,
/// and sixteen at the K.O., sorted.
pub(super) fn flash_times(ev: &[Event], looks: &[Box<dyn Look>], t_ko: f64) -> Vec<f64> {
    let mut out: Vec<f64> = ev
        .iter()
        .filter(|e| {
            e.kind == "ability"
                || (e.kind == "hit"
                    && super::owner(e).is_some_and(|k| {
                        // (opt-in flash_hit: the look decides for its hits, else its flash_hits)
                        looks[k]
                            .flash_hit(e)
                            .unwrap_or_else(|| looks[k].flash_hits().contains(&e.s(7)))
                    }))
        })
        .map(|e| e.t)
        .collect();
    out.extend((0..16).map(|j| t_ko + 0.03 * f64::from(j)));
    out.sort_by(|a, b| a.total_cmp(b));
    out
}

/// `tuple(int(v) for v in col)`: a Pillow ink.
fn ink(col: V3) -> [u8; 3] {
    [col[0] as u8, col[1] as u8, col[2] as u8]
}

/// What the painter pass draws: `(depth, kind, index, colour)`.
enum Item {
    Stand(usize, V3),
    Person(usize),
    Board(usize),
}

impl PictureCtx {
    /// `led_colour(am, t, wk)`: the LED boards: each fighter's colour on its own side, a chase that steps on the
    /// beat, gold for the champion. (Bold hit effects, F30: in the final stretch the chase steps twice a beat and
    /// the boards glow brighter.)
    pub fn led_colour(&self, am: f64, t: f64, wk: f64) -> V3 {
        let g = &self.show.grid;
        let fin = self.arena_fx.fin(t);
        let beat = if fin > 0.0 { 2.0 * t / g.beat } else { t / g.beat };
        let u = py::fmod_py(am / (2.0 * dmath::PI) * 16.0 + beat, 4.0);
        let side = if dmath::sin(am) < 0.0 { self.col[0] } else { self.col[1] };
        let base = if u < 2.0 { side } else { side.map(|c| c * 0.42 + 40.0) };
        let mut k = 0.55 + 0.45 * g.beat_pulse(t, 0.18, 0.12);
        if fin > 0.0 {
            k *= 1.0 + 0.3 * fin;
        }
        let gold = [255.0, 200.0, 90.0];
        std::array::from_fn(|c| (base[c] * (1.0 - wk) + gold[c] * wk) * k)
    }

    /// How deep the crowd bows at `t` (opt-in [`Look::crowd_bow`]): the deepest bow the looks ask for.
    pub(super) fn crowd_bow(&self, t: f64) -> f64 {
        self.looks
            .iter()
            .enumerate()
            .filter(|(k, _)| !self.fx_muted[*k])
            .filter_map(|(_, look)| look.crowd_bow(self, t))
            .fold(0.0, py_max)
    }

    /// How far up a person at `at` is, and how much more light is on them (opt-in [`Look::crowd_wave`]).
    pub(super) fn crowd_wave(&self, t: f64, at: (f64, f64)) -> (f64, f64) {
        self.looks
            .iter()
            .enumerate()
            .filter(|(k, _)| !self.fx_muted[*k])
            .filter_map(|(_, look)| look.crowd_wave(self, t, at))
            .fold((0.0, 0.0), |a, b| (py_max(a.0, b.0), py_max(a.1, b.1)))
    }

    /// `arena(fr, cam, L, t)`: tiers, people and LED boards in one painter pass (far to near).
    ///
    /// With the bold hit effects the boards buckle on a shock and the front rows duck from a close ball (F25), and
    /// in the final stretch everyone jumps on the beat (F30); `fs` are the two balls as this frame draws them.
    pub(super) fn arena(&self, fr: &mut Frame, cam: &Cam, l: &Lights, t: f64, fs: &[BallState; 2]) {
        if let Some(e) = &self.entrance {
            fr.pil = e.back(self, cam, t, fs);
            return;
        }
        if let Some(r) = &self.remaster {
            fr.pil = r.back(self, cam, t, fs);
            return;
        }
        if self.venue.is_some() {
            return self.venue_arena(fr, cam, l, t, fs);
        }
        let g = &self.show.grid;
        let dl = &self.lists;
        let wk = self.win_k(t);
        let afx = &self.arena_fx;
        let fin = afx.fin(t);
        let balls: [Option<[f64; 2]>; 2] = std::array::from_fn(|k| (afx.on && fs[k].vis).then_some(fs[k].p));
        // (opt-in crowd_laugh) lk = max over the looks that laugh, from 0
        let mut lk = 0.0;
        for (k, look) in self.looks.iter().enumerate() {
            if self.fx_muted[k] {
                continue;
            }
            if let Some(v) = look.crowd_laugh(self, t) {
                lk = py_max(lk, v);
            }
        }
        let bow = self.crowd_bow(t);
        let mut items: Vec<(f64, Item)> = Vec::new();
        // vis = np.einsum('ij,ij->i', STAND_N, cam.pos[None] - STAND_C) > 0
        let facing = |n: &[V3], c: &[V3]| -> Vec<usize> {
            (0..n.len())
                .filter(|&j| v3::dot(n[j], v3::sub(cam.pos, c[j])) > 0.0)
                .collect()
        };
        let idx = facing(&dl.stand_n, &dl.stand_c);
        let pick = |a: &[V3]| -> Vec<V3> { idx.iter().map(|&j| a[j]).collect() };
        let (nrm, ctr) = (pick(&dl.stand_n), pick(&dl.stand_c));
        let cols = shade(l, &nrm, &ctr, &pick(&dl.stand_a), None, 0.2, 0.0, 5.0);
        for ((&j, c), d) in idx.iter().zip(&cols).zip(cam.depth(&ctr)) {
            items.push((d, Item::Stand(j, c.map(|v| v * 0.55))));
        }
        let bidx = facing(&dl.bar_n, &dl.bar_c);
        let bctr: Vec<V3> = bidx.iter().map(|&j| dl.bar_c[j]).collect();
        for (&j, d) in bidx.iter().zip(cam.depth(&bctr)) {
            items.push((d, Item::Board(j)));
        }
        let crowd = &self.scene.crowd;
        // heads = CROWD_P + [0, 0.55 * CROWD_HT, 0]
        let heads: Vec<V3> = crowd
            .iter()
            .map(|q| [q.p[0] + 0.0, q.p[1] + 0.55 * q.ht, q.p[2] + 0.0])
            .collect();
        // attack lights reach the crowd
        let tint = self.fx.fl.tint(&heads, self.fx_clock(t), 1.0);
        let dh = cam.depth(&heads);
        let sp = cam.wp(&heads);
        for (j, &d) in dh.iter().enumerate() {
            items.push((d - 0.3, Item::Person(j)));
        }
        // items.sort(key=lambda it: -it[0]): a stable sort, far to near
        items.sort_by(|a, b| (-a.0 + 0.0).total_cmp(&(-b.0 + 0.0)));
        let beat = np::f64_to_i64(t / g.beat);
        // recent = FLASH_T[(FLASH_T <= t) & (FLASH_T > t - 0.1)]
        let recent: Vec<f64> = self
            .flash_t
            .iter()
            .copied()
            .filter(|&ft| ft <= t && ft > t - 0.1)
            .collect();
        let nflash = recent.len() as i64;
        let spill = 0.48 + 0.28 * py_max(wk, 0.6 * fin);
        let ph_b = py::fmod_py(t, g.beat);
        let on_b = ph_b < 0.12 || ph_b > g.beat - 0.04;
        let beat_j = beat + i64::from(ph_b > g.beat - 0.04);
        let mut signs = Vec::new();
        for (_, item) in &items {
            match *item {
                Item::Stand(j, c) => {
                    fr.poly(cam, &self.scene.stands[j].q, c, true);
                }
                Item::Board(j) => {
                    let b = &self.scene.barrier[j];
                    let col = self.led_colour(b.am, t, wk);
                    let dent = if afx.on { afx.dent(b.am, t) } else { None };
                    let Some((dk, att)) = dent else {
                        fr.poly(cam, &b.q, col.map(|c| (c * 0.55 + 18.0).min(255.0)), true);
                        let top = cam.wp(&b.q[2..4]);
                        let edge = col.map(|c| np::clip(c * 0.9 + 60.0, 0.0, 255.0));
                        pil::line(&mut fr.pil, &[top[0], top[1]], &ink(edge), 1);
                        continue;
                    };
                    // (F25) buckled: the board goes dark and its top edge bends in, lit in the hitter's colour
                    let dark = [10.0, 8.0, 18.0];
                    let fill: V3 = std::array::from_fn(|c| {
                        let lit = (col[c] * 0.55 + 18.0).min(255.0);
                        lit + (dark[c] - lit) * 0.85 * dk
                    });
                    fr.poly(cam, &b.q, fill, true);
                    let top = cam.wp(&b.q[2..4]);
                    let sag = 1.0 + 2.0 * dk;
                    let mid = ((top[0].0 + top[1].0) / 2.0, (top[0].1 + top[1].1) / 2.0 + sag);
                    let edge = self.col[att].map(|c| np::clip(c * 0.6 + 110.0, 0.0, 255.0));
                    pil::line(&mut fr.pil, &[top[0], mid, top[1]], &ink(edge), 1);
                }
                Item::Person(j) => {
                    let q = &crowd[j];
                    let (x, mut y) = sp[j];
                    let even = py::imod_py(beat_j + q.ci as i64, 2) == 0;
                    let rh = 0.15 * cam.f / dh[j];
                    // (F25) the front rows duck from a ball close to the ropes on their side
                    let duck = if afx.on { afx.duck(q.row, q.p, &balls, t) } else { 0.0 };
                    let hop = (even && on_b) || (wk > 0.3 && q.ph < wk && on_b) || (fin > 0.5 && on_b);
                    if bow > 0.0 {
                        // (opt-in crowd_bow) everybody bows, and stays down
                        y += (BOW * rh * bow).round();
                    } else if duck > 0.3 {
                        y += (1.6 * rh * duck).round().max(1.0);
                    } else if hop {
                        // (F30) the whole crowd jumps on the beat in the final stretch
                        y -= if fin > 0.5 && rh >= 1.4 { 2.0 } else { 1.0 };
                    }
                    // (opt-in crowd_wave) the stadium wave: up, and lit
                    let (up, lamp) = self.crowd_wave(t, sp[j]);
                    y -= up;
                    // (opt-in crowd_laugh) heads bob "ha-ha-ha", bodies rock and lean back, each at its own phase
                    let mut sway = 0.0;
                    if lk > 0.0 {
                        #[allow(clippy::approx_constant)] // the kit's own 6.28
                        let ph = q.ph * 6.28;
                        y -=
                            lk * (1.2 + 1.2 * dmath::sin(2.0 * dmath::PI * 5.2 * t + ph).abs()) * py_max(1.0, rh * 0.8);
                        sway = lk * 1.3 * dmath::sin(2.0 * dmath::PI * 1.7 * t + ph) * py_max(1.0, rh * 0.6);
                    }
                    if !(-6.0 < x && x < W as f64 + 6.0 && -6.0 < y && y < H as f64 + 10.0) {
                        continue;
                    }
                    // (a person behind the camera has a radius below zero: Pillow refuses the ellipse and the
                    // Python frame fails. The ring's camera never turns its back on the crowd; skip.)
                    if rh < 0.0 {
                        continue;
                    }
                    let side = q.p[0];
                    let tone = if side < -1.5 {
                        self.crowd_tint[0]
                    } else if side > 1.5 {
                        self.crowd_tint[1]
                    } else {
                        [1.0, 0.92, 1.0]
                    };
                    // crowd_lit = 1.0 + 0.9 * FL.tint(heads, tc)
                    let body: V3 = std::array::from_fn(|c| {
                        // (a crowd that bows is lit: else nobody sees it in the dark)
                        let lit = 1.0 + 0.9 * tint[j][c] + 0.9 * bow + lamp;
                        if lk > 0.0 {
                            np::clip(
                                CROWD_COLS[q.ci][c] * tone[c] * spill * lit * (1.0 + 0.25 * lk),
                                0.0,
                                255.0,
                            )
                        } else {
                            np::clip(CROWD_COLS[q.ci][c] * tone[c] * spill * lit, 0.0, 255.0)
                        }
                    });
                    // (opt-in crowd_laugh) arms thrown up, every third person; (F30) in the final stretch too
                    let arms = py_max(lk, if duck > 0.3 || bow > 0.0 { 0.0 } else { fin });
                    // (the opening's hooks) a requester's sign, held over their head through the fight
                    if duck <= 0.3
                        && self.sign_from() <= t
                        && t < g.t_glide
                        && let Some((_, name)) = self.signs.iter().find(|(seat, _)| *seat == j)
                    {
                        // drawn once the whole crowd is down: the people beside the holder must not stand on it
                        let light: V3 = std::array::from_fn(|c| spill * (1.0 + 0.9 * tint[j][c]));
                        signs.push((name, (x + sway, y), rh, body, light));
                    }
                    let ph = q.ph;
                    // phones up (lots more for the champion)
                    let phone = (duck <= 0.3 && ph < 0.07 + 0.45 * py_max(wk, 0.5 * fin))
                        .then(|| 0.65 + 0.35 * dmath::sin(2.0 * dmath::PI * (t / WP + ph * 11.0)));
                    let flash = recent.last().is_some_and(|&last| {
                        let roll = np::f64_to_i64(ph * 997.0) + np::f64_to_i64(last * 100.0);
                        py::imod_py(roll, 47) < 1 + nflash
                    });
                    person(
                        &mut fr.pil,
                        &PersonDraw {
                            x,
                            y,
                            rh,
                            body,
                            sway: (lk > 0.0).then_some(sway),
                            arms,
                            raise: j % 3 == 0,
                            phone,
                            flash,
                        },
                    );
                }
            }
        }
        // far to near, as the crowd was drawn
        for (name, at, rh, body, light) in signs {
            crate::bold::opening::OpeningFx::held_sign(&mut fr.pil, name, at, rh, body, light);
        }
    }
}

/// One person of the original arena's crowd as `PictureCtx::arena` has worked them out this frame: what
/// [`person`] draws.
pub(crate) struct PersonDraw {
    /// The head's screen point (after the hop, the duck and the laugh's bob).
    pub x: f64,
    pub y: f64,
    /// The head's radius, px (`0.15 cam.f / depth`).
    pub rh: f64,
    /// The body's colour (shirt x tone x spill x the attack lights, clipped).
    pub body: V3,
    /// The laugh's sideways rock: `Some` only while the crowd laughs (`lk > 0`), so the head and the rim keep
    /// their two expressions (`x - rh + sway` against `x - rh`).
    pub sway: Option<f64>,
    /// How far the arms are up, 0..1 (thrown up past 0.3).
    pub arms: f64,
    /// Whether this person throws their arms up at all (every third person, `j % 3 == 0`).
    pub raise: bool,
    /// The phone held up, with its twinkle, or `None`.
    pub phone: Option<f64>,
    /// A flashbulb goes off over the head.
    pub flash: bool,
}

/// One crowd person, as `PictureCtx::arena` draws one (the original arena's `Item::Person`): the body ellipse,
/// the head, the rim light on the head, the arms, the phone, the flashbulb, in that order, on the frame's
/// picture. Also the kit's people (`boxlook`).
pub(crate) fn person(pic: &mut crate::img::Img<u8>, p: &PersonDraw) {
    let (x, y, rh, body) = (p.x, p.y, p.rh, p.body);
    // the arms rock by the sway, which is 0.0 when the crowd does not laugh (as Boxing's loop had it)
    let sway = p.sway.unwrap_or(0.0);
    pil::ellipse(
        pic,
        (x - 1.9 * rh, y + 0.6 * rh, x + 1.9 * rh, y + 3.4 * rh),
        Some(&ink(body.map(|v| v * 0.8))),
        None,
        1,
    );
    let head = if let Some(sway) = p.sway {
        (x - rh + sway, y - rh, x + rh + sway, y + rh)
    } else {
        (x - rh, y - rh, x + rh, y + rh)
    };
    pil::ellipse(pic, head, Some(&ink(body.map(|v| v * 0.62))), None, 1);
    // rim light from the ring on the heads (they face it)
    if rh >= 1.5 {
        let rim = body.map(|v| np::clip(v * 1.5 + 30.0, 0.0, 255.0));
        let ends = if let Some(sway) = p.sway {
            [(x - rh * 0.6 + sway, y - rh * 0.8), (x + rh * 0.6 + sway, y - rh * 0.8)]
        } else {
            [(x - rh * 0.6, y - rh * 0.8), (x + rh * 0.6, y - rh * 0.8)]
        };
        pil::line(pic, &ends, &ink(rim), 1);
    }
    let arms = p.arms;
    if arms > 0.3 && rh >= 1.2 && p.raise {
        let ya = y + 0.9 * rh;
        let arm = ink(body.map(|v| v * 0.8));
        let up = ya - 1.6 * rh * arms;
        pil::line(pic, &[(x - 1.6 * rh, ya), (x - 2.1 * rh + sway, up)], &arm, 1);
        pil::line(pic, &[(x + 1.6 * rh, ya), (x + 2.1 * rh + sway, up)], &arm, 1);
    }
    if let Some(tw) = p.phone {
        let c2 = ink([255.0 * tw, 248.0 * tw, 226.0 * tw]);
        let py_ = y - 2.2 * rh;
        pil::rectangle(
            pic,
            (
                x + rh * 0.3,
                py_ - py_max(1.0, rh * 0.7),
                x + rh * 0.3 + py_max(1.0, rh * 0.5),
                py_,
            ),
            Some(&c2),
            None,
        );
    }
    if p.flash {
        pil::ellipse(
            pic,
            (x - 1.6, y - 2.6 * rh - 1.6, x + 1.6, y - 2.6 * rh + 1.6),
            Some(&[255, 255, 255]),
            None,
            1,
        );
    }
}
