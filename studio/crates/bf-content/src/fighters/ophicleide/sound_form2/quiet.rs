//! Where the band is out. "Nothing" in the design's tables means nothing: the band is gone, the enemy's own notes with it, and
//! what still rings is let down, because a joke is a silence and then something else. Between the silences, while the snake
//! brings its own players along, the band only waits.

use bf_core::event::Event;
use bf_sound::SRF;
use bf_sound::mix::Mix;

use super::{End, Mine};

/// How low the enemy's own notes go while the band waits.
const FOE: f64 = 0.22;
/// What still rings on the shared effects in a silence.
const RINGS: f64 = 0.25;

/// Everything gives way from `a` to `z`, each down to its own part of what it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dip {
    pub a: f64,
    pub z: f64,
    pub band: f64,
    pub foe: f64,
    /// Its own horn, and the shared effects.
    pub own: f64,
    pub fx: f64,
    /// How long it takes to go, and to come back, seconds.
    pub go: f64,
    pub back: f64,
}

impl Dip {
    /// Nothing at all, until the blow.
    pub(super) fn nothing(a: f64, z: f64) -> Dip {
        Dip {
            a,
            z,
            band: 0.0,
            foe: 0.0,
            own: 0.0,
            fx: RINGS,
            go: 0.05,
            back: 0.004,
        }
    }

    /// The band is out; the snake is not.
    pub(super) fn out(a: f64, z: f64) -> Dip {
        Dip {
            foe: FOE,
            own: 1.0,
            fx: 1.0,
            back: 0.02,
            ..Dip::nothing(a, z)
        }
    }

    /// The band is only further away, down to `to`.
    fn low(a: f64, z: f64, to: f64) -> Dip {
        Dip {
            band: to,
            foe: to.max(0.5),
            back: 0.12,
            ..Dip::out(a, z)
        }
    }

    /// How much of a sound that goes down to `to` is there at `t`.
    pub(super) fn gain(&self, to: f64, t: f64) -> f64 {
        let down = ((t - self.a) / self.go.max(1e-6)).clamp(0.0, 1.0);
        let up = ((t - self.z) / self.back.max(1e-6)).clamp(0.0, 1.0);
        1.0 - (1.0 - to) * (down - up).max(0.0)
    }
}

/// The silences of the fight.
pub(super) fn of_the_fight(mine: &Mine, beat: f64, t_ko: f64) -> Vec<Dip> {
    let mut all = Vec::new();
    for (e, rest) in mine.each() {
        let end = mine.end(e, rest);
        let over = |mut d: Dip| {
            // (a move that breaks off gives the band back at once)
            d.z = d.z.min(end.t).min(t_ko);
            (d.a < d.z).then_some(d)
        };
        all.extend(of(e, rest, beat, end).into_iter().filter_map(over));
    }
    all
}

/// The silences of one event.
fn of(e: &Event, rest: &[&Event], beat: f64, end: End) -> Vec<Dip> {
    match e.kind.as_str() {
        // one bar in four the rattle stops dead
        "op_bar" if e.i(10) == 6 => {
            let on = |x: f64| e.f(3) + x * beat;
            vec![Dip::nothing(on(1.5), on(2.0))]
        }
        // from the bite to the crack there is only the hump
        "op_bite" if e.i(5) == 1 && e.f(8) > e.t => vec![Dip::out(e.t, e.f(8))],
        "op_bite" if e.i(6) != 2 => vec![Dip::low(e.t, e.t + beat, 0.35)],
        "op_dead" => vec![
            Dip {
                foe: 0.12,
                ..Dip::out(e.f(3), e.f(4))
            },
            Dip::nothing(e.f(4), e.f(5)),
        ],
        "opa_start" => {
            let on = |x: f64| e.f(3) + x * beat;
            let first = e.i(4) == 1;
            let holes = if first {
                [(4.0, 5.0), (7.5, 8.0)]
            } else {
                [(2.0, 2.5), (4.5, 5.0)]
            };
            let bolt = on(if first { 8.0 } else { 5.0 });
            let mut v = vec![Dip::out(on(0.0), bolt)];
            v.extend(holes.map(|(a, z)| Dip::nothing(on(a), on(z))));
            // (everybody's chord is the only one there is)
            v.push(Dip {
                foe: 0.0,
                back: 0.1,
                ..Dip::out(bolt, bolt + 1.4 * beat)
            });
            v
        }
        "opb_start" => {
            let on = |x: f64| e.f(3) + x * beat;
            let bitten = rest.iter().any(|n| n.kind == "opb_bite" && n.t <= end.t);
            vec![
                Dip::out(on(0.0), on(if bitten { 13.0 } else { 12.0 })),
                Dip {
                    own: 1.0,
                    ..Dip::nothing(on(9.5), on(11.5))
                },
                Dip::nothing(on(11.5), on(12.0)),
            ]
        }
        "opc_start" => {
            let on = |x: f64| e.f(3) + x * beat;
            vec![
                Dip::out(on(0.5), on(13.0)),
                Dip::nothing(on(2.0), on(2.5)),
                Dip::nothing(on(10.5), on(11.0)),
                Dip::nothing(on(12.5), on(13.0)),
            ]
        }
        _ => Vec::new(),
    }
}

/// The dips so that none begins only where another ends: the band would come up between the two for a moment.
fn joined(dips: &[Dip]) -> Vec<Dip> {
    let follows = |d: &Dip| dips.iter().any(|e| (e.z - d.a).abs() < 1e-6);
    let early = |d: &Dip| Dip { a: d.a - d.go, ..*d };
    dips.iter().map(|d| if follows(d) { early(d) } else { *d }).collect()
}

/// Lets every bus of `mix` down through `dips`: `own` and `foe` are the names of the two fighters' buses.
pub(super) fn hush(mix: &mut Mix, dips: &[Dip], own: &str, foe: &str) {
    let dips = joined(dips);
    let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
    for name in &names {
        for d in &dips {
            let to = match name.as_str() {
                n if n == own => d.own,
                n if n == foe => d.foe,
                "fx" => d.fx,
                _ => d.band,
            };
            let bus = mix.gives_way(name);
            let from = (d.a.max(0.0) * SRF) as usize;
            let till = (((d.z + d.back) * SRF).max(0.0) as usize).min(bus.len());
            if to >= 1.0 || till <= from {
                continue;
            }
            for (i, f) in bus[from..till].iter_mut().enumerate() {
                let g = d.gain(to, (from + i) as f64 / SRF);
                f[0] *= g;
                f[1] *= g;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_silence_is_there_until_the_blow() {
        let d = Dip::nothing(10.0, 10.4);
        assert_eq!(d.gain(d.band, 9.99), 1.0);
        assert_eq!(d.gain(d.band, 10.2), 0.0);
        assert!((d.gain(d.fx, 10.2) - RINGS).abs() < 1e-9);
        assert_eq!(d.gain(d.band, 10.41), 1.0);
        assert_eq!(Dip::out(1.0, 2.0).gain(1.0, 1.5), 1.0);
    }

    #[test]
    fn nobody_comes_up_between_two_silences() {
        let two = joined(&[Dip::out(1.0, 2.0), Dip::nothing(2.0, 2.4)]);
        for j in 0..=100 {
            let t = 1.9 + 0.004 * f64::from(j);
            let g: f64 = two.iter().map(|d| d.gain(d.band, t)).product();
            assert!(g < 1e-9, "{g} at {t}");
        }
    }
}
