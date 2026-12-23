//! The squares that are lit up ([`super::cue::Cell`]): the floor's own light panels, showing where a hit went, where one is
//! coming, and what is out of order.

use bf_core::dmath;

use super::cue::{Cell, CellStyle};
use super::fx::WHITE;
use super::geo::Geo;
use super::pen::{INK, Pen, mix};
use super::sheet::Sheet;
use crate::camera::V3;

/// `c` deeper: its strongest part full, the others down by `power`.
fn deep(c: V3, power: f64) -> V3 {
    let top = c[0].max(c[1]).max(c[2]).max(1.0);
    c.map(|v| 255.0 * dmath::pow(v / top, power))
}

/// Lights square `cell` of the stage `geo` on its top `sheet`, `k` strong; `beat` is 1 on the beat and falls until the next.
pub(super) fn draw(sheet: &mut Sheet, geo: &Geo, cell: &Cell, k: f64, beat: f64) {
    if k <= 0.005 {
        return;
    }
    let (x, y, sq, _) = geo.sq_rect(f64::from(cell.sq.c), f64::from(cell.sq.r), 0.0);
    // a panel `ins` in from the square's edge
    let panel = |pen: &mut Pen, ins: f64, col: V3, a: f64| {
        let side = sq - 2.0 * ins;
        pen.rrect(x + ins, y + ins, side, side, 4.0 + 0.5 * ins, col, a);
    };
    let k1 = k.min(1.0);
    match cell.style {
        CellStyle::Lit => {
            // (deeper than the colour itself, or the lamps would bleach it)
            let deep = deep(cell.col, 1.45);
            let mut pen = sheet.lit();
            panel(&mut pen, 2.0, mix(deep, INK, 0.62), 0.88 * k1);
            panel(&mut pen, 6.0, mix(deep, INK, 0.16), 0.70 * k1);
            panel(&mut pen, 17.0, deep, 0.45 * k1);
            let mut pen = sheet.light();
            // past 1 it flashes
            let over = (k - 1.0).max(0.0);
            panel(&mut pen, 6.0, deep, (0.07 + 0.09 * beat) * k1 + 0.5 * over);
            panel(&mut pen, 16.0, deep, (0.05 + 0.08 * beat) * k1 + 0.4 * over);
            panel(&mut pen, 30.0, mix(deep, WHITE, 0.25), 0.05 * k1 + 0.5 * over);
        }
        CellStyle::Warn => {
            let mut pen = sheet.lit();
            panel(&mut pen, 6.0, cell.col, (0.12 + 0.16 * beat) * k1);
            for (right, front) in [(false, false), (true, false), (false, true), (true, true)] {
                let at = |far: bool| if far { sq - 8.0 } else { 8.0 };
                let into = |far: bool| if far { -26.0 } else { 26.0 };
                let (cx, cy) = (x + at(right), y + at(front));
                pen.line((cx, cy), (cx + into(right), cy), 6.0, cell.col, 0.95 * k1);
                pen.line((cx, cy), (cx, cy + into(front)), 6.0, cell.col, 0.95 * k1);
            }
            let mut pen = sheet.light();
            panel(&mut pen, 6.0, cell.col, 0.16 * beat * k1);
        }
        CellStyle::Edge => {
            let mut pen = sheet.lit();
            for (ins, a) in [(3.0, 0.9), (8.0, 0.4)] {
                let s = sq - 2.0 * ins;
                for (px, py, w, h) in [
                    (0.0, 0.0, s, 4.0),
                    (0.0, s - 4.0, s, 4.0),
                    (0.0, 0.0, 4.0, s),
                    (s - 4.0, 0.0, 4.0, s),
                ] {
                    pen.rect(x + ins + px, y + ins + py, w, h, cell.col, a * k1);
                }
            }
        }
        CellStyle::Dark => panel(&mut sheet.paint(), 0.0, [10.0, 7.0, 18.0], 0.8 * k1),
    }
}
