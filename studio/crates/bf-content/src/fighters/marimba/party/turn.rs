//! THE DAD'S TURN, when the Marimba has won: the pose, the children round it, the Dad who lowers his camera; Grandma holds
//! out the mallet to him; a child gets the camera, the others take one step back; one beat in which nobody moves; BONK. The
//! last thing anybody sees of this fight is the child's photograph.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::raster::Frame;

use super::act::{Ball, Scene};
use super::can::{Can, On, PLAIN, Paper};
use super::cones;
use super::dad::DadPose;
use super::finale::{arrives, cheers};
use super::gear::{self, Held, hop};
use super::heap::{self, beside};
use super::kids::Kid;
use super::kit::{P2, W2, deep, dist, lerp, lerp_p, lerp2, pop, rnd, spring, ss};
use super::marks::{self, Paperburst};
use super::props::{Cone, Mallet};
use super::sprites::{Lay, dad, ink, sprite};
use crate::fighters::marimba::when::When;

/// Where they stand, from the ring's middle (to the right on the picture, to us; ring units).
const DAD: P2 = (1.95, 0.2);
const GRANDMA: P2 = (0.9, -1.1);
const FILMS: P2 = (1.05, 1.75);
/// The children's places: behind it, and to both sides.
const PLACES: [P2; 17] = [
    (-2.35, -0.55),
    (-1.75, -1.15),
    (-1.05, -1.4),
    (-0.35, -1.55),
    (0.35, -1.6),
    (1.85, -1.4),
    (2.6, -0.8),
    (-1.45, -2.0),
    (-0.7, -2.2),
    (0.0, -2.3),
    (0.75, -2.15),
    (1.5, -2.0),
    (-2.6, 0.25),
    (-2.05, 0.95),
    (-1.35, 1.6),
    (2.95, 0.5),
    (2.1, 1.3),
];
/// The child that gets the camera.
const FILMER: usize = PLACES.len();
/// The photograph's half width and half height, its white border, and the wider one below (pixels).
const PHOTO: P2 = (84.0, 80.0);
const BORDER: f64 = 7.0;
const BELOW: f64 = 22.0;

const FATHER: u32 = 0;
const MOTHER: u32 = 1;
const MALLET: u32 = 2;
const BLOW: u32 = 3;
const CONE: u32 = 4;
const CAMERA: u32 = 5;

/// The people of it.
#[derive(Clone, Debug, Default)]
pub(super) struct DadsTurn {
    beat: f64,
    dad: DadPose,
    from: Vec<Kid>,
}

fn at(q: P2) -> W2 {
    beside([0.0; 2], q.0, q.1)
}

impl DadsTurn {
    pub(super) fn finds(&mut self, all: &[Kid]) {
        self.from = all.to_vec();
    }

    pub(super) fn finish(&mut self, beat: f64, dad: DadPose) {
        self.beat = beat;
        self.dad = dad;
    }

    /// The time in the photograph stands still.
    fn still(w: &When, t: f64) -> f64 {
        t.min(w.photo())
    }

    /// Its own ball: two hops to the middle, the pose, and the blow from above.
    pub(super) fn body(&self, w: &When, now: W2, from: W2, t: f64) -> Ball {
        let home = ss(w.away - 0.1, w.away + 0.35, t);
        let t = Self::still(w, t);
        let posed = w.posed();
        let u = ((t - w.t_hs) / (posed - w.t_hs)).clamp(0.0, 1.0);
        let q = lerp2(from, [0.0; 2], ss(0.0, 1.0, u));
        let far = dmath::hypot(from[0], from[1]);
        let mut b = Ball::up((0.15 + 0.3 * far.min(1.5)) * hop((2.0 * u).fract()) * f64::from(u < 1.0));
        b.at = Some(lerp2(q, now, home));
        let mut press = 0.0;
        if t < w.bonk {
            // it swells, and breathes; and when nobody moves it does not either
            let v = t - posed;
            if v > 0.0 {
                press -= 0.13 * (1.0 - spring(v, 3.0, 6.0)) * (1.0 - ss(0.0, 0.3, t - w.bonk));
                let calm = 1.0 - ss(w.swaps(), w.swaps() + 0.15, t);
                press += 0.035 * calm * dmath::cos(TAU * t / self.beat);
                b.turn += 0.05 * calm * dmath::sin(PI * t / self.beat);
            }
        } else {
            let age = t - w.bonk;
            press += 0.95 * (1.0 - ss(0.12, 0.24, age)) - 0.1 * ss(0.0, 0.03, age);
            if age > 0.24 {
                press -= 0.32 * spring(age - 0.24, 4.0, 6.0);
            }
            b.turn += 0.24 * dmath::sin(TAU * 2.2 * age) * ss(0.2, 0.35, age);
        }
        let left = 1.0 - home;
        Ball {
            turn: b.turn * left,
            ..b.press(press * left)
        }
    }

