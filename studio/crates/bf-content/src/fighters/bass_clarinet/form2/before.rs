//! The ball gets dressed. It stands in its corner as plain as everybody else, and on the count it is made into what it is:
//! right after the 3 a leg shoots out of it, on the 2 the tutu flops open round it, on the 1 the tiara drops on its head out of the
//! sky. At the very end of the video, on its way home, it has nothing on again: so the video begins once more.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::look::Phase;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Scene};
use super::body::{Arm, Body, Leg, RIG_R, UP_TOE, hoop};
use super::lay::{Lay, P2, Tone};
use super::pen::{self, lerp, lerp_p, polar, pop, ppu, rnd, spring, ss};
use super::soldier::star;
use super::toe;

/// How long before its beat each thing begins to move, so that it is there on the beat.
const EARLY: f64 = 0.07;
/// How long the tiara falls, and from how high up (rig pixels).
const FALLS: f64 = 0.26;
const SKY: f64 = 190.0;

/// The count: 3, 2, 1, FIGHT!
#[derive(Default)]
pub(super) struct Before {
    count: [f64; 4],
}

/// How far the leg is out, the second foot at its knee, the tutu open, the tiara fallen.
#[derive(Clone, Copy, Debug)]
struct Dress {
    leg: f64,
    foot: f64,
    skirt: f64,
    fall: f64,
}

/// A leg that has only grown `g` of the way out of the ball.
fn grown(leg: Leg, g: f64) -> Leg {
    let from = (leg.hip.0, 16.0);
    let k = |p: P2| lerp_p(from, p, g);
    Leg {
        hip: k(leg.hip),
        knee: k(leg.knee),
        ankle: k(leg.ankle),
        toe: k(leg.toe),
        g: leg.g * g.clamp(0.3, 1.0),
        peg: leg.peg * g,
        ..leg
    }
}

impl Before {
    /// When the leg shoots out: the ball has come down on the 3, and thinks for half a beat.
    fn leg(&self) -> f64 {
        0.5 * (self.count[0] + self.count[1])
    }

    fn dress(&self, t: f64) -> Dress {
        let [_, two, one, _] = self.count;
        let leg = self.leg();
        Dress {
            leg: pop((t - leg + EARLY) / 0.24),
            foot: pop((t - leg - 0.13) / 0.16),
            skirt: ((t - two + EARLY) / 0.24).clamp(0.0, 1.0),
            fall: (t - one + FALLS) / FALLS,
        }
    }

    fn body_at(&self, s: &Scene<'_>, t: f64) -> Option<Body> {
        let [_, two, one, fight] = self.count;
        let three = self.leg();
        if t < three - 0.2 {
            return None;
        }
        let d = self.dress(t);
        let n = s.pose.layers.max(1) as f64;
        let mut b = Body::stand(n);
        // from where it lies on the floor, plain, up on its toe
        let k = R * ppu(&s.cam, s.me, R) / RIG_R;
        let lies = (s.px(s.me, 0.0).1 - s.px(s.me, R).1) / k;
        let grows = t >= three - EARLY;
        let crouch = ss(three - 0.2, three - EARLY, t) * (1.0 - ss(three - EARLY, three, t));
        b.up = lerp(lies, UP_TOE, if grows { d.leg } else { 0.0 }) - 3.0 * crouch;
        b.sy = 1.0 - 0.20 * crouch + 0.16 * spring(t - three, 3.4, 7.0);
        b.sx = 2.0 - b.sy;
        b.stand = grown(b.stand, if grows { d.leg.max(0.0) } else { 0.0 });
        b.free = grown(b.free, d.foot.max(0.0));
        if !grows {
            b.stand.hip.1 = 0.0;
        }
        // one leg is not much to stand on
        let sways = ss(three, three + 0.15, t) * (1.0 - ss(two - 0.05, two + 0.25, t));
        b.lean = 0.13 * sways * dmath::sin(TAU * 1.9 * (t - three));
        // the tutu falls open, too far, and bounces
        let j = spring(t - two - 0.06, 3.0, 5.5);
        b.tutu.open = if t < two - EARLY { 0.0 } else { pop(d.skirt) };
        b.tutu.droop = lerp(26.0, 0.0, ss(0.0, 1.0, d.skirt)) - 11.0 * j;
        b.tutu.turn = -7.0 * (1.0 - ss(two - EARLY, two + 0.5, t));
        b.up += 8.0 * j;
        // the tiara comes down out of the sky, and the ball feels it
        b.tiara.k = f64::from(u8::from(d.fall > 0.0));
        let f = d.fall.clamp(0.0, 1.0);
        b.tiara.off.1 = -SKY * (1.0 - f * f);
        b.tiara.turn = 1.3 * (1.0 - f) + 0.16 * spring(t - one, 3.0, 5.0) * f64::from(u8::from(t > one));
        let hit = spring(t - one, 3.6, 6.5);
        if t > one {
            b.up -= 11.0 * hit;
            b.sy *= 1.0 - 0.15 * hit;
            b.sx *= 1.0 + 0.15 * hit;
            b.tutu.droop += 10.0 * hit;
        }
        // now it knows what it is: up go the arms
        b.reach = pop((t - one - 0.10) / 0.24);
        let low: [Arm; 2] = std::array::from_fn(|i| {
            let x = if i == 0 { -1.0 } else { 1.0 };
            Arm::new((22.0 * x, -4.0), (40.0 * x, 8.0), (50.0 * x, 22.0))
        });
        let up = ss(one + 0.18, one + 0.42, t);
        let h = hoop();
        b.arms = std::array::from_fn(|i| {
            Arm::new(
                lerp_p(low[i].from, h[i].from, up),
                lerp_p(low[i].by, h[i].by, up),
                lerp_p(low[i].hand, h[i].hand, up),
            )
        });
        let walk = toe::trot(s, n, t, 1.0);
        Some(Body::mix(&b, &walk, ss(fight - 0.26, fight, t)))
    }
}

