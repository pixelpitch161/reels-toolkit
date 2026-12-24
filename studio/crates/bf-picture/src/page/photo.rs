//! What stands on the screen after the K.O. (the better version's review, r10 3.7 and 3.8): the winners' headline, the
//! photo of their team, the stamp that answers a request, and the beer mat that asks for the next fight.
//!
//! - **The headline** (TUBAS WIN, one a side TUBA WINS) lands on the first bar line after the K.O.'s bar in poster
//!   letters of the winners' colour, punches on every beat and stays until the last bar.
//! - **The photo** slams down a bar later, or after the last blow has been shown once more ([`super::replay`]): a print in a white border, turned a little, the winners' colour in rays and
//!   the bar's counter behind the whole team, big. What each has left is the drink in its glass, who is out is grey
//!   with a rest, under each stands the damage it did, counted up, and the best wears a star. Where the photo has more
//!   than its one bar the team comes in a ball a beat, the best last. Then everybody still in hops on every beat.
//! - **The stamp**: CALLED IT! or NOT TODAY, for whoever asked for the fight and named a winner.
//! - **The ask** ([`ask`]): WANT A FIGHT? on a beer mat, long enough in every video to be read. It lies on the photo's
//!   foot and on the next fight's bill ([`super::bill`]).
//!
//! What does not move is painted once and kept.

use std::sync::OnceLock;

use bf_barfight::{Match, Side};
use bf_core::dmath;
use bf_core::roster::team_name;

use super::cards::Times;
use super::glass::Drink;
use super::letters::{Poster, Tones};
use super::lit::vnoise;
use super::paint::{self, CREAM, GOLD, Glass, INK, Ink, Layer, Letters, RED, SLIP, Stand, face, fat, mix, over};
use super::{BarArt, BarPicture};
use crate::bold::opening;
use crate::bold::px::{self, Surface};
use crate::camera::V3;
use crate::config::{H, SAFE_BUTTONS, W, ease, safe_overshoot};
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

/// The headline: its letters, its middle, and the smaller sizes a long name takes to stay in the safe zone as it punches. A
/// name too long for them all stands on a line of its own over WIN: the size of the two, how much smaller a name is tried
/// that is too long for that as well, and the rows.
const HEADLINE: Poster = Poster {
    size: 57.0,
    wide: 0.80,
    gap: 3,
    arc: -7.0,
    depth: 5,
    turn: 0.0,
    tones: [INK; 5],
};
const HEADLINE_AT: (f64, f64) = (180.0, 141.0);
const SMALLER: [f64; 2] = [47.0, 38.0];
const TWO_LINES: (f64, f64, [f64; 2]) = (38.0, 0.97, [119.0, 155.0]);
/// How the headline lands: how much too big it is and for how long; and its punch on every beat.
const LANDS: (f64, f64) = (0.32, 0.09);
const PUNCH: (f64, f64) = (0.03, 0.07);

/// The photo: its size, its middle, and how many degrees it lies turned with the clock.
const PRINT: (f64, f64) = (312.0, 232.0);
const PRINT_AT: (f64, f64) = (178.0, 304.0);
const PRINT_TURN: f64 = 2.0;
/// Its white border and its foot; and how deep the counter in it is.
const BORDER: f64 = 9.0;
const FOOT: f64 = 27.0;
const COUNTER: f64 = 46.0;
/// How many sectors its ground's rays make, and the light and the dark ones' share of the winners' colour.
const RAYS: (f64, f64, f64) = (26.0, 0.82, 0.62);
/// The part of the frame the kept photo takes, with its shadow.
const PRINT_ON: [i32; 4] = [0, 160, W as i32, 460];
/// How it slams down: for how long before its beat it falls, and from how much too big.
const SLAM: (f64, f64) = (0.12, 0.55);
/// How dark the room gets round it, and over how long.
const ROOM: (f64, f64) = (0.38, 0.20);

