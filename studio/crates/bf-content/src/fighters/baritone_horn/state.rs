//! What BARITONE HORN's look and its part both read from the recording: its triangles, caps, chords, holds and
//! ropes, as rows of its own events (`bf_sim::kinds::triad` writes them).

use bf_core::event::Event;

/// A triangle being played: a `triad` event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fig {
    pub t: f64,
    /// 0 TRIAD, 1 INVERSION, 2 SUSPENSION.
    pub mode: i64,
    /// Its centre, ring frame.
    pub c: [f64; 2],
    /// Its corners' distance from the centre, in ball radii.
    pub size: f64,
    /// When it rings (SUSPENSION: when its caps land).
    pub when: f64,
}

/// A cap landing: a `cap_land` event, with where (its `cap_pop` said).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Land {
    pub t: f64,
    pub cap: i64,
    pub mode: i64,
    pub at: [f64; 2],
}

/// A chord ringing: a `chord` event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chord {
    pub t: f64,
    pub landed: bool,
    pub mode: i64,
}

/// A SUSPENSION that caught the enemy: from the pin to the resolve (or to where it was cut short).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    pub t0: f64,
    pub t1: f64,
    /// It ended in its resolve (not cut short by NOT A EUPHONIUM or the fight's end).
    pub resolved: bool,
}

/// A NOT A EUPHONIUM: a `rope_start` event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rope {
    pub t0: f64,
    pub taps: i64,
    /// When the first tap lands and when the last note lands.
    pub drill: f64,
    pub last: f64,
}

fn mine<'a>(ev: &'a [Event], k: usize, kind: &'a str) -> impl Iterator<Item = &'a Event> {
    ev.iter().filter(move |e| e.kind == kind && e.who() == Some(k))
}

/// The times side `k`'s events of `kind` happened.
pub fn times(ev: &[Event], k: usize, kind: &str) -> Vec<f64> {
    mine(ev, k, kind).map(|e| e.t).collect()
}

/// Every triangle side `k` played.
pub fn figs(ev: &[Event], k: usize) -> Vec<Fig> {
    mine(ev, k, "triad")
        .map(|e| Fig {
            t: e.t,
            mode: e.i(3),
            c: [e.f(4), e.f(5)],
            size: e.f(6),
            when: e.f(7),
        })
        .collect()
}

/// Every cap of side `k` that landed, with where.
pub fn lands(ev: &[Event], k: usize) -> Vec<Land> {
    let mut at = [[0.0; 2]; 3];
    let mut out = Vec::new();
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        let cap = usize::try_from(e.i(3)).unwrap_or(0).min(2);
        match e.kind.as_str() {
            "cap_pop" => at[cap] = [e.f(4), e.f(5)],
            "cap_land" => out.push(Land {
                t: e.t,
                cap: cap as i64,
                mode: e.i(4),
                at: at[cap],
            }),
            _ => {}
        }
    }
    out
}

/// Every chord of side `k` that rang.
pub fn chords(ev: &[Event], k: usize) -> Vec<Chord> {
    mine(ev, k, "chord")
        .map(|e| Chord {
            t: e.t,
            landed: e.i(3) == 1,
            mode: e.i(5),
        })
        .collect()
}

/// Every SUSPENSION of side `k` that caught the enemy: until its resolve, or until a NOT A EUPHONIUM cut it short,
/// or `t_end` when the fight ended first.
pub fn holds(ev: &[Event], k: usize, t_end: f64) -> Vec<Hold> {
    let mut out = Vec::new();
    let mut open: Option<f64> = None;
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "suspend" if e.i(3) == 1 => open = Some(e.t),
            "resolve" | "rope_start" => {
                if let Some(t0) = open.take() {
                    out.push(Hold {
                        t0,
                        t1: e.t,
                        resolved: e.kind == "resolve",
                    });
                }
            }
            _ => {}
        }
    }
    if let Some(t0) = open {
        out.push(Hold {
            t0,
            t1: t_end.max(t0),
            resolved: false,
        });
    }
    out
}

/// Every NOT A EUPHONIUM of side `k`.
pub fn ropes(ev: &[Event], k: usize) -> Vec<Rope> {
    mine(ev, k, "rope_start")
        .map(|e| Rope {
            t0: e.t,
            taps: e.i(3),
            drill: e.f(4),
            last: e.f(5),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_core::event::Value;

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
    fn a_hold_ends_at_its_resolve_or_where_it_is_cut_short() {
        let evs = [
            ev(1.0, "suspend", vec![Value::Int(1), Value::Float(2.0)]),
            ev(2.0, "resolve", vec![Value::Int(1)]),
            ev(3.0, "suspend", vec![Value::Int(0), Value::Float(4.0)]),
            ev(5.0, "suspend", vec![Value::Int(1), Value::Float(6.0)]),
            ev(
                5.5,
                "rope_start",
                vec![Value::Int(6), Value::Float(6.5), Value::Float(8.0)],
            ),
            ev(9.0, "suspend", vec![Value::Int(1), Value::Float(10.0)]),
        ];
        let h = holds(&evs, 0, 9.4);
        assert_eq!(h.len(), 3);
        assert_eq!((h[0].t0, h[0].t1, h[0].resolved), (1.0, 2.0, true));
        assert_eq!((h[1].t0, h[1].t1, h[1].resolved), (5.0, 5.5, false));
        assert_eq!((h[2].t0, h[2].t1, h[2].resolved), (9.0, 9.4, false));
        assert_eq!(ropes(&evs, 0)[0].taps, 6);
        assert!(holds(&evs, 1, 9.0).is_empty());
    }

    #[test]
    fn a_landing_knows_where_its_cap_was_sent() {
        let evs = [
            ev(
                1.0,
                "cap_pop",
                vec![Value::Int(1), Value::Float(0.5), Value::Float(-0.25), Value::Float(1.2)],
            ),
            ev(1.2, "cap_land", vec![Value::Int(1), Value::Int(0)]),
        ];
        let l = lands(&evs, 0);
        assert_eq!(l.len(), 1);
        assert_eq!((l[0].cap, l[0].mode, l[0].at), (1, 0, [0.5, -0.25]));
    }
}
