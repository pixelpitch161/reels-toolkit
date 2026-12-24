//! The `Look` trait: how a fighter draws in the ring. The port of `Look` in `projects/ballfight/kit/fighters/base.py`.
//!
//! A fighter's look subclasses the Python base class and overrides the hooks it needs; every hook is optional and
//! the defaults draw nothing beyond the shared ball (glass and the model's sprite), sparks and shatter. The ring
//! renderer ([`crate::ring`]) calls the hooks in a fixed order, the order `kit/picture.py` makes them in, so a
//! look only ever adds its own layers. Here a look implements this trait: one method per hook, with the same
//! names and the same defaults, plus the base class's attributes as methods.
//!
//! Where a Python hook reads the renderer module `P` (`self.P`), the hook here takes `p: &PictureCtx`: the run,
//! the timeline, the colours, the built effects and the renderer's helpers (`fighter`, `sim_i`, `solo_env`, ...).
//! A Python look keeps `P`, its side `k` and its own precomputed state from [`Look::setup`]; here `setup` hands
//! the look its side and the context once, before any other hook, and the look keeps what it needs.
//!
//! The hooks that build effects (`fx_setup`, `fx_event`, `fx_after`, `ko_fx`, `fx_end`) also take `fx`, the
//! effects being built ([`Fx`]): `P.FL`, `P.BU`, `P.PA`, `P.MK` and `P.MO`. All looks share the one
//! [`Particles`](crate::fx::Particles) generator, so the order of their `emit` calls is part of the picture.

use std::any::Any;
use std::sync::{Arc, OnceLock};

use bf_core::event::Event;
use bf_core::roster::FighterCfg;

use crate::camera::{Cam, V3};
use crate::fx::{Bursts, Emit, Flares, Marks, Moments, Particles};
use crate::img::{Img, RgbF};
use crate::lighting::Lights;
use crate::raster::Frame;
use crate::ring::PictureCtx;
use crate::ring::ropes::RopeEv;
use crate::ring::state::{BallState, Wave};
use crate::sprite::Mesh;
use crate::title::GLASS;
use crate::title::layout::Layout;
use crate::ui::{DrawLog, HudPart, HudSide};

/// The phase `fighter(k, t)` is in when it calls [`Look::state`]: Python's `'rev'`, `'fight'` and `'tail'`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// In the corners, before FIGHT!.
    Rev,
    /// The fight, through the hit-stop.
    Fight,
    /// After the K.O. (`gl` is the glide home, 0 to 1).
    Tail,
}

/// The effects of one picture, `kit/picture.py`'s `FL`, `BU`, `PA`, `MK` and `MO`: built once from the run's
/// events (`_fx_build`), then only read.
#[derive(Clone, Debug)]
pub struct Fx {
    /// `FL = fx.Flares(max_n=6)`.
    pub fl: Flares,
    /// `BU = fx.Bursts()`.
    pub bu: Bursts,
    /// `PA = fx.Particles(seed=T.FX_SEED)`.
    pub pa: Particles,
    /// `MK = fx.Marks()`.
    pub mk: Marks,
    /// `MO = fx.Moments()`.
    pub mo: Moments,
}

impl Fx {
    /// The five empty effect objects with Python's defaults; `fx_seed` seeds the particles.
    pub fn new(fx_seed: u64) -> Fx {
        Fx {
            fl: Flares::new(6, 3.0),
            bu: Bursts::new(3, 7.0, 9.0, 2),
            pa: Particles::new(fx_seed, 600),
            mk: Marks::new(12.0, 40),
            mo: Moments::new(0.3, 0.55, 0.14, 0.4),
        }
    }
}

/// A float picture between the lens and the cut to bytes. numpy carries either dtype there and the arithmetic
/// follows it: the lens returns `float32` when nothing is out of focus and `float64` otherwise, and the particle
/// and speed-line draws return `float32`.
#[derive(Clone, Debug, PartialEq)]
pub enum Pic {
    F32(Img<f32>),
    F64(Img<f64>),
}

impl Pic {
    /// Pixel `i` (`y * W + x`).
    pub fn at(&self, i: usize) -> V3 {
        std::array::from_fn(|c| match self {
            Pic::F32(a) => f64::from(a.data[i * a.c + c]),
            Pic::F64(a) => a.data[i * a.c + c],
        })
    }

    /// Sets pixel `i`.
    pub fn set(&mut self, i: usize, col: V3) {
        for (c, v) in col.into_iter().enumerate() {
            match self {
                Pic::F32(a) => a.data[i * a.c + c] = v as f32,
                Pic::F64(a) => a.data[i * a.c + c] = v,
            }
        }
    }
}

/// What the painter pass drew for a ball: Python's `drawn[k] = (s, rp)`, in the order the balls were drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawnBall {
    /// The fighter, 0 or 1.
    pub k: usize,
    /// `s`: the ball's centre on the screen.
    pub s: (f64, f64),
    /// `rp`: its radius in pixels.
    pub rp: f64,
}

/// The per-frame context handed to the looks: Python's `F = Ctx(t, f, cam, L, fs, i, in_fight, spot, fr)`. The
/// frame being drawn (`F.fr`) is handed to the hooks that draw as its own argument.
pub struct FrameCtx<'a> {
    /// The frame's time, `f / FPS`.
    pub t: f64,
    /// The frame's number, in the looks' frames of 1/30 s ([`crate::config::FPS`]): the video frame at 30 fps,
    /// and half of it (rounded down) at 60 fps, so a flicker or a per-frame jitter keeps its pace.
    pub f: usize,
    /// The camera, with the shake's offset.
    pub cam: &'a Cam,
    /// `L`: the lights.
    pub l: &'a Lights,
    /// `fs`: both fighters' picture state.
    pub fs: &'a [BallState; 2],
    /// `i = sim_i(t)`: the recording frame.
    pub i: usize,
    /// `T.T_FIGHT <= t < T_HS`.
    pub in_fight: bool,
    /// `S.SPOT`: the spotlight's position.
    pub spot: V3,
    /// One slot per look for what it computes once a frame (the FLUTE's `cobs(F)` keeps its cobras on `F`). The
    /// frame never reads it.
    pub memo: [OnceLock<Box<dyn Any + Send + Sync>>; 2],
}