/// How a team of one to four stands in the photo: a glass's radius, its ring's width, and how far apart they are.
const STAND: [(f64, f64, f64); 4] = [
    (54.0, 9.0, 0.0),
    (42.0, 7.0, 128.0),
    (33.0, 6.0, 97.0),
    (23.0, 4.0, 73.0),
];
/// How far left a row of four stands, clear of the app's buttons.
const FOUR_LEFT: f64 = 6.0;
/// How far a glass's foot stands in front of the counter's edge.
const ON_COUNTER: f64 = 12.0;
/// How long the damage takes to count up; and how many pixels its ink and its slant reach beyond its letters.
const COUNTS: f64 = 0.4;
const NUMBER_INK: f64 = 5.0;
/// The best one's star: its radius, a team of four's, and how far its points' notches reach in.
const STAR: (f64, f64, f64) = (18.0, 13.0, 0.46);
/// How high a ball hops on a beat, and the best one.
const HOPS: (f64, f64) = (8.0, 13.0);
/// How far a ball that comes into the photo falls, and for how long.
const COMES: (f64, f64) = (90.0, 0.12);

/// The confetti: how many note heads, from which row to which they fall, and how fast (of that way a second).
const CONFETTI: (u64, (f64, f64), f64) = (46, (60.0, 600.0), 0.16);

/// The stamp: its middle, how many degrees it is turned against the clock, and how many beats after the ask it comes.
const STAMP: ((f64, f64), f64, f64) = ((210.0, 214.0), 8.0, 2.0);

/// The ask's mat: across, down, how high; how many degrees it lies turned against the clock; its corners; and how long
/// it slides in, in beats.
const MAT: ((i32, i32), i32, i32) = ((20, 292), 440, 58);
const MAT_TURN: f64 = 1.2;
const MAT_CORNERS: [usize; 6] = [6, 4, 3, 2, 1, 1];
const SLIDES: f64 = 0.35;

/// A ball of the winners' team in the photo.
struct Posed {
    /// The share of its HP it has left.
    left: f64,
    /// The damage it did to the other side.
    damage: f64,
    /// When it is there.
    comes: f64,
}

/// What the screen shows of the winners of one match.
pub(super) struct Photo {
    side: Side,
    ink: Ink,
    /// The headline's lines: the words, their letters and their middle.
    headline: Vec<(String, Poster, (f64, f64))>,
    /// The team, in its order; which of it did the most damage; and when that one gets its star.
    team: Vec<Posed>,
    best: usize,
    star: f64,
    /// What the stamp says, and to whom.
    stamp: Option<(String, String)>,
    /// The print without the team.
    print: OnceLock<Layer>,
}

impl Photo {
    /// The photo of the winners of the match `m`, drawn with `art`, which lands when `times` say; `None` where nobody
    /// has won, or too late for one.
    pub(super) fn new(m: &Match, art: &BarArt, times: &Times) -> Option<Photo> {
        let side = m.winner?;
        let lands = times.photo?;
        let beat = times.bar / 4.0;
        let mut balls: Vec<usize> = (0..m.balls.len()).filter(|&i| m.balls[i].side == side).collect();
        balls.sort_by_key(|&i| m.balls[i].idx);
        let last = m.turns.last();
        let did = |ball: usize| -> f64 {
            (m.turns.iter().flat_map(|turn| &turn.hits))
                .filter(|h| h.by == ball && !h.friendly)
                .map(|h| h.damage)
                .sum()
        };
        let damage: Vec<f64> = balls.iter().map(|&i| did(i)).collect();
        // the first of those who did the most
        let best = (0..balls.len()).fold(0, |b, i| if damage[i] > damage[b] { i } else { b });
        // with more than a bar of its own the team comes in a ball a beat, the best last
        let one_by_one = times.last - lands > 1.5 * times.bar;
        let mut order: Vec<usize> = (0..balls.len()).filter(|&i| i != best).collect();
        order.push(best);
        let comes = |i: usize| {
            let k = order.iter().position(|&o| o == i).unwrap_or(0);
            if one_by_one { lands + k as f64 * beat } else { lands }
        };
        let team = (balls.iter().enumerate())
            .map(|(i, &ball)| Posed {
                left: last
                    .and_then(|turn| turn.hp.get(ball))
                    .map_or(1.0, |hp| hp / m.balls[ball].hp0.max(1e-9)),
                damage: damage[i],
                comes: comes(i),
            })
            .collect::<Vec<_>>();
        let star = if one_by_one {
            comes(best) + beat
        } else {
            lands + 2.0 * beat
        };
        let ink = Ink::of(art.colors)[side.index()];
        let name = team_name(&opening::clean(&art.names[side.index()], 40), balls.len());
        Some(Photo {
            side,
            ink,
            headline: headline(&name, balls.len(), tones(&ink)),
            team,
            best,
            star,
            stamp: (art.request.as_ref())
                .and_then(|r| r.answer(side.index()))
                .and_then(|(words, _)| words.split_once(", ").map(|(w, who)| (w.to_string(), who.to_string())))
                .map(|(w, who)| (if w == "CALLED IT" { format!("{w}!") } else { w }, who)),
            print: OnceLock::new(),
        })
    }

