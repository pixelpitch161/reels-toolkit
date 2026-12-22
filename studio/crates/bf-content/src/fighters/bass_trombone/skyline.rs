//! The gravestones outside the two far ropes: one more for every row that hit, from the LEFT and RIGHT corners up toward
//! the TOP one, the fight's own score kept in stone. They stand across the ropes' line, one behind the other, because in
//! LAST LAUGH! they are the dominoes.
//!
//! They are painted on the floor's picture, under the far ropes, on the ring's own apron, so they need no ground of the
//! arena's.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::V3;

use super::row::DOME;
use super::sound::{ROW, SILENT, row_beat};
use super::stone::{Block, CARVED, FLAT, Pose, Solid, Spot, W2, grave, part, plate, spring};

/// How far out they stand, where the first one is along the ropes, and the step from one to the next.
const OUT: f64 = 3.6;
const FIRST: f64 = 2.45;
const STEP: f64 = 0.8;
/// Their thickness and width, and how tall the first and the last one are.
const TH: f64 = 0.2;
const WIDE: f64 = 0.7;
const TALL: (f64, f64) = (1.05, 1.75);
/// How far they are turned out of their line, toward us (radians).
const TURN: f64 = 0.62;
/// Seconds one takes to come up, and to sink.
const SHOOT: f64 = 0.16;
const SINK: f64 = 0.45;

/// The stones raised, and the rows that topple them.
#[derive(Clone, Debug, Default)]
pub struct Skyline {
    /// When the stone at each place came up: left and right, from the corner on.
    up: [[Option<f64>; ROW]; 2],
    /// LAST LAUGH!: when it began, its beat, and when each row was tapped.
    laugh: Option<(f64, f64, [Option<f64>; 2])>,
}

impl Skyline {
    /// Reads one event of the fighter's.
    pub fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "gs_fall" if e.i(9) == 1 && self.laugh.is_none() => {
                let n = (e.i(10) - 1).max(0) as usize;
                if n < 2 * ROW {
                    self.up[n % 2][n / 2].get_or_insert(e.t + 0.12);
                }
            }
            "gs_laugh" => {
                let (t0, beat) = (e.f(3), e.f(4).max(0.05));
                let mut j = 0;
                for i in 0..ROW {
                    for side in 0..2 {
                        if self.up[side][i].is_none() {
                            self.up[side][i] = Some(t0 + (1.0 + 0.5 * f64::from(j) / (2 * ROW) as f64) * beat);
                            j += 1;
                        }
                    }
                }
                self.laugh = Some((t0, beat, [None; 2]));
            }
            "gs_row" => {
                if let Some(l) = &mut self.laugh {
                    l.2[usize::from(e.i(3) != 1)] = Some(e.t);
                }
            }
            _ => {}
        }
    }

    /// When stone `i` on `side` starts to fall, and when it meets the next (or the giant).
    fn falls(&self, side: usize, i: usize) -> Option<(f64, f64, f64)> {
        let (t0, beat, rows) = self.laugh?;
        rows[side]?;
        let at = |i: usize| t0 + row_beat(side, i) * beat;
        let t = at(i);
        let meet = if i + 1 < ROW {
            at(i + 1)
        } else {
            // the last one: into the giant (the first row's is slow, and says nothing)
            t + if side == 0 { 0.5 } else { 0.25 } * beat
        };
        Some((t, meet, beat))
    }

    /// Everything of it at `t`, far to near; `foe` lights the edge of a stone that has sounded.
    pub fn block<'a>(&self, t: f64, foe: V3, t_end: f64) -> Block<'a> {
        let mut out = Block::new();
        let gone = part(t_end, t_end + SINK, t);
        if gone >= 1.0 {
            return out;
        }
        for side in 0..2 {
            for i in 0..ROW {
                let Some(up) = self.up[side][i].filter(|&u| t > u) else {
                    continue;
                };
                let rise = spring(part(up, up + SHOOT, t));
                let h = TALL.0 + (TALL.1 - TALL.0) * i as f64 / (ROW - 1) as f64;
                let along = FIRST - STEP * i as f64;
                let (at, way): (W2, W2) = if side == 0 {
                    ([-OUT, along], [0.0, -1.0])
                } else {
                    ([along, -OUT], [-1.0, 0.0])
                };
                let (mut a, mut lit) = (0.0, 0.0);
                if let Some((t0, meet, beat)) = self.falls(side, i).filter(|f| t > f.0) {
                    let touch = dmath::asin(((STEP - TH) / h).min(1.0));
                    let rest = 0.4 * PI;
                    a = touch * dmath::pow(part(t0, meet, t), 1.7)
                        + (rest - touch) * dmath::pow(part(meet, meet + 0.3 * beat, t), 1.4);
                    if side == 1 || i != SILENT {
                        lit = 1.0 - part(t0 + 0.2 * beat, t0 + 1.5 * beat, t);
                    }
                }
                let y = -(1.0 - rise) * (h + 0.1) - gone * gone * (h + 0.3);
                let seed = 300 + (side * ROW + i) as u64;
                out.add(Solid::new(
                    plate(&grave(WIDE, h, DOME), TH, 0.045),
                    Pose::upright(at, y, way)
                        .spun(if side == 0 { TURN } else { -TURN })
                        .tipped(a),
                    Box::new(move |s: &Spot| {
                        let v = s.bright(seed) - 0.08;
                        if lit > 0.0 && (s.part == CARVED || s.part == FLAT) {
                            // a line round its face lights as it sounds
                            let e = (0.5 * WIDE - s.q[0].abs()).min(s.q[1]).min(h - s.q[1]);
                            if e < 0.13 {
                                return super::stone::mix(s.painted(foe, v + 0.2), foe, lit);
                            }
                            return s.stone(v + 0.25 * lit);
                        }
                        s.stone(v)
                    }),
                ));
            }
        }
        out
    }

    /// The moments a stone comes up: when, and where, for the dust.
    pub fn sprouts(&self) -> Vec<(f64, W2)> {
        let mut out = Vec::new();
        for side in 0..2 {
            for (i, t) in self.up[side].iter().enumerate() {
                let along = FIRST - STEP * i as f64;
                let at = if side == 0 { [-OUT, along] } else { [along, -OUT] };
                out.extend(t.map(|t| (t, at)));
            }
        }
        out
    }
}
