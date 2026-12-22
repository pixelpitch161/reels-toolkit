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
