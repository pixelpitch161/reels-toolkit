//! The engine's numbers that the CIMBASSO's picture and sound need (`bf_sim::brain::cimbasso`, kept in step by
//! `bf-harness`'s `cimbasso_numbers` test: this crate does not see the engine).

/// A house front: its half width and its height, in ring units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    pub half: f64,
    pub tall: f64,
}

/// Cottage, town house, saloon, tenement, castle, palace.
pub const KINDS: [Kind; 6] = [
    Kind { half: 1.75, tall: 3.5 },
    Kind { half: 1.75, tall: 3.9 },
    Kind { half: 2.0, tall: 3.8 },
    Kind { half: 1.8, tall: 4.6 },
    Kind { half: 2.0, tall: 4.6 },
    Kind { half: 2.15, tall: 5.1 },
];
/// The window's half width and half height; how far ahead of the ball the front's foot is.
pub const HOLE_W: f64 = 0.9;
pub const HOLE_H: f64 = 1.02;
pub const REACH: f64 = 1.3;

/// Beats after a front comes up: the blow, the slam, the shutters' clap, the front that hangs, its second note.
pub const BLOW: f64 = 2.0;
pub const SLAM: f64 = 3.0;
pub const CLAP: f64 = 3.5;
pub const HANG: f64 = 1.0;
pub const TOOT: f64 = 2.5;
/// Beats a front takes to fall the wrong way.
pub const WRONG: f64 = 0.8;

/// MIND THE GLASS: its beats, and half the width of its two panes.
pub mod glass {
    pub const STAND: f64 = 2.0;
    pub const DASH: f64 = 3.0;
    pub const HIT: f64 = 3.6;
    pub const CRASH: f64 = 4.0;
    pub const ROPE: f64 = 4.5;
    pub const AGAIN: f64 = 6.0;
    pub const ASIDE: f64 = 6.3;
    pub const TWANG: f64 = 6.7;
    pub const CRASH2: f64 = 7.0;
    pub const FREE: f64 = 7.6;
    pub const TINK: f64 = 8.5;
    pub const END: f64 = 9.0;
    pub const PANE: f64 = 1.55;
    pub const PANE2: f64 = 1.95;
}

/// WRONG DOOR: where its doors stand (across the screen, toward the camera), how tall and half how wide they are, and the
/// one that falls on the enemy.
pub mod doors {
    pub const DOORS: [[f64; 2]; 5] = [[-2.62, -0.85], [-1.36, -2.1], [0.0, -3.15], [1.36, -2.1], [2.62, -0.85]];
    pub const TALL: f64 = 2.55;
    pub const HALF: f64 = 0.82;
    pub const LAST: usize = 2;
}

/// FULL HOUSE: its beats, and where its window lands (along the way it falls, across it).
pub mod theatre {
    pub const BLOW: f64 = 6.0;
    pub const SLAM: f64 = 8.0;
    pub const TINK: f64 = 11.5;
    pub const SPOT: [f64; 2] = [0.5, 0.0];
}