    pub(super) fn children(&self, w: &When, t: f64) -> Vec<Kid> {
        let t = Self::still(w, t);
        let posed = w.posed();
        let back = 1.0 + 0.13 * pop((t - w.swaps()) / 0.2);
        let mut all: Vec<Kid> = PLACES
            .iter()
            .enumerate()
            .filter_map(|(who, &(x, y))| {
                let sd = 7000 + 5 * who as u64;
                let (t0, there) = (
                    lerp(w.t_hs, posed, 0.05 + 0.3 * rnd(sd, 1)),
                    lerp(w.t_hs, posed, 0.8 + 0.3 * rnd(sd, 2)),
                );
                if t < there {
                    return arrives(&self.from, who, at((x, y)), t0, there, t);
                }
                let q = at((x * back, y * back));
                let left = x > 0.0;
                if t < w.lowers() + 0.3 * self.beat * rnd(sd, 3) {
                    return Some(cheers(who, q, left, t, self.beat));
                }
                if t > w.bonk {
                    // now everybody jumps
                    let age = t - w.bonk - 0.05 * rnd(sd, 4);
                    let up = hop(age / 0.34).max(0.7 * hop((age - 0.34) / 0.28));
                    return Some(Kid {
                        h: 0.8 * up,
                        ..Kid::stands(who, q, "up", left)
                    });
                }
                // they look at the Dad; one step back, all at once
                let step = 0.22 * hop((t - w.swaps()) / 0.18);
                Some(Kid {
                    h: step,
                    ..Kid::stands(who, q, "stand", x > DAD.0)
                })
            })
            .collect();
        let there = posed + 0.1;
        let films = at(FILMS);
        if t < there {
            all.extend(arrives(&self.from, FILMER, films, w.t_hs + 0.25, there, t));
        } else {
            let has = t > w.swaps() + 0.2;
            let glad = 0.3 * hop((t - w.swaps() - 0.2) / 0.2);
            all.push(if t < w.lowers() {
                cheers(FILMER, films, true, t, self.beat)
            } else {
                Kid {
                    h: glad,
                    ..Kid::stands(FILMER, films, if has { "film" } else { "stand" }, true)
                }
            });
        }
        all
    }

    /// Where the Dad stands, how high, and whether he still walks: over the rope, and to its side.
    fn walks(&self, w: &When, t: f64) -> (W2, f64, bool) {
        let from = self.dad.at;
        let u = ((t - w.t_hs - 0.08) / (w.posed() + 0.1 - w.t_hs - 0.08)).clamp(0.0, 1.0);
        let over = (u / 0.45).min(1.0);
        let inside = [from[0].max(-2.5), from[1].max(-2.5)];
        let q = if u < 0.45 {
            lerp2(from, inside, over)
        } else {
            lerp2(inside, at(DAD), (u - 0.45) / 0.55)
        };
        let low = if self.dad.gone {
            -1.8 * (1.0 - ss(0.0, 0.4, over))
        } else {
            0.0
        };
        (
            q,
            1.7 * hop(over) + low + 0.12 * hop((u * 8.0).fract()) * f64::from(u < 1.0),
            u < 1.0,
        )
    }

    /// The Dad's picture, and which way he looks.
    fn father(&self, w: &When, t: f64) -> (&'static str, bool) {
        let (_, _, walks) = self.walks(w, t);
        let step = (t * if walks { 9.0 } else { 1.0 / self.beat }).rem_euclid(2.0) < 1.0;
        let left = !walks || self.dad.at[0] - self.dad.at[1] > DAD.0 * std::f64::consts::SQRT_2;
        let name = match t {
            t if t < w.lowers() && step => "film_a",
            t if t < w.lowers() => "film_b",
            t if t < w.swaps() + 0.06 => "low",
            _ => "swing",
        };
        (name, left)
    }

