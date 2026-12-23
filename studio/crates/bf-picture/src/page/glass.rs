//! A ball as the page shows it (the better version, r02 3.3): a glass with its side's drink in it, soda, and the
//! fighter's instrument standing in the drink. The drink is the ball's HP: its surface sinks as the ball is hit, the
//! slice it lost shows pale for a moment, it slops when the glass is knocked. Everything is drawn in whole pixels with
//! one ink outline and an ordered dither, as the strikes are ([`super::strike`]), and as bright outside the lamp's pool
//! as in it: a fighter always reads.
//!
//! [`paint`] draws one glass as a [`Glass`] says; where every glass stands and how it moves is [`super::pose`]'s, how
//! full it is [`super::balls::Lives`]'s.

use bf_core::dmath;

use super::balls::Took;
use super::lit::{lifted, luma};
use super::strike::geom::{TAU, len, rnd};
use super::strike::{INK, WHITE, mix};
use crate::boxlook::BallArt;
use crate::camera::V3;
use crate::config::{BAYER, ss};
use crate::img::Img;
use crate::sprite;

/// The radius (pixels) the numbers below are given for: a glass drawn bigger has its lines as much thicker.
pub(crate) const NOMINAL: f64 = 26.0;
/// The glass where it is empty: cool and pale, so the drink's colour is the only colour in it; and how much darker it
/// gets down on the right.
const EMPTY: V3 = [226.0, 222.0, 226.0];
const EMPTY_SHADE: f64 = 0.26;
/// The slice of drink a blow just took, on the glass and on the mat's band: cream, the one pale thing in the glass.
pub(crate) const LOST: V3 = [255.0, 246.0, 226.0];
/// How wide the side's coloured rim is (pixels at [`NOMINAL`]), and as a blow whitens it.
const RIM: (f64, f64) = (2.6, 3.4);
/// How much of a side's colour goes to black to make its drink, and how light a side may be (its L*) for that: a
/// lighter one's drink is deeper and warmer instead, or it would be mud.
const DEEP: f64 = 0.30;
const LIGHT_SIDE: f64 = 75.0;
/// How many of an instrument's drawn pixels go to one pixel of a glass, across, and how many of a pixel's nine parts it
/// covers where it is seen.
const FINER: f64 = 1.3;
const COVERS: i32 = 4;
/// An instrument this much lighter than its drink (in L*), or less than as much darker, has a dark line round it, and is
/// this much paler where the two are near: gold in amber would be lost. One darker than that has a pale line.
const DARKER: f64 = 14.0;
const PALER: f64 = 0.40;
/// How far the drink's surface runs from the middle, a share of the radius: a full glass's stands this high.
const FILL: f64 = 0.93;
/// The widest and the longest an instrument is in its glass: its box's longer side and its box's diagonal, in radii.
const FIT: (f64, f64) = (1.42, 1.78);
/// The radii (pixels) the instruments are drawn ready at; one between is made from the next bigger.
const SIZES: [f64; 11] = [10.0, 13.0, 16.0, 19.0, 22.0, 26.0, 30.0, 36.0, 44.0, 56.0, 72.0];

/// A side's instrument as its glasses show it, drawn ready at a few sizes ([`SIZES`]).
pub(crate) struct Instrument {
    drawn: Vec<Drawn>,
    /// Its lightness L*, the mean of all that is drawn of it.
    tone: f64,
}

/// An instrument at one size: its RGBA picture, the middle of what is drawn on it, and how many of its pixels are one
/// radius of the ball it fits in.
struct Drawn {
    img: Img<u8>,
    mid: (f64, f64),
    per_r: f64,
}

impl Instrument {
    /// The instrument of the ball art `art`, turned as the roster shows it.
    pub(crate) fn new(art: &BallArt) -> Instrument {
        let (yaw, _, roll) = art.view;
        let drawn = (SIZES.iter())
            .filter_map(|r| {
                let asked = ((r * art.look.sprite_k()).round() as u32).clamp(1, sprite::MAX_RADIUS);
                // (a look that draws its own no bigger than a boxing ball needs it has the model drawn instead)
                let own = art
                    .look
                    .sprite(asked, yaw, roll)
                    .filter(|img| img.w as u32 >= 2 * asked);
                Drawn::of(own.unwrap_or_else(|| sprite::render_sprite(&art.mesh, asked, yaw, roll)))
            })
            .collect::<Vec<Drawn>>();
        let tone = drawn.last().map_or(50.0, |d: &Drawn| lstar(d.mean()));
        Instrument { drawn, tone }
    }