impl Act for Before {
    fn read(&mut self, _e: &Event) {}

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        self.count = p.show.grid.count.map(|c| c.0);
    }

    fn body(&self, s: &Scene<'_>) -> Option<Option<Body>> {
        (s.phase == Phase::Rev).then(|| self.body_at(s, s.now))
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let ([_, two, one, _], three) = (self.count, self.leg());
        let on = |t: f64| (0.0..0.55).contains(&(s.now - t));
        if s.phase != Phase::Rev || !(on(three) || on(two) || on(one)) {
            return Vec::new();
        }
        vec![(pen::deep(&s.cam, s.me, R) - 0.06, 0)]
    }

    /// What flies off at each of the three.
    fn draw(&self, s: &Scene<'_>, _layer: u32, arr: &mut Img<f32>) {
        let ([_, two, one, _], three) = (self.count, self.leg());
        let t = s.now;
        pen::dust_ring(arr, &s.cam, s.me, t - three, 0.4, 9, 0.95, 9300);
        let Some(b) = self.body_at(s, t) else { return };
        let board = s.place(&b).board;
        let k = board.k;
        let mut l = Lay::new();
        // little stars: a ring of them out of the skirt, a few off the tiara
        for (at, from, n, wide, seed) in [
            (two, (0.0, 24.0), 12_u64, 1.0, 9400_u64),
            (one, (0.0, -30.0), 7, 0.8, 9500),
        ] {
            let u = (t - at) / 0.5;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let c = board.at(from);
            let go = 1.0 - (1.0 - u) * (1.0 - u);
            for i in 0..n {
                let a = TAU * (i as f64 + 0.6 * rnd(seed + i, 1)) / n as f64;
                let far = k * (22.0 + (44.0 + 22.0 * rnd(seed + i, 2)) * wide * go);
                let flat = if at == two { 0.42 } else { 1.0 };
                let p = polar(c, a, far);
                let p = (p.0, c.1 + (p.1 - c.1) * flat + 14.0 * u * u);
                let r = k * (4.2 + 2.0 * rnd(seed + i, 3)) * (1.0 - u * u);
                if r < 1.0 {
                    continue;
                }
                let col = if i % 3 == 0 { [255, 180, 206] } else { [250, 252, 255] };
                let b = super::lay::Board::new(p, 1.0, 0.5 * PI * u, false);
                l.cut(&b, Tone::flat(col), |c| {
                    c.poly(&star((0.0, 0.0), r, 0.42 * r, 4));
                });
            }
        }
        l.on(arr, 1.0);
    }
}