    fn feet(&self, w: &When, s: &Scene<'_>, t: f64) -> P2 {
        let (q, h, _) = self.walks(w, t);
        let c = s.px(q, h);
        // (he goes up on his toes before the blow, and the blow lifts him off them)
        let up = 5.0 * ss(w.bonk - 0.6 * self.beat, w.bonk - 0.3 * self.beat, t) * (1.0 - ss(w.bonk - 0.08, w.bonk, t));
        (c.0, c.1 - up.round() - 5.0 * hop((t - w.bonk) / 0.2))
    }

    /// Where the Dad's hands are when he has the mallet.
    fn hands(&self, w: &When, s: &Scene<'_>, t: f64) -> P2 {
        dad(self.dad.state, "swing").hand_at(self.feet(w, s, t), true)
    }

    fn mother_at(&self, w: &When, t: f64) -> (W2, f64, &'static str) {
        let door = at((2.9, -1.9));
        let (t0, there) = (w.t_hs + 0.2, w.posed().max(w.offers() - 0.6));
        let step = if (t * 6.0).rem_euclid(2.0) < 1.0 {
            "walk0"
        } else {
            "walk1"
        };
        if t < there {
            let u = ((t - t0) / (there - t0)).clamp(0.0, 1.0);
            return (lerp2(door, at(GRANDMA), u), 0.05 * hop((t * 6.0).fract()), step);
        }
        let name = match t {
            t if t < w.offers() - 0.1 => "walk0",
            t if t < w.offers() + 0.12 => "shoulder",
            t if t < w.swaps() + 0.12 => "throw",
            _ => "bag",
        };
        (at(GRANDMA), 0.0, name)
    }

    /// The mallet on its way: from the Marimba's shoulder into Grandma's hand, from hers into the Dad's, and down.
    fn mallet(&self, w: &When, s: &Scene<'_>, t: f64) -> Mallet {
        const LONG: f64 = 52.0;
        let r = gear::head_r(s, [0.0; 2], 2.7);
        let stick =
            |hand: P2, th: f64, long: f64| (hand, (hand.0 + long * dmath::cos(th), hand.1 + long * dmath::sin(th)));
        let (q, h, name) = self.mother_at(w, t);
        let hers = sprite(&format!("grandma_{name}")).hand_at(s.px(q, h), false);
        // (she holds it upright, and tilts it to him)
        let nod = 0.12 * spring(t - w.offers() - 0.22, 3.0, 5.0) * ss(0.2, 0.24, t - w.offers());
        let given = stick(hers, -0.5 * PI + 0.35 * ss(0.1, 0.3, t - w.offers()) + nod, LONG);
        let own = {
            let m = Held::new(s).m;
            (m.hand, m.head)
        };
        let glide = |a: (P2, P2), b: (P2, P2), u: f64| (lerp_p(a.0, b.0, u), lerp_p(a.1, b.1, u));
        if t < w.swaps() {
            let (hand, head) = glide(own, given, pop((t - w.offers()) / 0.24));
            return Mallet::new(hand, head, r);
        }
        let his = self.hands(w, s, t);
        let (_, ball) = s.ball(s.k);
        // (where the top of its ball is before the blow)
        let middle = s.px([0.0; 2], super::gear::DOWN);
        let top = (middle.0 + 2.0, middle.1 - 1.3 * ball);
        let down = (dmath::atan2(top.1 - his.1, top.0 - his.0), dist(his, top));
        let down_th = if down.0 > 0.0 { down.0 - TAU } else { down.0 };
        let beat = self.beat;
        let wind = ss(w.bonk - 0.95 * beat, w.bonk - 0.45 * beat, t);
        let v = ((t - (w.bonk - 0.12)) / 0.12).clamp(0.0, 1.0);
        let fall = v * v;
        // upright, far back behind him, and over
        let ready = -0.52 * PI;
        let back = -0.2 * PI + 0.04 * dmath::sin(TAU * 12.0 * t) * wind;
        let mut th = lerp(lerp(ready, back, wind), down_th, fall);
        let mut long = lerp(LONG, down.1.max(30.0), fall);
        let mut flat = 1.0;
        if t > w.bonk {
            // it bounces off, and he leans on the air with it
            let age = t - w.bonk;
            let off = ss(0.1, 0.36, age);
            th = lerp(down_th, ready + 0.25, off) + 0.1 * spring(age - 0.36, 3.0, 5.0) * ss(0.34, 0.38, age);
            long = lerp(down.1.max(30.0), LONG, off);
            // (the ball goes down under it)
            flat = 1.0 + 0.14 * (1.0 - ss(0.0, 0.14, age));
        }
        let (mut hand, mut head) = glide(given, stick(his, th, long), pop((t - w.swaps()) / 0.2));
        if t > w.bonk {
            let sink = 14.0 * (1.0 - ss(0.1, 0.22, t - w.bonk));
            head.1 += sink;
            hand.1 += 0.3 * sink;
        }
        Mallet {
            flat,
            ..Mallet::new(hand, head, r)
        }
    }

