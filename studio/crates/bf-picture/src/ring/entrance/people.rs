//! The crowd: people of a few pixels each, drawn beforehand (`studio/tools/entrance_people`) as pictures of materials.
//!
//! What belongs to the fight is filled in here, once for each seat: a fan's clothes in its fighter's colour, the light
//! of the seat, and the rim of light on the edges that face the ring. A frame then only picks what everybody does at
//! that beat and lays their pictures down, far to near.

use bf_core::dmath;
use serde::Deserialize;

use super::px::{self, Px, rnd, u3};
use crate::img::Img;

/// The pictures of one way to dress, by the number a mood's look has for it.
static OUTFITS: [(&str, &[u8]); 7] = [
    (include_str!("people/modern.json"), include_bytes!("people/modern.png")),
    (include_str!("people/street.json"), include_bytes!("people/street.png")),
    (include_str!("people/future.json"), include_bytes!("people/future.png")),
    (include_str!("people/formal.json"), include_bytes!("people/formal.png")),
    (include_str!("people/hats30.json"), include_bytes!("people/hats30.png")),
    (include_str!("people/winter.json"), include_bytes!("people/winter.png")),
    (include_str!("people/summer.json"), include_bytes!("people/summer.png")),
];

/// Where someone's pictures are used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(in crate::ring) enum Group {
    /// The rows behind the ring, seen from the front.
    Far,
    /// The rows before it, seen from behind.
    Near,
    /// Along the ways down.
    Side,
    /// Who holds a sign up.
    Sign,
    /// The last row, right before the camera.
    Big,
}

/// What someone does. The numbers are how far up the arms are, how the hands are, or how the scarf swings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ring) enum Pose {
    Idle,
    Clap(usize),
    Arms(usize),
    One(usize),
    Point(usize),
    Phone(usize),
    Wave(usize),
    Sign,
}

const POSES: usize = 16;

impl Pose {
    fn index(self) -> usize {
        match self {
            Pose::Idle => 0,
            Pose::Clap(i) => 1 + i,
            Pose::Arms(i) => 3 + i,
            Pose::One(i) => 5 + i,
            Pose::Point(i) => 7 + i,
            Pose::Phone(i) => 9 + i,
            Pose::Wave(i) => 11 + i,
            Pose::Sign => 15,
        }
    }

    fn named(name: &str) -> usize {
        const NAMES: [&str; POSES] = [
            "idle", "clap0", "clap1", "arms0", "arms1", "one0", "one1", "point0", "point1", "phone0", "phone1",
            "wave0", "wave1", "wave2", "wave3", "sign",
        ];
        NAMES.iter().position(|n| *n == name).expect("a pose of the crowd")
    }
}

/// One picture on the page: its box, the place of the head's middle in it, and a phone's lamp from there.
#[derive(Clone, Copy, Debug)]
struct Pic {
    x: usize,
    y: usize,
    w: i32,
    h: i32,
    head: (i32, i32),
    lamp: Option<(i32, i32)>,
}

/// One person at one size: what they wear and their pictures.
#[derive(Debug)]
pub(in crate::ring) struct Person {
    pub group: Group,
    pub r: i32,
    /// They wear their fighter's colour.
    pub fan: bool,
    mats: Vec<Vec<f64>>,
    pics: [Option<Pic>; POSES],
}

#[derive(Deserialize)]
struct Entry {
    group: Group,
    r: i32,
    fan: bool,
    mats: Vec<Vec<f64>>,
    pics: Vec<(String, Vec<i32>)>,
}

/// Everyone who comes dressed for one mood.
#[derive(Debug)]
pub(in crate::ring) struct People {
    wide: usize,
    /// Per pixel: the material and 64 times the tone, and where its edge faces.
    stuff: Vec<u8>,
    edge: Vec<u8>,
    pub folk: Vec<Person>,
}

