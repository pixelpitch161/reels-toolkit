//! The pictures of the party's people and things: `sprites.txt`, one letter a pixel, read once. The palette stands on top of
//! the file; every picture has its dark outline in it already, and all of them look to the right.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use bf_core::dmath;
use bf_picture::camera::V3;

use super::can::Paper;
use super::kit::P2;

/// The colour of every letter.
pub(super) type Inks = [V3; 128];

/// How many children there are in `sprites.txt`: their skin, their hair, their hats.
pub(super) const KIDS: usize = 4;

/// The light line round what lies straight on the floor, so that it shows on a dark one too.
pub(super) const EDGE: V3 = [255.0, 250.0, 236.0];

/// One of them.
#[derive(Clone, Debug, Default)]
pub(super) struct Sprite {
    pub(super) w: usize,
    pub(super) h: usize,
    /// Its own point in it: a person's feet, a thing's middle, the lower edge of a pair of eyes.
    pub(super) anchor: (i64, i64),
    /// Where the hand is that holds something, from the anchor.
    #[allow(dead_code)] // Grandma and the child hold things
    pub(super) hand: Option<(i64, i64)>,
    px: Vec<u8>,
}

/// The file, read.
struct Book {
    all: BTreeMap<String, Sprite>,
    inks: Inks,
    #[allow(dead_code)] // the children come with EVERYBODY'S TURN
    kids: [Inks; KIDS],
}

/// Where the reader is in the file.
enum Part {
    Palette,
    Kid(usize),
    Sprite(String),
}

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| read(include_str!("sprites.txt")))
}

fn read(text: &str) -> Book {
    let mut all: BTreeMap<String, Sprite> = BTreeMap::new();
    let mut inks = [[0.0; 3]; 128];
    let mut own: [Vec<(usize, V3)>; KIDS] = Default::default();
    let mut part = Part::Palette;
    for row in text.lines() {
        if row.is_empty() || row.starts_with('#') {
            continue;
        }
        if let Some((name, rest)) = row.strip_prefix('[').and_then(|r| r.split_once(']')) {
            part = match name.strip_prefix("child_palette_") {
                Some(i) => Part::Kid(i.parse::<usize>().unwrap_or(0).min(KIDS - 1)),
                None if name == "palette" => Part::Palette,
                None => {
                    let n: Vec<i64> = rest.split([' ', '|']).filter_map(|v| v.parse().ok()).collect();
                    let at = |i: usize| n.get(i).copied().unwrap_or(0);
                    let s = Sprite {
                        w: at(0) as usize,
                        h: at(1) as usize,
                        anchor: (at(2), at(3)),
                        hand: (n.len() > 5).then(|| (at(4), at(5))),
                        px: Vec::new(),
                    };
                    all.insert(name.to_string(), s);
                    Part::Sprite(name.to_string())
                }
            };
            continue;
        }
        let ink = || -> Option<(usize, V3)> {
            let mut w = row.split(' ');
            let key = *w.next()?.as_bytes().first()? as usize;
            let c: Vec<f64> = w.filter_map(|v| v.parse().ok()).collect();
            Some((key.min(127), [*c.first()?, *c.get(1)?, *c.get(2)?]))
        };
        match &part {
            Part::Palette => {
                if let Some((key, col)) = ink() {
                    inks[key] = col;
                }
            }
            Part::Kid(i) => own[*i].extend(ink()),
            Part::Sprite(name) => {
                if let Some(s) = all.get_mut(name) {
                    s.px.extend(row.bytes());
                }
            }
        }
    }
    let kids = own.map(|own| {
        let mut all = inks;
        for (key, col) in own {
            all[key] = col;
        }
        all
    });
    Book { all, inks, kids }
}

/// The party's own colours.
pub(super) fn inks() -> &'static Inks {
    &book().inks
}

/// The colour of one letter.
pub(super) fn ink(letter: u8) -> V3 {
    book().inks[usize::from(letter) & 127]
}

/// The colours of child `i` in a shirt of the colour `shirt`, which is its fighter's.
#[allow(dead_code)] // the children come with EVERYBODY'S TURN
pub(super) fn kid_inks(i: usize, shirt: V3) -> Inks {
    let mut all = book().kids[i % KIDS];
    all[usize::from(b'1')] = shirt;
    all[usize::from(b'2')] = shirt.map(|v| 0.62 * v);
    all
}

