//! The camera (design 6.1) and the hit stop, played from the record.
//!
//! The camera is a list of keys, each a view (`z` 1 the whole stage) at a time; between two keys it glides, eased,
//! from one to the other, and a key the same as the one before holds it still. Every move starts on the music's
//! eighth-note grid and nothing moves with the beat. Per turn: from the wind-up (two beats before the turn starts)
//! it leans part of the way toward the mover (1.13); on the one it punches in a touch (+0.06) toward the first
//! fighter pushed, then settles back to the whole stage. A dive pushes in on the catching hands (1.35) and stays
//! until the next side winds up; a fighter stopped on an edge square gets a close-up (1.4) for two beats. Wide
//! specials pull back to the whole stage, and specials with several pushes hop from push to push. The K.O. closes
//! in on the winners (2.0) over the rest of its bar and holds through the victory; over the last bar the camera
//! glides back to the line-up view, the whole stage, so the video loops.
//!
//! The hit stop ([`picture_time`]): on the first push of each turn that pushes someone, the picture holds for a
//! sixteenth note, then catches up over the next sixteenth. The music and the camera run on.

use bf_stagedive::kit::Form;
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, Out, TimedEvent, Turn, TurnPlay};
use bf_stagedive::stage::{Dir, Sq};
use bf_stagedive::time::VIDEO;
use bf_stagedive::world::MoveEnd;

use super::places::Places;
use super::stage::Geo;
use crate::config::{H, W, lerp};

/// One key of the camera: at time `t` (seconds), the world point `(cx, cy)` at the frame's middle at zoom `z`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CamKey {
    /// When.
    pub t: f64,
    /// The world point at the frame's middle.
    pub cx: f64,
    /// The world point at the frame's middle.
    pub cy: f64,
    /// The zoom: 1 is the whole stage.
    pub z: f64,
}

/// The lean toward the mover.
pub const Z_LEAN: f64 = 1.13;
/// The punch in on the one, added to the zoom.
pub const Z_PUNCH: f64 = 0.06;
/// The close-up on a fighter stopped on an edge square.
pub const Z_TEETER: f64 = 1.4;
/// The push in on the catching hands.
pub const Z_CATCH: f64 = 1.35;
/// The K.O. close-up on the winners.
pub const Z_KO: f64 = 2.0;
/// The K.O. close-up's least zoom, when the winners stand far apart.
const Z_KO_LEAST: f64 = 1.4;
/// The last frame at 30 fps, where the glide back to the line-up view ends (at 60 fps the last frame is later).
const LOOP_END: f64 = (VIDEO * 30.0 - 1.0) / 30.0;

/// A view: the world point at the middle and the zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shot {
    x: f64,
    y: f64,
    z: f64,
}

/// The whole stage: the line-up view.
const WHOLE: Shot = Shot {
    x: W as f64 / 2.0,
    y: H as f64 / 2.0,
    z: 1.0,
};

impl Shot {
    /// The same zoom, moved so the frame shows nothing past the world's edges.
    fn kept_in(self) -> Shot {
        let (hw, hh) = (W as f64 / (2.0 * self.z), H as f64 / (2.0 * self.z));
        Shot {
            x: self.x.clamp(hw, W as f64 - hw),
            y: self.y.clamp(hh, H as f64 - hh),
            z: self.z,
        }
    }

    /// Part of the way from the whole stage toward the ball at `p`, at zoom `z`.
    fn toward(p: (f64, f64), z: f64) -> Shot {
        Shot {
            x: lerp(WHOLE.x, p.0, 0.42),
            y: lerp(WHOLE.y, p.1 + 20.0, 0.3),
            z,
        }
    }
}

/// The keys as they are laid, each move starting on the eighth-note grid.
struct Keys {
    keys: Vec<CamKey>,
    eighth: f64,
}

impl Keys {
    fn last(&self) -> Shot {
        let k = self.keys[self.keys.len() - 1];
        Shot {
            x: k.cx,
            y: k.cy,
            z: k.z,
        }
    }

    /// Arrive at `shot` at `t` (moved onto the grid), gliding from the last key. A time before the last key's is
    /// too late and is left out; the last key's own time takes the new shot.
    fn to(&mut self, t: f64, shot: Shot) {
        let t = (t / self.eighth - 1e-9).ceil() * self.eighth;
        self.exact(t, shot);
    }