impl People {
    pub(in crate::ring) fn new(outfit: usize) -> People {
        let (list, page) = OUTFITS[outfit];
        // the json lists a picture as [name, numbers...]
        let raw: Vec<serde_json::Value> = serde_json::from_str(list).expect("the crowd's list");
        let folk = raw
            .into_iter()
            .map(|mut v| {
                for p in v["pics"].as_array_mut().expect("pictures") {
                    let mut all = std::mem::take(p.as_array_mut().expect("a picture"));
                    let name = all.remove(0);
                    *p = serde_json::json!([name, all]);
                }
                let e: Entry = serde_json::from_value(v).expect("a person");
                let mut pics = [None; POSES];
                for (name, n) in &e.pics {
                    pics[Pose::named(name)] = Some(Pic {
                        x: n[0] as usize,
                        y: n[1] as usize,
                        w: n[2],
                        h: n[3],
                        head: (n[4], n[5]),
                        lamp: (n.len() > 7).then(|| (n[6], n[7])),
                    });
                }
                Person {
                    group: e.group,
                    r: e.r,
                    fan: e.fan,
                    mats: e.mats,
                    pics,
                }
            })
            .collect();
        let mut reader = png::Decoder::new(std::io::Cursor::new(page))
            .read_info()
            .expect("the crowd's page");
        let mut stuff = vec![0; reader.output_buffer_size().expect("a page of a sane size")];
        let info = reader.next_frame(&mut stuff).expect("the crowd's page");
        let edge = stuff.split_off(info.buffer_size() / 2);
        People {
            wide: info.width as usize,
            stuff,
            edge,
            folk,
        }
    }

    /// The people of a group, fans or not, `r` big (any size when `r` is 0): their numbers.
    pub(in crate::ring) fn pick(&self, group: Group, r: i32, fan: Option<bool>) -> Vec<usize> {
        (0..self.folk.len())
            .filter(|&i| {
                let p = &self.folk[i];
                p.group == group && (r == 0 || p.r == r) && fan.is_none_or(|f| p.fan == f)
            })
            .collect()
    }
}

/// The light at a seat: all round, on the side that faces it, and its edge.
#[derive(Clone, Copy, Debug)]
pub(in crate::ring) struct Lit {
    pub amb: [f64; 3],
    pub key: [f64; 3],
    pub rim: [f64; 3],
}

/// Someone at their place.
#[derive(Clone, Debug)]
pub(in crate::ring) struct Seat {
    /// The middle of the head on the picture.
    pub x: i32,
    pub y: i32,
    /// Who it is, and whether mirrored.
    pub who: usize,
    pub mirror: bool,
    pub seed: i64,
    /// The fighter they are for.
    pub side: Option<usize>,
    /// The seat's place for the crowd's hooks: its row, and its place in the hall.
    pub row: usize,
    pub at: [f64; 3],
    /// What they do all the time instead of what they like.
    pub pose: Option<Pose>,
    /// Five colours a material: dark, middle, light, edge, half edge.
    dyes: Vec<[Px; 5]>,
    /// For every way an edge can face: 0 nothing, 1 half a rim of light, 2 a full one.
    lit: [u8; 17],
}

/// What the crowd is doing now: the beats gone by, how loud it is, how hard it laughs and how deep it bows.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::ring) struct Heat {
    pub beat: f64,
    pub energy: f64,
    pub laugh: f64,
    pub bow: f64,
}

/// What a moment does to one seat: lifted by so many pixels, so much brighter, so far down behind the row in front.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::ring) struct Stir {
    pub up: f64,
    pub lamp: f64,
    pub duck: f64,
}

/// Where the ring's middle is on the picture: the light on the crowd's edges comes from there.
const RING: (f64, f64) = (180.0, 330.0);