    pub(super) fn floor(&self, w: &When, s: &Scene<'_>, t: f64, on: &mut dyn Paper) {
        let left = 1.0 - ss(w.away - 0.22, w.away - 0.02, t);
        let t = Self::still(w, t);
        let (q, h, walks) = self.walks(w, t);
        if h > -0.1 {
            marks::shade(on, s.cam(), q, 0.36 * left, 0.4);
        }
        marks::shade(on, s.cam(), self.mother_at(w, t).0, 0.28 * left, 0.36);
        marks::dust(on, s.cam(), [0.0; 2], t - w.bonk, 0.5, 14, 1.7, 720);
        if walks && (q[0] < -3.3 || q[1] < -3.3) {
            self.draw_father(w, s, t, 1.0, on);
        }
        // two sweets have fallen out of it: the Dad was right
        for i in 0..2 {
            let lands = w.bonk + (0.4 + 0.2 * f64::from(i)) * self.beat;
            if t >= lands {
                let to = at(self.falls(i));
                marks::shade(on, s.cam(), to, 0.24, 0.35);
                heap::lay(
                    s,
                    on,
                    3 + i64::from(i),
                    to,
                    0.12 + 0.2 * hop((t - lands) / 0.14),
                    1.0,
                    0.2,
                );
            }
        }
    }

    fn falls(&self, i: i32) -> P2 {
        if i == 0 { (-0.75, 1.0) } else { (0.3, 1.25) }
    }

    pub(super) fn layers(&self, w: &When, s: &Scene<'_>, t: f64) -> Vec<(f64, u32)> {
        let t = Self::still(w, t);
        let (q, _, _) = self.walks(w, t);
        let mut all = vec![(deep(s.cam(), self.mother_at(w, t).0, 0.3), MOTHER)];
        if !(q[0] < -3.3 || q[1] < -3.3) {
            all.push((deep(s.cam(), q, 0.3), FATHER));
        }
        if t >= w.offers() - 0.02 {
            all.push((s.depth(s.k) - 1.4, MALLET));
        }
        if t >= w.bonk {
            all.push((s.depth(s.k) + 0.012, CONE));
            all.push((f64::MIN, BLOW));
        }
        if (0.0..0.24).contains(&(t - w.swaps())) {
            all.push((f64::MIN, CAMERA));
        }
        all
    }

    fn draw_father(&self, w: &When, s: &Scene<'_>, t: f64, k: f64, on: &mut dyn Paper) {
        let (name, left) = self.father(w, t);
        let u = t - w.bonk;
        let lean =
            0.1 * ss(-0.9 * self.beat, -0.5 * self.beat, u) * (1.0 - ss(-0.1, 0.0, u)) - 0.1 * hop((u + 0.04) / 0.3);
        dad(self.dad.state, name).draw(
            on,
            self.feet(w, s, t),
            &Lay {
                left,
                k: (k, k),
                th: if t > w.swaps() { lean } else { 0.0 },
                ..Lay::default()
            },
        );
    }