    /// The picture to draw it from in a glass `r` pixels round: the smallest with [`FINER`] pixels to one of the
    /// glass's, so a thin tube is not lost between two.
    fn at(&self, r: f64) -> Option<&Drawn> {
        (self.drawn.iter().find(|d| d.per_r >= FINER * r)).or(self.drawn.last())
    }
}

impl Drawn {
    /// What the RGBA picture `img` shows, fitted to a glass ([`FIT`]); `None` for an empty one.
    fn of(img: Img<u8>) -> Option<Drawn> {
        let (mut x0, mut y0, mut x1, mut y1) = (img.w, img.h, 0, 0);
        for y in 0..img.h {
            for x in 0..img.w {
                if img.px(x, y)[3] > 127 {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
                }
            }
        }
        (x1 > x0 && y1 > y0).then(|| {
            let (w, h) = ((x1 - x0) as f64, (y1 - y0) as f64);
            Drawn {
                img,
                mid: ((x0 + x1) as f64 / 2.0, (y0 + y1) as f64 / 2.0),
                per_r: (w.max(h) / FIT.0).max(len(w, h) / FIT.1),
            }
        })
    }

    /// The mean colour of what it shows.
    fn mean(&self) -> V3 {
        let (mut sum, mut n) = ([0.0; 3], 0.0);
        for px in self.img.data.chunks_exact(self.img.c).filter(|px| px[3] > 127) {
            n += 1.0;
            for (s, &c) in sum.iter_mut().zip(px) {
                *s += f64::from(c);
            }
        }
        sum.map(|s| s / f64::max(n, 1.0))
    }

    /// The colour of the instrument over the pixel whose middle lies (`x`, `y`) radii from the glass's middle, `cos` and
    /// `sin` of the turn it has there and `half` a pixel's half side in radii: the mean of those of the pixel's nine
    /// parts that it covers, where it covers [`COVERS`] of them at least.
    fn px(&self, (x, y): (f64, f64), (cos, sin): (f64, f64), half: f64) -> Option<V3> {
        const PARTS: [f64; 3] = [-2.0 / 3.0, 0.0, 2.0 / 3.0];
        let (mut sum, mut n) = ([0.0; 3], 0);
        for j in PARTS {
            for i in PARTS {
                let (a, b) = (x + i * half, y + j * half);
                let (u, v) = (
                    (a * cos + b * sin) * self.per_r + self.mid.0,
                    (b * cos - a * sin) * self.per_r + self.mid.1,
                );
                if u >= 0.0 && v >= 0.0 && u < self.img.w as f64 && v < self.img.h as f64 {
                    let c = self.img.px(u as usize, v as usize);
                    if c[3] > 127 {
                        n += 1;
                        for (s, &c) in sum.iter_mut().zip(c) {
                            *s += f64::from(c);
                        }
                    }
                }
            }
        }
        (n >= COVERS).then(|| sum.map(|s| s / f64::from(n)))
    }
}

/// The colour of the drink in the glass of a side whose colour is `col`: the colour a third to black; and for a light
/// side its own hue, full and warm (the gold side's soda is amber).
pub(crate) fn drink(col: V3) -> V3 {
    if light(col) {
        // the hue at full strength: what the colour has over its own grey, twice, and a tenth darker
        let low = col[0].min(col[1]).min(col[2]);
        let top = col[0].max(col[1]).max(col[2]);
        if top - low < 40.0 {
            return mix(col, [150.0, 168.0, 196.0], 0.55);
        }
        let k = ((top - low) / top).clamp(0.0, 1.0);
        let deep = col.map(|c| top * (1.0 - (1.0 - c / top) * (0.88 / k).max(1.0)));
        return [deep[0] * 0.96, deep[1] * 0.86, deep[2].max(28.0) * 0.9];
    }
    mix(col, [0.0; 3], DEEP)
}