/// The picture called `name`; an empty one if there is none (there is a test for that).
pub(super) fn sprite(name: &str) -> &'static Sprite {
    static NONE: OnceLock<Sprite> = OnceLock::new();
    book()
        .all
        .get(name)
        .unwrap_or_else(|| NONE.get_or_init(Sprite::default))
}

/// How one is laid on the picture.
#[derive(Clone, Copy)]
pub(super) struct Lay<'a> {
    /// Mirrored: it looks to the left.
    pub(super) left: bool,
    /// How wide and how tall it is squashed, from its anchor.
    pub(super) k: P2,
    /// How far it is turned round its anchor (radians, clockwise on the picture).
    pub(super) th: f64,
    /// Its colours, if they are not the party's.
    pub(super) inks: Option<&'a Inks>,
    /// The light line round it.
    pub(super) edge: bool,
    /// Everything of it in this one colour (a flash).
    pub(super) flash: Option<V3>,
    /// Nothing of it below this row of the picture (it stands behind something).
    pub(super) floor: i64,
}

impl Default for Lay<'_> {
    fn default() -> Self {
        Lay {
            left: false,
            k: (1.0, 1.0),
            th: 0.0,
            inks: None,
            edge: false,
            flash: None,
            floor: i64::MAX,
        }
    }
}

impl Lay<'_> {
    /// Mirrored if `left`.
    #[allow(dead_code)] // whoever walks
    pub(super) fn facing(left: bool) -> Self {
        Lay { left, ..Lay::default() }
    }
}

impl Sprite {
    fn letter(&self, x: i64, y: i64) -> u8 {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return b'.';
        }
        self.px.get(y as usize * self.w + x as usize).copied().unwrap_or(b'.')
    }

    /// Where its hand is on the picture when its anchor is at `at`.
    #[allow(dead_code)] // Grandma and the child hold things
    pub(super) fn hand_at(&self, at: P2, left: bool) -> P2 {
        let (x, y) = self.hand.unwrap_or((0, 0));
        (at.0 + if left { -x } else { x } as f64, at.1 + y as f64)
    }

    /// The letter that is seen at every pixel of the picture where there is one.
    fn each(&self, at: P2, o: &Lay<'_>, mut each: impl FnMut(i64, i64, u8, bool)) {
        if o.k.0 < 0.04 || o.k.1 < 0.04 || !(at.0.is_finite() && at.1.is_finite() && o.th.is_finite()) {
            return;
        }
        let (ax, ay) = (self.anchor.0 as f64 + 0.5, self.anchor.1 as f64 + 0.5);
        // (whole pixels, so that nothing crawls when it only slides)
        let (cx, cy) = (at.0.floor() + 0.5, at.1.floor() + 0.5);
        let (co, si) = (dmath::cos(o.th), dmath::sin(o.th));
        let at = |x: i64, y: i64| -> u8 {
            let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
            let (u, v) = (dx * co + dy * si, -dx * si + dy * co);
            let u = if o.left { -u } else { u };
            self.letter((ax + u / o.k.0).floor() as i64, (ay + v / o.k.1).floor() as i64)
        };
        // how far its corners are from its anchor
        let (l, r) = (ax * o.k.0, (self.w as f64 - ax) * o.k.0);
        let (u, d) = (ay * o.k.1, (self.h as f64 - ay) * o.k.1);
        let (l, r) = if o.left { (r, l) } else { (l, r) };
        let (l, r, u, d) = if o.th.abs() > 1e-6 {
            let m = dmath::hypot(l.max(r), u.max(d));
            (m, m, m, m)
        } else {
            (l, r, u, d)
        };
        for y in (cy - u - 2.0).floor() as i64..=((cy + d + 2.0).ceil() as i64).min(o.floor) {
            for x in (cx - l - 2.0).floor() as i64..=(cx + r + 2.0).ceil() as i64 {
                let c = at(x, y);
                if c != b'.' {
                    each(x, y, c, false);
                } else if o.edge
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|&(i, j)| at(x + i, y + j) != b'.')
                {
                    each(x, y, c, true);
                }
            }
        }
    }

    /// The picture with its anchor at `at`.
    pub(super) fn draw(&self, arr: &mut dyn Paper, at: P2, o: &Lay<'_>) {
        let inks = o.inks.unwrap_or(inks());
        self.each(at, o, |x, y, c, edge| {
            if edge {
                arr.put(x, y, EDGE, 0.7);
            } else {
                arr.put(x, y, o.flash.unwrap_or(inks[usize::from(c) & 127]), 1.0);
            }
        });
    }
}

