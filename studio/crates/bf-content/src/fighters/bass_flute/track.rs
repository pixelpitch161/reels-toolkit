//! What the umbrella is doing, read off the fight's events (`bf_sim::brain::bflute`): the pops, the casts of the J,
//! the blows on the canopy, the clouds, the flights and the storm, each with its times, so that a frame can ask what
//! goes on at `t`.

use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::kit::W2;

/// The numbers of the engine's this reads by (keep in step with `bf_sim::brain::bflute`).
pub(super) const OUT: f64 = 0.25;
/// Seconds the BIG POP's canopy stays crimson.
const CRIMSON: f64 = 8.0 / 30.0;

/// What it is at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Mode {
    /// Before the fight, and between things: the flute is held, the canopy shut.
    Shut,
    /// The canopy is open in front of it (after a pop: which one).
    Guard(Option<usize>),
    /// The canopy is still open (after a flight).
    Open,
    /// It furls and flips the flute over.
    Furl,
    /// The J forward, drawn back.
    Aim,
    /// The J is out: which cast.
    Cast(usize),
    /// The hook was knocked aside.
    Broken,
    /// A special: which one of its kind.
    Cloud(usize),
    Flight(usize),
    Storm(usize),
}

/// A pop.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pop {
    pub(super) t: f64,
    pub(super) dir: W2,
    pub(super) big: bool,
    pub(super) hit: bool,
}

/// What the J caught.
#[derive(Clone, Copy, Debug)]
pub(super) struct Catch {
    pub(super) t: f64,
    /// Whether it swings the enemy round itself.
    pub(super) swing: bool,
    pub(super) foe: W2,
    pub(super) secs: f64,
}

/// The J's way to the ropes, and the flute's after it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Zip {
    pub(super) t: f64,
    pub(super) rope: W2,
}

/// One throw of the J.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cast {
    pub(super) t: f64,
    pub(super) at: W2,
    pub(super) dir: W2,
    pub(super) reach: f64,
    pub(super) caught: Option<Catch>,
    pub(super) zip: Option<Zip>,
    /// When it lost what it had, or was broken off.
    pub(super) lost: Option<f64>,
}

/// The lane on the floor from when it aims until the J goes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lane {
    pub(super) t: f64,
    pub(super) end: f64,
}

/// A blow the canopy took, or somebody running into it: where.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tok {
    pub(super) t: f64,
    pub(super) at: W2,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Puddle {
    pub(super) t: f64,
    pub(super) at: W2,
    pub(super) r: f64,
    pub(super) secs: f64,
}

/// One JUST YOU.
#[derive(Clone, Debug)]
pub(super) struct Cloud {
    pub(super) t: f64,
    pub(super) beat: f64,
    pub(super) at: W2,
    /// Where the cloud is, every quarter beat.
    pub(super) path: Vec<(f64, W2)>,
    /// The wettings: when, where, whether it wet the enemy.
    pub(super) rain: Vec<(f64, W2, bool)>,
    pub(super) lend: Option<(f64, W2)>,
    pub(super) saved: Option<(f64, W2)>,
    pub(super) home: Option<(f64, W2)>,
    pub(super) wring: Option<(f64, W2, f64)>,
    pub(super) splash: Option<(f64, W2, bool)>,
    pub(super) end: f64,
}

/// One UP AND AWAY.
#[derive(Clone, Debug)]
pub(super) struct Flight {
    pub(super) t: f64,
    pub(super) beat: f64,
    pub(super) me: W2,
    pub(super) had: bool,
    /// The way across the picture it goes, and whether that is to the right (1) or to the left (-1).
    pub(super) way: W2,
    pub(super) side: f64,
    pub(super) post: W2,
    pub(super) down: W2,
    pub(super) land: W2,
    pub(super) clonks: Vec<f64>,
    pub(super) crash: Option<f64>,
    pub(super) landed: Option<f64>,
    pub(super) broke: Option<f64>,
    pub(super) end: f64,
}

/// ONE DROP.
#[derive(Clone, Debug)]
pub(super) struct Storm {
    pub(super) t: f64,
    pub(super) beat: f64,
    pub(super) at: W2,
    pub(super) plip: Option<f64>,
    pub(super) tap: Option<(f64, W2)>,
    pub(super) sky: Option<f64>,
    /// When the wall landed; its axis, its way, where it stands, the ring's limit, the flute's lane.
    pub(super) wall: Option<(f64, usize, f64, f64, f64, f64)>,
    pub(super) slams: Vec<(f64, W2, bool)>,
    pub(super) over: Option<f64>,
    pub(super) curl: Option<(f64, W2, W2)>,
    pub(super) spokes: Option<(f64, W2)>,
    pub(super) bloom: Option<(f64, W2, bool)>,
    pub(super) down: Option<(f64, W2)>,
    pub(super) end: f64,
}

