//! What OPHICLEIDE's look and its part both read from the recording: its key claps, husks, coils and great serpents,
//! as its own events and the rows of `SERPENT` (`bf_sim::kinds::serpent` writes them).

use bf_core::event::{Event, Value};

/// A number at an event's Python index `i` (`e[i]`), or `None`.
fn num(e: &Event, i: usize) -> Option<f64> {
    match i.checked_sub(2).and_then(|n| e.fields.get(n)) {
        Some(Value::Float(x)) => Some(*x),
        Some(Value::Int(n)) => Some(*n as f64),
        _ => None,
    }
}

/// The times side `k`'s events of `kind` happened.
pub fn times(ev: &[Event], k: usize, kind: &str) -> Vec<f64> {
    ev.iter()
        .filter(|e| e.kind == kind && e.who() == Some(k))
        .map(|e| e.t)
        .collect()
}

/// One CONSTRICT.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coil {
    /// When the head struck.
    pub t0: f64,
    /// When the loop pulls tight.
    pub t_tight: f64,
    /// When it lets go (or is broken off, or the fight ends).
    pub t_end: f64,
    /// Whether the strike landed: a missed one is over at once.
    pub caught: bool,
    /// Whether it let go with its knock (and was not broken off).
    pub thrown: bool,
}

/// Every CONSTRICT of side `k`, oldest first; one still running at `t_end` ends there.
pub fn coils(ev: &[Event], k: usize, t_end: f64) -> Vec<Coil> {
    let mut out: Vec<Coil> = Vec::new();
    let mut open = false;
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "coil" => {
                let caught = num(e, 3) == Some(1.0);
                let t_tight = num(e, 4).unwrap_or(e.t);
                out.push(Coil {
                    t0: e.t,
                    t_tight,
                    t_end: if caught { t_end.max(e.t) } else { e.t },
                    caught,
                    thrown: false,
                });
                open = caught;
            }
            "uncoil" if open => {
                if let Some(c) = out.last_mut() {
                    c.t_end = e.t;
                    c.thrown = num(e, 3) == Some(1.0);
                }
                open = false;
            }
            _ => {}
        }
    }
    out
}

/// The CONSTRICT that has side `k`'s enemy caught at `t`.
pub fn coil_at(coils: &[Coil], t: f64) -> Option<&Coil> {
    coils.iter().find(|c| c.caught && c.t0 <= t && t < c.t_end)
}

/// `(rise, go, gone)` of every THE SERPENT of side `k`: when its warning starts, when it sets off and when it has
/// left (`t_end` when the fight ended first).
pub fn greats(ev: &[Event], k: usize, t_end: f64) -> Vec<(f64, f64, f64)> {
    let mut out: Vec<(f64, f64, f64)> = Vec::new();
    let mut open = false;
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "serpent_rise" => {
                out.push((e.t, num(e, 3).unwrap_or(e.t), t_end.max(e.t)));
                open = true;
            }
            "serpent_gone" if open => {
                if let Some(g) = out.last_mut() {
                    g.2 = e.t;
                }
                open = false;
            }
            _ => {}
        }
    }
    out
}

/// One recorded row of `SERPENT`, in ring units.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// A serpent's body: it runs along the ball's path from `d0` behind its centre, `len` long at most, with `avail`
    /// of path to lie on; `hw` is half its width.
    Body {
        clap: bool,
        len: f64,
        d0: f64,
        avail: f64,
        hw: f64,
    },
    /// A shed husk: its time left (1 to 0) and its line, the head's end first.
    Husk {
        left: f64,
        clap: bool,
        hw: f64,
        pts: Vec<[f64; 2]>,
    },
    /// A coil: its phase (0 closing, 1 circling, 2 held) and how far through it, the enemy, the loop's radius and
    /// the head's angle round the enemy.
    Coil {
        phase: i64,
        u: f64,
        enemy: [f64; 2],
        orbit: f64,
        th: f64,
    },
    /// The great serpent's head: waiting outside the ropes or going, the seconds in that phase, where it is, its
    /// heading and its radius.
    Great {
        going: bool,
        age: f64,
        p: [f64; 2],
        th: f64,
        r: f64,
    },
}

/// Side `k`'s rows of one frame of `SERPENT`.
pub fn rows(frame: &Value, k: usize) -> Vec<Row> {
    let Value::List(rows) = frame else {
        return Vec::new();
    };
    rows.iter().filter_map(|r| row(r, k)).collect()
}