/// The canvas context: Python's `C = Ctx(t, i, in_fight, fs, sxp, szp, ys, xs)`, the canvas pixels of a frame.
pub struct CanvasCtx<'a> {
    pub t: f64,
    pub i: usize,
    pub in_fight: bool,
    pub fs: &'a [BallState; 2],
    /// The ring-frame x of each canvas pixel.
    pub sxp: &'a [f64],
    /// The ring-frame z of each canvas pixel.
    pub szp: &'a [f64],
    /// The screen row of each canvas pixel (`BAYER_FULL[C.ys, C.xs]` is `config::bayer_full().px(x, y)[0]`).
    pub ys: &'a [usize],
    /// The screen column of each canvas pixel.
    pub xs: &'a [usize],
}

/// How the camera is tipped ([`Look::tip`]): the picture turns (degrees, + the left side up) and moves (pixels, right and
/// down), and the ring's far corner goes down towards us (degrees, +) round the ring's middle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tip {
    pub roll: f64,
    pub dx: f64,
    pub dy: f64,
    pub pitch: f64,
}

/// What a painter item carries from [`Look::items_ball`] or [`Look::items_free`] to [`Look::draw_item`].
pub type Payload = Box<dyn Any + Send>;

/// `(colour, n, speed, life)` of a spark spray.
pub type Spark = (V3, usize, f64, f64);

/// The tint of [`BallSprite`]: `fn(lit) -> lit` on the lit sprite, a `float32` RGB picture of the sprite's part
/// on the frame. It changes the picture in place, so the result is `float32`: a Python tint that returns a
/// `float64` array (a product with a numpy array of colours, say) cannot be written as it is, and its port must
/// round each sample to `f32` last, which is what storing into the frame does to it in Python anyway (the
/// renderer only clips the result and stores it).
pub type Tint<'a> = Box<dyn Fn(&mut Img<f32>) + 'a>;

/// What [`Look::ball_sprite`] returns: the sprite to draw in the ball instead of the usual one, and its tint.
pub struct BallSprite<'a> {
    /// The RGBA sprite, square.
    pub sprite: Arc<Img<u8>>,
    /// `fn(lit) -> lit`, or `None`.
    pub tint: Option<Tint<'a>>,
}

/// Whether `how` is one of `kinds` (Python's `how in self.spark_big`).
fn has(kinds: &[&str], how: &str) -> bool {
    kinds.contains(&how)
}

/// `e[7]`, the `how` of a `hit` event, or `""` when the event has none (Python would raise).
fn how(e: &Event) -> &str {
    match e.fields.get(5) {
        Some(bf_core::event::Value::Str(s)) => s,
        _ => "",
    }
}

/// How a fighter draws in the ring: one method per hook of `kit/fighters/base.py` `Look`, with its defaults.
///
/// `Send + Sync`: frames are drawn from several threads at once, and every hook but [`Look::setup`] takes
/// `&self`.
#[allow(unused_variables)] // the defaults ignore most of their arguments
pub trait Look: Send + Sync {
    // ------------------------------------------------------------ the class attributes
    /// `glass`: its ball's glass (the ring and the VS card's close-up). The default is the cream [`GLASS`].
    fn glass(&self) -> [f64; 3] {
        GLASS
    }

    /// `flare_scale`: its attack lights are its colour times this (a near-white fighter: 0.85).
    fn flare_scale(&self) -> f64 {
        1.0
    }

    /// `shards`: its parts in the K.O. shatter (after the 24 glass shards), drawn by [`Look::draw_shard`].
    fn shards(&self) -> Vec<String> {
        Vec::new()
    }

    /// `spark_big`: its hit kinds with the big spark spray.
    fn spark_big(&self) -> &[&str] {
        &["slam", "wave", "shockwave", "cannon"]
    }

    /// `spark_flash`: its hit kinds with a 3 px white impact point.
    fn spark_flash(&self) -> &[&str] {
        &[]
    }

    /// `flash_hits`: its hit kinds that set off the crowd's flashbulbs.
    fn flash_hits(&self) -> &[&str] {
        &["slam", "wave", "shockwave"]
    }

    /// `fringe_hits`: its hit kinds that get chromatic fringing.
    fn fringe_hits(&self) -> &[&str] {
        &["slam", "wave", "shockwave"]
    }

    /// `quiet_hits`: its hit kinds that do not flash the victim's HP bar.
    fn quiet_hits(&self) -> &[&str] {
        &[]
    }

    /// `teleports`: its ball can jump, so no speed lines across a teleport.
    fn teleports(&self) -> bool {
        false
    }

    /// `speed_lift`: its speed lines are measured at its ball's lift.
    fn speed_lift(&self) -> bool {
        false
    }

    /// `rope_kinds`: its ability kinds that shake the ropes, with the strength.
    fn rope_kinds(&self) -> &[(&str, f64)] {
        &[("wave", 1.0), ("shockwave", 0.6)]
    }

    /// `sprite_k`: its instrument's size in the ball, times the ball's radius.
    fn sprite_k(&self) -> f64 {
        0.80
    }

    /// `block_burst`: the ink burst where a hit lands on its shield.
    fn block_burst(&self) -> [f64; 3] {
        [255.0, 226.0, 150.0]
    }

    /// `block_spark`: `(colour, n, speed, life)` of that block's spark spray.
    fn block_spark(&self) -> Spark {
        ([160.0, 220.0, 255.0], 12, 2.6, 0.3)
    }

    /// `title_pattern`: the fighter's panel pattern on the VS card. `base` is the panel's gradient, an
    /// `(H, W, 3)` `float64` picture not yet dithered; a look with a pattern changes it in place. The default
    /// (`title_pattern = None`) leaves it alone: the panel stays plain.
    ///
    /// A pattern reads the card's geometry from [`crate::title::layout`]: `side()` is `title.SIDE`, `dd()` is
    /// `title.DD`, and `title.XX`, `title.YY` are the pixel's column and row.
    ///
    /// As in Python (`PATTERNS.setdefault(name, look.title_pattern)`), a pattern the card itself has for the
    /// fighter's name ([`crate::title::patterns::builtin`]) is used instead, and this hook is then not called.
    ///
    /// The card calls [`Look::title_pattern_with`], whose default calls this. A pattern that reads the card's
    /// balls or words (TUBA's rings round its ball read `title.BALLS[k]`, which the fight file's `title_balls`
    /// can move) implements that one instead.
    fn title_pattern(&self, base: &mut RgbF) {}