    fn exact(&mut self, t: f64, shot: Shot) {
        let s = shot.kept_in();
        let key = CamKey {
            t,
            cx: s.x,
            cy: s.y,
            z: s.z,
        };
        let last = self.keys[self.keys.len() - 1].t;
        if t > last + 1e-9 {
            self.keys.push(key);
        } else if (t - last).abs() <= 1e-9 {
            let i = self.keys.len() - 1;
            self.keys[i] = CamKey { t: last, ..key };
        }
    }

    /// Hold the last shot until `t`.
    fn hold(&mut self, t: f64) {
        let s = self.last();
        self.to(t, s);
    }

    /// Forget everything planned from `t` on, keeping where the camera is at `t`.
    fn cut(&mut self, t: f64) {
        let (x, y, z) = cam_at(&self.keys, t);
        self.keys.retain(|k| k.t < t - 1e-9);
        if self.keys.is_empty() {
            self.keys.push(CamKey { t, cx: x, cy: y, z });
        } else {
            self.exact(t, Shot { x, y, z });
        }
    }
}

/// Whether a turn's special is filmed wide: big rings, lines, waves, every-enemy and swarm specials, the big fan
/// and the fog bank.
fn wide(turn: &Turn) -> bool {
    match &turn.play {
        TurnPlay::Special { form, name, .. } => {
            matches!(
                form,
                Form::BigRing | Form::Line | Form::Wave | Form::EveryEnemy | Form::Swarm | Form::BigFan
            ) || name == "FOG BANK"
        }
        _ => false,
    }
}

/// The turn's pushes that land on someone other than the mover, on its one or after, in time order.
fn hits(turn: &Turn) -> impl Iterator<Item = (&TimedEvent, usize)> {
    turn.events
        .iter()
        .filter(move |e| e.t >= turn.t_one - 1e-9)
        .filter_map(move |e| {
            let who = match &e.what {
                What::Moved(m) | What::Thrown(m) => m.who,
                What::Swapped { b, .. } => *b,
                _ => return None,
            };
            (Some(who) != turn.mover).then_some((e, who))
        })
}

/// When a turn's first push lands on someone, for the turns a mover played.
fn first_hit(turn: &Turn) -> Option<f64> {
    match turn.play {
        TurnPlay::Move | TurnPlay::Special { .. } => hits(turn).next().map(|(e, _)| e.t),
        _ => None,
    }
}

/// The world point of the hands that catch the dive `o`: just past the edge it went over, in the crowd (on the
/// square itself when it fell into a hole).
fn catch_spot(geo: &Geo, turn: &Turn, o: &Out) -> (f64, f64) {
    let (c, r) = (f64::from(o.over.c), f64::from(o.over.r));
    if o.hole {
        return geo.ball_at(c, r);
    }
    let last = geo.n as i8 - 1;
    // the way it went: its path's last step, else the open edge it stood on
    let path_dir = turn.events.iter().find_map(|e| match &e.what {
        What::Moved(m) | What::Thrown(m) if m.who == o.who && matches!(m.end, MoveEnd::Out { .. }) => {
            let n = m.path.len();
            (n >= 2).then(|| Dir::of(m.path[n - 2], m.path[n - 1])).flatten()
        }
        _ => None,
    });
    let edge = if o.over.r == last {
        Dir::S
    } else if o.over.c == 0 {
        Dir::W
    } else if o.over.c == last {
        Dir::E
    } else {
        Dir::S
    };
    let d = path_dir.filter(|d| d.dr >= 0 && past(geo, o.over, *d)).unwrap_or(edge);
    let (dc, dr) = (f64::from(d.dc), f64::from(d.dr));
    let (x, y) = geo.ball_at(c + dc * 0.9, r + dr * 0.9);
    (x + dc * 6.0, y + geo.face() + 18.0)
}

/// Whether a step from `s` along `d` leaves the stage.
fn past(geo: &Geo, s: Sq, d: Dir) -> bool {
    let n = geo.n as i8;
    let t = s + d;
    t.c < 0 || t.c >= n || t.r >= n
}