/// The sweets by their number in `mb_sweet`.
pub(super) const SWEETS: [&str; 10] = [
    "sweet_toffee_pink",
    "sweet_toffee_yellow",
    "sweet_toffee_blue",
    "sweet_toffee_lime",
    "sweet_toffee_orange",
    "sweet_toffee_end_pink",
    "sweet_lollipop",
    "sweet_peanut",
    "sweet_mandarin",
    "sweet_chocolate_coin",
];

/// The sweet of that number.
pub(super) fn sweet(which: i64) -> &'static Sprite {
    sprite(SWEETS[which.rem_euclid(SWEETS.len() as i64) as usize])
}

/// The Dad's six states, as his pictures are called.
pub(super) const DADS: [&str; 6] = ["0_party", "1_plaster", "2_collar", "3_sling", "4_crutch", "5_mummy"];

/// The Dad in state `state`, doing `what` (`film_a`, `film_b`, `hit`).
pub(super) fn dad(state: i64, what: &str) -> &'static Sprite {
    sprite(&format!("dad_{}_{what}", DADS[state.clamp(0, 5) as usize]))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Every name in the file.
    pub(in super::super) fn names() -> Vec<&'static str> {
        book().all.keys().map(String::as_str).collect()
    }

    #[test]
    fn every_picture_is_there_and_whole() {
        assert_eq!(book().all.len(), 61);
        for (name, s) in &book().all {
            assert_eq!(s.px.len(), s.w * s.h, "{name}: {} x {}", s.w, s.h);
            let (ax, ay) = s.anchor;
            assert!(
                (-1..=s.w as i64).contains(&ax) && (-2..=s.h as i64 + 2).contains(&ay),
                "{name}"
            );
            for &c in &s.px {
                assert!(c == b'.' || inks()[usize::from(c)] != [0.0; 3], "{name}: {}", c as char);
            }
        }
        assert_eq!(ink(b'K'), [34.0, 14.0, 40.0]);
        assert_eq!(ink(b't'), [34.0, 204.0, 196.0]);
    }

    #[test]
    fn every_name_the_party_asks_for_is_in_the_file() {
        let mut all: Vec<String> = SWEETS.iter().map(|s| (*s).to_string()).collect();
        for d in DADS {
            all.extend(["film_a", "film_b", "hit"].map(|w| format!("dad_{d}_{w}")));
        }
        for g in [
            "walk0", "walk1", "bag", "shoulder", "wind", "swing", "bend", "slipper", "throw",
        ] {
            all.push(format!("grandma_{g}"));
        }
        for c in ["run0", "run1", "up", "dive", "carry", "film"] {
            all.push(format!("child_{c}"));
        }
        for e in ["ahead", "side", "up", "wide", "shut", "sorry", "dizzy"] {
            all.push(format!("eyes_{e}"));
        }
        for i in 0..4 {
            all.push(format!("slipper_{i}"));
        }
        for x in ["dad_5_mummy_swing", "dad_camera_up", "handbag", "little_star"] {
            all.push(x.to_string());
        }
        for name in &all {
            assert!(sprite(name).w > 0, "{name}");
        }
        for name in all.iter().filter(|n| n.starts_with("grandma") || n.ends_with("_swing")) {
            assert!(sprite(name).hand.is_some(), "{name} has a hand");
        }
    }

    #[test]
    fn the_children_wear_their_fighters_colour() {
        let shirt = [100.0, 200.0, 50.0];
        for i in 0..KIDS {
            let k = kid_inks(i, shirt);
            assert_eq!(k[usize::from(b'1')], shirt);
            assert_eq!(k[usize::from(b'2')], [62.0, 124.0, 31.0]);
            assert_ne!(k[usize::from(b'3')], [0.0; 3]);
        }
        assert_ne!(
            kid_inks(0, shirt)[usize::from(b'5')],
            kid_inks(1, shirt)[usize::from(b'5')]
        );
    }
}