/// Whether a side's colour is a light one ([`LIGHT_SIDE`]): its drink is, too, and what is drawn on it is dark.
pub(crate) fn light(col: V3) -> bool {
    lstar(col) > LIGHT_SIDE
}

/// The lightness L* of the colour `col`, 0 to 100.
pub(crate) fn lstar(col: V3) -> f64 {
    let lin = col.map(|c| dmath::pow((c / 255.0).clamp(0.0, 1.0), 2.2));
    let y = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
    if y > 0.008856 {
        116.0 * dmath::pow(y, 1.0 / 3.0) - 16.0
    } else {
        903.3 * y
    }
}

/// The ordered dither's threshold at a pixel, 0 to 1: the frame's own 4 x 4 pattern refined to 8 x 8, so a soft edge has
/// 64 shades to go through.
pub(crate) fn grain(x: usize, y: usize) -> f64 {
    const FINER: [[f64; 2]; 2] = [[0.0, 2.0], [3.0, 1.0]];
    BAYER[y % 4][x % 4] + (FINER[(y / 4) % 2][(x / 4) % 2] + 0.5) / 64.0
}

/// `f` in `n` steps, dithered by the pixel's threshold `th` ([`grain`]).
pub(crate) fn steps(f: f64, n: f64, th: f64) -> f64 {
    ((f.clamp(0.0, 1.0) * n + th).floor() / n).clamp(0.0, 1.0)
}

/// How the drink stands in a glass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Drink {
    /// How full the glass is, 0 to 1, and how full it was: the slice between is just lost, and shows pale.
    pub level: f64,
    pub old: f64,
    /// How far its surface leans (its slope: down on the right above 0) and how high its waves go (pixels at
    /// [`NOMINAL`]).
    pub tilt: f64,
    pub wave: f64,
    /// How many bubbles rise in it.
    pub bubbles: u32,
    /// How much of its lost slice blinks away: 1 shows it whole.
    pub shows: f64,
    /// The slice under the surface that the shot in the air will take for sure, a share of the glass; and what it may
    /// take besides ([`Glass`] shows them pale).
    pub taken: f64,
    pub maybe: f64,
}

impl Drink {
    /// A still drink, `level` full.
    pub(crate) fn still(level: f64) -> Drink {
        Drink {
            level,
            old: level,
            tilt: 0.0,
            wave: 0.5,
            bubbles: 3,
            shows: 1.0,
            taken: 0.0,
            maybe: 0.0,
        }
    }
}

/// A glass as a frame shows it.
pub(crate) struct Glass<'a> {
    /// Its middle on the screen and its radius, pixels.
    pub at: (f64, f64),
    pub r: f64,
    /// Its side's colour and instrument.
    pub col: V3,
    pub instrument: &'a Instrument,
    pub drink: Drink,
    /// The angle it is pressed along, and how long it is along that and across it, shares of itself.
    pub way: f64,
    pub along: f64,
    pub across: f64,
    /// How far its instrument is turned, radians, and how big it is next to its own size (0 for a glass without one).
    pub turn: f64,
    pub size: f64,
    /// How white a blow has it, 0 to 1, from the side opposite to [`Glass::way`].
    pub white: f64,
    /// The cracks in it: lines from corner to corner, radii from its middle.
    pub cracks: &'a [Vec<(f64, f64)>],
    /// How much colour it has lost, how far it is frozen, and how far its rim has turned to the winners' gold, 0 to 1.
    pub faded: f64,
    pub frozen: f64,
    pub gold: f64,
    /// How lit the room is, 0 to 1: a lights-out dims a glass, the lamp's pool does not.
    pub room: f64,
    /// The time, seconds, for what rises in the drink.
    pub t: f64,
}

/// How a faded thing looks: a weakened ball's drink and band, a popped one's band.
pub(crate) const FADED: V3 = [140.0, 134.0, 140.0];
/// The ice over a frozen drink.
const ICE: V3 = [206.0, 236.0, 255.0];
/// The rim of a winner's glass.
const GOLD: V3 = [244.0, 180.0, 44.0];