/// Where a ball stands on square `s`.
fn ball(geo: &Geo, s: Sq) -> (f64, f64) {
    geo.ball_at(f64::from(s.c), f64::from(s.r))
}

/// The camera's keys for the match, in time order: the line-up view at 0, the turns, the K.O. and the glide back.
pub fn cam_plan(m: &Match) -> Vec<CamKey> {
    let geo = Geo::new(m.stage);
    let places = Places::new(m);
    let (bar, beat) = (m.clock.bar, m.clock.bar / 4.0);
    let mut keys = Keys {
        keys: vec![CamKey {
            t: 0.0,
            cx: WHOLE.x,
            cy: WHOLE.y,
            z: WHOLE.z,
        }],
        eighth: bar / 8.0,
    };
    for turn in &m.turns {
        let (ts, t1) = (turn.t_start, turn.t_one);
        keys.hold(ts - 2.0 * beat);
        let Some(mover) = turn
            .mover
            .filter(|_| matches!(turn.play, TurnPlay::Move | TurnPlay::Special { .. } | TurnPlay::Nobody))
        else {
            // a round card, or a turn nobody plays: the whole stage
            keys.to(ts, WHOLE);
            continue;
        };
        let Some(at) = places.at(mover, ts + 2.5 * beat).or(places.at(mover, ts)) else {
            keys.to(ts, WHOLE);
            continue;
        };
        let wide = wide(turn);
        let lean = if wide {
            WHOLE
        } else {
            Shot::toward(ball(&geo, at), Z_LEAN)
        };
        keys.to(ts, lean);
        // the pushes, with where each one's fighter stood when it was hit
        let pushed: Vec<(f64, (f64, f64))> = hits(turn)
            .map(|(e, who)| {
                let from = match &e.what {
                    What::Moved(m) | What::Thrown(m) => m.path.first().copied(),
                    _ => None,
                };
                let sq = from.or(places.at(who, e.t_strike - 1e-6)).unwrap_or(at);
                (e.t, ball(&geo, sq))
            })
            .collect();
        if !wide && let Some(&(_, p)) = pushed.first() {
            keys.to(t1, lean);
            keys.to(
                t1 + beat / 2.0,
                Shot {
                    x: lean.x + (p.0 - lean.x) * 0.2,
                    y: lean.y + (p.1 - lean.y) * 0.2,
                    z: lean.z + Z_PUNCH,
                },
            );
            // several pushes at their own times: hop from one to the next
            let mut last_t = pushed[0].0;
            for &(t, p) in &pushed[1..] {
                if t > last_t + 1e-9 {
                    keys.to(t, Shot::toward(p, Z_LEAN + Z_PUNCH));
                    last_t = t;
                }
            }
        }
        // after the play: the catch, else a teeter close-up, else back to the whole stage
        let dive = turn.outs.iter().find(|o| o.t >= t1 - 1e-9);
        let teeter = turn.events.iter().rev().find_map(|e| match &e.what {
            What::Moved(m) | What::Thrown(m)
                if e.t >= t1 - 1e-9
                    && m.path.len() >= 2
                    && !matches!(m.end, MoveEnd::Out { .. })
                    && turn.teetering.contains(&m.who) =>
            {
                m.path.last().map(|&s| (e.t, s))
            }
            _ => None,
        });
        if let Some(o) = dive {
            // still until the dive is struck, then onto the hands as it lands
            keys.hold(o.t - beat);
            let (x, y) = catch_spot(&geo, turn, o);
            keys.to(
                o.t + beat / 2.0,
                Shot {
                    x,
                    y: y - 18.0,
                    z: Z_CATCH,
                },
            );
        } else if let Some((t, s)) = teeter {
            let (x, y) = ball(&geo, s);
            let close = Shot {
                x,
                y: y + 12.0,
                z: Z_TEETER,
            };
            keys.to(t + beat / 2.0, close);
            keys.to(t + 2.0 * beat, close);
        } else if !wide {
            keys.to(t1 + 2.0 * beat, WHOLE);
        }
        if m.ko_turn == Some(turn.n) {
            break;
        }
    }
    match (m.t_ko, m.ko_turn, m.winner) {
        (Some(t_ko), Some(n), Some(side)) => {
            keys.cut(t_ko);
            let end_of_turn = m.turns.iter().find(|t| t.n == n).map_or(t_ko, |t| t.t_end) - 1e-6;
            let winners: Vec<(f64, f64)> = places
                .on_stage(end_of_turn)
                .into_iter()
                .filter(|&(f, _)| m.fighters[f].side == side)
                .map(|(_, s)| ball(&geo, s))
                .collect();
            let shot = if winners.is_empty() {
                WHOLE
            } else {
                let k = winners.len() as f64;
                let mx = winners.iter().map(|p| p.0).sum::<f64>() / k;
                let my = winners.iter().map(|p| p.1).sum::<f64>() / k;
                let fit = winners.iter().fold(Z_KO, |z, &(x, y)| {
                    z.min(W as f64 / (2.0 * ((x - mx).abs() + 1.5 * geo.cw)))
                        .min(H as f64 / (2.0 * ((y - my).abs() + 2.4 * geo.ch)))
                });
                Shot {
                    x: mx,
                    y: my + 4.0,
                    z: fit.max(Z_KO_LEAST),
                }
            };
            // over the rest of the K.O.'s bar
            keys.to(((t_ko / bar + 1e-9).floor() + 1.0) * bar, shot);
        }
        _ => {
            if let Some(last) = m.turns.last() {
                keys.hold(last.t_end - 2.0 * beat);
                keys.to(last.t_end, WHOLE);
            }
        }
    }
    // over the last bar, back to the line-up view
    keys.hold((f64::from(m.clock.bars) - 1.0) * bar);
    keys.exact(LOOP_END, WHOLE);
    keys.keys
}