/// Everything it did.
#[derive(Clone, Debug, Default)]
pub(super) struct Track {
    modes: Vec<(f64, Mode)>,
    pub(super) pops: Vec<Pop>,
    pub(super) casts: Vec<Cast>,
    pub(super) lanes: Vec<Lane>,
    pub(super) toks: Vec<Tok>,
    pub(super) puddles: Vec<Puddle>,
    pub(super) clouds: Vec<Cloud>,
    pub(super) flights: Vec<Flight>,
    pub(super) storms: Vec<Storm>,
    /// The loaded panels from each time on.
    red: Vec<(f64, i64)>,
    /// The hard blows it took: when, how much.
    pub(super) blows: Vec<(f64, f64)>,
    /// When its hook was knocked aside.
    pub(super) broken: Vec<f64>,
}

fn w2(e: &Event, i: usize) -> W2 {
    [e.f(i), e.f(i + 1)]
}

impl Track {
    /// Reads the fight for side `k`.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Track {
        let mut s = Track::default();
        let late = p.t_hs + 60.0;
        for e in &p.rec.events {
            let t = e.t;
            if e.kind == "hit" && e.fields.len() > 4 {
                // hit: attacker, victim, damage ...
                if e.i(3) == k as i64 && e.f(4) >= 3.0 {
                    s.blows.push((t, e.f(4)));
                }
                continue;
            }
            if e.who() != Some(k) || !e.kind.starts_with("bf_") {
                continue;
            }
            s.event(e, t, late);
        }
        s
    }

    /// `n` panels are loaded from `t` on, which is after every change so far.
    fn load_later(&mut self, t: f64, n: i64) {
        self.red.push((t, n));
    }

    /// `n` panels are loaded from `t` on, or from when the last change comes, where that is still to come.
    fn load(&mut self, t: f64, n: i64) {
        match self.red.last_mut() {
            Some(q) if q.0 > t => q.1 = n,
            _ => self.red.push((t, n)),
        }
    }

    fn event(&mut self, e: &Event, t: f64, late: f64) {
        let s = self;
        // whatever comes next, the lane is gone (unless it is only fixed)
        if e.kind != "bf_lane"
            && e.kind != "bf_tok"
            && let Some(l) = s.lanes.last_mut()
        {
            l.end = l.end.min(t);
        }
        match e.kind.as_str() {
            "bf_open" => s.modes.push((t, Mode::Guard(None))),
            "bf_furl" => s.modes.push((t, Mode::Furl)),
            "bf_aim" => {
                s.modes.push((t, Mode::Aim));
                s.lanes.push(Lane { t, end: late });
            }
            "bf_cast" => {
                s.modes.push((t, Mode::Cast(s.casts.len())));
                s.casts.push(Cast {
                    t,
                    at: w2(e, 3),
                    dir: w2(e, 5),
                    reach: e.f(7),
                    caught: None,
                    zip: None,
                    lost: None,
                });
            }
            "bf_catch" => {
                if let Some(c) = s.casts.last_mut() {
                    c.caught = Some(Catch {
                        t,
                        swing: e.i(3) != 0,
                        foe: w2(e, 4),
                        secs: e.f(12),
                    });
                }
            }
            "bf_zip" => {
                if let Some(c) = s.casts.last_mut() {
                    c.zip = Some(Zip { t, rope: w2(e, 7) });
                }
            }
            "bf_slip" | "bf_break" => {
                if e.kind == "bf_break" {
                    s.broken.push(t);
                    s.modes.push((t, Mode::Broken));
                }
                if let Some(c) = s.casts.last_mut()
                    && c.lost.is_none()
                {
                    c.lost = Some(t);
                }
            }
            "bf_pop" => {
                s.modes.push((t, Mode::Guard(Some(s.pops.len()))));
                let big = e.i(8) != 0;
                if big {
                    // the BIG POP opens in all its crimson, and has spent it a moment later
                    s.load(t, e.i(10));
                    s.load_later(t + CRIMSON, e.i(11));
                } else {
                    // the panels it wins turn over one by one, once we have seen it open
                    let (before, after) = (e.i(10), e.i(11));
                    s.load(t, before);
                    for (i, n) in (before + 1..=after).enumerate() {
                        s.load_later(t + CRIMSON + i as f64 * 2.0 / 30.0, n);
                    }
                }
                s.pops.push(Pop {
                    t,
                    dir: w2(e, 5),
                    big,
                    hit: e.i(9) != 0,
                });
            }
            "bf_tok" => {
                s.load(t, e.i(5));
                s.toks.push(Tok { t, at: w2(e, 3) });
            }
            "bf_puddle" => s.puddles.push(Puddle {
                t,
                at: w2(e, 3),
                r: e.f(5),
                secs: e.f(6),
            }),
            k if k.starts_with("bf_cloud")
                || matches!(
                    k,
                    "bf_rain" | "bf_lend" | "bf_saved" | "bf_home" | "bf_wring" | "bf_splash"
                ) =>
            {
                s.cloud(e, t, late);
            }
            "bf_up" => {
                s.modes.push((t, Mode::Flight(s.flights.len())));
                let side = if e.f(9) >= e.f(10) { 1.0 } else { -1.0 };
                s.flights.push(Flight {
                    way: [
                        side * std::f64::consts::FRAC_1_SQRT_2,
                        -side * std::f64::consts::FRAC_1_SQRT_2,
                    ],
                    side,
                    t,
                    beat: e.f(8).max(0.1),
                    me: w2(e, 3),
                    had: e.i(7) != 0,
                    post: w2(e, 9),
                    down: w2(e, 11),
                    land: w2(e, 13),
                    clonks: Vec::new(),
                    crash: None,
                    landed: None,
                    broke: None,
                    end: late,
                });
            }
            "bf_clonk" | "bf_crash" | "bf_land" | "bf_up_break" | "bf_up_end" => {
                let Some(f) = s.flights.last_mut() else { return };
                match e.kind.as_str() {
                    "bf_clonk" => f.clonks.push(t),
                    "bf_crash" => f.crash = Some(t),
                    "bf_land" => f.landed = Some(t),
                    _ => {
                        if e.kind == "bf_up_break" {
                            f.broke = Some(t);
                        }
                        f.end = f.end.min(t);
                        let still = e.kind == "bf_up_end";
                        s.modes.push((t, if still { Mode::Open } else { Mode::Guard(None) }));
                    }
                }
            }
            _ => s.storm(e, t, late),
        }
    }

    fn cloud(&mut self, e: &Event, t: f64, late: f64) {
        if e.kind == "bf_cloud" {
            self.modes.push((t, Mode::Cloud(self.clouds.len())));
            self.clouds.push(Cloud {
                t,
                beat: e.f(5).max(0.1),
                at: w2(e, 3),
                path: vec![(t, w2(e, 3))],
                rain: Vec::new(),
                lend: None,
                saved: None,
                home: None,
                wring: None,
                splash: None,
                end: late,
            });
            return;
        }
        let Some(c) = self.clouds.last_mut() else { return };
        match e.kind.as_str() {
            "bf_cloud_at" => c.path.push((t, w2(e, 3))),
            "bf_rain" => c.rain.push((t, w2(e, 3), e.i(5) != 0)),
            "bf_lend" => c.lend = Some((t, w2(e, 3))),
            "bf_saved" => c.saved = Some((t, w2(e, 3))),
            "bf_home" => c.home = Some((t, w2(e, 3))),
            "bf_wring" => c.wring = Some((t, w2(e, 3), e.f(5))),
            "bf_splash" => c.splash = Some((t, w2(e, 3), e.i(5) != 0)),
            _ => c.end = c.end.min(t),
        }
    }

    fn storm(&mut self, e: &Event, t: f64, late: f64) {
        if e.kind == "bf_low" {
            self.modes.push((t, Mode::Storm(self.storms.len())));
            self.storms.push(Storm {
                t,
                beat: e.f(5).max(0.1),
                at: w2(e, 3),
                plip: None,
                tap: None,
                sky: None,
                wall: None,
                slams: Vec::new(),
                over: None,
                curl: None,
                spokes: None,
                bloom: None,
                down: None,
                end: late,
            });
            return;
        }
        let Some(s) = self.storms.last_mut() else { return };
        match e.kind.as_str() {
            "bf_plip" => s.plip = Some(t),
            "bf_tap" => s.tap = Some((t, w2(e, 3))),
            "bf_sky" => s.sky = Some(t),
            "bf_wall" => s.wall = Some((t, e.i(3) as usize, e.f(4), e.f(5), e.f(6), e.f(7))),
            "bf_slam" => s.slams.push((t, w2(e, 4), e.i(6) != 0)),
            "bf_over" => s.over = Some(t),
            "bf_curl" => s.curl = Some((t, w2(e, 3), w2(e, 5))),
            "bf_spokes" => s.spokes = Some((t, w2(e, 3))),
            "bf_bloom" => s.bloom = Some((t, w2(e, 3), e.i(5) != 0)),
            "bf_down" => s.down = Some((t, w2(e, 3))),
            "bf_low_end" => {
                s.end = s.end.min(t);
                self.load(t, 8);
            }
            _ => {}
        }
    }

    /// What it is at at `t`, and since when.
    pub(super) fn mode(&self, t: f64) -> (f64, Mode) {
        let i = self.modes.partition_point(|m| m.0 <= t + 1e-9);
        if i == 0 { (0.0, Mode::Shut) } else { self.modes[i - 1] }
    }

    /// The loaded panels at `t`.
    pub(super) fn red(&self, t: f64) -> i64 {
        let i = self.red.partition_point(|r| r.0 <= t + 1e-9);
        if i == 0 { 0 } else { self.red[i - 1].1.clamp(0, 8) }
    }

    /// The next pop after `t`.
    pub(super) fn next_pop(&self, t: f64) -> Option<&Pop> {
        self.pops.iter().find(|p| p.t > t + 1e-9)
    }

    /// The last blow on the canopy within `window` seconds before `t`.
    pub(super) fn tok(&self, t: f64, window: f64) -> Option<&Tok> {
        self.toks.iter().rev().find(|q| q.t <= t && t - q.t < window)
    }

    /// When the first storm-free wet floor begins: the first crash (or the end) of an UP AND AWAY.
    pub(super) fn wet_from(&self) -> Option<f64> {
        self.flights.iter().find_map(|f| f.crash)
    }
}