    /// Opt-in: its panel is its own ([`Look::title_pattern_with`]) even if the card has a pattern for the fighter's
    /// name. TROMBONE: its second form has another panel than its first, which the card has built in.
    fn title_own_panel(&self) -> bool {
        false
    }

    /// Opt-in: pictures on one of the bold card's balls, over the words and everything else. `side` is its own panel
    /// (0 the top left), `card` the card's layout. TROMBONE: its brush paints a moustache on the enemy.
    fn title_sticker(&self, side: usize, card: &Layout) -> Option<crate::title::Sticker> {
        None
    }

    /// The colour its name, HP bar and level pips take on the HUD, for a fighter whose own colour is too dark to
    /// read there (SUB-CONTRABASS SAX's pitch black); `None`: its roster colour.
    fn hud_colour(&self) -> Option<[f64; 3]> {
        None
    }

    /// The colour of its WINS! when it has won, for a fighter whose own colour is too dark to read over the crowd;
    /// `None`: its roster colour.
    fn wins_colour(&self) -> Option<[f64; 3]> {
        None
    }

    /// The colour its name takes on the VS card, where that is not the colour the HUD writes it in
    /// ([`Look::hud_colour`], else its roster colour); the card lightens it as it lightens every name.
    fn title_name_colour(&self) -> Option<[f64; 3]> {
        None
    }

    /// `title_pattern(base)` with the card's layout: the words and the balls of this card (Python's
    /// `title.WORDS` and `title.BALLS`, which the fight file's opt-ins change). This is what the card calls; the
    /// default is [`Look::title_pattern`], which does not need them.
    fn title_pattern_with(&self, base: &mut RgbF, card: &Layout) {
        self.title_pattern(base)
    }

    /// Its things on the bold VS card that cross the divider or must stay put while its panel drifts: a picture
    /// over the whole card and its opacity (one channel). The bold card draws it on each door's half, under the
    /// balls and the words. `side` is its panel (0 the top left), `card` the card's layout. `None`: nothing.
    fn title_deco(&self, side: usize, card: &Layout) -> Option<(RgbF, Img<f64>)> {
        None
    }

    /// Opt-in: what its big ball on the bold VS card wears, for a ball of radius `r` pixels on side `side`: two RGBA
    /// pictures, square, with the ball's middle in their middle, drawn behind the ball and in front of it wherever it flies.
    /// TENOR SAX: the goose.
    fn title_worn(&self, side: usize, r: f64) -> Option<[Img<u8>; 2]> {
        None
    }

    /// Opt-in: how many pictures there are of what its ball wears ([`Look::title_worn`]): they play once, 15 a second, and
    /// the last one stays. PIANO: the grand piano's candles and mouth are a face.
    fn title_worn_frames(&self) -> usize {
        1
    }

    /// Opt-in: picture `i` of them; the only one is [`Look::title_worn`].
    fn title_worn_frame(&self, side: usize, r: f64, i: usize) -> Option<[Img<u8>; 2]> {
        self.title_worn(side, r)
    }

    /// Opt-in: its panel does not drift along the divider: a moving panel moves what shall move itself. PIANO: its keys
    /// lie on the divider, and a foot comes down on one of them.
    fn title_panel_stays(&self) -> bool {
        false
    }

    /// Opt-in: once the card is broken, its ball falls into the ring without what it wears ([`Look::title_worn`]), and its
    /// stickers ([`Look::title_sticker`]) are gone. BASS CLARINET: it gets dressed again on the count.
    fn title_bare_fall(&self) -> bool {
        false
    }

    /// Opt-in: how many pictures its panel on the bold VS card loops through, at 15 a second; 0 (the default)
    /// keeps the still panel ([`Look::title_pattern_with`]). SOPRILLO SAX: its rings as live wires.
    fn title_pattern_frames(&self) -> usize {
        0
    }

    /// Opt-in: picture `i` of the `n` of its moving panel ([`Look::title_pattern_frames`]), drawn on the panel's
    /// base as [`Look::title_pattern_with`] draws the still one.
    fn title_pattern_frame(&self, base: &mut RgbF, card: &Layout, i: usize, n: usize) {}

    // ------------------------------------------------------------ setup (once, from the run)
    /// `setup()`: precompute its state from the run's events. Called once, before every other hook, with the
    /// look's side `k` (Python's `Look(P, k)` and `setup()` in one). The other fighter's look is not in `p` yet
    /// (`p.looks` is empty), so `p.fighter` cannot be called here.
    ///
    /// The ring renderer calls this for each fighter's own look. A look whose hooks read its own roster numbers
    /// (Python's `self.cfg`) should take them from [`Look::setup_as`] and implement `setup` as
    /// `self.setup_as(p, k, &p.cfg[k])`, so that it can also be made for another side.
    fn setup(&mut self, p: &PictureCtx, k: usize) {}

    /// `Look(P, k)` with `cfg` for `self.cfg`, then `setup()`: the look made for side `k` with another fighter's
    /// roster numbers (EUPHONIUM's IDENTITY CRISIS: `dup = module(enemy).Look(P, k)`, `dup.cfg = CFG[enemy]`,
    /// `dup.setup()`, `euphonium.py` 192-201). Everything else a Python look takes from its side stays the side's:
    /// `self.k`, `self.enemy`, `self.name` and `self.col` are side `k`'s (`p.names[k]`, `p.col[k]`), only
    /// `self.cfg` is `cfg`. The ring renderer never calls it; another look does, and then calls the copy's hooks
    /// itself.
    ///
    /// The default is [`Look::setup`], which is right for a look that reads no roster numbers of its own after
    /// `p.cfg[k]` (there `cfg` and `p.cfg[k]` are the same thing for the ring's own looks). A look that reads its
    /// numbers implements this one and makes `setup` call it with `&p.cfg[k]` (FLUTE and TROMBONE do).
    fn setup_as(&mut self, p: &PictureCtx, k: usize, cfg: &FighterCfg) {
        self.setup(p, k)
    }

