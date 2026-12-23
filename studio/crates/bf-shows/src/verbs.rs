//! The verbs a show is drawn with, one by one, for the guide's pictures (`docs/studio/bar-fight/shows.md`) and for
//! looking at the engine itself: `cargo run --profile show -p bf-shows --bin show -- --verbs`.

use bf_picture::page::strike::geom::{P, PI, TAU, along, bump, curve, eo, off, polar, seg};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, BRASS_LO, FRIENDLY, Fx, HIGH, Hit, INK, LOW, MID, Place, Pose, SCRAP, SILVER, SMOKE, Show,
    Strike, Tool, WHITE, hex, mix, thud, up,
};

const GOLD: [f64; 3] = hex(0xffc830);
const RED: [f64; 3] = hex(0xe23c4a);
const BLUE: [f64; 3] = hex(0x3f7bff);

/// One verb as the guide shows it.
pub struct Verb {
    /// Its call, as a show writes it.
    pub name: &'static str,
    /// The seconds after its start it is shown at.
    pub ages: [f64; 4],
    /// Draws it round the page point, that many seconds in.
    pub draw: fn(&mut Fx, P, f64),
}

const fn verb(name: &'static str, ages: [f64; 4], draw: fn(&mut Fx, P, f64)) -> Verb {
    Verb { name, ages, draw }
}

