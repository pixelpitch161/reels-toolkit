//! What one part of the BASS OBOE's look (the clock's hands, the enemy's age, a special) may do. Each part reads its
//! own events in [`Part::read`] and answers what it needs; the look calls every part in one fixed order.

use std::sync::Arc;

use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::dust::Dust;

/// What a part does to a ball at a moment: how high it is over the canvas, its squash about its foot (across and up
/// the screen, 1 is none), how far toward the camera it is drawn, whether it is out of sight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    pub lift: f64,
    pub sx: f64,
    pub sy: f64,
    pub bias: f64,
    pub hidden: bool,
}

impl Default for Pose {
    fn default() -> Pose {
        Pose {
            lift: 0.0,
            sx: 1.0,
            sy: 1.0,
            bias: 0.0,
            hidden: false,
        }
    }
}

/// Something round the enemy stands on: its middle, how high its flat top is and how far out that goes, and how far out
/// its foot is. The beard lies on it and hangs over its side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mound {
    pub at: [f64; 2],
    pub high: f64,
    pub top: f64,
    pub foot: f64,
}

/// What a part does to the enemy's beard at a moment. Points are `[x, z, y]`: the ring's own two axes and the height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Tug {
    /// Its tip is caught here.
    pub pin: Option<V3>,
    /// ... and it is pulled this straight (0 hanging, 1 a taut line).
    pub taut: f64,
    /// A wind on it, units a second a second.
    pub wind: V3,
    /// What it lies on is this high (0 the canvas).
    pub floor: f64,
    /// ... or it lies on this.
    pub mound: Option<Mound>,
    /// It is in the hourglass of THE LAST GRAIN, turned so far (sine and cosine): it stays inside the glass.
    pub flask: Option<[f64; 2]>,
    /// How much of its length is left (torn, burnt).
    pub length: f64,
    /// How torn its ends are (0 to 1), how much of its length is burnt at the tips (0 to 1), how big the flames on them
    /// are (0 none, 1 a candle's), and how full of sand it is (0 to 1).
    pub torn: f64,
    pub burnt: f64,
    pub alight: f64,
    pub sandy: f64,
}

impl Default for Tug {
    fn default() -> Tug {
        Tug {
            pin: None,
            taut: 0.0,
            wind: [0.0; 3],
            floor: 0.0,
            mound: None,
            flask: None,
            length: 1.0,
            torn: 0.0,
            burnt: 0.0,
            alight: 0.0,
            sandy: 0.0,
        }
    }
}

impl Tug {
    /// Both at once: the first pin, the straighter pull, both winds, the higher floor, the shorter beard, the worse of
    /// everything done to it.
    pub fn and(self, o: Tug) -> Tug {
        Tug {
            pin: self.pin.or(o.pin),
            taut: self.taut.max(o.taut),
            wind: std::array::from_fn(|i| self.wind[i] + o.wind[i]),
            floor: self.floor.max(o.floor),
            mound: self.mound.or(o.mound),
            flask: self.flask.or(o.flask),
            length: self.length.min(o.length),
            torn: self.torn.max(o.torn),
            burnt: self.burnt.max(o.burnt),
            alight: self.alight.max(o.alight),
            sandy: self.sandy.max(o.sandy),
        }
    }

    /// How high what it lies on is at `x`, `z`.
    pub fn ground(&self, x: f64, z: f64) -> f64 {
        let on = self.mound.map_or(0.0, |m| {
            let d = [x - m.at[0], z - m.at[1]];
            let far = (d[0] * d[0] + d[1] * d[1]).sqrt();
            m.high * (1.0 - ((far - m.top) / (m.foot - m.top)).clamp(0.0, 1.0))
        });
        self.floor.max(on)
    }
}