    /// What the look took from the roster numbers it was set up with (`cfg` of [`Look::setup_as`]: the values the
    /// kit's look reads from `self.cfg`), as text in any fixed form; `None` (the default) for a look that reads
    /// none. The proving harness sets the look up for its side with its own numbers and with the other fighter's
    /// and requires the two to differ, so a look that reads `p.cfg[self.k]` instead of `cfg` (and would draw
    /// EUPHONIUM's copy with the copier's numbers) fails its own test. A port whose kit look reads `self.cfg`
    /// returns, for example, `Some(format!("{:?}", (&self.roll, &self.low)))` of exactly those fields.
    fn cfg_summary(&self) -> Option<String> {
        None
    }

    /// The colour design the fight file has this fighter wear (`picture.designs`, 2026-12-09): called once, right
    /// after the look is made and before every other hook, with the design's number (1 is the first; never 0) and
    /// the fighter's model with that design painted on, if the design has one. The picture is handed the painted
    /// model as the fighter's model, so the default (nothing) is right for a look that draws its instrument from
    /// the picture's model. A look that draws the instrument itself (its own sprite, close-up or copies) takes
    /// the design here.
    fn wear(&mut self, design: u32, painted: Option<&Mesh>) {}

    /// The form the fight file has this fighter fight in ([`bf_core::fightfile::FightFile::form`]: 1, the first, where
    /// it names none; 0 without the rework): called once, right after [`Look::wear`], for what is drawn before there is
    /// a fight to read (the VS card).
    fn form(&mut self, form: i64) {}

    /// `title_closeup(r)`: the look's own close-up sprite for the VS card, RGBA and square, for a ball of radius
    /// `r` pixels; `None` (the default) for the fighter's model.
    fn title_closeup(&self, r: u32) -> Option<Img<u8>> {
        None
    }

    // ------------------------------------------------------------ the ball
    /// `sprite(r, yaw, roll)`: its own in-ball sprite (RGBA, square), or `None` for the model's.
    fn sprite(&self, r: u32, yaw: f64, roll: f64) -> Option<Img<u8>> {
        None
    }

    /// `sprite_rolls(kk, roll)`: extra sprite rolls ball `kk` needs. Python's sprite precompute reads it; the
    /// Studio draws sprites on demand, so nothing calls it.
    fn sprite_rolls(&self, kk: usize, roll: f64) -> Vec<f64> {
        Vec::new()
    }

    /// `ball(kk, st, t, glass, roll)`: changes ball `kk`'s glass tint and sprite roll at `t` (its debuffs on the
    /// enemy). Returns `(glass, roll)`.
    fn ball(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, glass: [f64; 3], roll: f64) -> ([f64; 3], f64) {
        (glass, roll)
    }