    pub(super) fn draw(&self, w: &When, s: &Scene<'_>, t: f64, layer: u32, fr: &mut Frame) {
        // (all of them go at once when everything is put away; the photograph is gone by then)
        let left = 1.0 - ss(w.away - 0.22, w.away - 0.02, t);
        if left < 0.06 {
            return;
        }
        let t = Self::still(w, t);
        let on = &mut On { fr, z: f64::MAX };
        match layer {
            FATHER => self.draw_father(w, s, t, left, on),
            MOTHER => {
                let (q, h, name) = self.mother_at(w, t);
                let me = sprite(&format!("grandma_{name}"));
                let c = s.px(q, h);
                let comes = t < w.posed().max(w.offers() - 0.6);
                me.draw(
                    on,
                    c,
                    &Lay {
                        k: (left, left),
                        ..Lay::facing(comes)
                    },
                );
                if name.starts_with("walk") {
                    sprite("handbag").draw(on, me.hand_at(c, comes), &Lay::facing(comes));
                }
            }
            MALLET => {
                let m = self.mallet(w, s, t);
                let m = Mallet {
                    head: lerp_p(m.hand, m.head, left),
                    r: m.r * left,
                    ..m
                };
                let mut paper = m.paper();
                m.draw(&mut paper);
                paper.outline();
                paper.lay(on);
            }
            CONE => {
                let (c, r) = s.ball(s.k);
                let (sx, sy) = s.press(s.k);
                let age = t - w.bonk - 0.07;
                let k = r / gear::DRAWN;
                let cone = Cone {
                    foot: 20.0 * k,
                    long: 27.0 * k,
                    half: 11.0 * k,
                    k: (sx, sy),
                    tassel: ss(0.08, 0.2, age),
                    ..Cone::new(c, -0.5 * PI - 0.32 + 0.2 * spring(age, 3.0, 4.0), b'y')
                };
                let mut paper = Can::round(c, 80.0, 80.0);
                cone.sized(cones::grown(age) * left).draw(&mut paper);
                paper.outline();
                paper.lay(on);
            }
            BLOW => {
                let middle = s.px([0.0; 2], super::gear::DOWN);
                let c = (middle.0, middle.1 - 22.0);
                let age = t - w.bonk;
                Paperburst {
                    t: w.bonk,
                    at: [0.0; 2],
                    h: 1.2,
                    way: [0.0; 2],
                    n: 26,
                    fast: 1.6,
                    seed: 740,
                }
                .draw(on, s.cam(), t);
                marks::rays(on, c, 24.0, 86.0, 12, age / 0.32, 750);
                marks::impact(on, c, 42.0, age, 760);
                for i in 0..2 {
                    let lands = w.bonk + (0.4 + 0.2 * f64::from(i)) * self.beat;
                    let v = age / (lands - w.bonk);
                    if v < 1.0 {
                        let q = lerp2([0.0; 2], at(self.falls(i)), v);
                        let h = 1.2 * (1.0 - v) + 4.0 * 1.1 * v * (1.0 - v);
                        heap::lay(s, on, 3 + i64::from(i), q, h, 1.0, 6.0 * v);
                    }
                }
            }
            CAMERA => {
                // it goes from hand to hand
                let u = ((t - w.swaps()) / 0.22).clamp(0.0, 1.0);
                let a = self.feet(w, s, t);
                let b = s.px(at(FILMS), 0.6);
                let c = (lerp(a.0 - 14.0, b.0, u), lerp(a.1 - 8.0, b.1, u) - 14.0 * hop(u));
                let mut paper = Can::round(c, 10.0, 10.0);
                let boxy = paper.rect((c.0 - 5.0, c.1 - 4.0), (c.0 + 5.0, c.1 + 3.0));
                paper.part(&boxy, b'A', PLAIN);
                let lens = paper.ell((c.0 - 1.0, c.1), 3.4, 3.4);
                paper.part(&lens, b'x', PLAIN);
                let eye = paper.ell((c.0 - 1.0, c.1), 1.6, 1.6);
                paper.fill(&eye, b'K');
                paper.outline();
                paper.lay(on);
            }
            _ => {}
        }
    }

