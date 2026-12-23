//! Its panel on the VS card: over the drum heads its panel always had, one big leg in a striped sock swings an orange boot into the VS as that slams
//! down. Nothing here may read the fight: the app draws the card before there is one.

use bf_core::dmath;
use bf_picture::img::RgbF;
use bf_picture::title::layout::{self, Layout};

use super::body::{boot, sock};
use super::lay::{Board, INK, Lay, P2, Rgb, WHITE, star};

/// How many pictures there are, at the card's 15 a second: more than the card ever shows, so that it kicks once.
pub(crate) const PICTURES: usize = 32;
/// The picture on which the boot is there: the VS slams on beat 2.
pub(crate) const HITS: usize = 6;
/// How big the boot is, and how thick its leg.
const BOOT: f64 = 3.1;
const LEG: f64 = 40.0;
const YELLOW: Rgb = [255, 204, 51];

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Where the leg is on picture `i`: hip, knee, ankle, and how the boot is turned; on the lower half, where the kick goes up.
fn pose(i: usize) -> ([P2; 3], f64) {
    const HIP: P2 = (-46.0, 566.0);
    let lerp = |a: P2, b: P2, u: f64| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
    let (drawn, there) = (((-14.0, 640.0), 40.0), ((92.0, 432.0), -50.0));
    let x = i as f64;
    let whip = [0.0, 0.0, 0.0, 0.12, 0.42, 0.8];
    let (u, back) = if i < HITS {
        (whip[i], 0.0)
    } else {
        // it gives a little, and stays with its toe on them
        (
            1.0,
            9.0 * dmath::exp(-(x - HITS as f64) * 0.55) * dmath::sin((x - HITS as f64) * 1.7),
        )
    };
    let mut a = lerp(drawn.0, there.0, u);
    a = (a.0 - 0.64 * back, a.1 + 0.77 * back);
    // the knee is ahead of the line from the hip to the ankle until the leg is stretched
    let mid = lerp(HIP, a, 0.52);
    let bent = 44.0 * (1.0 - u) + 13.0;
    let knee = (mid.0 + 0.8 * bent, mid.1 - 0.5 * bent);
    ([HIP, knee, a], drawn.1 + (there.1 - drawn.1) * u)
}

/// Picture `i`, over the panel as it was.
pub(crate) fn draw(base: &mut RgbF, card: &Layout, i: usize) {
    let bare = base.clone();
    let side = layout::side();
    for lower in [true, false] {
        // the card moves the panel along the crack as time goes: the leg stays where it is
        let d = layout::dd();
        let t = (i as f64 + 0.5) / 15.0;
        let drift = (t - 0.86) * 36.0 * if lower { -1.0 } else { 1.0 };
        let (ox, oy) = ((d[0] * drift).round(), (d[1] * drift).round());
        // the upper half is the lower one turned half round
        let at = |p: P2| {
            if lower {
                (p.0 - ox, p.1 - oy)
            } else {
                (360.0 - p.0 - ox, 640.0 - p.1 - oy)
            }
        };
        let turn = if lower { 0.0 } else { 180.0 };
        let l = leg(i, at, turn);
        let mut only = Lay::frame();
        for y in 0..base.h as i32 {
            for x in 0..base.w as i32 {
                if (side.px(x as usize, y as usize)[0] < 0.0) == lower
                    && let Some(c) = l.get(x, y)
                {
                    only.put(x, y, c);
                }
            }
        }
        only.on(base, 1.0);
    }
    shade(base, &bare, card);
}

fn leg(i: usize, at: impl Fn(P2) -> P2, turn: f64) -> Lay {
    let mut l = Lay::frame();
    let (p, deg) = pose(i);
    let since = i as f64 - HITS as f64;
    if (0.0..6.0).contains(&since) {
        // the bang where the toe is
        let c = at((150.0, 366.0));
        let out = [70.0, 92.0, 88.0, 84.0, 70.0, 48.0][since as usize];
        let mut s = Lay::round(c, 104.0, 104.0);
        s.poly(&star(c, out, 0.62 * out, 11, 0.2), WHITE);
        let mut s = s.ink(3);
        s.poly(&star(c, 0.84 * out, 0.54 * out, 11, 0.2), YELLOW);
        l.lay(&s);
    }
    let mut s = Lay::frame();
    sock(&mut s, &p.map(&at), LEG, 27.0);
    s.edge(4, INK);
    s.edge(1, WHITE);
    l.lay(&s);
    let mut s = Lay::frame();
    boot(&mut s, &Board::new(at(p[2]), BOOT, deg + turn, false), 0.0);
    s.edge(4, INK);
    s.edge(1, WHITE);
    l.lay(&s);
    if (0.0..1.0).contains(&(since + 1.0)) || since == 0.0 {
        // the swing's streaks behind the heel
        let w = [0.77, 0.64];
        for k in [-1.0, 0.0, 1.0] {
            let q = |far: f64| {
                at((
                    p[2].0 - 30.0 - w[1] * far + 24.0 * k * w[0],
                    p[2].1 + 26.0 + w[0] * far + 24.0 * k * w[1],
                ))
            };
            l.line(&[q(14.0), q(64.0)], 4.0, WHITE);
        }
    }
    l
}

/// What of the leg lies under the name is in its shade, so that the name reads.
fn shade(base: &mut RgbF, bare: &RgbF, card: &Layout) {
    let side = layout::side();
    for y in 0..base.h {
        for x in 0..base.w {
            if base.px(x, y) == bare.px(x, y) {
                continue;
            }
            let word = &card.words[if side.px(x, y)[0] > 0.0 { 0 } else { 2 }];
            let off = |p: usize, mid: f64, half: f64| ((p as f64 - mid).abs() - half).max(0.0) / 18.0;
            // half a letter of the card's font is three of its pixels wide and high
            let half = 3.0 * f64::from(word.scale);
            let far = dmath::hypot(off(x, word.cx, half * word.text.len() as f64), off(y, word.cy, half));
            let k = 1.0 - 0.5 * (1.0 - ss(0.0, 1.0, far));
            for c in base.px_mut(x, y) {
                *c *= k;
            }
        }
    }
}