/// Draws the glass `g` over what `arr` holds.
pub(crate) fn paint(arr: &mut Img<f32>, g: &Glass) {
    let r = g.r.max(2.0);
    let reach = r * g.along.max(g.across).max(1.0) + 3.0;
    let (w, h) = (arr.w as f64, arr.h as f64);
    let (xa, ya) = ((g.at.0 - reach).floor().max(0.0), (g.at.1 - reach).floor().max(0.0));
    let (xb, yb) = ((g.at.0 + reach).ceil().min(w), (g.at.1 + reach).ceil().min(h));
    if !(xb > xa && yb > ya && g.at.0.is_finite() && g.at.1.is_finite()) {
        return;
    }
    let (xa, ya, nx, ny) = (xa as usize, ya as usize, (xb - xa) as usize, (yb - ya) as usize);
    let px = (r / NOMINAL).max(0.8);
    let fade = |c: V3| mix(mix(c, FADED, 0.7 * g.faded), ICE, 0.45 * g.frozen);
    let col = mix(fade(g.col), GOLD, g.gold);
    let liq = fade(drink(g.col));
    // (in a light side's drink an instrument is told by a dark line, unless it is a dark one itself)
    let over = g.instrument.tone - lstar(liq);
    let dark_on_light = light(g.col) && over > -DARKER;
    let paler = if dark_on_light {
        PALER * ss(2.0 * DARKER, 0.0, over)
    } else {
        0.0
    };
    let (uc, us) = (dmath::cos(g.way), dmath::sin(g.way));
    // where a pixel's middle lies in the glass before it was pressed, in radii
    let plain = |x: f64, y: f64| {
        let (dx, dy) = (x - g.at.0, y - g.at.1);
        let (p, q) = ((dx * uc + dy * us) / g.along, (dy * uc - dx * us) / g.across);
        ((p * uc - q * us) / r, (p * us + q * uc) / r)
    };
    let mid = |i: usize, j: usize| ((xa + i) as f64 + 0.5, (ya + j) as f64 + 0.5);
    // the instrument: where it is, and the line round it
    let (tc, ts) = (dmath::cos(g.turn), dmath::sin(g.turn));
    let art = g.instrument.at(r * g.size).filter(|_| g.size > 0.0);
    let half = 0.5 / r;
    let mut shown: Vec<Option<V3>> = vec![None; nx * ny];
    if let Some(art) = art {
        for j in 0..ny {
            for i in 0..nx {
                let (x, y) = mid(i, j);
                let (ex, ey) = plain(x, y);
                if ex * ex + ey * ey <= 1.0 {
                    let k = 1.0 / g.size.max(0.05);
                    shown[j * nx + i] = art.px((ex * k, ey * k), (tc, ts), half * k);
                }
            }
        }
    }
    let near = |i: usize, j: usize| {
        let (i, j) = (i as i64, j as i64);
        (-1..=1).any(|b| {
            (-1..=1).any(|a| {
                let (u, v) = (i + a, j + b);
                u >= 0
                    && v >= 0
                    && (u as usize) < nx
                    && (v as usize) < ny
                    && shown[v as usize * nx + u as usize].is_some()
            })
        })
    };
    // the drink's surface at a pixel's column, for a glass `level` full
    let d = &g.drink;
    let surface = |x: f64, level: f64| {
        let dx = x - g.at.0;
        g.at.1 + r * FILL * (1.0 - 2.0 * level) + d.tilt * dx + d.wave * px * dmath::sin(dx / r * 3.2 + 1.0 + 5.0 * g.t)
    };
    let cracked = crack_pixels(g, (xa, ya, nx, ny), r, (uc, us));
    let rim = if g.white > 0.3 { RIM.1 } else { RIM.0 } * px / r;
    let thin = g.along.min(g.across) * r;
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = mid(i, j);
            let (ex, ey) = plain(x, y);
            let far = len(ex, ey);
            if far > 1.0 {
                // one line of ink round it
                if (far - 1.0) * thin <= px.max(1.0) {
                    put(arr.px_mut(xa + i, ya + j), INK.map(|c| c * g.room));
                }
                continue;
            }
            let th = grain(xa + i, ya + j);
            let out = if far > 1.0 - rim {
                if g.white > 0.3 {
                    WHITE
                } else if ex + ey < -0.55 {
                    mix(col, WHITE, 0.42)
                } else if ex + ey > 0.75 {
                    mix(col, [0.0; 3], 0.28)
                } else {
                    col
                }
            } else {
                // the empty glass, darker down on the right
                let shade = steps((ex + ey) * 0.42 + 0.42, 4.0, th);
                let mut c = EMPTY.map(|c| c * (1.0 - EMPTY_SHADE * shade));
                let top = surface(x, d.level);
                let wet = d.level > 0.0 && y >= top;
                if d.old > d.level && d.shows > th && !wet && y >= surface(x, d.old) {
                    c = LOST;
                }
                if wet {
                    let depth = steps((y - top) / (1.7 * r) + 0.12 * ex, 4.0, th);
                    c = mix(mix(liq, WHITE, 0.10), liq.map(|v| v * 0.55), depth);
                    // what the shot in the air will take of it is pale already
                    if d.taken > 0.0 && y < surface(x, d.level - d.taken) {
                        c = mix(liq, WHITE, 0.55);
                    } else if d.maybe > 0.0 && y < surface(x, d.level - d.taken - d.maybe) {
                        c = LOST;
                    }
                    if y < top + 1.6 * px {
                        c = mix(liq, WHITE, 0.62);
                    } else if bubble(d, (ex, ey), g.t, px / r) {
                        c = mix(liq, WHITE, 0.6);
                    }
                }
                match cracked.as_ref().map_or(0, |c| c[j * nx + i]) {
                    2 => c = [255.0; 3],
                    1 => c = mix(c, INK, 0.55),
                    _ => {}
                }
                if let Some(art) = shown[j * nx + i] {
                    c = mix(mix(art, WHITE, paler), ICE, 0.35 * g.frozen);
                } else {
                    if near(i, j) {
                        c = match (wet, dark_on_light) {
                            (true, false) => mix(liq, WHITE, 0.58),
                            (_, true) => mix(c, INK, 0.85),
                            _ => mix(c, INK, 0.62),
                        };
                    }
                    if g.white > 0.0 {
                        // white from the side it was struck on, thinning out through the dither
                        let from = (0.45 - 0.8 * (ex * uc + ey * us)).clamp(0.0, 1.0);
                        c = mix(c, WHITE, steps(from * g.white, 3.0, th));
                    }
                }
                // light on the glass
                let (hx, hy) = ((ex + 0.40) * 0.95, (ey + 0.42) * 1.15);
                if hx * hx + hy * hy < 0.155 * 0.155 {
                    c = WHITE;
                } else if (far - 0.86).abs() < 0.03_f64.max(0.55 / r) {
                    let way = dmath::atan2(ey, ex);
                    if (way + 2.36).abs() < 0.62 {
                        c = mix(c, WHITE, 0.75);
                    } else if (way - 0.80).abs() < 0.38 {
                        c = mix(col, WHITE, 0.55);
                    }
                }
                c
            };
            put(arr.px_mut(xa + i, ya + j), out.map(|c| c * g.room));
        }
    }
}