    /// The photograph: the ring as the child has seen it in this moment, a little askew, with a white border, and a thumb
    /// in its corner.
    pub(super) fn photo(&self, w: &When, s: &Scene<'_>, img: &mut Img<u8>, t: f64) {
        let age = t - w.photo();
        let falls = ((t - (w.away - 0.62)) / 0.4).clamp(0.0, 1.0);
        if age < 0.0 || falls >= 1.0 {
            return;
        }
        let mid = s.px([0.0; 2], 0.75);
        let c = (mid.0 + 2.0, mid.1 - 6.0);
        // it comes out of the flash a little too big, and settles; a breath of a sway keeps it alive
        let k = 1.0 + 0.16 * (1.0 - pop(age / 0.26));
        let th = -0.075 + 0.1 * spring(age, 2.0, 5.0) + 0.006 * dmath::sin(PI * t / self.beat) + 0.5 * falls * falls;
        let to = (c.0 + 20.0 * falls, c.1 + 520.0 * falls * falls);
        let (co, si) = (dmath::cos(th), dmath::sin(th));
        let was = img.clone();
        let far = dmath::hypot(PHOTO.0 + BORDER, PHOTO.1 + BELOW) * k + 8.0;
        let place = |x: i64, y: i64, dx: f64, dy: f64| {
            let (u, v) = (x as f64 + 0.5 - to.0 - dx, y as f64 + 0.5 - to.1 - dy);
            ((u * co + v * si) / k, (-u * si + v * co) / k)
        };
        // whether a place lies on the paper, `g` pixels wider
        let paper = |q: P2, g: f64| {
            q.0.abs() <= PHOTO.0 + BORDER + g && q.1 >= -PHOTO.1 - BORDER - g && q.1 <= PHOTO.1 + BELOW + g
        };
        for y in (to.1 - far).max(0.0) as i64..=((to.1 + far) as i64).min(H as i64 - 1) {
            for x in (to.0 - far).max(0.0) as i64..=((to.0 + far) as i64).min(W as i64 - 1) {
                let q = place(x, y, 0.0, 0.0);
                if !paper(q, 1.2) {
                    if paper(place(x, y, 4.0, 5.0), 1.2) {
                        img.put(x, y, [12.0, 4.0, 18.0], 0.5);
                    }
                    continue;
                }
                let col = if !paper(q, 0.0) {
                    [34.0, 14.0, 40.0]
                } else if q.0.abs() <= PHOTO.0 && q.1.abs() <= PHOTO.1 {
                    let (i, j) = ((c.0 + q.0).floor(), (c.1 + q.1).floor());
                    let i = i.clamp(0.0, W as f64 - 1.0) as usize;
                    let j = j.clamp(0.0, H as f64 - 1.0) as usize;
                    let p = was.px(i, j);
                    if let Some(c) = thumb(q) {
                        img.put(x, y, c, 1.0);
                        continue;
                    }
                    // (a print is a little warmer and paler than the ring)
                    [
                        (f64::from(p[0]) * 1.04 + 14.0).min(255.0),
                        (f64::from(p[1]) * 1.02 + 10.0).min(255.0),
                        f64::from(p[2]) * 0.96 + 6.0,
                    ]
                } else if q.0 > PHOTO.0 + BORDER - 1.6 || q.1 > PHOTO.1 + BELOW - 1.8 {
                    [214.0, 204.0, 214.0]
                } else {
                    [255.0, 252.0, 244.0]
                };
                img.put(x, y, col, 1.0);
            }
        }
        // the flash, once
        let flash = 0.9 * (1.0 - ss(0.0, 0.16, age));
        if flash > 0.02 {
            for (i, d) in img.data.iter_mut().enumerate() {
                if i % img.c < 3 {
                    *d = (f64::from(*d) * (1.0 - flash) + 255.0 * flash + 0.5) as u8;
                }
            }
        }
    }
}

/// The child's thumb was before the lens: a corner of the photograph is all thumb. Its colour at `q` (from the picture's
/// middle), if it is there.
fn thumb(q: P2) -> Option<V3> {
    let (a, b) = ((-PHOTO.0 - 8.0, PHOTO.1 + 6.0), (-PHOTO.0 + 15.0, PHOTO.1 - 15.0));
    let far = |q: P2| {
        let d = (b.0 - a.0, b.1 - a.1);
        let u = (((q.0 - a.0) * d.0 + (q.1 - a.1) * d.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0.0, 1.0);
        dist(q, (a.0 + d.0 * u, a.1 + d.1 * u))
    };
    let r = far(q);
    // (so near the lens nothing has a sharp edge: a light rim where the flash shines through)
    Some(match r {
        r if r > 14.0 => return None,
        r if r > 12.6 => ink(b'K'),
        _ if dist(q, (b.0 + 2.0, b.1 - 2.0)) < 6.4 => ink(b'e'),
        _ if far((q.0 + 3.0, q.1 + 3.0)) > 12.6 => ink(b'S'),
        _ => ink(b's'),
    })
}