    /// Everything of the ending over the finished frame at `t`, from the headline's landing to the last bar.
    pub(super) fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        let times = &pic.screen.times;
        let (Some(won), Some(lands)) = (times.won, times.photo) else {
            return;
        };
        let beat = times.bar / 4.0;
        if t < won || t >= times.last || times.replay.is_some_and(|replay| replay.on(t)) {
            return;
        }
        let dims = (t - lands + ROOM.1 / 2.0) / ROOM.1;
        if dims > 0.0 {
            let k = 1.0 - ROOM.0 * ease(dims);
            img.data.iter_mut().for_each(|v| *v = (f64::from(*v) * k) as u8);
        }
        self.confetti(img, t - won);
        if t >= lands {
            self.photo(img, log, pic, t);
        } else if t > lands - SLAM.0 {
            // it falls: painted as it will lie, bigger and fainter the higher it is (all of its light at once would be a
            // flash)
            let mut whole = Layer::new(PRINT_ON);
            self.photo(&mut whole, &mut DrawLog::new(), pic, lands);
            let high = (lands - t) / SLAM.0;
            whole.fade(1.0 - high);
            whole.lay_turned(img, PRINT_AT, (0.0, 0.0), 0.0, 1.0 + SLAM.1 * high);
        }
        // the headline, which lands on its bar line and punches on every beat
        let u = t - won;
        let grow = if u < LANDS.1 {
            1.0 + LANDS.0 * (1.0 - u / LANDS.1)
        } else {
            1.0 + PUNCH.0 * dmath::exp(-(u.rem_euclid(beat)) / PUNCH.1)
        };
        for (words, letters, at) in &self.headline {
            let big = Poster {
                size: letters.size * grow,
                ..*letters
            };
            let on = big.write(img, words, *at, 1.0);
            // (as it lands nobody reads it yet)
            if u >= LANDS.1 {
                note(log, on, words);
            }
        }
        if let Some(asked) = times.ask {
            let u = (t - asked) / beat;
            if u > -SLIDES {
                let off = 320.0 * dmath::pow((-u / SLIDES).clamp(0.0, 1.0), 2.0);
                ask(img, log, 0, -(off.round() as i32));
            }
            if let Some((word, who)) = &self.stamp {
                stamp(img, log, word, who, t - asked - STAMP.2 * beat);
            }
        }
        // the headline, the photo, each ball that comes in and the star all shake it
        let jolts = (self.team.iter())
            .filter(|p| p.comes > lands)
            .map(|p| (p.comes, 3.0))
            .chain([(won, 6.0), (lands, 6.0), (self.star, 3.0)]);
        let (dx, dy) = jolts
            .map(|(at, amp)| paint::shake(t - at, amp, 1))
            .fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        paint::jolt(img, (dx.round() as i32, dy.round() as i32));
    }

    /// The photo as it lies at `t`, with the team as far as it has come in.
    fn photo<S: Surface>(&self, s: &mut S, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        self.print.get_or_init(|| print(&self.ink)).put(s);
        note(log, printed_on(), "DAMAGE DONE");
        let beat = pic.screen.times.bar / 4.0;
        let n = self.team.len().clamp(1, STAND.len());
        let (r, ring, apart) = STAND[n - 1];
        let middle = PRINT.0 / 2.0 - if n == 4 { FOUR_LEFT } else { 0.0 };
        let counter = PRINT.1 - FOOT - COUNTER;
        for (i, p) in self.team.iter().enumerate().filter(|(_, p)| t > p.comes - COMES.1) {
            let out = p.left <= 0.0;
            // up in the air as it comes; then it hops on every beat, once all have come and the star is on
            let falls = COMES.0 * dmath::pow(((p.comes - t) / COMES.1).clamp(0.0, 1.0), 2.0);
            let since = t - self.star + if self.star - p.comes > 1.5 * beat { beat } else { 0.0 };
            let hop = if out || since < 0.0 {
                0.0
            } else {
                let up = if i == self.best { HOPS.1 } else { HOPS.0 };
                up * dmath::sin((since.rem_euclid(beat) / beat / 0.55).min(1.0) * dmath::PI)
            };
            let glass = Glass {
                sprites: &pic.art.sprites[self.side.index()],
                ink: self.ink,
                r,
                ring,
                bright: 1.08,
                out,
            };
            let across = middle + (i as f64 - (n as f64 - 1.0) / 2.0) * apart;
            let stands = counter + ON_COUNTER - glass.reach();
            let c = on_print((across, stands - hop - falls));
            let off = (4.0, 6.0 + 0.8 * (hop + falls));
            if out {
                glass.draw(s, c, off, 0.5);
                let sign = paint::rest(1.5 * r);
                let at = (
                    c.0.round() as i32 - (sign.w / 2) as i32,
                    c.1.round() as i32 - (sign.h / 2) as i32,
                );
                over(s, &fat(&sign, 2), (at.0 - 2, at.1 - 2), INK, 1.0);
                over(s, &sign, at, [255.0, 248.0, 232.0], 1.0);
            } else {
                // the page's own glass, with what it has left in it, slopping as it hops
                paint::soft_disc(s, (c.0 + off.0, c.1 + off.1), glass.reach(), 7.0, 0.5);
                let drink = Drink {
                    wave: 0.8 + 0.2 * hop,
                    bubbles: 9,
                    ..Drink::still(p.left)
                };
                paint::page_glass(s, pic, self.side, (c, glass.reach() - 2.0), drink, t);
            }
            let best = i == self.best;
            let done = ((t - p.comes) / COUNTS).clamp(0.0, 1.0) * p.damage;
            let letters = Letters {
                turn: -PRINT_TURN,
                drop: Some(((0, 2), INK)),
                ..Letters::inked(
                    if n == 4 { 2 } else { 3 },
                    if best {
                        ([255.0, 240.0, 150.0], [255.0, 196.0, 60.0])
                    } else {
                        ([255.0, 250.0, 236.0], CREAM)
                    },
                )
            };
            let words = format!("{}", done.round() as i64);
            let high = f64::from(letters.size) * 7.0 / 2.0;
            let (x, y) = on_print((across, counter + 15.0 + high));
            // under its glass; the last one of a row as far left of that as keeps it clear of the app's buttons
            let widest = opening::width(&format!("{}", p.damage.round() as i64), letters.size);
            let right = f64::from(SAFE_BUTTONS.0) - f64::from(widest) / 2.0 - NUMBER_INK;
            let on = letters.write(s, &words, (x.min(right), y), Stand::Middle, 1.0);
            note(log, on, &words);
            if best && t >= self.star {
                let size = if n == 4 { STAR.1 } else { STAR.0 };
                let u = t - self.star;
                let k = 1.0 + 1.4 * (1.0 - u / 0.10).max(0.0);
                let far = glass.reach();
                star(s, (c.0 - 0.74 * far, c.1 - 0.80 * far), size * k);
            }
        }
    }

    /// The note heads that fall all through the ending, `u` seconds after the headline landed: in the winners' colour,
    /// its light tone, gold and cream, some with their stem.
    fn confetti(&self, img: &mut Rgb8, u: f64) {
        let (n, (y0, y1), speed) = CONFETTI;
        let cols = [self.ink.col, self.ink.light, GOLD, [255.0, 246.0, 226.0]];
        for i in 0..n {
            let roll = |k: u64| px::rnd(5, 7 * i + k);
            let x = roll(0) * W as f64;
            let y = y0 + (roll(1) + u * speed * (0.5 + 0.5 * roll(2))).fract() * (y1 - y0);
            let k = 0.62 + 0.5 * roll(3);
            let (m, c) = paint::head(6.4 * k, 4.4 * k, -60.0 + 120.0 * roll(4) + 40.0 * u);
            let at = (x.round() as i32, y.round() as i32);
            over(img, &fat(&m, 1), (at.0 - c - 1, at.1 - c - 1), INK, 1.0);
            over(img, &m, (at.0 - c, at.1 - c), cols[(roll(5) * 4.0) as usize % 4], 1.0);
        }
    }
}

