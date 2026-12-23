//! The beats of the three specials, counted from their start: the engine's own numbers (`bf_sim::brain::timpani`; the
//! test below reads them there and holds the two together).

/// HOLY COW.
pub mod holy {
    pub const GULP: f64 = 1.0;
    pub const COW: f64 = 2.0;
    pub const BULGE: f64 = 2.5;
    pub const BIG: f64 = 3.0;
    pub const OUT: f64 = 4.0;
    pub const MOO: f64 = 4.9;
    pub const RUN: f64 = 6.0;
    pub const SLAM: f64 = 7.0;
    pub const BURST: f64 = 8.0;
}

/// CROP CIRCLE.
pub mod crop {
    pub const PEN: f64 = 1.0;
    pub const ROUND: f64 = 4.0;
    pub const STAMP: f64 = 4.0;
    pub const AGAIN: f64 = 4.5;
    pub const DONE: f64 = 5.5;
    pub const BLOW: f64 = 6.0;
    pub const OFF: f64 = 7.2;
    pub const END: f64 = 7.9;
    /// The lap's radius, the grin's, and the H's half width and half height, in units.
    pub const R: f64 = 2.15;
    pub const BAR: (f64, f64) = (1.0, 1.32);
}

/// MOTHERSHIP.
pub mod mother {
    pub const DOCK: f64 = 1.6;
    pub const GRAB: f64 = 2.0;
    pub const TIP: f64 = 3.0;
    pub const STROKE: f64 = 4.0;
    pub const THROUGH: f64 = 7.0;
    pub const TUG: f64 = 9.0;
    pub const RIP: f64 = 10.0;
    pub const SHADOW: f64 = 10.8;
    pub const CRASH: f64 = 12.0;
    pub const END: f64 = 14.0;
    /// Where the enemy lands on the skin before each stroke, across and down, in radii; and how high the strokes throw it.
    pub const SPOTS: [(f64, f64); 4] = [(-0.42, 0.12), (0.46, -0.16), (-0.34, -0.28), (0.04, 0.12)];
    pub const THROWS: [f64; 3] = [2.4, 3.6, 5.0];
}

/// How a fight it wins ends, in beats of [`win`](self::finish::win)'s: the light comes on, the cow goes up in three
/// steps, she is in, the hatch shuts; the solo; one still beat; her face behind the dome.
pub mod finish {
    pub const STEPS: [f64; 3] = [1.0, 2.0, 3.0];
    pub const IN: f64 = 3.75;
    pub const SHUT: f64 = 4.0;
    /// The solo's strokes, and which are both mallets at once.
    pub const SOLO: [(f64, bool); 9] = [
        (5.0, true),
        (5.5, false),
        (6.0, false),
        (6.5, false),
        (7.0, false),
        (7.5, false),
        (8.0, false),
        (8.5, false),
        (9.0, true),
    ];
    pub const FACE: f64 = 11.0;
    const LAST: f64 = 13.0;

    /// When the scene starts and how long its beat is: the song's, or shorter when the K.O. comes late.
    pub fn win(t_hs: f64, t_glide: f64, beat: f64) -> (f64, f64) {
        let t0 = ((t_hs + 0.45) / beat).ceil() * beat;
        (t0, beat * ((t_glide - t0) / (LAST * beat)).clamp(0.25, 1.0))
    }

    /// How a fight it loses ends.
    #[derive(Clone, Copy, Debug)]
    pub struct Loss {
        /// The wreck comes down, and how long it spins like a coin after that.
        pub land: f64,
        pub spin: f64,
        /// The cow bites, and the last mallet falls over.
        pub bite: f64,
        pub tik: f64,
        /// Her beat.
        pub beat: f64,
    }

    /// How often the spinning wreck turns a second at first.
    const RATE: f64 = 2.1;

    pub fn loss(t_hs: f64, t_reassemble: f64, beat: f64) -> Loss {
        let land = t_hs + 0.45;
        let room = (t_reassemble - land).max(1.0);
        let spin = (0.42 * room).clamp(0.5, 3.0);
        let beat = beat * ((room - spin) / (7.0 * beat)).clamp(0.2, 1.0);
        let bite = land + spin + 2.0 * beat;
        Loss {
            land,
            spin,
            bite,
            tik: bite + 3.5 * beat,
            beat,
        }
    }

    impl Loss {
        /// How many times round it has gone `x` seconds after it came down: ever faster, until it lies.
        pub fn turns(&self, x: f64) -> f64 {
            2.0 * RATE * self.spin * (1.0 - (1.0 - (x / self.spin).clamp(0.0, 1.0)).sqrt())
        }

        /// When its rim taps the floor: once a turn.
        pub fn taps(&self) -> Vec<f64> {
            let all = (2.0 * RATE * self.spin).floor() as usize;
            (0..=all)
                .map(|n| {
                    let q = 1.0 - n as f64 / (2.0 * RATE * self.spin);
                    self.land + self.spin * (1.0 - q * q)
                })
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    /// Every number of the beats above is the engine's.
    #[test]
    fn the_beats_are_the_engines() {
        let mine = include_str!("beats.rs");
        let engine = [
            ("holy", include_str!("../../../../../bf-sim/src/brain/timpani/holy.rs")),
            ("crop", include_str!("../../../../../bf-sim/src/brain/timpani/crop.rs")),
            (
                "mother",
                include_str!("../../../../../bf-sim/src/brain/timpani/mother.rs"),
            ),
        ];
        for (name, source) in engine {
            let part = mine.split(&format!("pub mod {name} {{")).nth(1).unwrap();
            let part = part.split("\n}").next().unwrap();
            let mut seen = 0;
            for line in part.lines().map(str::trim) {
                if line.starts_with("pub const") && line.contains(": f64 =") {
                    assert!(source.contains(line), "{name}: the engine has no `{line}`");
                    seen += 1;
                }
            }
            assert!(seen > 5, "{name}: {seen} numbers");
        }
    }
}
