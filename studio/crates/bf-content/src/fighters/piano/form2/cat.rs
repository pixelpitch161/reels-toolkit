//! The cat. From the first second on it sits in the front row, and its head follows every hammer. When the PIANO has won and
//! has still not played its last note, it comes down from there, goes over the keys, and plays it. (0, 0) is the ground
//! between its paws; it is about 40 pixels long and looks to the right.

use bf_picture::img::Img;

use super::board::*;

const FUR: Rgb = [34, 34, 52];
const FUR2: Rgb = [62, 66, 98];
const PAWS: Rgb = [246, 246, 252];
const SHUT: Rgb = [198, 206, 230];
const EYE: Rgb = [255, 218, 60];
const NOSE: Rgb = [255, 140, 150];

/// What it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Pose {
    /// Which of its four steps.
    Walk(usize),
    Sit,
    /// It washes itself, one hind leg straight up; whether its head is up.
    Wash(bool),
    /// One paw out, this many pixels over where it will press; whether it looks at you.
    Paw(f64, bool),
    Sleep,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Eyes {
    /// Ahead.
    Side,
    /// Wide, at you.
    You,
    Shut,
}

fn head(c: &mut Board, x: f64, y: f64, eyes: Eyes) {
    for s in [-1.0, 1.0] {
        c.poly(
            &[(x + 7.0 * s, y - 3.0), (x + 7.0 * s, y - 12.0), (x + s, y - 7.0)],
            FUR,
        );
        c.poly(
            &[(x + 5.4 * s, y - 6.0), (x + 5.6 * s, y - 9.0), (x + 3.0 * s, y - 7.0)],
            NOSE,
        );
    }
    c.ellipse((x, y), 8.0, 7.0, FUR);
    let m = if eyes == Eyes::You { 0.0 } else { 2.0 };
    c.ellipse((x + m, y + 4.0), 4.6, 3.0, PAWS);
    c.poly(
        &[(x + m - 1.0, y + 3.0), (x + m, y - 5.0), (x + m + 1.0, y + 3.0)],
        PAWS,
    );
    let dot = |c: &mut Board, x: f64, y: f64, col: Rgb| {
        c.poly_by(&[(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)], col, 0.0)
    };
    dot(c, x + m - 1.0, y + 2.0, NOSE);
    dot(c, x + m, y + 2.0, NOSE);
    for s in [-1.0, 1.0] {
        let ex = x + m * 0.6 + s * 4.0;
        if eyes == Eyes::Shut {
            c.line((ex - 1.6, y), (ex + 1.6, y), 1.0, SHUT);
            continue;
        }
        let you = eyes == Eyes::You;
        c.ellipse((ex, y - 1.0), 2.6, if you { 2.6 } else { 2.0 }, EYE);
        let px = ex + if you { 0.0 } else { 1.0 };
        c.poly_by(
            &[
                (px - 0.5, y - 3.0),
                (px + 0.5, y - 3.0),
                (px + 0.5, y + 1.0),
                (px - 0.5, y + 1.0),
            ],
            INK,
            0.0,
        );
    }
}

fn leg(c: &mut Board, a: P2, k: P2, b: P2, col: Rgb) {
    c.path(&[a, k, b], 4.4, col);
    c.ellipse((b.0 + 1.0, b.1 - 1.4), 3.2, 2.2, PAWS);
}