/// The headline of the winners `name`, `balls` of them, in `tones`: its lines, each with its letters and its middle.
fn headline(name: &str, balls: usize, tones: Tones) -> Vec<(String, Poster, (f64, f64))> {
    let win = if balls > 1 { "WIN" } else { "WINS" };
    let whole = format!("{name} {win}");
    let set = |size: f64| Poster {
        size,
        tones,
        ..HEADLINE
    };
    let safe = |letters: Poster, words: &str, at: (f64, f64)| {
        let size = letters.size * (1.0 + PUNCH.0);
        let [x0, y0, x1, y1] = Poster { size, ..letters }.takes(words, at);
        safe_overshoot(x0, y0, x1, y1) == 0
    };
    let fits = [HEADLINE.size, SMALLER[0], SMALLER[1]]
        .into_iter()
        .find(|&size| safe(set(size), &whole, HEADLINE_AT));
    if let Some(size) = fits {
        return vec![(whole, set(size), HEADLINE_AT)];
    }
    let (size, smaller, rows) = TWO_LINES;
    let [first, second] = rows.map(|y| (HEADLINE_AT.0, y));
    let flat = Poster { arc: -3.0, ..set(size) };
    let mut named = flat;
    while !safe(named, name, first) && named.size > 1.0 {
        named.size *= smaller;
    }
    vec![(name.to_string(), named, first), (win.to_string(), flat, second)]
}