/// The camera at `t`: `(cx, cy, z)`, eased between the keys around it (held before the first and after the last).
pub fn cam_at(keys: &[CamKey], t: f64) -> (f64, f64, f64) {
    let Some(first) = keys.first() else {
        return (WHOLE.x, WHOLE.y, WHOLE.z);
    };
    let i = keys.partition_point(|k| k.t <= t);
    if i == 0 {
        return (first.cx, first.cy, first.z);
    }
    let a = keys[i - 1];
    let Some(&b) = keys.get(i) else {
        return (a.cx, a.cy, a.z);
    };
    let u = ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    (lerp(a.cx, b.cx, e), lerp(a.cy, b.cy, e), lerp(a.z, b.z, e))
}

/// The picture's time at the music's time `t`: the same, but for the hit stop on the first push of each turn that
/// pushes someone, where the picture holds for a sixteenth note and catches up over the next.
pub fn picture_time(m: &Match, t: f64) -> f64 {
    let s = m.clock.bar / 16.0;
    let behind: f64 = m
        .turns
        .iter()
        .filter_map(first_hit)
        .map(|h| {
            let x = t - h;
            if x > 0.0 && x < s {
                x
            } else if x >= s && x < 2.0 * s {
                2.0 * s - x
            } else {
                0.0
            }
        })
        .sum();
    t - behind
}

#[cfg(test)]
mod tests {
    use super::super::tests::matches;
    use super::*;

    /// The music's times of a whole video at 60 frames a second.
    fn times() -> impl Iterator<Item = f64> {
        (0..(VIDEO * 60.0) as usize).map(|f| f as f64 / 60.0)
    }

    #[test]
    fn zoom_in_range() {
        let mut closed_in = 0;
        for m in matches() {
            let keys = cam_plan(m);
            for t in times() {
                let (cx, cy, z) = cam_at(&keys, t);
                let top = if m.t_ko.is_some_and(|k| t >= k) { Z_KO } else { Z_TEETER };
                assert!(
                    (1.0 - 1e-9..=top + 1e-9).contains(&z),
                    "seed {} at {t}: zoom {z}",
                    m.seed
                );
                // the frame never shows past the world's edges
                let (hw, hh) = (W as f64 / (2.0 * z), H as f64 / (2.0 * z));
                assert!(cx >= hw - 1e-6 && cx <= W as f64 - hw + 1e-6 && cy >= hh - 1e-6 && cy <= H as f64 - hh + 1e-6);
            }
            if let Some(t_ko) = m.t_ko {
                // closed in by the end of the K.O.'s bar, until the last bar
                let bar = m.clock.bar;
                let t = (((t_ko / bar + 1e-9).floor() + 1.0) * bar).min((f64::from(m.clock.bars) - 1.0) * bar);
                let z = cam_at(&keys, t).2;
                assert!(z >= Z_KO_LEAST - 1e-9, "seed {}: the K.O. close-up, {z}", m.seed);
                closed_in += 1;
            }
        }
        assert!(closed_in >= 3, "the matches must have K.O.s to check");
    }