impl Seat {
    /// `who` sits at `(x, y)` in this light, in the colours of fighter `side`.
    pub(in crate::ring) fn new(
        people: &People,
        (x, y): (f64, f64),
        who: usize,
        seed: i64,
        side: Option<(usize, Px)>,
        light: &Lit,
    ) -> Seat {
        let p = &people.folk[who];
        // people at the sides are drawn looking right, so on the right they are mirrored; the others as it comes
        let mirror = match p.group {
            Group::Side => x > RING.0,
            _ => rnd([seed, 3, 0]) < 0.5,
        };
        let (dx, dy) = (RING.0 - x, RING.1 - y);
        let n = (dx * dx + dy * dy).sqrt().max(1e-9);
        let (hi, lo) = if p.r >= 5 { (0.42, 0.10) } else { (0.72, 0.30) };
        let lit = std::array::from_fn(|i| {
            if i == 0 {
                return 0;
            }
            let a = (i as f64 - 1.0) * dmath::PI / 8.0;
            let ex = if mirror { -dmath::cos(a) } else { dmath::cos(a) };
            let c = (ex * dx + dmath::sin(a) * dy) / n;
            u8::from(c > lo) + u8::from(c > hi)
        });
        let team = side.map_or([200, 200, 210], |s| s.1);
        Seat {
            x: x.round() as i32,
            y: y.round() as i32,
            who,
            mirror,
            seed,
            side: side.map(|s| s.0),
            row: 0,
            at: [0.0; 3],
            pose: None,
            dyes: p.mats.iter().map(|m| dyes(m, team, light)).collect(),
            lit,
        }
    }

    pub(in crate::ring) fn posed(mut self, pose: Pose) -> Seat {
        self.pose = Some(pose);
        self
    }

    pub(in crate::ring) fn sits(mut self, row: usize, at: [f64; 3]) -> Seat {
        (self.row, self.at) = (row, at);
        self
    }

    /// What they do at this beat: the picture of it, how many pixels they are lifted, and how far they sway.
    fn stand(&self, people: &People, heat: Heat, stir: Stir) -> Option<(Pose, Pic, i32, i32)> {
        let p = &people.folk[self.who];
        let (mut pose, mut hop, mut sway) = self.act(p, heat);
        let r = f64::from(p.r);
        if stir.duck > 0.3 {
            (pose, hop) = (Pose::Idle, -((1.6 * 0.55 * r * stir.duck).round().max(1.0) as i32));
        } else if heat.bow > 0.0 && pose != Pose::Sign {
            (pose, sway) = (Pose::Idle, 0);
            hop = -((1.5 * r * heat.bow).round() as i32);
        } else if heat.laugh > 0.0 {
            // heads bob ha-ha-ha, everyone in their own time; every third throws the arms up
            let u = rnd([self.seed, 41, 0]);
            hop += (heat.laugh * (0.5 + 0.12 * r) * (0.5 + 0.5 * dmath::sin(2.0 * dmath::PI * (heat.beat * 2.0 + u))))
                .round() as i32;
            if heat.laugh > 0.3 && self.seed % 3 == 0 && pose == Pose::Idle {
                pose = Pose::Arms(1);
            }
        }
        hop += stir.up.round() as i32;
        let pic = p.pics[pose.index()].or(p.pics[0])?;
        Some((pose, pic, hop, sway))
    }

    /// The highest pixel of the hand they hold up at this beat, if they do.
    pub(in crate::ring) fn hand(&self, people: &People, heat: Heat, stir: Stir) -> Option<(i32, i32)> {
        let (pose, pic, hop, sway) = self.stand(people, heat, stir)?;
        if !matches!(pose, Pose::One(_)) {
            return None;
        }
        let x = (0..pic.w).find(|&x| people.stuff[pic.y * people.wide + pic.x + x as usize] > 0)?;
        let x = if self.mirror { pic.head.0 - x } else { x - pic.head.0 };
        let whole = if people.folk[self.who].r < 8 {
            (sway + 1).div_euclid(2)
        } else {
            0
        };
        Some((self.x + whole + x, self.y - hop - pic.head.1))
    }

