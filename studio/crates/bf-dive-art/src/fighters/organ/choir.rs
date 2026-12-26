//! TOCCATA: the ghost choir, a row of round white singers in wine red robes, each with a green candle, and the one place in it
//! where nobody stands but the moonlight.

use super::super::prelude::*;
use super::pipes::NIGHT;

type P2 = (f64, f64);

const ROBE: V3 = [162.0, 22.0, 62.0];
const ROBE_LIT: V3 = [222.0, 52.0, 96.0];
const ROBE_DARK: V3 = [96.0, 10.0, 46.0];
const SHEET: V3 = [250.0, 248.0, 255.0];
const SHEET_DARK: V3 = [190.0, 186.0, 230.0];
const THROAT: V3 = [70.0, 6.0, 40.0];
const WAX: V3 = [250.0, 240.0, 210.0];
pub const FLAME: V3 = [60.0, 232.0, 104.0];
const FLAME_LIT: V3 = [222.0, 255.0, 180.0];
pub const MOON: V3 = [178.0, 218.0, 255.0];
pub const FOG: V3 = [208.0, 198.0, 234.0];

/// The row: where it walks to, and its gap.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    /// 0: to the right, 2: to the front, 4: to the left.
    pub dir: i32,
    /// How many squares it is wide, and how many lines it can walk.
    pub lanes: i32,
    pub lines: i32,
    /// The lane that is empty.
    pub gap: i32,
}

impl Row {
    /// The one that `t` tells of.
    pub fn of(s: &Scene, t: &Told) -> Option<Row> {
        let q = t.sq.first()?;
        let many = |long: f64| (long / Geo::SQ).round() as i32;
        let (w, h) = (many(s.geo.x1() - s.geo.x0), many(s.geo.depth()));
        let dir = t.n.round() as i32;
        Some(if dir == 2 {
            Row {
                dir,
                lanes: w,
                lines: h,
                gap: q.c.into(),
            }
        } else {
            Row {
                dir,
                lanes: h,
                lines: w,
                gap: q.r.into(),
            }
        })
    }

    /// The middle of its lane `i` when it is on `line`; fractions are between two lines.
    pub fn at(&self, s: &Scene, i: i32, line: f64) -> P2 {
        let i = f64::from(i);
        match self.dir {
            0 => s.geo.tc(line, i),
            2 => s.geo.tc(i, line),
            _ => s.geo.tc(f64::from(self.lines - 1) - line, i),
        }
    }

    /// Its lanes with a singer in them.
    pub fn singers(self) -> impl Iterator<Item = i32> {
        (0..self.lanes).filter(move |&i| i != self.gap)
    }

    /// To which side it looks: -1, 0 or 1.
    pub fn looks(&self) -> f64 {
        match self.dir {
            0 => 1.0,
            2 => 0.0,
            _ => -1.0,
        }
    }
}

/// One of them.
#[derive(Clone, Copy, Debug)]
pub struct Singer {
    /// How much of it is out of the boards, 0 to 1.
    pub out: f64,
    /// How wide its mouth is open, 0 to 1.
    pub sings: f64,
    /// To which side it looks, -1 to 1.
    pub looks: f64,
    /// How tall it is against the others.
    pub tall: f64,
    /// How far its robe and its flame are blown back, page units to the right.
    pub blown: f64,
}

impl Singer {
    /// How high they are.
    const HIGH: f64 = 90.0;
    /// Where the candle is.
    const CANDLE: f64 = -37.0;