fn shape(c: &mut Board, pose: Pose) {
    match pose {
        Pose::Walk(i) => {
            let i = i % 4;
            let s: P2 = [(5.0, -5.0), (2.0, -1.0), (-5.0, 5.0), (-1.0, 2.0)][i];
            let up: P2 = [(0.0, 2.0), (4.0, 0.0), (2.0, 0.0), (0.0, 4.0)][i];
            let b = if i % 2 == 1 { -1.0 } else { 0.0 };
            c.path(
                &[
                    (-13.0, -17.0 + b),
                    (-19.0, -23.0 + b),
                    (-20.0, -31.0 + b),
                    (-16.0, -36.0 + b),
                ],
                3.6,
                FUR,
            );
            c.disc((-16.0, -36.0 + b), 1.8, PAWS);
            leg(
                c,
                (-9.0, -13.0 + b),
                (-9.0 - s.1 * 0.3, -7.0),
                (-10.0 + s.1, -up.1),
                FUR2,
            );
            leg(c, (8.0, -13.0 + b), (8.0 - s.0 * 0.3, -7.0), (8.0 + s.1, -up.0), FUR2);
            c.ellipse((-1.0, -15.0 + b), 14.0, 6.4, FUR);
            c.ellipse((1.0, -11.0 + b), 9.0, 2.4, PAWS);
            leg(
                c,
                (-9.0, -12.0 + b),
                (-9.0 + s.0 * 0.4, -6.0),
                (-10.0 + s.0, -up.0),
                FUR,
            );
            leg(
                c,
                (8.0, -12.0 + b),
                (8.0 + s.1 * 0.3, -6.0),
                (8.0 - s.1 * 0.8, -up.1),
                FUR,
            );
            head(c, 15.0, -22.0 + b, Eyes::Side);
        }
        Pose::Sleep => {
            c.ellipse((0.0, -7.0), 17.0, 8.0, FUR);
            c.ellipse((-4.0, -9.0), 10.0, 4.6, FUR2);
            c.path(&[(-15.0, -5.0), (-10.0, -1.6), (4.0, -1.6), (9.0, -3.0)], 4.0, FUR);
            c.disc((9.0, -3.0), 2.0, PAWS);
            head(c, 12.0, -9.0, Eyes::Shut);
        }
        _ => {
            c.path(&[(-6.0, -3.0), (-13.0, -2.0), (-17.0, -6.0), (-15.0, -10.0)], 3.8, FUR);
            c.disc((-15.0, -10.0), 1.9, PAWS);
            c.ellipse((-2.0, -9.0), 9.0, 9.4, FUR);
            c.poly(&[(-8.0, -12.0), (-2.0, -27.0), (6.0, -27.0), (8.0, -8.0)], FUR);
            c.poly(&[(3.0, -22.0), (7.0, -20.0), (8.0, -6.0), (4.0, -5.0)], PAWS);
            if let Pose::Wash(up) = pose {
                c.path(&[(-6.0, -8.0), (-11.0, -20.0), (-13.0, -34.0)], 5.4, FUR);
                c.ellipse((-13.0, -36.0), 2.8, 3.6, PAWS);
                leg(c, (6.0, -12.0), (7.0, -6.0), (6.0, 0.0), FUR);
                let (x, y) = if up { (0.0, -24.0) } else { (-2.0, -20.0) };
                head(c, x, y, Eyes::Shut);
                c.ellipse((x - 6.0, y + 2.5), 1.4, 2.0, NOSE);
                return;
            }
            leg(c, (-6.0, -5.0), (-4.0, -2.0), (0.0, 0.0), FUR);
            leg(c, (4.0, -12.0), (5.0, -6.0), (5.0, 0.0), FUR);
            if let Pose::Paw(over, you) = pose {
                c.path(
                    &[(6.0, -16.0), (14.0, -17.0 - 0.7 * over), (22.0, -12.0 - over)],
                    4.8,
                    FUR,
                );
                c.ellipse((24.0, -11.0 - over), 3.6, 2.8, PAWS);
                head(c, 3.0, -30.0, if you { Eyes::You } else { Eyes::Side });
            } else {
                leg(c, (8.0, -12.0), (9.0, -6.0), (9.0, 0.0), FUR);
                head(c, 4.0, -30.0, Eyes::Side);
            }
        }
    }
}

/// It, with its feet at `at`; `flip`: it looks to the left.
pub(super) fn cat(at: P2, pose: Pose, flip: bool) -> Board {
    let mut c = Board::new(at, 36, 54);
    shape(&mut c, pose);
    c.rim(RIM);
    c.outline(INK);
    if flip { c.mirrored() } else { c }
}

/// The one in the front row: 14 pixels of cat. `look`: which way its head is turned (-1, 0, 1).
pub(super) fn front_row(arr: &mut Img<f32>, at: P2, look: f64, blinks: bool) {
    let mut c = Board::new(at, 14, 14);
    for s in [-1.0, 1.0] {
        c.poly(&[(6.0 * s, -1.0), (6.0 * s + look, -8.0), (s, -4.0)], FUR2);
    }
    c.ellipse((0.0, 0.0), 7.0, 5.0, FUR2);
    c.ellipse((look, 3.0), 3.0, 2.0, PAWS);
    for s in [-3.0, 3.0] {
        let x = s + look;
        if blinks {
            c.line((x - 1.0, 0.0), (x + 1.0, 0.0), 1.0, SHUT);
        } else {
            c.poly_by(
                &[(x - 1.0, -2.0), (x + 1.0, -2.0), (x + 1.0, 1.0), (x - 1.0, 1.0)],
                EYE,
                0.0,
            );
            let p = s + 2.0 * look - 0.5;
            c.poly_by(&[(p, -1.0), (p + 1.0, -1.0), (p + 1.0, 1.0), (p, 1.0)], INK, 0.0);
        }
    }
    c.outline(INK);
    c.lay(arr);
}