/// Draws the instrument `ins` alone, out of its glass, over what `arr` holds: round the screen point `at`, as big as it
/// is in a glass `r` pixels round, turned by `turn`, two lines of ink round it; its shadow `off` pixels from it. `shows`
/// of its pixels are there, 0 to 1, through the dither.
#[allow(clippy::too_many_arguments)] // a thing's own numbers
pub(crate) fn bare(
    arr: &mut Img<f32>,
    ins: &Instrument,
    at: (f64, f64),
    r: f64,
    turn: f64,
    off: (f64, f64),
    shows: f64,
    room: f64,
) {
    let Some(art) = ins.at(r) else { return };
    let ink = (2.0 * r / NOMINAL).clamp(2.0, 4.0) as i64;
    let reach = r * FIT.1 / 2.0 + ink as f64 + 2.0;
    let (x0, y0) = ((at.0 - reach).floor(), (at.1 - reach).floor());
    let n = (2.0 * reach).ceil() as i64 + 1;
    if !(x0.is_finite() && y0.is_finite() && n < 1024) {
        return;
    }
    let (cos, sin) = (dmath::cos(turn), dmath::sin(turn));
    let shown: Vec<Option<V3>> = (0..n * n)
        .map(|i| {
            let (x, y) = (x0 + (i % n) as f64 + 0.5 - at.0, y0 + (i / n) as f64 + 0.5 - at.1);
            art.px((x / r, y / r), (cos, sin), 0.5 / r)
        })
        .collect();
    let is = |i: i64, j: i64| i >= 0 && j >= 0 && i < n && j < n && shown[(j * n + i) as usize].is_some();
    let (w, h) = (arr.w as i64, arr.h as i64);
    let on_picture = |x: i64, y: i64| x >= 0 && y >= 0 && x < w && y < h;
    let mut out: Vec<(usize, usize, V3)> = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let (x, y) = (x0 as i64 + i, y0 as i64 + j);
            if !on_picture(x, y) || grain(x as usize, y as usize) >= shows {
                continue;
            }
            let near = || (-ink..=ink).any(|b| (-ink..=ink).any(|a| a * a + b * b <= ink * ink && is(i + a, j + b)));
            let col = match shown[(j * n + i) as usize] {
                Some(c) => c,
                None if near() => INK,
                None => continue,
            };
            out.push((x as usize, y as usize, col.map(|c| c * room)));
        }
    }
    // (its shadow first, where it lies on the page)
    for j in 0..n {
        for i in 0..n {
            let (x, y) = (x0 as i64 + i + off.0 as i64, y0 as i64 + j + off.1 as i64);
            if is(i, j) && on_picture(x, y) && grain(x as usize, y as usize) < shows {
                for o in arr.px_mut(x as usize, y as usize) {
                    *o *= 0.62;
                }
            }
        }
    }
    for (x, y, col) in out {
        put(arr.px_mut(x, y), col);
    }
}