    /// Draws them as they are at this beat.
    pub(in crate::ring) fn draw(&self, img: &mut Img<u8>, people: &People, heat: Heat, stir: Stir) {
        let p = &people.folk[self.who];
        let Some((pose, pic, hop, sway)) = self.stand(people, heat, stir) else {
            return;
        };
        let r = f64::from(p.r);
        let k = 1.0 + 0.9 * heat.bow + stir.lamp + 0.25 * heat.laugh;
        if let Some(l) = pic.lamp {
            let at = f64::from(self.x + if self.mirror { -l.0 } else { l.0 });
            let glow = if p.group == Group::Far { 0.6 } else { 1.0 };
            px::glow(
                img,
                at,
                f64::from(self.y - hop + l.1),
                2.3 * r,
                [74, 84, 122],
                glow,
                7.0,
            );
        }
        // the big ones move only their heads
        let neck = if p.r >= 8 && pose == Pose::Idle {
            pic.head.1 + p.r * 9 / 10
        } else {
            0
        };
        let whole = if neck == 0 { (sway + 1).div_euclid(2) } else { 0 };
        self.lay(img, people, pic, (self.x + whole, self.y - hop), (neck, sway), k);
    }

    fn lay(&self, img: &mut Img<u8>, people: &People, pic: Pic, at: (i32, i32), (neck, sway): (i32, i32), k: f64) {
        let head = if self.mirror {
            pic.w - 1 - pic.head.0
        } else {
            pic.head.0
        };
        let (x0, y0) = (at.0 - head, at.1 - pic.head.1);
        let (w, h) = (img.w as i32, img.h as i32);
        for j in (-y0).max(0)..pic.h.min(h - y0) {
            let x0 = x0 + if j < neck { sway } else { 0 };
            let row = (pic.y + j as usize) * people.wide + pic.x;
            for i in (-x0).max(0)..pic.w.min(w - x0) {
                let i2 = if self.mirror { pic.w - 1 - i } else { i } as usize;
                let s = people.stuff[row + i2];
                if s == 0 {
                    continue;
                }
                let rim = self.lit[usize::from(people.edge[row + i2])];
                let tone = match rim {
                    0 => usize::from(s >> 6),
                    n => 5 - usize::from(n),
                };
                let c = self.dyes[usize::from(s & 63) - 1][tone];
                px::put(img, x0 + i, y0 + j, if k == 1.0 { c } else { px::mul(c, k) });
            }
        }
    }

    /// The pose, how high they hop and how far they sway, in pixels.
    fn act(&self, p: &Person, heat: Heat) -> (Pose, i32, i32) {
        let h = |k: i64| rnd([self.seed, 100 + k, 0]);
        let (b, energy) = (heat.beat, heat.energy);
        let half = ((b * 2.0).rem_euclid(1.0) < 0.5) as usize;
        let (mut hop, mut sway) = (0, 0);
        if self.pose == Some(Pose::Sign) {
            return (Pose::Sign, 0, 0);
        }
        if h(0) < 0.12 + 0.80 * energy {
            let most = if p.r < 6 {
                1.0
            } else if p.r < 11 {
                2.0
            } else {
                3.0
            };
            let amp = (most * (0.45 + 0.55 * energy)).round().max(1.0);
            let every = if h(1) < 0.30 + 0.6 * energy { 1.0 } else { 2.0 };
            let u = (b / every + 0.10 * h(2)).rem_euclid(1.0);
            hop = (amp * dmath::sin(dmath::PI * (u * 1.7).min(1.0))).round() as i32;
        } else if h(1) < 0.7 {
            let slow = if h(2) < 0.4 { 1.0 } else { 2.0 };
            let z = dmath::sin(dmath::PI * b / slow + 2.0 * dmath::PI * h(3));
            sway = i32::from(z > 0.5) - i32::from(z < -0.5);
        }
        let swing = (b * 2.0).floor().rem_euclid(4.0) as usize;
        if let Some(pose) = self.pose {
            let pose = match pose {
                Pose::Wave(_) => Pose::Wave(swing),
                Pose::Clap(_) => Pose::Clap(half),
                other => other,
            };
            return (pose, hop, sway);
        }
        let has = |pose: Pose| p.pics[pose.index()].is_some();
        let cycle = 6.0 + 10.0 * h(4);
        let q = b / cycle + h(5);
        let u = q.rem_euclid(1.0);
        let (part, pose) = if has(Pose::Phone(1)) && h(6) < 0.05 + 0.13 * energy {
            (0.55 + 0.4 * energy, Pose::Phone(1))
        } else {
            let x = rnd([self.seed, 120, q.floor() as i64]);
            let pose = match x {
                x if x < 0.40 => Pose::Arms(1),
                x if x < 0.68 => Pose::One(1),
                x if x < 0.86 => Pose::Clap(half),
                x if x < 0.91 => Pose::Point(1),
                _ if has(Pose::Wave(0)) => Pose::Wave(swing),
                _ => Pose::Arms(1),
            };
            ((energy * (0.20 + h(7))).min(0.92), pose)
        };
        if u >= part {
            return (Pose::Idle, hop, sway);
        }
        // on the way up and on the way down the arms are half up for a moment
        let going = (u * cycle).min((part - u) * cycle) < 0.22;
        let pose = match pose {
            Pose::Arms(_) if going => Pose::Arms(0),
            Pose::One(_) if going => Pose::One(0),
            Pose::Point(_) if going => Pose::Point(0),
            Pose::Phone(_) if going => Pose::Phone(0),
            other => other,
        };
        (pose, hop, sway)
    }
}