/// One part of the look. Every hook's default does nothing.
#[allow(unused_variables)]
pub(super) trait Part: Send + Sync {
    /// Reads what it needs off the fight's events (`k` its side), once.
    fn read(&mut self, p: &PictureCtx, k: usize);
    /// What it does to the enemy's ball at `t`, and to the fighter's own.
    fn foe(&self, t: f64) -> Option<Pose> {
        None
    }
    fn own(&self, t: f64) -> Option<Pose> {
        None
    }
    /// More of the enemy's picture state (its glass's tint is `ball`'s).
    fn foe_state(&self, p: &PictureCtx, st: &mut BallState, t: f64) {}
    /// Whether the enemy's instrument is squeezed with its glass ([`bf_picture::look::Look::squeezes_sprite`]).
    fn squeezes_foe(&self, t: f64) -> bool {
        false
    }
    /// Whether the usual star and rings pop at this hit of ours, or it shows it all itself.
    fn pops(&self, e: &Event) -> bool {
        true
    }
    /// Whether it shows the enemy's K.O. itself ([`bf_picture::look::Look::takes_ko`]), and the beaten enemy's picture
    /// state after the bell (the ring has it shattered and unseen until this says otherwise).
    fn takes_ko(&self) -> bool {
        false
    }
    fn foe_end(&self, p: &PictureCtx, st: &mut BallState, t: f64) {}
    /// The winner's own picture state after the bell (the ring has it glide to its middle, then home).
    fn own_end(&self, p: &PictureCtx, st: &mut BallState, t: f64) {}
    /// Whether what it draws on the canvas, among the balls and over the ring is still drawn at `t` after the bell.
    fn lasts(&self, t: f64) -> bool {
        false
    }
    /// What it does to the enemy's glass at `t` (the glass's colour, then the rim's), and what it draws on that glass
    /// before the rim: the ball is at `s` on the screen, `r` pixels big.
    fn glass(&self, t: f64, glass: V3, rim: V3) -> (V3, V3) {
        (glass, rim)
    }
    fn on_glass(&self, t: f64, arr: &mut Img<f32>, s: (f64, f64), r: f64) {}
    /// What it does to the enemy's beard at `t`.
    fn beard(&self, t: f64) -> Option<Tug> {
        None
    }
    /// Whether the instrument is out of the ball at `t`, in this part's hands: the ball then shows its silver hub and
    /// the twelve hour ticks instead of the model.
    fn out(&self, t: f64) -> bool {
        false
    }
    /// Whether the enemy's HP number is hidden at `t`.
    fn hides_foe_hp(&self, t: f64) -> bool {
        false
    }
    /// When it takes all the sand that lies on the canvas (the sand is gone from there on), and the fight's sand once it
    /// is laid ([`super::dust::Dust::heaps`] says where it lies).
    fn takes_dust(&self) -> Vec<f64> {
        Vec::new()
    }
    fn dusted(&mut self, dust: &Arc<Dust>) {}
    /// How dark the room is at `t`: 1 as it is, 0 black (the specials dim the lights; drawn by the look).
    fn room(&self, t: f64) -> f64 {
        1.0
    }
    /// What it lights the two balls (and the canvas) with at `t`: where (`[x, z, y]` in the screen's floor axes), the
    /// light, how far it reaches.
    fn lamps(&self, t: f64) -> Vec<(V3, V3, f64)> {
        Vec::new()
    }
    /// Camera shakes, and more of them later.
    fn shake(&self, e: &Event) -> Option<f64> {
        None
    }
    fn shake_more(&self, e: &Event) -> Vec<(f64, f64)> {
        Vec::new()
    }
    /// How hard one of its events rocks the ropes.
    fn rope(&self, e: &Event) -> Option<f64> {
        None
    }
    /// The canvas: its own colour, the light on it, what is painted on the lit canvas, and lines drawn over it before
    /// the balls.
    fn albedo(&self, p: &PictureCtx, alb: &mut [V3], c: &CanvasCtx<'_>) {}
    fn light(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {}
    fn paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}
    fn floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {}
    /// Things sorted by depth among the balls and the ropes: each one's depth and its number, and how each is drawn.
    fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, u32)> {
        Vec::new()
    }
    fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, which: u32) {}
    /// Whether a ball that is at `at` (the ring's own axes) is drawn over the front ropes at `t`, not behind them: the
    /// fighter's own (`own`), and with it everything of [`Part::items`], or the enemy's.
    fn late(&self, own: bool, at: [f64; 2], t: f64) -> bool {
        false
    }
    /// Things over the ring, after the front ropes (behind what stands in front, by `depth`).
    fn over(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {}
}
