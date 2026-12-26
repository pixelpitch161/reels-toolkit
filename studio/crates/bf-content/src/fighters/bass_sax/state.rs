//! What BASS SAX's look and its part both read from the recording: its pops, tosses, flips, pearls and TILTs, as
//! rows of its own events (`bf_sim::kinds::bumpers` writes them).

use bf_core::event::Event;

/// The times side `k`'s events of `kind` happened.
pub fn times(ev: &[Event], k: usize, kind: &str) -> Vec<f64> {
    ev.iter()
        .filter(|e| e.kind == kind && e.who() == Some(k))
        .map(|e| e.t)
        .collect()
}

/// `(t, what, x, z)` of every bounce of side `k`'s pearls: `what` 0 off a rope, 1 off a pad, 2 off the enemy.
pub fn bounces(ev: &[Event], k: usize) -> Vec<(f64, i64, f64, f64)> {
    ev.iter()
        .filter(|e| e.kind == "pearl_bounce" && e.who() == Some(k))
        .map(|e| (e.t, e.f(4) as i64, e.f(5), e.f(6)))
        .collect()
}

/// `(t, chain number, x, z)` of every pop of side `k`'s pads.
pub fn pops(ev: &[Event], k: usize) -> Vec<(f64, i64, f64, f64)> {
    ev.iter()
        .filter(|e| e.kind == "bumper_pop" && e.who() == Some(k))
        .map(|e| (e.t, e.f(4) as i64, e.f(5), e.f(6)))
        .collect()
}

/// One TILT of side `k`: when it starts, when the floor tips, when it ends (the slam, or the fight's end), the
/// downhill direction and the corner it runs to (zero until the pads are set), where the enemy was at the slam and
/// whether the slam landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tilt {
    pub t0: f64,
    pub t_tip: f64,
    pub t_end: f64,
    pub down: [f64; 2],
    pub corner: [f64; 2],
    pub at: [f64; 2],
    pub landed: bool,
}

/// Every TILT of side `k`, in order. One the fight ended in the middle of ends at `t_end`.
pub fn tilts(ev: &[Event], k: usize, t_end: f64) -> Vec<Tilt> {
    let mut out = Vec::new();
    let mut open: Option<Tilt> = None;
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "tilt_start" => {
                open = Some(Tilt {
                    t0: e.t,
                    t_tip: e.f(3),
                    t_end: t_end.max(e.t),
                    down: [0.0, 0.0],
                    corner: [0.0, 0.0],
                    at: [0.0, 0.0],
                    landed: false,
                });
            }
            "tilt_set" => {
                if let Some(t) = open.as_mut() {
                    t.down = [e.f(3), e.f(4)];
                    t.corner = [e.f(5), e.f(6)];
                }
            }
            "tilt_slam" => {
                if let Some(mut t) = open.take() {
                    t.t_end = e.t;
                    t.at = [e.f(3), e.f(4)];
                    t.landed = e.f(5) != 0.0;
                    out.push(t);
                }
            }
            _ => {}
        }
    }
    out.extend(open);
    out
}

/// The TILT `t` is inside, if any.
pub fn tilt_at(w: &[Tilt], t: f64) -> Option<&Tilt> {
    w.iter().find(|x| x.t0 <= t && t < x.t_end)
}

/// `(start, until, corner)` of every FLIPPERS of side `k`: the corner its levers hinge at.
pub fn flippers(ev: &[Event], k: usize) -> Vec<(f64, f64, [f64; 2])> {
    ev.iter()
        .filter(|e| e.kind == "flippers" && e.who() == Some(k))
        .map(|e| (e.t, e.f(5), [e.f(3), e.f(4)]))
        .collect()
}

/// `(start, until)` of every MULTIBALL of side `k`.
pub fn multiballs(ev: &[Event], k: usize) -> Vec<(f64, f64)> {
    ev.iter()
        .filter(|e| e.kind == "multiball" && e.who() == Some(k))
        .map(|e| (e.t, e.f(3)))
        .collect()
}

/// The share of the window `(start, until)` that is left at `t`, 1 to 0; `None` outside it.
pub fn left(start: f64, until: f64, t: f64) -> Option<f64> {
    (start <= t && t < until).then(|| (until - t) / (until - start).max(1e-6))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_core::event::Value;

    fn ev(t: f64, kind: &str, rest: &[f64]) -> Event {
        let mut fields = vec![Value::Int(0)];
        fields.extend(rest.iter().map(|x| Value::Float(*x)));
        Event {
            t,
            kind: kind.to_string(),
            fields,
        }
    }

    #[test]
    fn a_tilt_is_read_from_its_three_events_and_an_unfinished_one_ends_with_the_fight() {
        let evs = [
            ev(1.0, "tilt_start", &[1.5, 3.5]),
            ev(1.5, "tilt_set", &[0.6, -0.8, 2.4, -2.4]),
            ev(3.0, "tilt_slam", &[2.3, -2.2, 1.0]),
            ev(5.0, "tilt_start", &[5.5, 7.5]),
        ];
        let w = tilts(&evs, 0, 6.0);
        assert_eq!(w.len(), 2);
        assert_eq!((w[0].t0, w[0].t_tip, w[0].t_end, w[0].landed), (1.0, 1.5, 3.0, true));
        assert_eq!((w[0].down, w[0].corner), ([0.6, -0.8], [2.4, -2.4]));
        assert_eq!(w[0].at, [2.3, -2.2]);
        assert_eq!((w[1].t0, w[1].t_end, w[1].landed), (5.0, 6.0, false));
        assert!(tilt_at(&w, 2.0).is_some() && tilt_at(&w, 3.0).is_none() && tilt_at(&w, 5.5).is_some());
        assert!(tilts(&evs, 1, 6.0).is_empty());
        assert_eq!(
            (left(1.0, 2.0, 1.5), left(1.0, 2.0, 2.0), left(1.0, 2.0, 0.9)),
            (Some(0.5), None, None)
        );
        let more = [ev(2.0, "flippers", &[3.0, -3.0, 6.0]), ev(4.0, "multiball", &[9.0])];
        assert_eq!(flippers(&more, 0), vec![(2.0, 6.0, [3.0, -3.0])]);
        assert_eq!(multiballs(&more, 0), vec![(4.0, 9.0)]);
    }
}