/// Every verb.
pub static VERBS: [Verb; 32] = [
    verb("paper().disc / poly / line / stroke / arc", [0.0; 4], |fx, c, _| {
        fx.paper()
            .disc(off(c, 0.0, -1.7, -0.6), 0.7, hex(0x2a1710), 0.5)
            .ring(off(c, 0.0, 0.2, -0.7), 0.8, 0.16, RED, 0.9)
            .line(off(c, 0.0, -2.4, 0.9), off(c, 0.0, 2.4, 0.9), 0.14, INK, 0.9)
            .stroke(
                &curve(off(c, 0.0, -2.0, 1.5), c, off(c, 0.0, 2.4, 1.5), 10),
                0.05,
                0.4,
                BLUE,
                0.8,
            )
            .arc(off(c, 0.0, 1.9, -0.7), 0.6, 0.2, 0.0, 4.2, hex(0x2f7d4a), 0.9);
    }),
    verb("light().disc / ring / poly", [0.0; 4], |fx, c, _| {
        fx.light()
            .disc(off(c, 0.0, -1.5, 0.0), 0.8, GOLD, 0.8)
            .disc(off(c, 0.0, -1.5, 0.0), 0.4, WHITE, 0.9)
            .ring(off(c, 0.0, 0.5, 0.0), 0.8, 0.2, BLUE, 0.9)
            .line(off(c, 0.0, 1.8, -1.0), off(c, 0.0, 2.2, 1.0), 0.3, RED, 0.9);
    }),
    verb("pool(at, r, col, k)", [0.0; 4], |fx, c, _| {
        fx.pool(off(c, 0.0, -1.3, 0.0), 1.6, GOLD, 1.0);
        fx.pool(off(c, 0.0, 1.5, 0.0), 1.3, BLUE, 1.0);
    }),
    verb("shock(at, r, u, col)", [0.04, 0.12, 0.22, 0.32], |fx, c, age| {
        fx.shock(c, 2.7, seg(age, 0.0, 0.4), GOLD)
    }),
    verb("scorch(at, r, a, seed)", [0.0; 4], |fx, c, _| fx.scorch(c, 2.2, 0.9, 5)),
    verb("cracks(at, r, n, u, a, seed)", [0.02, 0.05, 0.1, 0.2], |fx, c, age| {
        fx.cracks(c, 2.5, 7, eo(age / 0.14), 0.9, 4);
    }),
    verb("splat(at, r, col, a, seed)", [0.0, 0.08, 0.16, 0.24], |fx, c, age| {
        fx.splat(c, 2.1 + 2.0 * age, GOLD, 0.95 * (1.0 - age / 0.3), 3);
    }),
    verb("lane(p, q, w, col, k)", [0.0; 4], |fx, c, _| {
        fx.lane(off(c, 0.0, -2.6, 0.0), off(c, 0.0, 2.4, 0.0), 1.8, GOLD, 1.0)
    }),
    verb(
        "ripple(at, front, wave, n, amp)",
        [0.1, 0.25, 0.4, 0.6],
        |fx, c, age| {
            fx.ripple(c, 5.0 * age + 0.6, 0.9, 3.0, 0.42 * (1.0 - age / 0.9));
        },
    ),
    verb("tool(Tool: slab, bar, oval, rod, taper, dot)", [0.0; 4], |fx, c, _| {
        let mut t = Tool::new(Place::facing(up(c, MID + 0.5), 0.0));
        t.bar(-2.4, -0.4, -1.4, 0.7, BRASS)
            .oval((-0.6, 0.1), 0.5, 0.8, SILVER)
            .metal()
            .rod((0.3, -0.7), (0.7, 0.9), 0.22, RED)
            .taper(&[(1.2, -0.5), (1.8, 0.1), (1.6, 0.9)], 0.12, 0.42, BLUE)
            .dot((2.4, 0.0), 0.36, GOLD)
            .hot();
        fx.tool(t);
    }),
    verb(
        "the same at LOW, MID, 4 and HIGH: Place::along",
        [0.0, 0.1, 0.2, 0.3],
        |fx, c, age| {
            let h = [LOW, MID, 4.0, HIGH][((age * 10.0 + 0.5) as usize).min(3)];
            let mut t = Tool::new(Place::along(up(c, h), -0.4));
            t.rod((-1.3, 0.0), (0.6, 0.0), 0.24, hex(0xc98f52))
                .bar(0.5, -0.8, 1.3, 0.8, SILVER)
                .metal();
            fx.tool(t);
        },
    ),
    verb(
        "tool: metal(), hot(), flat(), glass(a), tint(col, k)",
        [0.0; 4],
        |fx, c, _| {
            for (i, x) in [-2.0, -0.7, 0.7, 2.0].into_iter().enumerate() {
                let mut t = Tool::new(Place::facing(up(off(c, 0.0, x, 0.0), MID + 0.3), 0.0));
                t.bar(-0.45, -0.9, 0.45, 0.9, GOLD);
                match i {
                    0 => t.metal(),
                    1 => t.hot(),
                    2 => t.flat(),
                    _ => t.glass(0.4),
                };
                fx.tool(t);
            }
        },
    ),
    verb(
        "blade(c, r, a0, a1, w, col, a)",
        [0.0, 0.04, 0.08, 0.12],
        |fx, c, age| {
            let a1 = -2.6 + 3.6 * eo((age + 0.02) / 0.14);
            fx.blade(up(off(c, 0.0, -0.8, 0.4), 2.4), 2.0, a1 - 1.7, a1, 0.8, SILVER, 1.0);
        },
    ),
    verb("beam(p, q, w, col, a)", [0.0; 4], |fx, c, _| {
        fx.beam(
            up(off(c, 0.0, -2.6, 0.5), 2.2),
            up(off(c, 0.0, 2.6, -0.5), 2.2),
            0.9,
            GOLD,
            1.0,
        );
    }),
    verb("bolt(h, pts, w, col, a, flick)", [0.0, 0.1, 0.2, 0.3], |fx, c, age| {
        let pts = [off(c, 0.0, -2.5, -0.6), off(c, 0.0, 0.0, 0.7), off(c, 0.0, 2.5, -0.3)];
        fx.bolt(2.2, &pts, 0.24, hex(0x7fd4ff), 1.0, (age * 30.0) as u64);
    }),
    verb(
        "trail(h, pts, w, col, a) and shot(h, path, r, col)",
        [0.0; 4],
        |fx, c, _| {
            fx.trail(
                1.2,
                &curve(
                    off(c, 0.0, -2.6, -0.9),
                    off(c, 0.0, 0.0, -1.9),
                    off(c, 0.0, 2.4, -0.7),
                    12,
                ),
                0.7,
                BLUE,
                0.8,
            );
            fx.shot(
                2.2,
                &curve(off(c, 0.0, -2.6, 1.1), off(c, 0.0, 0.0, 0.0), off(c, 0.0, 2.2, 1.1), 12),
                0.42,
                RED,
            );
        },
    ),
    verb(
        "star(at, r, col, age, seed)",
        [0.0, 0.035, 0.055, 0.08],
        |fx, c, age| fx.star(up(c, 2.4), 1.7, GOLD, age, 5),
    ),
    verb(
        "puff(at, r, col, u, seed) and dust(at, r, u, seed)",
        [0.05, 0.2, 0.35, 0.5],
        |fx, c, age| {
            fx.puff(up(off(c, 0.0, -1.6, 0.0), 1.0), 0.9, SMOKE, age / 0.6, 2);
            fx.dust(off(c, 0.0, 1.2, 0.0), 1.3, age / 0.6, 7);
        },
    ),
    verb(
        "boom(at, r, age, [outer, middle, inner], seed)",
        [0.02, 0.14, 0.32, 0.6],
        |fx, c, age| {
            fx.boom(up(c, 2.2), 1.9, age, [hex(0xc8501c), hex(0xf0a020), hex(0xfff0a0)], 3);
        },
    ),
    verb(
        "chips(at, way, age, life, n, speed, col, seed)",
        [0.05, 0.15, 0.3, 0.6],
        |fx, c, age| {
            fx.chips(up(c, 1.4), None, age, 1.0, 14, 8.0, BRASS, 3);
        },
    ),
    verb(
        "scraps(at, age, life, n, speed, col, seed)",
        [0.05, 0.15, 0.3, 0.6],
        |fx, c, age| {
            fx.scraps(up(c, 0.6), age, 1.1, 12, 8.0, SCRAP, 3);
        },
    ),
    verb(
        "splash(at, way, age, life, n, speed, col, seed)",
        [0.05, 0.12, 0.2, 0.3],
        |fx, c, age| {
            fx.splash(up(c, 1.0), None, age, 0.7, 16, 8.0, hex(0x2c2440), 3);
        },
    ),
    verb(
        "embers(at, way, age, life, n, speed, col, seed)",
        [0.03, 0.1, 0.2, 0.35],
        |fx, c, age| {
            fx.embers(up(off(c, 0.0, -1.5, 0.0), MID), Some(0.0), age, 0.6, 18, 11.0, GOLD, 3);
        },
    ),
    verb("ring3(at, r, w, col, a)", [0.0, 0.1, 0.2, 0.3], |fx, c, age| {
        fx.ring3(up(c, 2.2), 0.6 + 6.0 * age, 0.34, GOLD, 1.0 - 2.4 * age);
    }),
    verb("arc3(at, r, a0, a1, w, col, a)", [0.0; 4], |fx, c, _| {
        for i in 0..3 {
            fx.arc3(
                up(off(c, 0.0, -1.8, 0.0), 2.2),
                1.2 + 1.1 * f64::from(i),
                -0.8,
                0.8,
                0.4,
                GOLD,
                1.0,
            );
        }
    }),
    verb(
        "blast(at, ang, len, spread, col, u, n)",
        [0.08, 0.16, 0.26, 0.36],
        |fx, c, age| {
            fx.blast(up(off(c, 0.0, -2.4, 0.0), 2.2), 0.0, 4.6, 0.62, GOLD, age / 0.42, 4);
        },
    ),
    verb(
        "note(at, size, col, tilt) and streaks(at, ang, len, wide, col, a)",
        [0.0; 4],
        |fx, c, _| {
            fx.note(up(off(c, 0.0, -1.6, 0.0), 2.2), 1.7, INK, -0.2);
            fx.streaks(up(off(c, 0.0, 2.2, 0.0), 2.2), 0.0, 2.2, 0.8, GOLD, 1.0);
        },
    ),
    verb("pipe(h, pts, col, shine)", [0.0; 4], |fx, c, _| {
        let pts: Vec<(P, f64)> = (0..=24)
            .map(|i| {
                let u = f64::from(i) / 24.0;
                (off(c, 0.0, -2.4 + 4.8 * u, 0.8 * (u * TAU).sin()), 0.16 + 0.2 * u)
            })
            .collect();
        fx.pipe(2.0, &pts, RED, 0.2);
    }),
    verb("ghost(side, at, r, a)", [0.0; 4], |fx, c, _| {
        for (i, a) in [0.25, 0.45, 0.8].into_iter().enumerate() {
            fx.ghost(0, up(off(c, 0.0, -1.7 + 1.6 * i as f64, 0.0), 1.9), 1.0, a);
        }
    }),
    verb("lit(at, col, k, r)", [0.0; 4], |fx, c, _| {
        fx.lit(up(off(c, 0.0, -1.2, 0.0), 1.6), RED, 1.4, 1.9);
        fx.lit(up(off(c, 0.0, 1.4, 0.0), 1.6), BLUE, 1.4, 1.9);
    }),
    verb(
        "flash(at, col, k, r, age) and glow(at, r, col, k)",
        [0.0, 0.1, 0.2, 0.3],
        |fx, c, age| {
            fx.flash(up(off(c, 0.0, -1.2, 0.0), 1.8), GOLD, 2.0, 2.4, age);
            fx.glow(up(off(c, 0.0, 1.8, 0.0), 1.8), 1.0, RED, 0.8);
        },
    ),
    verb("thud(fx, at, r, age, seed)", [0.03, 0.14, 0.3, 0.55], |fx, c, age| {
        thud(fx, c, 2.4, age, 4)
    }),
];

/// Where the verb `i` is drawn on the page.
pub fn spot(i: usize) -> P {
    (3.6 + 6.2 * (i % 5) as f64, 3.2 + 3.95 * (i / 5) as f64)
}

/// A show that draws every verb at once, each on its own spot: its turn's age is each verb's.
pub static SHOW: Show = Show {
    ordinary: Act::new(all).hit(Hit::NONE),
    ..Show::STUB
};

fn all(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    if s.age < 0.0 {
        return;
    }
    fx.solid = 1.0;
    for (i, v) in VERBS.iter().enumerate() {
        if fx.seen(spot(i), 2.0) {
            (v.draw)(fx, spot(i), s.age);
        }
    }
    let _ = (
        BRASS_HI,
        BRASS_LO,
        FRIENDLY,
        Pose::REST,
        PI,
        along((0.0, 0.0), (0.0, 0.0), bump(0.0)),
        polar,
        mix(INK, INK, 0.0),
    );
}