fn row(v: &Value, k: usize) -> Option<Row> {
    let Value::List(r) = v else { return None };
    let f = |i: usize| match r.get(i) {
        Some(Value::Float(x)) => Some(*x),
        Some(Value::Int(n)) => Some(*n as f64),
        _ => None,
    };
    if f(0)? != k as f64 {
        return None;
    }
    Some(match f(1)? as i64 {
        0 => Row::Body {
            clap: f(2)? > 0.5,
            len: f(3)?,
            d0: f(4)?,
            avail: f(5)?,
            hw: f(6)?,
        },
        1 => Row::Husk {
            left: f(2)?,
            clap: f(3)? > 0.5,
            hw: f(4)?,
            pts: (5..r.len().saturating_sub(1))
                .step_by(2)
                .filter_map(|i| Some([f(i)?, f(i + 1)?]))
                .collect(),
        },
        2 => Row::Coil {
            phase: f(2)? as i64,
            u: f(3)?,
            enemy: [f(4)?, f(5)?],
            orbit: f(6)?,
            th: f(7)?,
        },
        3 => Row::Great {
            going: f(2)? > 0.5,
            age: f(3)?,
            p: [f(4)?, f(5)?],
            th: f(6)?,
            r: f(7)?,
        },
        _ => return None,
    })
}

/// `t` is inside one of the windows.
pub fn within(w: &[(f64, f64)], t: f64) -> bool {
    w.iter().any(|&(a, b)| a <= t && t < b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(t: f64, kind: &str, data: Vec<Value>) -> Event {
        let mut fields = vec![Value::Int(0)];
        fields.extend(data);
        Event {
            t,
            kind: kind.to_string(),
            fields,
        }
    }

    #[test]
    fn coils_and_serpents_read_from_the_events() {
        let events = vec![
            ev(
                1.0,
                "coil",
                vec![Value::Int(0), Value::Float(2.0), Value::Float(0.0), Value::Float(0.0)],
            ),
            ev(
                3.0,
                "coil",
                vec![Value::Int(1), Value::Float(4.0), Value::Float(0.5), Value::Float(0.0)],
            ),
            ev(5.0, "uncoil", vec![Value::Int(1)]),
            ev(
                6.0,
                "serpent_rise",
                vec![
                    Value::Float(7.0),
                    Value::Float(4.0),
                    Value::Float(0.0),
                    Value::Float(0.0),
                ],
            ),
            ev(
                8.0,
                "coil",
                vec![Value::Int(1), Value::Float(9.0), Value::Float(0.5), Value::Float(0.0)],
            ),
        ];
        let c = coils(&events, 0, 10.0);
        assert_eq!(c.len(), 3);
        assert!(!c[0].caught && c[0].t_end == 1.0);
        assert!(c[1].caught && c[1].thrown && c[1].t_end == 5.0 && c[1].t_tight == 4.0);
        assert!(c[2].caught && !c[2].thrown && c[2].t_end == 10.0);
        assert!(coil_at(&c, 1.0).is_none() && coil_at(&c, 3.5).is_some() && coil_at(&c, 5.0).is_none());
        assert_eq!(greats(&events, 0, 10.0), vec![(6.0, 7.0, 10.0)]);
        assert!(coils(&events, 1, 10.0).is_empty());
        assert_eq!(times(&events, 0, "coil"), vec![1.0, 3.0, 8.0]);
        assert!(within(&[(1.0, 2.0)], 1.5) && !within(&[(1.0, 2.0)], 2.0));
    }

    #[test]
    fn the_rows_of_a_frame_read() {
        let row = |v: &[f64], owner: i64, kind: i64| {
            let mut out = vec![Value::Int(owner), Value::Int(kind)];
            out.extend(v.iter().map(|x| Value::Float(*x)));
            Value::List(out)
        };
        let frame = Value::List(vec![
            row(&[1.0, 2.4, 0.9, 5.0, 0.24], 0, 0),
            row(&[0.5, 0.0, 0.24, 0.0, 0.0, 1.0, 0.0, 2.0, 0.5], 0, 1),
            row(&[1.0, 0.25, 0.5, 0.5, 1.29, 0.1], 1, 2),
            row(&[1.0, 0.2, 3.0, 0.0, 3.1, 0.9], 0, 3),
        ]);
        let mine = rows(&frame, 0);
        assert_eq!(mine.len(), 3);
        assert_eq!(
            mine[0],
            Row::Body {
                clap: true,
                len: 2.4,
                d0: 0.9,
                avail: 5.0,
                hw: 0.24
            }
        );
        match &mine[1] {
            Row::Husk { pts, left, clap, .. } => {
                assert_eq!(pts, &vec![[0.0, 0.0], [1.0, 0.0], [2.0, 0.5]]);
                assert!(*left == 0.5 && !clap);
            }
            r => panic!("{r:?}"),
        }
        assert!(matches!(mine[2], Row::Great { going: true, .. }));
        assert!(matches!(rows(&frame, 1)[..], [Row::Coil { phase: 1, .. }]));
        assert!(rows(&Value::Int(3), 0).is_empty());
    }
}
