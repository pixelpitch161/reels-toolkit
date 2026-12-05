//! What ENGLISH HORN's look and its part both read from the recording: its glides and strikes, rivers, still pools,
//! jokes, stamps and the pear bell, as rows of its own events (`bf_sim::kinds::tuonela` writes them).

use bf_core::event::Event;

/// A glide of the swan: a `glide` event, and its `swan_strike`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    pub t0: f64,
    /// Where the water runs to, and when the swan strikes there.
    pub to: [f64; 2],
    pub strike: f64,
    /// Whether the strike landed (`None`: called off, or the fight ended first).
    pub landed: Option<bool>,
}

/// A RIVER OF TUONELA: from its `river` event to its `river_end` (or the fight's end).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct River {
    pub t0: f64,
    pub t1: f64,
    /// A point on it and its direction downstream.
    pub p: [f64; 2],
    pub d: [f64; 2],
}

/// A STILL WATER: from its `still` event to its `still_burst`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Still {
    pub t0: f64,
    pub burst: f64,
    pub c: [f64; 2],
    /// Its radius, in ball radii.
    pub r: f64,
    pub landed: Option<bool>,
}

/// A NEITHER ENGLISH NOR A HORN: its `neither` event, its two stamps and the bell's drop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joke {
    pub t0: f64,
    /// When the first stamp lands, when the bell drops.
    pub stamp0: f64,
    pub drop: f64,
    /// Where each stamp came down (`None`: it never did).
    pub stamps: [Option<(f64, [f64; 2])>; 2],
    /// Where the bell dropped and whether it landed (`None`: the fight ended first).
    pub bell: Option<([f64; 2], bool)>,
}

fn mine<'a>(ev: &'a [Event], k: usize, kind: &'a str) -> impl Iterator<Item = &'a Event> {
    ev.iter().filter(move |e| e.kind == kind && e.who() == Some(k))
}

/// The times side `k`'s events of `kind` happened.
pub fn times(ev: &[Event], k: usize, kind: &str) -> Vec<f64> {
    mine(ev, k, kind).map(|e| e.t).collect()
}

/// Every glide of side `k`'s swan, with its strike.
pub fn glides(ev: &[Event], k: usize) -> Vec<Glide> {
    let mut out: Vec<Glide> = Vec::new();
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "glide" => out.push(Glide {
                t0: e.t,
                to: [e.f(3), e.f(4)],
                strike: e.f(5),
                landed: None,
            }),
            "swan_strike" => {
                if let Some(g) = out.last_mut().filter(|g| g.landed.is_none()) {
                    g.landed = Some(e.i(3) == 1);
                }
            }
            _ => {}
        }
    }
    out
}

/// Every river of side `k`, until it stopped flowing or `t_end`.
pub fn rivers(ev: &[Event], k: usize, t_end: f64) -> Vec<River> {
    let mut out: Vec<River> = Vec::new();
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "river" => out.push(River {
                t0: e.t,
                t1: e.f(7).min(t_end).max(e.t),
                p: [e.f(3), e.f(4)],
                d: [e.f(5), e.f(6)],
            }),
            "river_end" => {
                if let Some(r) = out.last_mut() {
                    r.t1 = e.t;
                }
            }
            _ => {}
        }
    }
    out
}

/// Every still pool of side `k`, with how its reflection burst.
pub fn stills(ev: &[Event], k: usize) -> Vec<Still> {
    let mut out: Vec<Still> = Vec::new();
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "still" => out.push(Still {
                t0: e.t,
                c: [e.f(3), e.f(4)],
                r: e.f(5),
                burst: e.f(6),
                landed: None,
            }),
            "still_burst" => {
                if let Some(s) = out.last_mut().filter(|s| s.landed.is_none()) {
                    s.landed = Some(e.i(3) == 1);
                    s.burst = e.t;
                }
            }
            _ => {}
        }
    }
    out
}

/// Every NEITHER ENGLISH NOR A HORN of side `k`.
pub fn jokes(ev: &[Event], k: usize) -> Vec<Joke> {
    let mut out: Vec<Joke> = Vec::new();
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "neither" => out.push(Joke {
                t0: e.t,
                stamp0: e.f(3),
                drop: e.f(4),
                stamps: [None; 2],
                bell: None,
            }),
            "stamp" => {
                if let Some(j) = out.last_mut() {
                    let which = usize::try_from(e.i(3)).unwrap_or(0).min(1);
                    j.stamps[which] = Some((e.t, [e.f(5), e.f(6)]));
                }
            }
            "alto_oboe" => {
                if let Some(j) = out.last_mut() {
                    j.bell = Some(([e.f(4), e.f(5)], e.i(3) == 1));
                    j.drop = e.t;
                }
            }
            _ => {}
        }
    }
    out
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
    fn a_glide_knows_its_strike_and_a_joke_its_stamps() {
        let f = Value::Float;
        let evs = [
            ev(1.0, "glide", vec![f(0.5), f(-0.5), f(1.6)]),
            ev(1.6, "swan_strike", vec![Value::Int(1), f(0.5), f(-0.5)]),
            ev(2.0, "glide", vec![f(1.0), f(1.0), f(2.6)]),
            ev(3.0, "neither", vec![f(4.0), f(6.0)]),
            ev(4.0, "stamp", vec![Value::Int(0), Value::Int(1), f(0.1), f(0.2)]),
            ev(4.5, "stamp", vec![Value::Int(1), Value::Int(1), f(0.3), f(0.4)]),
            ev(6.0, "alto_oboe", vec![Value::Int(0), f(0.5), f(0.6)]),
        ];
        let g = glides(&evs, 0);
        assert_eq!(g.len(), 2);
        assert_eq!((g[0].to, g[0].strike, g[0].landed), ([0.5, -0.5], 1.6, Some(true)));
        assert_eq!(g[1].landed, None);
        let j = jokes(&evs, 0);
        assert_eq!(j.len(), 1);
        assert_eq!(j[0].stamps, [Some((4.0, [0.1, 0.2])), Some((4.5, [0.3, 0.4]))]);
        assert_eq!(j[0].bell, Some(([0.5, 0.6], false)));
        assert!(glides(&evs, 1).is_empty());
    }

    #[test]
    fn a_river_ends_where_it_stops_or_with_the_fight() {
        let f = Value::Float;
        let evs = [
            ev(1.0, "river", vec![f(0.0), f(0.0), f(1.0), f(0.0), f(4.5)]),
            ev(4.5, "river_end", vec![]),
            ev(8.0, "river", vec![f(0.0), f(0.0), f(0.0), f(1.0), f(11.5)]),
            ev(9.0, "still", vec![f(1.0), f(1.0), f(1.5), f(10.0)]),
            ev(10.0, "still_burst", vec![Value::Int(1)]),
        ];
        let r = rivers(&evs, 0, 9.5);
        assert_eq!((r[0].t1, r[1].t1, r[1].d), (4.5, 9.5, [0.0, 1.0]));
        let s = stills(&evs, 0);
        assert_eq!((s[0].r, s[0].burst, s[0].landed), (1.5, 10.0, Some(true)));
    }
}