    /// Its foot at the page's `(0, 0)`.
    pub fn draw(&self, tool: &mut Tool, b: f64) {
        let sunk = (1.0 - self.out) * Singer::HIGH;
        let p = |x: f64, y: f64| (x, (self.tall * y - sunk).max(0.0));
        let hem = |x: f64, y: f64| p(x + self.blown, y + 2.0 * wave(0.8 * b + x / 60.0));
        tool.slab(
            &[
                hem(-45.0, 6.0),
                hem(-30.0, 0.0),
                hem(-15.0, 7.0),
                hem(0.0, 0.0),
                hem(15.0, 7.0),
                hem(30.0, 0.0),
                hem(45.0, 6.0),
                p(35.0, 30.0),
                p(22.0, 47.0),
                p(-22.0, 47.0),
                p(-35.0, 30.0),
            ],
            ROBE,
        )
        .flat();
        tool.slab(
            &[
                hem(-45.0, 6.0),
                hem(-30.0, 0.0),
                p(-20.0, 30.0),
                p(-14.0, 47.0),
                p(-22.0, 47.0),
                p(-35.0, 30.0),
            ],
            ROBE_LIT,
        )
        .flat();
        tool.slab(
            &[
                hem(45.0, 6.0),
                hem(30.0, 0.0),
                hem(17.0, 6.0),
                p(17.0, 30.0),
                p(13.0, 47.0),
                p(22.0, 47.0),
                p(35.0, 30.0),
            ],
            ROBE_DARK,
        )
        .flat();
        tool.slab(&[hem(-8.0, 3.0), hem(3.0, 1.0), p(1.0, 32.0)], ROBE_DARK)
            .flat();
        // its collar
        tool.slab(
            &[
                p(-24.0, 47.0),
                p(-17.0, 34.0),
                p(-8.0, 41.0),
                p(0.0, 31.0),
                p(8.0, 41.0),
                p(17.0, 34.0),
                p(24.0, 47.0),
            ],
            SHEET,
        )
        .flat();
        // its round head
        let round = |x: f64, y: f64, rx: f64, ry: f64| -> Vec<P2> {
            (0..18)
                .map(|i| {
                    let a = f64::from(i) * dmath::TAU / 18.0;
                    p(x + rx * dmath::cos(a), y + ry * dmath::sin(a))
                })
                .collect()
        };
        let x = 4.0 * self.looks;
        tool.slab(&round(x, 64.0, 27.0, 25.0), SHEET_DARK).flat();
        tool.slab(&round(x - 3.0, 66.0, 23.5, 22.0), SHEET).flat();
        // its face: it sings with its whole head
        let fx = x + 6.0 * self.looks;
        let high = |y: f64| self.tall * y - sunk;
        if high(70.0) > 6.0 {
            for side in [-1.0, 1.0] {
                tool.oval((fx + 10.0 * side, high(72.0)), 4.2, 6.4 - 2.2 * self.sings, NIGHT)
                    .flat();
            }
        }
        if high(56.0) > 10.0 {
            let (rx, ry) = (6.5 + 2.5 * self.sings, 4.0 + 9.5 * self.sings);
            tool.oval((fx, high(58.0)), rx, ry, THROAT).flat();
        }
        // its candle, and the sleeve that holds it
        let c = Singer::CANDLE;
        if high(30.0) > 4.0 {
            tool.taper(&[p(-20.0, 40.0), p(-29.0, 27.0), p(c + 4.0, 23.0)], 8.0, 9.0, ROBE_LIT);
            wick(tool, (c, high(12.0).max(0.0)), 1.0, self.blown, b);
            tool.dot((c + 2.0, high(21.0)), 7.5, SHEET);
        }
    }
}

/// A candle on `tool`'s page, its foot at `at`, `k` of its size, with its green flame.
fn wick(tool: &mut Tool, at: P2, k: f64, blown: f64, b: f64) {
    let flicker = 2.4 * wave(1.7 * b + 0.01 * at.0) + 0.6 * blown;
    let (x, y) = at;
    tool.rod((x, y + 5.0 * k), (x, y + 24.0 * k), 5.6 * k, WAX);
    let tip = (x + flicker, y + (54.0 + 3.0 * wave(2.3 * b)) * k);
    tool.taper(
        &[(x, y + 32.0 * k), (x + 0.4 * flicker, y + 41.0 * k), tip],
        8.0 * k,
        1.5 * k,
        FLAME,
    )
    .flat();
    tool.taper(
        &[(x, y + 31.0 * k), (x + 0.3 * flicker, y + 40.0 * k)],
        4.0 * k,
        1.4 * k,
        FLAME_LIT,
    )
    .flat();
}

/// The candle of the singer at floor point `at` while nobody holds it yet: it stands on the boards, `k` (0 to 1) of it.
pub fn candle(fx: &mut Fx, at: P2, k: f64, b: f64) {
    if k <= 0.05 {
        return;
    }
    let mut tool = Tool::new(Place::facing(up(at, 0.0), 0.0));
    wick(&mut tool, (Singer::CANDLE, 0.0), k, 0.0, b);
    fx.tool(tool);
    fx.glow((at.0 + Singer::CANDLE, at.1, 58.0), 52.0, FLAME, 0.4 * k);
}

/// The singer of a lane at floor point `at`, and the light of its candle.
pub fn singer(fx: &mut Fx, at: P2, one: Singer, sways: f64, b: f64) {
    if one.out <= 0.04 {
        return;
    }
    let mut tool = Tool::new(Place::facing(up(at, 0.0), sways));
    one.draw(&mut tool, b);
    fx.tool(tool);
    if one.out > 0.7 {
        fx.glow((at.0 + Singer::CANDLE, at.1 + 2.0, 74.0), 46.0, FLAME, 0.32);
    }
}

/// The moon shines on floor point `at`, `k` (0 to 1) of it: a soft slanting beam.
pub fn moonlight(fx: &mut Fx, at: P2, k: f64) {
    if k <= 0.0 {
        return;
    }
    let beam = |foot: f64, top: f64, a: f64| {
        let q = |x: f64, h: f64| (at.0 + x + 0.16 * h, at.1 - 20.0, h);
        (
            vec![q(-foot, 0.0), q(foot, 0.0), q(top, 520.0), q(-top, 520.0)],
            MOON,
            a * k,
        )
    };
    fx.panes(
        up((at.0, at.1 - 20.0), 0.0),
        bf_picture::dive::air::Panes {
            edge: Vec::new(),
            panes: vec![beam(46.0, 26.0, 0.2), beam(30.0, 15.0, 0.2)],
            glint: 0.0,
        },
    );
}