fn put(px: &mut [f32], c: V3) {
    for (o, c) in px.iter_mut().zip(c) {
        *o = c as f32;
    }
}

/// Whether the point (`ex`, `ey`), radii from the glass's middle, lies on one of the drink's bubbles, which rise from
/// its bottom to its surface; `px` is a pixel (at [`NOMINAL`]) in radii.
fn bubble(d: &Drink, (ex, ey): (f64, f64), t: f64, px: f64) -> bool {
    (0..d.bubbles).any(|i| {
        let k = f64::from(i);
        let up = (f64::from(i * 37 % 60) / 60.0 + t * (0.28 + 0.05 * f64::from(i % 3))).rem_euclid(1.0);
        let (bx, by) = (0.6 * dmath::sin(k * 2.4 + 1.0), 0.78 - up * 1.5 * d.level);
        let (dx, dy) = (ex - bx, ey - by);
        dx * dx + dy * dy < 1.1 * 1.1 * px * px
    })
}

/// The pixels the glass's cracks lie on in the part of the picture `at` (x, y, wide, high): 2 on a crack, 1 beside it
/// down on the right, its shadow; `None` for a glass with none.
fn crack_pixels(
    g: &Glass,
    (xa, ya, nx, ny): (usize, usize, usize, usize),
    r: f64,
    (uc, us): (f64, f64),
) -> Option<Vec<u8>> {
    if g.cracks.is_empty() {
        return None;
    }
    let mut on = vec![0_u8; nx * ny];
    let place = |(a, b): (f64, f64)| {
        let (p, q) = ((a * uc + b * us) * g.along, (b * uc - a * us) * g.across);
        (g.at.0 + (p * uc - q * us) * r, g.at.1 + (p * us + q * uc) * r)
    };
    let mut mark = |x: f64, y: f64, v: u8| {
        let (i, j) = (x.floor() - xa as f64, y.floor() - ya as f64);
        if i >= 0.0 && j >= 0.0 && (i as usize) < nx && (j as usize) < ny {
            let o = &mut on[j as usize * nx + i as usize];
            *o = (*o).max(v);
        }
    };
    for line in g.cracks {
        for ends in line.windows(2) {
            let (p, q) = (place(ends[0]), place(ends[1]));
            let n = (q.0 - p.0).abs().max((q.1 - p.1).abs()).ceil().max(1.0);
            for s in 0..=n as u32 {
                let u = f64::from(s) / n;
                let (x, y) = (p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u);
                mark(x, y, 2);
                mark(x + 1.0, y + 1.0, 1);
            }
        }
    }
    Some(on)
}

/// How many blows a glass keeps the cracks of, how many lines each cuts in it by its size, and how long after it lands
/// they are there (a frame, so the blow is seen first).
const CRACKED: usize = 5;
const LINES: [u64; 3] = [2, 3, 4];
const CRACKS_S: f64 = 0.034;