    /// `ball_sprite(kk, st, t, rp, yaw)`: its own ball's instrument at `t` instead of the usual one, or `None`.
    fn ball_sprite<'a>(
        &'a self,
        p: &'a PictureCtx,
        kk: usize,
        st: &BallState,
        t: f64,
        rp: f64,
        yaw: f64,
    ) -> Option<BallSprite<'a>> {
        None
    }

    /// The way its instrument is turned on the VS card (opt-in), in degrees; `yaw` is the roster's.
    fn card_yaw(&self, yaw: f64) -> f64 {
        yaw
    }

    /// `extra_sprites()`: `[(side, yaw centre, yaw swing, roll)]`, more views for Python's sprite precompute.
    /// Nothing calls it here (sprites are drawn on demand).
    fn extra_sprites(&self) -> Vec<(usize, f64, f64, f64)> {
        Vec::new()
    }

    /// `state(kk, st, t, phase, gl)`: adds to ball `kk`'s picture state (its own weapon fields, or its status
    /// effects on the enemy). `gl` is the glide home in the tail, 0 otherwise.
    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, gl: f64) {}

    /// `hides_hp(kk, t)`: is ball `kk` hidden under something of its (no HP number drawn)?
    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        false
    }

    // ------------------------------------------------------------ events -> camera, ropes, crowd, sparks
    /// `shake(e)`: the camera shake for one of its events, or `None`.
    fn shake(&self, p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.kind == "slam" { Some(1.6) } else { None }
    }

    /// `rope(e)`: the rope wobble strength for one of its events, or `None`.
    fn rope(&self, p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.kind == "ability" {
            // self.rope_kinds.get(e[4])
            let kind = match e.fields.get(2) {
                Some(bf_core::event::Value::Str(s)) => s.as_str(),
                _ => return None,
            };
            return self
                .rope_kinds()
                .iter()
                .find(|(name, _)| *name == kind)
                .map(|&(_, k)| k);
        }
        if e.kind == "slam" { Some(0.9) } else { None }
    }

    /// `spark(e)`: `(colour, n, speed, life)` of the spark spray for one of its hits.
    fn spark(&self, p: &PictureCtx, e: &Event) -> Spark {
        let (n, sp, life) = if has(self.spark_big(), how(e)) {
            (16, 3.2, 0.3)
        } else {
            (5, 1.8, 0.18)
        };
        // P.COL[e[2]] * 0.6 + 100
        let col = p.col[crate::ring::checked_owner(e)];
        (col.map(|c| c * 0.6 + 100.0), n, sp, life)
    }

    /// `hit_glow(e)`: `(radius px, alpha)` of the glow on one of its fresh hits, or `None`.
    fn hit_glow(&self, p: &PictureCtx, e: &Event) -> Option<(f64, f64)> {
        None
    }

    // ------------------------------------------------------------ effects, built once in time order
    /// `fx_setup()`: effects from its own state (before the event pass).
    fn fx_setup(&self, p: &PictureCtx, fx: &mut Fx) {}

    /// `fx_event(e)`: effects for one of its events, in event order.
    fn fx_event(&self, p: &PictureCtx, fx: &mut Fx, e: &Event) {}

    /// `fx_after()`: effects after the event pass.
    fn fx_after(&self, p: &PictureCtx, fx: &mut Fx) {}

    /// Whether it shatters at its K.O. (it lost): the 24 glass shards and its own parts ([`Look::shards`]). A look
    /// that answers `false` has no parts at all and draws its own K.O. from its tail (its `state` in
    /// [`Phase::Tail`], where the ring has it shattered and unseen until the glide home).
    fn shatters(&self) -> bool {
        true
    }

    /// Whether it rains its own confetti when it wins: then the arena leaves out its K.O. confetti (its paper only,
    /// not its streamers or its other bursts) and the look draws the confetti itself.
    fn own_confetti(&self) -> bool {
        false
    }

    /// Whether it draws the K.O. itself when it wins: then the loser does not shatter (no glass, none of its parts, no
    /// spray and no burst of its colour), and this look shows the loser's end from its own [`Look::state`] in
    /// [`Phase::Tail`], where the ring has the loser shattered and unseen until the glide home.
    fn takes_ko(&self) -> bool {
        false
    }

    /// Whether fighter `k`'s instrument is squeezed as its ball is (`st.sx`, `st.sy`). Otherwise it keeps its shape
    /// and sticks out of a ball that is squashed flat or pressed thin.
    fn squeezes_sprite(&self, _p: &PictureCtx, _k: usize, _st: &BallState, _t: f64) -> bool {
        false
    }

    /// `ko_fx(pos)`: its K.O. spray (it lost): particles from where it shattered.
    fn ko_fx(&self, p: &PictureCtx, fx: &mut Fx, pos: V3) {
        // self.P.PA.emit(self.P.T_KO, pos, 'sparks', n=30, spread=180, speed=(0.8, 2.2))
        fx.pa.emit(
            p.t_ko,
            pos,
            "sparks",
            &Emit {
                n: Some(30),
                spread: Some(180.0),
                speed: Some((0.8, 2.2)),
                ..Emit::default()
            },
        );
    }

    /// `fx_end()`: effects after the K.O.'s.
    fn fx_end(&self, p: &PictureCtx, fx: &mut Fx) {}

    /// `light(L, t)`: its own point lights in the scene's lights at `t`, after the attack flares.
    fn light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {}

    // ------------------------------------------------------------ the canvas (per pixel)
    /// `shadows(st, spot)`: extra casters right after its ball (its weapon), as polygons in the canvas grid's
    /// frame (world x and z).
    fn shadows(&self, p: &PictureCtx, st: &BallState, spot: V3) -> Vec<Vec<(f64, f64)>> {
        Vec::new()
    }

    /// Opt-in: whether ball `kk` throws no shadow of its own on the canvas, because this look carries it high above something that
    /// throws one. HARP: its ball on the seal's nose.
    fn shadeless(&self, p: &PictureCtx, kk: usize, st: &BallState) -> bool {
        false
    }

    /// `shadows_free(F, spot)`: extra casters after both balls (things it left on the canvas).
    fn shadows_free(&self, p: &PictureCtx, f: &FrameCtx<'_>, spot: V3) -> Vec<Vec<(f64, f64)>> {
        Vec::new()
    }

    /// `canvas_first(Ic, C)`: light under both fighters' decals. Opt-in in Python (`hasattr`); the default here
    /// changes nothing, which is the same.
    fn canvas_first(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {}

    /// `canvas(Ic, C)`: canvas light decals; `ic` holds the light of each canvas pixel.
    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {}

    /// `canvas_wave(Ic, C, w)`: the canvas band of one of its expanding rings (a row of `RUN['WAVES']`).
    fn canvas_wave(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, w: &Wave) {}

    /// `canvas_after(Ic, C)`: decals after the rings (a slam's darkening).
    fn canvas_after(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {}

    /// `canvas_overlay(F, arr)`: lines drawn on the lit canvas before the back ropes. `arr` is the `float32`
    /// picture.
    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {}

    // ------------------------------------------------------------ the painter pass, effects over the ring
    /// `items_ball(F, st)`: `[(depth, payload)]` drawn in the painter pass, queued right after its ball.
    fn items_ball(&self, p: &PictureCtx, f: &FrameCtx<'_>, st: &BallState) -> Vec<(f64, Payload)> {
        Vec::new()
    }

    /// `items_free(F)`: `[(depth, payload)]` queued after both balls (its things on the canvas).
    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        Vec::new()
    }

    /// `draw_item(F, payload)`: draws one of its painter items into `fr` (Python's `F.fr`).
    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {}

    /// `over_ring(F, arr, depth)`: its effects over the ring, after the front ropes. `arr` and `depth` are the
    /// `float32` buffers taken from `fr`; a look that draws through `fr` sets them into it first and takes them
    /// back after, as the Python does.
    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {}

    /// `draw_shard(arr, cam, kind, p, rot, size, curl)`: one of its shatter parts (a kind from
    /// [`Look::shards`]); `pos` is `(x, y, z)`: ring-frame x, height, ring-frame z.
    #[allow(clippy::too_many_arguments)] // the Python signature
    fn draw_shard(
        &self,
        p: &PictureCtx,
        arr: &mut Img<f32>,
        cam: &Cam,
        kind: &str,
        pos: V3,
        rot: f64,
        size: f64,
        curl: f64,
    ) {
    }

    // ------------------------------------------------------------ lens, glows, post
    /// `shimmer(img, cam, t, w)`: heat shimmer for one of its rings (a row of `RUN['WAVES']`).
    fn shimmer(&self, p: &PictureCtx, img: &mut Pic, cam: &Cam, t: f64, w: &Wave) {}

    /// `shimmer_after(img, cam, t)`.
    fn shimmer_after(&self, p: &PictureCtx, img: &mut Pic, cam: &Cam, t: f64) {}

    /// `glows(F, drawn)`: its own glows (`F.fr.glow`).
    fn glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, drawn: &[DrawnBall]) {}

    /// `fringe(e)`: does this hit of its get chromatic fringing?
    fn fringe(&self, p: &PictureCtx, e: &Event) -> bool {
        has(self.fringe_hits(), how(e))
    }

    /// `fringe_size(e)`: `(radius px, shift px)` of the fringe on one of its fringed hits.
    fn fringe_size(&self, p: &PictureCtx, e: &Event) -> (f64, f64) {
        (26.0, 2.5)
    }

    /// `after_grade(img, F, drawn)`: crisp overlays after the grade.
    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {}

    // ------------------------------------------------------------ checks
    /// `focus_points(t, st)`: `[(world point, label)]` of its subject parts that must stay in focus at `t`.
    fn focus_points(&self, p: &PictureCtx, t: f64, st: &BallState) -> Vec<(V3, String)> {
        Vec::new()
    }

    // ------------------------------------------------------------ the older looks' opt-ins (milestone 4)
    // A layer of an older episode that no hook above can express has one named opt-in here, and the same one in
    // Python as a run-time patch of `kit/picture.py` (`tools/studio_export/older/picture_patches.py`). Each default
    // changes nothing, so a look that does not implement it draws exactly what it drew before (the kit calls the
    // hook only on a look that has it, `hasattr`; the defaults here make calling every look the same thing).
    // Every look's opt-in is called (both sides, in `LOOKS` order) unless the method says otherwise.

    // ------------------------------------------------------------ the bold effects (2026-11-24)
    // Read only when the fight file asks for the bold effects (`PictureCtx::bold`); see [`crate::bold`].

    /// The statuses this look's fighter has put on a ball (or on itself) at `t`, for the shared status marks
    /// (S12): stunned, pinned, slowed, silenced, out of tune. The engine's own slow is marked without this.
    fn bold_status(&self, p: &PictureCtx, t: f64) -> Vec<crate::bold::Status> {
        Vec::new()
    }

    /// How big one of its hits pops (S4): `by_damage` is the size its damage gives; `None` for a hit that
    /// should not pop at all (a tick of something that burns or drains).
    fn bold_hit_size(
        &self,
        p: &PictureCtx,
        e: &Event,
        by_damage: crate::bold::HitSize,
    ) -> Option<crate::bold::HitSize> {
        Some(by_damage)
    }

    /// What it does to its own side banner (N4) this frame, `u` seconds after the ribbon of the move `name`
    /// started in: `None` (the default) leaves the banner as every fighter's is.
    fn bold_banner(&self, p: &PictureCtx, name: &str, u: f64) -> Option<crate::bold::BannerPlay> {
        None
    }

    /// Opt-in: seconds its own side banner (N4) for the move `name` waits after the move has started before it comes
    /// in; 0 (the default) is with the move. BASS TROMBONE: LAST LAUGH! is only said once the hand has come down.
    fn bold_banner_wait(&self, p: &PictureCtx, name: &str) -> f64 {
        0.0
    }

    /// Opt-in: the words of its own side banner (N4) for the move `name` stand either side of something in the picture: `None` (the
    /// default) is one run of words. PIANO: its red key is in the middle of RIGHT NOTE.
    fn bold_banner_parted(&self, p: &PictureCtx, name: &str) -> Option<crate::bold::BannerParted> {
        None
    }

    /// Opt-in: side banners (N4) for a move that is no special, `(from, to, name)`: none by default. BASS DRUM: KICK DRUM, its standard
    /// attack, is named once, at the first kick.
    fn bold_banners_more(&self, p: &PictureCtx) -> Vec<(f64, f64, String)> {
        Vec::new()
    }

    /// Opt-in: the name its own hit `e` shows over its number, as HN2 names a rope slam (a name wins over ROPE
    /// SLAM when the two land together). SOPRILLO SAX: 33 CENTIMETRES' tally, which throws the enemy into a rope.
    fn hit_name(&self, p: &PictureCtx, e: &Event) -> Option<&'static str> {
        None
    }

    /// Opt-in: drawn over its own name on the fight HUD, whose first letter's corner is `at`. BASS RECORDER: the REC in its name
    /// is red while it records.
    fn hud_name(&self, p: &PictureCtx, img: &mut Img<u8>, at: (i32, i32), t: f64) {}

    /// Opt-in: letters of its own name that are lit in a colour of their own on the Main Event's sign, whose letters are not
    /// the HUD's: from, to, and the colour. What [`Look::hud_name`] draws on every other HUD.
    fn hud_name_lit(&self, p: &PictureCtx, t: f64) -> Option<(usize, usize, [u8; 3])> {
        None
    }

    /// Opt-in: drawn over its own side banner (N4) on the finished bytes, after the ribbon and its dot and before
    /// the move's name. SOPRILLO SAX: a live wire drawn round the ribbon.
    fn bold_banner_over(&self, p: &PictureCtx, img: &mut Img<u8>, at: &crate::bold::BannerAt<'_>) {}

    /// Opt-in `canvas_albedo(alb, C)`: the canvas albedo of every canvas pixel (`float64`), after `S.canvas_albedo`
    /// and before the fading marks. TURNTABLES: the record that turns under the ring.
    fn canvas_albedo(&self, p: &PictureCtx, alb: &mut [V3], c: &CanvasCtx<'_>) {}

    /// Opt-in `canvas_paint(col, Ic, C)`: the lit canvas colour (`alb * Ic`, `float64`) of every canvas pixel, before
    /// it is dithered; `ic` is the light it was lit by. BAGPIPES: WAR CRY's tartan ring.
    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}

    /// Opt-in (Studio): whether the look's paint hides the canvas under it at all (a sheet of paper laid over the
    /// whole floor, not light on it), so an arena's bright floor marks are not dimmed round it as round a glow.
    fn canvas_hidden(&self, p: &PictureCtx, c: &CanvasCtx<'_>) -> bool {
        false
    }

    /// Opt-in (Studio): whether a splinter of the loser's at `at` (in the world) is not drawn at `t`, because this look
    /// has put something over the ring that hides it.
    fn hides_shard(&self, p: &PictureCtx, cam: &Cam, at: V3, t: f64) -> bool {
        false
    }

    /// Opt-in (Studio): whether its shatter parts pass behind the winner's ball and lie behind it. The usual splinters are
    /// small enough to go over it; bars and tubes are not. VIBRAPHONE.
    fn shards_behind(&self) -> bool {
        false
    }

    /// Opt-in `ball_tint(kk, st, t, col)`: ball `kk`'s colour, as its glass mix and its rim read it. Returns the
    /// colour. VIOLA: VIOLA JOKE's frozen ball.
    fn ball_tint(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, col: V3) -> V3 {
        col
    }

    /// Opt-in `ball_glass(kk, st, t, inner, geo)`: ball `kk`'s inner glass at one pixel of its inside (`float64`),
    /// after the sink's darkening and before it is laid on the frame. Python hands the whole patch (`geo` holds `dx`,
    /// `dy`, `nz`, `band`, `inside`) and uses only the inside; a look whose arithmetic is per pixel (every numpy
    /// expression of the episodes is) is the same called pixel by pixel. BAGPIPES: the bag's tartan stretched over
    /// the swollen ball.
    fn ball_glass(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, px: &GlassPx, inner: &mut V3) {}

    /// Opt-in `ball_lit(kk, st, t, lit)`: a change to ball `kk`'s lit instrument sprite, applied after its own
    /// look's tint ([`BallSprite::tint`]) and before the sink, or `None` (the default: nothing). Like the tint it
    /// works on the `float32` picture, so under a numpy-scalar glow (`BallState::glow_np`) the `float64` product is
    /// rounded to `float32` before it, as for a tint. VIOLA: the frozen instrument greyed.
    fn ball_lit<'a>(&'a self, p: &'a PictureCtx, kk: usize, st: &BallState, t: f64) -> Option<Tint<'a>> {
        None
    }

    /// Opt-in `ball_after_sprite(kk, st, t, arr, s, rp)`: draws on the `float32` frame after ball `kk`'s sprite and
    /// before its rim, edge and highlight; `s` is the ball's centre on the screen (after a squash) and `rp` its
    /// radius in pixels. BARI SAX: the harness's straps and ring.
    #[allow(clippy::too_many_arguments)] // the Python signature
    fn ball_after_sprite(
        &self,
        p: &PictureCtx,
        kk: usize,
        st: &BallState,
        t: f64,
        arr: &mut Img<f32>,
        s: (f64, f64),
        rp: f64,
    ) {
    }

    /// Opt-in `ball_late(kk, F, st)`: whether ball `kk` is drawn late: after the front ropes and post and before
    /// [`Look::over_ring`], with its own look's [`Look::items_ball`], instead of in the painter pass. Any look may
    /// say so (the looks are asked in order until one does). BARI SAX: swung up over a front rope.
    fn ball_late(&self, p: &PictureCtx, kk: usize, f: &FrameCtx<'_>, st: &BallState) -> bool {
        false
    }

    /// Opt-in `rope_press(s, y, t, P, yy)`: the heights of the points of one rope (side `s`, height `y`) at `t`:
    /// `yy` holds `y - sag` on entry; `pts` are the points' ring-frame `[x, z]` before the rope's give. BARI SAX: the
    /// ropes pressed down under the swing.
    fn rope_press(&self, p: &PictureCtx, s: usize, y: f64, t: f64, pts: &[[f64; 2]], yy: &mut [f64]) {}

    /// Opt-in `rope_give(s, y, t, u, disp)`: more give on one rope (side `s`, height `y`) at `t`: `disp` holds the
    /// outward push (ring units) of each point at `u` (0..1 along the side) from the hits and the waves, before the
    /// bass thud. SOPRILLO SAX: the rope pulled back into a slingshot.
    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {}

    /// Opt-in `rope_events()`: more rope events, added to `ROPE_EV` once the picture is built (after the effects)
    /// and sorted with the recording's as Python sorts the tuples. BARI SAX: a pressed rope springing back.
    fn rope_events(&self, p: &PictureCtx) -> Vec<RopeEv> {
        Vec::new()
    }

    /// Opt-in: the ring is in two halves at `t`, torn from one side post to the other: how many pixels its far half is
    /// drawn higher and its near half lower. The look tears what is there when the painter begins (floor, back ropes)
    /// itself; the frame puts what comes after that where it belongs: the front ropes and the front post go down with
    /// the near half, and each half has its own two side posts. ELECTRIC: GUITAR SMASH.
    fn ring_split(&self, p: &PictureCtx, t: f64) -> Option<(f64, f64)> {
        None
    }

    /// Opt-in: whether ball `kk` casts no shadow of the engine's at `t` ([`Look::shadeless`] by the clock).
    fn shadow_off(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        false
    }

    /// Opt-in `after_post(img, F, drawn)`: the frame in bytes after the post effects, before the count-in; what it
    /// notes goes to the frame's draw log (`ui._note`). TURNTABLES: the VHS rewind and its glyph; VIOLA: the rests.
    fn after_post(&self, p: &PictureCtx, img: &mut Img<u8>, log: &mut DrawLog, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {}

    /// Opt-in: the frame's pixels (`y * W + x`) where this fighter's own body stands in front of the bold look's HP
    /// rings, which are drawn after everything else: the rings pass behind these. `depth` is the finished picture's
    /// depth, so what something nearer covers can be left out. SARRUSOPHONE: the T. rex round its ball.
    fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        Vec::new()
    }

    /// Opt-in: the name its bar shows at `t` instead of its own. SARRUSOPHONE: what it is once it is alive.
    fn hud_alias(&self, p: &PictureCtx, t: f64) -> Option<&'static str> {
        None
    }

    // ------------------------------------------------------------ what a fighter takes off the screen itself
    // TENOR SAX's goose (2026-12-23): letters out of the big words, the other fighter's name and health bar, the
    // numbers over its own ball. Each default changes nothing.

    /// Opt-in: the letter (from 0) that is missing at `t` from a big word of the show, `FIGHT!` or `K.O.`; the others
    /// stay where they are. TENOR SAX: the goose has it.
    fn word_gap(&self, p: &PictureCtx, word: &str, t: f64) -> Option<usize> {
        None
    }

    /// Opt-in: draws a part of the OTHER fighter's side of the fight HUD itself, right when it is due: true, and
    /// nothing else is drawn there. (The ability list comes over it, the bold effects' jolts move it.) TENOR SAX: the
    /// name and the bar it has been at.
    fn foe_hud(&self, p: &PictureCtx, img: &mut Img<u8>, part: HudPart, at: &HudSide<'_>, t: f64) -> bool {
        false
    }

    /// Opt-in: the other fighter's health bar is not in its place at `t`, so the bold effects crack and break nothing
    /// there. TENOR SAX: the goose has pulled it off.
    fn foe_bar_off(&self, p: &PictureCtx, t: f64) -> bool {
        false
    }

    /// Opt-in: when the number over its own ball whose first hit landed at `t0` is gone at once: until then it shows at
    /// full strength, from then on not at all. `None`: it fades as every number does. TENOR SAX: it falls to the floor.
    fn ends_number(&self, p: &PictureCtx, t0: f64) -> Option<f64> {
        None
    }

    /// Opt-in: the frame in bytes with the count-in, the HUD and the captions on it, before the VS card. TENOR SAX: the
    /// goose's neck, over the words and the score board.
    fn over_ui(&self, p: &PictureCtx, img: &mut Img<u8>, log: &mut DrawLog, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {}

    /// Opt-in: the finished frame with the VS card on it. ACCORDION: it folds the other fighter's half of the card.
    fn over_title(&self, p: &PictureCtx, img: &mut Img<u8>, t: f64) {}

    // ------------------------------------------------------------ VIOLA's opt-ins (plan m4 Task 11)
    // Three more of #42's layers no hook above can express (`picture_patches.py`, its VIOLA section). Each default
    // changes nothing.

    /// Opt-in `crowd_laugh(t)`: the crowd's laugh at `t` (0..1), or `None` (the default: a look without the
    /// opt-in). The crowd takes the largest of the looks' laughs (from 0): heads bob, bodies rock and lean, brighter,
    /// every third one's arms up. VIOLA: VIOLA JOKE's laugh.
    fn crowd_laugh(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        None
    }

    /// Opt-in `numbers_low()`: the numbers of the blows it lands stand beside the ball at its own height, not over it
    /// (default `false`). For a look that puts something on top of the enemy's ball. The reworked CELLO: the fruit.
    fn numbers_low(&self, p: &PictureCtx) -> bool {
        false
    }

    /// Opt-in `crowd_bow(t)`: how deep the whole crowd bows at `t` (0..1), and stays down, or `None` (the default). The
    /// reworked CELLO: TAKE A BOW.
    fn crowd_bow(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        None
    }

    /// Opt-in `crowd_wave(t, at)`: how far up whoever sits at `at` (on the picture) is at `t`, in pixels, and how much more
    /// light falls on them (0: none), for a crowd that does the wave; `None`: they do as they like. The reworked UKULELE.
    fn crowd_wave(&self, p: &PictureCtx, t: f64, at: (f64, f64)) -> Option<(f64, f64)> {
        None
    }

    /// Opt-in `tip(t)`: how the whole picture is tipped at `t`, the ring with it ([`Tip`]), or `None` (the default). The
    /// reworked UKULELE: the ring is a surfboard.
    fn tip(&self, p: &PictureCtx, t: f64) -> Option<Tip> {
        None
    }

    /// (the Main Event) What the look's farthest items (those at the depth `f64::MAX`) paint hangs behind the health signs,
    /// but for what is within this circle: its middle and its radius, in pixels. `None` (the default): all of it is before
    /// them. For what hangs there the whole fight long: it would hide the fighters' health.
    fn before_signs(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Option<((f64, f64), f64)> {
        None
    }

    /// (the Main Event and its remaster) From when on its ending is played where the cloth with the question hangs, in seconds
    /// of the video: the cloth is rolled up then, not only when the fighters go back, if the question has hung there for three seconds. The reworked
    /// PIANO, whose last key stands there.
    fn needs_the_back(&self) -> Option<f64> {
        None
    }

    /// Whether what [`Look::canvas_overlay`] paints beyond the ring belongs to the arena (umbrellas over the crowd): it is then
    /// behind the Main Event's health signs, not before them.
    fn paints_hall(&self) -> bool {
        false
    }

    /// Opt-in `behind_ring(F, arr)`: draws over the arena and its floor before the ring itself is drawn, on the `float32`
    /// frame. The reworked UKULELE: a sea all round.
    fn behind_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {}

    /// Whether [`Look::behind_ring`] draws anything at `t` (the frame is handed over only then), and how much of what the
    /// arena has in the air is gone with it, 0 to 1: its beams, its smoke, what hangs from its ceiling.
    fn away(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        None
    }

    /// Opt-in `flash_hit(e)`: whether this hit of its sets off the crowd's flashbulbs, instead of the
    /// [`Look::flash_hits`] test, or `None` (the default: that test). VIOLA: only VIOLA JOKE's note (`e[8] == 2`).
    fn flash_hit(&self, e: &Event) -> Option<bool> {
        None
    }

    /// Opt-in `spark_events`: more event kinds that throw the default spark spray (a `wall` event's), added to the
    /// kinds the sparks read (every look's, in order). VIOLA: `crushed`, a dart flattened by a rolling note.
    fn spark_events(&self) -> &[&str] {
        &[]
    }
    /// Opt-in `ball_under(kk, st, t, arr, cam)`: draws on the `float32` frame ball `kk` is about to be drawn into,
    /// right before it (every look in order, at the top of `draw_ball`): no 8-bit round trip between, as an
    /// [`Look::items_ball`] item has. BARI SAX: the swing's smear and coral trail under the ball.
    #[allow(clippy::too_many_arguments)] // the Python signature
    fn ball_under(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, arr: &mut Img<f32>, cam: &Cam) {}

    /// Opt-in `ability_hold(slot)`: how long its own HUD row `slot` stays lit after a use, in seconds, or `None` for
    /// the kit's `_hold`. BARI SAX: SKANK for its beats, CABLE SNAP until the crash.
    fn ability_hold(&self, p: &PictureCtx, slot: &str) -> Option<f64> {
        None
    }

    /// Opt-in `shake_more(e)`: more camera jolts `(t, px)` for one of its events, besides [`Look::shake`] (the
    /// shake keeps the strongest live jolt, so their order does not matter). BARI SAX: the crash's second jolt.
    fn shake_more(&self, p: &PictureCtx, e: &Event) -> Vec<(f64, f64)> {
        Vec::new()
    }
}

/// One pixel of a ball's inside for [`Look::ball_glass`]: Python's `geo` there (`dx`, `dy` the pixel's offset from the
/// centre in radii, after a squash; `nz` the sphere's depth; `band` the dithered light band) and the pixel itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassPx {
    /// The screen column.
    pub x: usize,
    /// The screen row.
    pub y: usize,
    pub dx: f64,
    pub dy: f64,
    pub nz: f64,
    pub band: f64,
}

/// Every default, as the Python base class: the bare ball.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DefaultLook;

impl Look for DefaultLook {}
