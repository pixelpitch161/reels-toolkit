//! The second form's rows of keys, as its fight has them (`bf_sim::brain::piano`: change them together): what the keys are,
//! where they lie in the ring, and the few times of its specials that the picture and the part need before their events come.

/// The keys of a row, by their place from the red one: the white ones, then the black ones.
pub(super) const A: i64 = 0;
pub(super) const B: i64 = 1;
pub(super) const C: i64 = 2;
pub(super) const D: i64 = 3;
pub(super) const E: i64 = 4;
pub(super) const F: i64 = 5;
pub(super) const G: i64 = 6;
pub(super) const CS: i64 = 7;
pub(super) const DS: i64 = 8;
pub(super) const FS: i64 = 9;

/// Where a key's middle is along its row, from the top corner, in keys.
pub(super) fn along(key: i64) -> f64 {
    match key {
        CS => 2.0,
        DS => 3.0,
        FS => 5.0,
        n => n as f64 - 0.5,
    }
}

/// Whether it is a black one.
pub(super) fn black(key: i64) -> bool {
    key >= CS
}

/// The point `s` keys along row `row` (0 the upper left rope, 1 the upper right one) from the top corner, `d` into a ring of
/// half side `a`.
pub(super) fn place(a: f64, row: usize, s: f64, d: f64) -> [f64; 2] {
    let (s, d) = (-a + s * a / 3.0, -a + d);
    if row == 0 { [d, s] } else { [s, d] }
}

/// From its own ball on the desk of the grand of INSIDE JOB up the screen to the middle of its strings (units).
pub(super) const MOUTH: f64 = 1.45;