/// The cracks in a glass that took the blows `took`, at the video's time `now`: lines from corner to corner, radii from
/// its middle. Each blow cuts its own from the point it touched, longer by the frame while the picture stands still, and
/// they stay; the one that bursts it cuts it through.
pub(crate) fn cracks(took: &[Took], now: f64) -> Vec<Vec<(f64, f64)>> {
    let mut out = Vec::new();
    let landed = took
        .iter()
        .filter(|b| !b.shielded && now >= b.t + if b.held > 0.0 { CRACKS_S } else { 0.0 });
    for b in landed.take(CRACKED) {
        let since = now - b.t;
        let grown = if since < b.held { 0.55 + 4.5 * since } else { 1.0 };
        if b.bursts() {
            let n = 4 + 2 * (since * 30.0) as u64;
            cut(&mut out, b, n.min(10), 2.3 / n as f64, 5, 1.6);
        } else if b.above {
            cut(
                &mut out,
                b,
                LINES[b.size as usize] + 1,
                TAU / (LINES[b.size as usize] + 1) as f64,
                3,
                grown,
            );
        } else {
            cut(&mut out, b, LINES[b.size as usize], 0.55, 4, grown);
        }
    }
    out
}

/// Cuts `n` lines of `parts` straight parts into a glass where the blow `b` touched it, `apart` radians from one to the
/// next, `long` times their own length, added to `out`.
fn cut(out: &mut Vec<Vec<(f64, f64)>>, b: &Took, n: u64, apart: f64, parts: u64, long: f64) {
    let r = |i: u64, k: u64| rnd(b.seed, 2000 + 32 * i + k);
    let (cos, sin) = (dmath::cos(b.way), dmath::sin(b.way));
    let turned = |(on, across): (f64, f64)| (on * cos - across * sin, on * sin + across * cos);
    for i in 0..n {
        // (from the rim it was struck on; from above, off the middle, where the instrument leaves it to be seen)
        let mut way = (i as f64 - (n as f64 - 1.0) / 2.0) * apart + 0.3 * (r(i, 0) - 0.5);
        let mut at = if b.above {
            (0.35 * dmath::cos(way), 0.35 * dmath::sin(way))
        } else {
            (-1.0, 0.24 * (r(i, 1) - 0.5))
        };
        let mut line = vec![turned(at)];
        for j in 0..parts {
            let step = (0.16 + 0.14 * r(i, 2 + j)) * long;
            at = (at.0 + step * dmath::cos(way), at.1 + step * dmath::sin(way));
            way += 1.5 * (r(i, 10 + j) - 0.5);
            line.push(turned(at));
            if j == 1 && r(i, 20) < 0.7 {
                let fork = (
                    at.0 + 0.2 * long * dmath::cos(way + 0.9),
                    at.1 + 0.2 * long * dmath::sin(way + 0.9),
                );
                out.push(vec![turned(at), turned(fork)]);
            }
        }
        out.push(line);
    }
}

/// How far apart two colours look: the distance between them in CIE L*a*b*.
pub(crate) fn apart(a: V3, b: V3) -> f64 {
    let lab = |c: V3| {
        let l = c.map(|c| dmath::pow((c / 255.0).clamp(0.0, 1.0), 2.2));
        let x = (0.4124 * l[0] + 0.3576 * l[1] + 0.1805 * l[2]) / 0.9505;
        let y = 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
        let z = (0.0193 * l[0] + 0.1192 * l[1] + 0.9505 * l[2]) / 1.089;
        let f = |t: f64| {
            if t > 0.008856 {
                dmath::pow(t, 1.0 / 3.0)
            } else {
                7.787 * t + 16.0 / 116.0
            }
        };
        [116.0 * f(y) - 16.0, 500.0 * (f(x) - f(y)), 200.0 * (f(y) - f(z))]
    };
    let (p, q) = (lab(a), lab(b));
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
}

/// The side's colour as its glass, its mat and its blows wear it: its own, but a near-black one's lifted until it tells
/// from the ink.
pub(crate) fn worn_colour(col: V3) -> V3 {
    if luma(col) < 70.0 {
        mix(col, lifted(col), 0.6)
    } else {
        col
    }
}