/// Where the lower edge of a sign goes that is held up by a person of size `r`, from the middle of the head.
pub(in crate::ring) fn sign_foot(r: i32) -> i32 {
    -(3 * r / 2) - (r / 4).max(1)
}

/// A material's five colours in this light. `m`: its kind (cloth, skin, a lamp, flat paint), then its colour, or what
/// it makes of the fighter's (see `bake.py`).
fn dyes(m: &[f64], team: Px, light: &Lit) -> [Px; 5] {
    let c = match m {
        [_, r, g, b] => [*r, *g, *b],
        [_, k, q] => shade_of(team, *k, *q),
        [_, k, q, r, g, b] => {
            let far = f64::from(team[0]) - r;
            let far = far.abs() + (f64::from(team[1]) - g).abs() + (f64::from(team[2]) - b).abs();
            if far > 150.0 {
                [*r, *g, *b]
            } else {
                shade_of(team, *k, *q)
            }
        }
        _ => [0.0; 3],
    };
    let Lit { amb, key, rim } = light;
    let all = |f: &dyn Fn(usize) -> f64| u3(std::array::from_fn(f));
    let kind = m[0] as i32;
    if kind == 2 {
        return [u3(c); 5];
    }
    let lit = |i: usize| {
        if kind == 3 {
            c[i] * (amb[i] + 0.45 * key[i])
        } else {
            c[i] * (amb[i] + key[i]) + [6.0, 5.0, 8.0][i] * amb[i]
        }
    };
    let edge = |k: f64, q: f64| all(&|i| rim[i] * k + lit(i) * q);
    let (a, b) = if kind == 1 { (0.46, 0.72) } else { (0.40, 0.68) };
    let (dark, mid) = if kind == 3 {
        (all(&lit), all(&lit))
    } else {
        (
            all(&|i| c[i] * a * [0.96, 0.90, 1.10][i] * amb[i] + [9.0, 6.0, 16.0][i] * amb[i]),
            all(&|i| c[i] * b * (amb[i] + 0.30 * key[i]) + [7.0, 5.0, 11.0][i] * amb[i]),
        )
    };
    [dark, mid, all(&lit), edge(0.84, 0.34), edge(0.50, 0.50)]
}

/// The fighter's colour (never darker than cloth in the stands may be), its lightness times `k` and its strength of
/// colour times `q`.
fn shade_of(team: Px, k: f64, q: f64) -> [f64; 3] {
    let t = px::f3(team);
    let hi = t[0].max(t[1]).max(t[2]).max(1.0);
    let t = if hi < 130.0 { in_hls(t, 130.0 / hi, 1.0) } else { t };
    in_hls(t, k, q)
}