    #[test]
    fn moves_start_on_beats() {
        for m in matches() {
            let keys = cam_plan(m);
            let eighth = m.clock.bar / 8.0;
            for w in keys.windows(2) {
                assert!(w[1].t > w[0].t, "keys in time order");
                let still = (w[0].cx, w[0].cy, w[0].z) == (w[1].cx, w[1].cy, w[1].z);
                if !still {
                    let k = w[0].t / eighth;
                    assert!(
                        (k - k.round()).abs() < 1e-6,
                        "seed {}: a move starts at {} off the grid",
                        m.seed,
                        w[0].t
                    );
                }
            }
        }
    }

    #[test]
    fn loop_view_matches() {
        for m in matches() {
            let keys = cam_plan(m);
            let first = cam_at(&keys, 0.0);
            assert_eq!(first, (WHOLE.x, WHOLE.y, WHOLE.z));
            for fps in [30.0, 60.0] {
                let last = cam_at(&keys, (VIDEO * fps - 1.0) / fps);
                assert_eq!(last, first, "seed {} at {fps} fps", m.seed);
            }
        }
    }

    #[test]
    fn no_bounce_between_moves() {
        for m in matches() {
            let keys = cam_plan(m);
            let beat = m.clock.bar / 4.0;
            // between two keys the zoom only goes one way
            for w in keys.windows(2) {
                let mut was = w[0].z;
                for i in 1..=50 {
                    let z = cam_at(&keys, w[0].t + (w[1].t - w[0].t) * f64::from(i) / 50.0).2;
                    assert!(
                        (z - was) * (w[1].z - w[0].z) >= -1e-12,
                        "seed {}: zoom turned between keys",
                        m.seed
                    );
                    was = z;
                }
            }
            // and, without holding still between, it never turns from in to out (or back) within a beat: nothing
            // pumps with the music
            let mut turns = Vec::new();
            let (mut was, mut way) = (cam_at(&keys, 0.0).2, 0.0f64);
            for t in times() {
                let z = cam_at(&keys, t).2;
                let d = z - was;
                if d == 0.0 {
                    way = 0.0;
                } else {
                    if way != 0.0 && d.signum() != way {
                        turns.push(t);
                    }
                    way = d.signum();
                }
                was = z;
            }
            for w in turns.windows(2) {
                assert!(
                    w[1] - w[0] >= beat - 1.0 / 60.0,
                    "seed {}: zoom turned at {} and {}",
                    m.seed,
                    w[0],
                    w[1]
                );
            }
        }
    }

    #[test]
    fn hit_stop_is_a_sixteenth() {
        let mut stops = 0;
        for m in matches() {
            let s = m.clock.bar / 16.0;
            let mut was = f64::NEG_INFINITY;
            for t in times() {
                let p = picture_time(m, t);
                assert!(
                    p >= was && (p - t).abs() <= s + 1e-9,
                    "the picture never runs back or far behind"
                );
                was = p;
            }
            for h in m.turns.iter().filter_map(first_hit) {
                stops += 1;
                assert_eq!(picture_time(m, h), h);
                assert_eq!(picture_time(m, h + s * 0.5), h, "held");
                assert!(
                    (picture_time(m, h + s - 1e-9) - h).abs() < 1e-6,
                    "held a whole sixteenth"
                );
                assert!((picture_time(m, h + 1.5 * s) - (h + s)).abs() < 1e-9, "catching up");
                assert_eq!(
                    picture_time(m, h + 2.0 * s),
                    h + 2.0 * s,
                    "caught up after two sixteenths"
                );
                assert_eq!(picture_time(m, h - 1e-3), h - 1e-3);
            }
        }
        assert!(stops > 20);
    }
}