/// A side's ink as poster letters wear it: a dark foot, its colour, and lighter and lighter tones of it.
fn tones(ink: &Ink) -> Tones {
    let white = [255.0; 3];
    [
        ink.col.map(|v| 0.38 * v),
        ink.col,
        mix(ink.col, white, 0.45),
        mix(ink.col, white, 0.88),
        white,
    ]
}

/// Where the point (`x`, `y`) of the photo, from its top left, lies on the frame.
fn on_print((x, y): (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (x - PRINT.0 / 2.0, y - PRINT.1 / 2.0);
    let (c, s) = (dmath::cos(PRINT_TURN.to_radians()), dmath::sin(PRINT_TURN.to_radians()));
    (PRINT_AT.0 + dx * c - dy * s, PRINT_AT.1 + dx * s + dy * c)
}

/// The box DAMAGE DONE takes on the photo's foot.
fn printed_on() -> [i32; 4] {
    let (x, y) = on_print(CAPTION_AT);
    let half = f64::from(opening::width(CAPTION, 2)) / 2.0;
    [
        (x - half) as i32,
        (y - 10.0) as i32,
        (x + half).ceil() as i32,
        (y + 10.0).ceil() as i32,
    ]
}

/// What is printed on the photo's foot, and where its middle is.
const CAPTION: &str = "DAMAGE DONE";
const CAPTION_AT: (f64, f64) = (PRINT.0 / 2.0, PRINT.1 - 14.0);

/// Paints the print as it lies on the page, with its shadow, but without the team.
fn print(ink: &Ink) -> Layer {
    let mut on = Layer::new(PRINT_ON);
    let (c, s) = (dmath::cos(PRINT_TURN.to_radians()), dmath::sin(PRINT_TURN.to_radians()));
    // the point of the photo under a pixel of the frame
    let under = |x: i32, y: i32| {
        let (dx, dy) = (f64::from(x) - PRINT_AT.0, f64::from(y) - PRINT_AT.1);
        (dx * c + dy * s + PRINT.0 / 2.0, -dx * s + dy * c + PRINT.1 / 2.0)
    };
    let inside = |(u, v): (f64, f64)| u >= 0.0 && v >= 0.0 && u < PRINT.0 && v < PRINT.1;
    let [x0, y0, x1, y1] = PRINT_ON;
    let mut shape: Img<u8> = Img::new((x1 - x0) as usize, (y1 - y0) as usize, 1);
    for (i, o) in shape.data.iter_mut().enumerate() {
        let w = (x1 - x0) as usize;
        *o = u8::from(inside(under(x0 + (i % w) as i32, y0 + (i / w) as i32)));
    }
    paint::shadow(&mut on, &shape, (x0, y0), (5, 11), 6, 0.62);
    over(&mut on, &fat(&shape, 1), (x0 - 1, y0 - 1), INK, 1.0);
    for y in y0..y1 {
        for x in x0..x1 {
            let (u, v) = under(x, y);
            if inside((u, v)) {
                on.mix(x, y, printed(ink, u, v), 1.0);
            }
        }
    }
    on.tooth();
    let caption = Letters {
        turn: -PRINT_TURN,
        ..Letters::plain(2, INK)
    };
    caption.write(&mut on, CAPTION, on_print(CAPTION_AT), Stand::Middle, 1.0);
    on
}

/// The colour of the print at (`u`, `v`) from its top left: its border's paper, a line of ink round the picture, the
/// winners' colour in rays, and the counter.
fn printed(ink: &Ink, u: f64, v: f64) -> V3 {
    let (w, h) = (PRINT.0 - 2.0 * BORDER, PRINT.1 - BORDER - FOOT);
    let (x, y) = (u - BORDER, v - BORDER);
    if x < -1.0 || y < -1.0 || x >= w + 1.0 || y >= h + 1.0 {
        let k = 0.97 + 0.05 * vnoise(u / 30.0, v / 30.0, 4);
        return [250.0, 242.0, 224.0].map(|c| c * k);
    }
    if x < 0.0 || y < 0.0 || x >= w || y >= h {
        return INK;
    }
    let down = y - (h - COUNTER);
    if down >= 0.0 {
        return match down {
            d if d < 2.0 => [236.0, 186.0, 104.0],
            d if d < 4.0 => [140.0, 86.0, 40.0],
            d => paint::wood([118.0, 66.0, 36.0], x, d, 14).map(|c| c * (1.15 - 0.45 * d / COUNTER)),
        };
    }
    let (sectors, light, dark) = RAYS;
    let way = (dmath::atan2(y - 0.62 * h, x - w / 2.0) + 0.05) / (2.0 * dmath::PI) * sectors;
    let k = if way.floor().rem_euclid(2.0) == 0.0 {
        light
    } else {
        dark
    };
    let off = dmath::hypot((x - w / 2.0) / (0.55 * w), (y - 0.45 * h) / (0.62 * h));
    let k = k * (1.30 - 0.62 * off.min(1.25));
    let warm = 60.0 * dmath::exp(-(off / 0.55) * (off / 0.55));
    [0, 1, 2].map(|i| ink.col[i] * k + warm * [1.0, 0.92, 0.75][i])
}

/// The best one's gold star at `c`, its points `r` pixels out, in ink.
fn star<S: Surface + ?Sized>(s: &mut S, c: (f64, f64), r: f64) {
    let n = r.ceil() as i32 + 1;
    let side = (2 * n + 1) as usize;
    let fifth = 2.0 * dmath::PI / 5.0;
    // the edge from a notch to the point beside it
    let (notch, tip) = (
        (STAR.2 * r, 0.0),
        (r * dmath::cos(fifth / 2.0), r * dmath::sin(fifth / 2.0)),
    );
    let mut m: Img<u8> = Img::new(side, side, 1);
    for (i, o) in m.data.iter_mut().enumerate() {
        let (x, y) = ((i % side) as f64 - f64::from(n), (i / side) as f64 - f64::from(n));
        let off = (dmath::atan2(x, -y).rem_euclid(fifth) - fifth / 2.0).abs();
        let d = dmath::hypot(x, y);
        let (px, py) = (d * dmath::cos(off), d * dmath::sin(off));
        let side = (tip.0 - notch.0) * (py - notch.1) - (tip.1 - notch.1) * (px - notch.0);
        *o = u8::from(side >= 0.0);
    }
    let at = (c.0.round() as i32 - n, c.1.round() as i32 - n);
    let edge = fat(&m, 2);
    over(s, &edge, (at.0 - 2, at.1), INK, 1.0);
    over(s, &edge, (at.0 - 2, at.1 - 2), INK, 1.0);
    face(s, &m, at, ([255.0, 240.0, 140.0], [255.0, 176.0, 30.0]), 1.0);
}

/// The red stamp `word` for `who`, `u` seconds after it came down on the photo's corner; nothing before.
fn stamp(img: &mut Rgb8, log: &mut DrawLog, word: &str, who: &str, u: f64) {
    if u < 0.0 {
        return;
    }
    let ((cx, cy), turn, _) = STAMP;
    let wide = opening::width(word, 4).max(opening::width(who, 2)) + 16;
    let k = 1.0 + 0.6 * (1.0 - u / 0.10).max(0.0);
    // the plate and its two lines, turned about its middle
    let plate = paint::slab(wide as usize, 62, &[]);
    let mut line = plate.clone();
    for y in 3..plate.h - 3 {
        line.row_mut(y)[3..plate.w - 3].fill(0);
    }
    let set = |m: &Img<u8>| paint::turned(&paint::grown(m, k), turn);
    let (plate, line) = (set(&plate), set(&line));
    let at = (
        (cx - plate.w as f64 / 2.0).round() as i32,
        (cy - plate.h as f64 / 2.0).round() as i32,
    );
    paint::shadow(img, &plate, at, (3, 5), 3, 0.55);
    over(img, &fat(&plate, 2), (at.0 - 2, at.1 - 2), INK, 1.0);
    over(img, &plate, at, SLIP, 1.0);
    over(img, &line, at, RED, 1.0);
    let (c, s) = (dmath::cos(turn.to_radians()), dmath::sin(turn.to_radians()));
    for (words, size, down) in [(word, 4, -9.0), (who, 2, 16.0)] {
        let letters = Letters {
            turn,
            grow: k,
            ..Letters::plain(size, RED)
        };
        let on = letters.write(img, words, (cx + down * k * s, cy + down * k * c), Stand::Middle, 1.0);
        // (while it is still coming down nobody reads it)
        if k <= 1.0 {
            note(log, on, words);
        }
    }
}

/// The ask, WANT A FIGHT? COMMENT YOUR MATCH-UP on its beer mat, `up` pixels over where it lies on the photo's foot and
/// `dx` pixels right of there.
pub(super) fn ask(img: &mut Rgb8, log: &mut DrawLog, up: i32, dx: i32) {
    static MAT_KEPT: OnceLock<Mat> = OnceLock::new();
    let (mat, words) = MAT_KEPT.get_or_init(mat);
    mat.lay(img, (dx, -up), 1.0);
    // (a word half out of the picture is on its way in or out: nobody reads it yet)
    for &([x0, y0, x1, y1], word) in words.iter().filter(|_| dx == 0) {
        note(log, [x0, y0 - up, x1, y1 - up], word);
    }
}

/// The ask's mat as it is painted once, and its words with their boxes.
type Mat = (Layer, Vec<([i32; 4], &'static str)>);

/// Paints the ask's mat, and says where its words are.
fn mat() -> Mat {
    let ((x0, x1), y0, h) = MAT;
    let mut on = Layer::new([0, y0 - 16, W as i32, (y0 + h + 24).min(H as i32)]);
    let (w, high) = ((x1 - x0) as usize, h as usize);
    let flat = paint::slab(w, high, &MAT_CORNERS);
    let mut line: Img<u8> = Img::new(w, high, 1);
    for y in 0..high {
        for x in 0..w {
            let edge = x.min(y).min(w - 1 - x).min(high - 1 - y);
            line.row_mut(y)[x] = u8::from((3..5).contains(&edge));
        }
    }
    let c = (f64::from(x0 + x1) / 2.0, f64::from(y0) + f64::from(h) / 2.0);
    let (shape, line) = (paint::turned(&flat, MAT_TURN), paint::turned(&line, MAT_TURN));
    let at = (
        (c.0 - shape.w as f64 / 2.0).round() as i32,
        (c.1 - shape.h as f64 / 2.0).round() as i32,
    );
    paint::shadow(&mut on, &shape, at, (3, 6), 4, 0.6);
    over(&mut on, &fat(&shape, 1), (at.0 - 1, at.1 - 1), INK, 1.0);
    for y in 0..shape.h {
        for (x, _) in shape.row(y).iter().enumerate().filter(|&(_, &on)| on != 0) {
            let k = 0.95 + 0.08 * vnoise(x as f64 / 6.0, y as f64 / 6.0, 5);
            on.mix(at.0 + x as i32, at.1 + y as i32, SLIP.map(|v| v * k), 1.0);
        }
    }
    on.tooth();
    over(&mut on, &line, at, RED, 1.0);
    let mut words = Vec::new();
    let (cos, sin) = (dmath::cos(MAT_TURN.to_radians()), dmath::sin(MAT_TURN.to_radians()));
    for (text, letters, down) in [
        ("WANT A FIGHT?", Letters::plain(3, RED), 19.5),
        ("COMMENT YOUR MATCH-UP", Letters::plain(2, INK), 43.0),
    ] {
        let down = down - f64::from(h) / 2.0;
        let letters = Letters {
            turn: MAT_TURN,
            ..letters
        };
        let at = (c.0 + down * sin, c.1 + down * cos);
        words.push((letters.write(&mut on, text, at, Stand::Middle, 1.0), text));
    }
    (on, words)
}

/// Files the word `word` on the box `b` in the draw log.
fn note(log: &mut DrawLog, [x0, y0, x1, y1]: [i32; 4], word: &str) {
    log.note(x0, y0, x1, y1, Kind::Label, word);
}

#[cfg(test)]
mod tests {
    use bf_barfight::kit::KITS;
    use bf_core::roster::shown_name;

    use super::*;

    /// The winners' line fits, whoever wins: for each of the fighters, alone and as a team, every line of it is inside the
    /// phone's safe zone at its biggest, on a beat's punch, and big enough to be read across a room.
    #[test]
    fn every_winners_line_fits() {
        for (kit, balls) in KITS.iter().flat_map(|kit| [(kit, 1), (kit, 3)]) {
            let name = team_name(&opening::clean(shown_name(kit.fighter), 40), balls);
            let lines = headline(&name, balls, HEADLINE.tones);
            let words: Vec<&str> = lines.iter().map(|(words, ..)| words.as_str()).collect();
            assert_eq!(
                words.join(" "),
                format!("{name} WIN{}", if balls > 1 { "" } else { "S" })
            );
            for (words, letters, at) in &lines {
                let most = Poster {
                    size: letters.size * (1.0 + PUNCH.0),
                    ..*letters
                };
                let [x0, y0, x1, y1] = most.takes(words, *at);
                assert_eq!(
                    safe_overshoot(x0, y0, x1, y1),
                    0,
                    "{words} at {:.0}: {x0} to {x1}",
                    letters.size
                );
                assert!(letters.size >= 20.0, "{words}: {:.0}", letters.size);
            }
        }
    }
}