/// A colour with its lightness and its saturation (as in HLS) multiplied, the hue kept.
fn in_hls(c: [f64; 3], k: f64, q: f64) -> [f64; 3] {
    let c = c.map(|v| v / 255.0);
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let (l, d) = ((hi + lo) / 2.0, hi - lo);
    if d <= 0.0 {
        return [(l * k).min(1.0) * 255.0; 3];
    }
    let most = |l: f64| 1.0 - (2.0 * l - 1.0).abs();
    let l2 = (l * k).min(1.0);
    let s2 = (d / most(l).max(1e-9) * q).min(1.0);
    let d2 = s2 * most(l2);
    c.map(|v| (l2 + (v - l) / d * d2) * 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ring::entrance::px::sprite;

    const DAY: Lit = Lit {
        amb: [0.6; 3],
        key: [0.4; 3],
        rim: [255.0; 3],
    };

    #[test]
    fn every_outfit_has_everybody() {
        for o in 0..OUTFITS.len() {
            let p = People::new(o);
            assert_eq!(p.stuff.len(), p.edge.len());
            for fan in [true, false] {
                assert!(p.pick(Group::Far, 5, Some(fan)).len() >= 4, "{o}");
                for r in 8..=12 {
                    assert!(!p.pick(Group::Near, r, Some(fan)).is_empty(), "{o} {r}");
                }
            }
            assert_eq!(p.pick(Group::Side, 0, None).len(), 4);
            assert_eq!(p.pick(Group::Sign, 0, None).len(), 2);
            assert_eq!(p.pick(Group::Big, 0, None).len(), 5);
            for (i, q) in p.folk.iter().enumerate() {
                for pic in q.pics.iter().flatten() {
                    assert!(pic.x + pic.w as usize <= p.wide && (pic.y + pic.h as usize) * p.wide <= p.stuff.len());
                    for y in pic.y..pic.y + pic.h as usize {
                        for x in pic.x..pic.x + pic.w as usize {
                            assert!(usize::from(p.stuff[y * p.wide + x] & 63) <= q.mats.len(), "{o} {i}");
                            assert!(p.edge[y * p.wide + x] <= 16);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_fan_wears_the_colour_and_never_leaves_the_picture() {
        let p = People::new(0);
        let who = p.pick(Group::Near, 10, Some(true));
        let reds = |team: Px| {
            let mut a = sprite(120, 120);
            for (j, &w) in who.iter().enumerate() {
                let s = Seat::new(&p, (20.0 + 20.0 * j as f64, 60.0), w, j as i64, Some((0, team)), &DAY);
                s.draw(&mut a, &p, Heat::default(), Stir::default());
            }
            (a.data.as_chunks::<4>().0.iter())
                .filter(|c| c[3] > 0 && c[0] > 150 && c[1] < 90 && c[2] < 90)
                .count()
        };
        assert!(reds([230, 40, 40]) > 200);
        assert_eq!(reds([40, 60, 230]), 0);
        // at every edge, in every pose
        let mut a = sprite(40, 40);
        for (i, &w) in p.pick(Group::Near, 12, None).iter().enumerate() {
            for at in [(-3.0, 5.0), (39.0, 39.0), (20.0, -8.0), (200.0, 20.0)] {
                let s = Seat::new(&p, at, w, i as i64, None, &DAY);
                for b in 0..40 {
                    let heat = Heat {
                        beat: f64::from(b) * 0.7,
                        energy: 1.0,
                        ..Heat::default()
                    };
                    s.draw(&mut a, &p, heat, Stir::default());
                }
            }
        }
    }

    #[test]
    fn a_loud_crowd_has_its_arms_up() {
        let p = People::new(0);
        let far = p.pick(Group::Far, 5, None);
        let busy = |energy: f64| {
            (0..200)
                .filter(|&i| {
                    let w = far[i as usize % far.len()];
                    let s = Seat::new(&p, (100.0, 100.0), w, i, None, &DAY);
                    let heat = Heat {
                        beat: 9.3,
                        energy,
                        ..Heat::default()
                    };
                    s.act(&p.folk[w], heat).0 != Pose::Idle
                })
                .count()
        };
        assert!(busy(0.0) < 30 && busy(1.0) > 120, "{} {}", busy(0.0), busy(1.0));
    }
}
