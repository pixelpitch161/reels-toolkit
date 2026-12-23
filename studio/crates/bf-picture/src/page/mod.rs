//! Bar Fight's picture (`docs/studio/2026-12-17-bar-fight-design.md` section 6): the page of music the match is fought
//! on, seen through the follow cam. One [`BarPicture`] is one match's video, built from its record
//! ([`bf_barfight::Match`], played with `run(.., true)` so its traces keep their paths) and its art ([`BarArt`]); a
//! frame is a pure function of its number, so frames render in any order and on any number of threads.
//!
//! - [`paper`]: the page as printed (paper, staves, clefs, and the cover it is given, in ink), drawn once at twice the
//!   page's size and sampled through the camera. A video's page is printed bare: its cover stands on it in relief, on
//!   the lit page and on the mini-map both. The desk's Page row prints the cover.
//! - [`preview`]: the empty page, before the first turn, for the desk's Page row.
//! - [`camera`]: the follow cam's plan ([`cam_plan`], [`cam_at`]) and the hit stop ([`picture_time`]).
//! - [`looks`]: how each fighter's shots look ([`shot_look`]) and the ink they and everything on the page are drawn in.
//! - `bites`: the bites shots take out of the page, each a chipped hole in the ink with the paper round it scorched and,
//!   while it is fresh, an ember on its rim in the shooter's colour.
//! - `shots`, `balls` and `specials`: what lives on the page, drawn over it at the picture's time: the bites and the
//!   cover the shots write, the shots in flight, the balls (never drawn under a floor of 14 pixels round, so a wide
//!   view still shows their instruments) with their rings, pops and states, and each special's own sight, its marks
//!   and its banner.
//! - [`strike`]: how a fighter's own show draws its attacks, in place of what `shots` and `specials` draw by form.
//! - `shatter`: the glass of every popped ball, Boxing's K.O. shatter seen from straight above, flying from its pop and
//!   lying on the page from then on, and the K.O.'s light.
//! - `relief`: the cover in relief at the picture's time (printed, bitten, written and the popped balls' rests), the
//!   ink the lit page stands up, bevels and casts shadows from.
//! - `mood` and `lit`: the light the page is drawn in ([`Mood`], [`MOOD`]) and the lit page: one frame's world, lit
//!   per pixel with the desk round it and the floating balls' shadows close under them.
//! - `world`: the Boxing look kit ([`crate::boxlook`]) draws the frame: the lit page as its backdrop, every ball one of
//!   its glass balls with the fighter's instrument in it, what lives on the page over them, then Boxing's glows, bloom,
//!   grade, vignette and scrim ([`BarPicture::lit`]), all seen through the kit's view of the follow cam
//!   ([`BarPicture::kit_view`]).
//!
//! A frame maps the page to the screen as `sx = (x - cx) * z + 180`, `sy = (y - cy) * z + 320`
//! ([`camera::to_screen`]), the camera looking at the page point (`cx`, `cy`) with the zoom `z`: 0.5 shows the whole
//! page, the desk above and below it. Everything on the page is drawn on the picture's time, which the hit stop holds
//! still for a sixteenth note on each turn's first hit; the music never stops for it.
//!
//! What lives on the page (balls, bites, shots, specials) is drawn over this on the picture's time; what sits on the
//! screen over it all is drawn on the video's time ([`BarPicture::screen`]):
//!
//! - `hud`: the top bar, the beat dots, the damage numbers and the K.O. number.
//! - `minimap`: the whole page small in a bottom corner, lit by the frame's own light, with the camera's view, while
//!   the camera is zoomed in and nothing it frames, nor anything a turn puts on its own side, is under the map.
//! - `skin`: how the screen's parts are drawn: the ink panels, the bars, the pills, the pips and the light round them.
//! - `cards`: the line-up card the video opens on (its cover) and comes back to at the end, so the last frame meets
//!   the first, and the winner card from the victory until then.
//!
//! [`shot_pos`] says where a shot's head is at a time, for the camera and the shots.

use std::sync::Arc;

use bf_barfight::kit::{self, Form, Landing};
use bf_barfight::shot::Trace;
use bf_barfight::{Match, Play, Side, Turn, flight};
use bf_core::grid::Grid;

use crate::boxlook::{BallArt, Kit, KitError, Shatter, View};
use crate::camera::V3;
use crate::config::DUR;
#[cfg(test)]
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::ui::DrawLog;

mod balls;
mod bites;
pub mod camera;
mod cards;
mod hud;
mod lit;
pub mod looks;
mod minimap;
mod mood;
pub mod paper;
pub mod preview;
mod relief;
mod shatter;
mod shots;
mod skin;
mod specials;
pub mod strike;
mod world;

#[cfg(test)]
mod look_tests;
#[cfg(test)]
mod tests;

pub use self::camera::{CamKey, cam_at, cam_plan, picture_time};
pub use self::cards::OpeningTimes;
pub use self::looks::{Glyph, ShotLook, Trail, shot_look};
pub use self::mood::{MOOD, MOOD_A, MOOD_B, Mood};
pub use self::paper::{DESK, INK, PAPER};

/// A requested fight's hooks as the cards draw them: who asked for the fight, their comment and their pick, and what
/// the K.O. says to them (CALLED IT or NOT TODAY). They are boxing's opening hooks, made the same way from the fight
/// file's opening ([`OpeningFx::new`](crate::bold::opening::OpeningFx::new)), so both games read a request alike.
pub type RequestArt = crate::bold::opening::OpeningFx;

/// What a Bar Fight's picture draws its fighters with: side A's first, then side B's in each pair.
#[derive(Clone, Debug, PartialEq)]
pub struct BarArt {
    /// The fighters' names as the video writes them.
    pub names: [String; 2],
    /// Each side's colour: its balls', its shots' and its bars'.
    pub colors: [[u8; 3]; 2],
    /// Each side's dark colour.
    pub darks: [[u8; 3]; 2],
    /// Each side's ball, drawn ready at every radius the page shows it at.
    pub sprites: [BallSprites; 2],
    /// The size of the damage numbers, as a share of their own size (the fight file's `picture.number_size`).
    pub number_size: f64,
    /// The request's hooks, for a fight someone asked for.
    pub request: Option<RequestArt>,
    /// When the music plays the opening bar's notes, as it plays them through the band's swing; `None` for the straight
    /// times ([`OpeningTimes::straight`]). The line-up card shows each ball's note and VS as they sound.
    pub opening: Option<OpeningTimes>,
    /// Frames a second: 30, or 60 for a smoother video.
    pub fps: u32,
    /// The light the page is drawn in ([`MOOD`] for every Bar Fight).
    pub mood: Mood,
    /// How each side's attacks are drawn ([`strike`]); [`strike::Shows::NONE`] draws both by their shots' forms.
    pub shows: strike::Shows,
}

/// A side's ball drawn ready at every whole radius from [`BallSprites::MIN_R`] to [`BallSprites::MAX_R`] pixels (the
/// page shows a ball at its radius, 22, times the zoom, but never under 14 pixels round): RGBA squares of odd side with
/// the ball's middle on the middle pixel, as `sprite::render_sprite` makes them (side `2 r + 7`). A pixel belongs to
/// the ball where its alpha is 255.
#[derive(Clone, Debug, PartialEq)]
pub struct BallSprites {
    /// The sprite of radius `MIN_R + k` at `k`.
    by_radius: Vec<Img<u8>>,
}

impl BallSprites {
    /// The smallest radius drawn.
    pub const MIN_R: u32 = 8;
    /// The largest radius drawn.
    pub const MAX_R: u32 = 48;

    /// The sprites `draw(r)` makes for every radius from [`BallSprites::MIN_R`] to [`BallSprites::MAX_R`].
    ///
    /// # Panics
    /// Where a sprite is not an RGBA square of odd side.
    pub fn new(mut draw: impl FnMut(u32) -> Img<u8>) -> BallSprites {
        let by_radius = (Self::MIN_R..=Self::MAX_R)
            .map(|r| {
                let s = draw(r);
                assert!(
                    s.c == 4 && s.w == s.h && s.w % 2 == 1,
                    "the sprite of radius {r} is {} x {} x {}, not an RGBA square of odd side",
                    s.w,
                    s.h,
                    s.c
                );
                s
            })
            .collect();
        BallSprites { by_radius }
    }

    /// A flat disc of `color` at every radius, for tests: no 3D model needed. Each sprite is `2 r + 7` on a side,
    /// alpha 255 on the pixels whose middles lie within `r` of the middle pixel's middle and all 0 elsewhere.
    pub fn plain(color: [u8; 3]) -> BallSprites {
        BallSprites::new(|r| {
            let side = 2 * r as usize + 7;
            let mid = f64::from(r) + 3.5;
            let mut s = Img::new(side, side, 4);
            for y in 0..side {
                for x in 0..side {
                    let (dx, dy) = (x as f64 + 0.5 - mid, y as f64 + 0.5 - mid);
                    if dx * dx + dy * dy <= f64::from(r * r) {
                        let [cr, cg, cb] = color;
                        s.px_mut(x, y).copy_from_slice(&[cr, cg, cb, 255]);
                    }
                }
            }
            s
        })
    }

    /// The sprite of radius `r`, which counts as the nearer end of the range outside it.
    pub fn at(&self, r: u32) -> &Img<u8> {
        let k = r.clamp(Self::MIN_R, Self::MAX_R) - Self::MIN_R;
        &self.by_radius[k as usize]
    }
}

/// A Bar Fight's video: the match, its art, the follow cam's keys, the page, the screen and the Boxing look kit its
/// frames are drawn through, each made once.
pub struct BarPicture {
    m: Arc<Match>,
    art: BarArt,
    keys: Vec<CamKey>,
    paper: paper::Paper,
    scene: Scene,
    screen: Screen,
    /// The kit: the page as its floor, the fighters' glass balls, the music's beat.
    kit: Kit,
    nf: usize,
}

/// What the page's frames draw from, worked out from the record once.
pub(crate) struct Scene {
    /// Each turn's ways, when their heads leave ([`leaves`]), in the order of its traces.
    ways: Vec<Vec<Leaves>>,
    /// Each side's shot.
    looks: [ShotLook; 2],
    /// The bites the shots took out of the page.
    bites: bites::Bites,
    /// The bites and the cover the shots wrote, in the order the engine applies them.
    page: shots::Page,
    /// The cover in relief: printed, bitten, written and the rests.
    relief: relief::Relief,
    /// The balls' pops and states.
    lives: balls::Lives,
    /// Each popped ball's glass: the ball, when it popped and its shatter's flight ([`shatter::of_pops`]).
    shatters: Vec<(usize, f64, Shatter)>,
}

/// What the screen over the page draws from, worked out from the record once.
pub(crate) struct Screen {
    /// When its parts come and go.
    times: cards::Times,
    hud: hud::Hud,
    cards: cards::Cards,
    map: minimap::MiniMap,
    /// How much of the mini-map the camera lets show.
    fade: minimap::Fade,
}

impl BarPicture {
    /// The video of the match `m` drawn with `art`, its balls the kit's glass balls in `balls` (side A's art, then side
    /// B's): the follow cam planned, the page printed and the kit made, once. The kit's grid is the match's tempo at
    /// the art's frames a second.
    ///
    /// # Errors
    /// What the kit refuses ([`Kit::new`]): a ball art whose model has no faces.
    pub fn new(m: Arc<Match>, art: BarArt, balls: [BallArt; 2]) -> Result<BarPicture, KitError> {
        let fps = art.fps.max(1);
        let kit = Kit::new(
            world::FLOOR,
            Grid::new(m.clock.bpm).at_fps(fps),
            Vec::from(balls),
            world::bar_kit_options(),
        )?;
        let (keys, frames) = camera::framed_plan(&m);
        // printed bare: the cover stands on it in relief
        let paper = paper::Paper::new(m.seed, &[]);
        let bites = bites::Bites::new(&m);
        let lives = balls::Lives::new(&m);
        let scene = Scene {
            ways: m.turns.iter().map(|turn| leaves(&m, turn)).collect(),
            looks: m.names.each_ref().map(|name| shot_look(name)),
            page: shots::Page::new(&m, &bites),
            relief: relief::Relief::new(&m, &bites),
            bites,
            shatters: shatter::of_pops(&m, &lives, kit.floor()),
            lives,
        };
        let times = cards::Times::new(&m);
        let screen = Screen {
            hud: hud::Hud::new(&m, times.winner.map_or(f64::INFINITY, |w| w.0)),
            cards: cards::Cards::new(&m, &art, &keys),
            map: minimap::MiniMap::new(&paper),
            fade: minimap::Fade::new(&m, &keys, &frames),
            times,
        };
        Ok(BarPicture {
            nf: (f64::from(fps) * DUR) as usize,
            m,
            art,
            keys,
            paper,
            scene,
            screen,
            kit,
        })
    }

    /// The match it draws.
    pub fn record(&self) -> &Match {
        &self.m
    }

    /// What it draws the fighters with.
    pub fn art(&self) -> &BarArt {
        &self.art
    }

    /// The follow cam's keys ([`cam_plan`]), on the picture's time.
    pub fn cam_keys(&self) -> &[CamKey] {
        &self.keys
    }

    /// The number of frames of the video: 61 s of them, 1,830 at 30 fps (3,660 at 60).
    pub fn nf(&self) -> usize {
        self.nf
    }

    /// Frames a second.
    pub fn fps(&self) -> u32 {
        self.art.fps.max(1)
    }

    /// Where the camera looks at the video's time `t`, as (`cx`, `cy`, `z`): its keys at that time. The camera runs on
    /// the video's time, so its punch in on a hit eases in while the hit stop holds the picture ([`picture_time`]).
    pub fn camera(&self, t: f64) -> (f64, f64, f64) {
        cam_at(&self.keys, t)
    }

    /// The picture's time at the video's time `t`: [`picture_time`]; and where shows draw the strikes, the picture
    /// catches up after a hit stop over the next sixteenth, at twice its pace, instead of jumping past what a blow does
    /// first.
    fn clock(&self, t: f64) -> f64 {
        let p = picture_time(&self.m, t);
        if self.art.shows.blank() {
            return p;
        }
        let stop = self.m.clock.bar / 16.0;
        (self.m.turns.iter())
            .find(|turn| t >= turn.t_one + stop && t < turn.t_one + 2.0 * stop && camera::lands(turn))
            .map_or(p, |turn| turn.t_one + 2.0 * (t - turn.t_one - stop))
    }

    /// The kit's view through the follow cam's `view` (`cx`, `cy`, `z`): its straight-down orthographic view on the
    /// page point (`cx`, `cy`) at `z` screen pixels a page unit ([`Kit::ortho_view`]), so a page point at any height is
    /// on the screen where [`camera::to_screen`] puts it, and a ball's radius is its own times `z`.
    pub fn kit_view(&self, view: (f64, f64, f64)) -> View {
        self.kit.ortho_view((view.0, view.1), view.2, (0.0, 0.0))
    }

    /// Frame `f`, 360 x 640: a pure function of `f`. A number at or past [`BarPicture::nf`] gives the last frame.
    pub fn frame(&self, f: usize) -> Rgb8 {
        self.frame_logged(f).0
    }

    /// Frame `f` with its draw log: every word and panel drawn on it, for the safe-zone check. It is the page at the
    /// picture's time ([`picture_time`]) through the camera at the video's time ([`BarPicture::draw`]), with the
    /// screen over it at the video's time ([`BarPicture::screen`]).
    pub fn frame_logged(&self, f: usize) -> (Rgb8, DrawLog) {
        let f = f.min(self.nf - 1);
        self.at(f as f64 / f64::from(self.fps()))
    }

    /// The picture at the video's time `t` with its draw log: the lit page at the picture's time with the cards' parts
    /// of the world at `t` ([`BarPicture::lit`]), and the screen over it.
    pub(crate) fn at(&self, t: f64) -> (Rgb8, DrawLog) {
        let view = self.camera(t);
        let Lit {
            mut img,
            mut log,
            under,
            ..
        } = self.lit(self.clock(t), Some(t), view);
        self.screen(&mut img, &mut log, t, view, under.as_ref());
        (img, log)
    }

    /// The draw log of the picture at the video's time `t` ([`BarPicture::at`]), its banner and its screen drawn over
    /// blank paper: for the tests that read the words of many frames and look at none of them.
    #[cfg(test)]
    pub(crate) fn log_at(&self, t: f64) -> DrawLog {
        let (p, view) = (self.clock(t), self.camera(t));
        let (mut img, mut log) = (Img::filled(W, H, &PAPER), DrawLog::new());
        let under = (self.screen.times.sheet(t) > 0.0).then(|| img.clone());
        specials::banner(&mut img, &mut log, &Draw { pic: self, p, view });
        self.screen(&mut img, &mut log, t, view, under.as_ref());
        log
    }

    /// The screen over the page at the video's time `t`, the camera looking through `view` (its keys' view at `t`): the
    /// top bar and its beat dots, the mini-map as far as the camera lets it show (by its zoom, and clear of what it
    /// frames), over them the damage numbers and the K.O. number, then the winner card, and over all what is written on
    /// the line-up card, the card first covering what went over it as much as it shows (`under`: the frame as the kit
    /// drew it with the card's sheet and balls, [`Lit::under`]).
    pub(crate) fn screen(
        &self,
        img: &mut Rgb8,
        log: &mut DrawLog,
        t: f64,
        view: (f64, f64, f64),
        under: Option<&Rgb8>,
    ) {
        let s = &self.screen;
        let shows = s.times.match_screen(t);
        s.hud.top_bar(img, log, self, t, shows);
        s.hud.dots(img, log, t, shows);
        // the map as much as the match's screen shows, of what the camera lets it
        let map = shows * s.fade.at(t);
        s.map.draw(img, log, self, self.clock(t), view, map);
        s.hud.numbers(img, log, self, t, view);
        s.hud.ko(img, log, t);
        s.cards.winner(img, log, self, t, view);
        s.cards.line_up(img, log, self, t, view, under);
    }

    /// The page as it is at the picture's time `p`, through the camera `view`, with its draw log: the page alone
    /// ([`BarPicture::lit`] with no cards' time).
    #[cfg(test)]
    pub(crate) fn draw(&self, p: f64, view: (f64, f64, f64)) -> (Rgb8, DrawLog) {
        let Lit { img, log, .. } = self.lit(p, None, view);
        (img, log)
    }

    /// The page alone as it is at the video's time `t`, seen through the camera `view` (the page point it looks at and
    /// its zoom), whatever the follow cam does then: for looking at a strike close up.
    pub fn look_at(&self, t: f64, view: (f64, f64, f64)) -> Rgb8 {
        self.lit(self.clock(t), Some(t), view).img
    }

    /// What the fighters' shows ([`strike`]) draw at the video's time `t`, seen through the camera `view`, on a flat page
    /// with nothing else on it, and how many things that is: a few milliseconds' work, for checking a show in all its
    /// frames.
    pub fn strikes_alone(&self, t: f64, view: (f64, f64, f64)) -> (usize, Rgb8) {
        let d = Draw {
            pic: self,
            p: self.clock(t),
            view,
        };
        strike::alone(&lit::World::new(&d, Some(t)))
    }

    /// The page lit as it is at the picture's time `p`, through the camera `view`, with the cards' parts of the world
    /// at the video's time `card_t` (`None` for the page alone), with its draw log, drawn through the kit
    /// ([`world::draw`]), in this order: the bare paper, the bites scorched into it and the marks the specials left on
    /// it, and over them the cover in relief (printed, bitten, written, being written now and the popped balls' rests),
    /// lit by the picture's mood with the desk round it, as dim as a lights-out has the room, and on it the fresh
    /// bites' embers, which it does not dim; the balls popping, the popped balls' glass lying on the page and flying
    /// low over it, and the line-up card's sheet while it shows; the kit's glass balls (those standing on the page,
    /// glowing as they shoot, frosted while frozen and sunk while weakened, dimmed by a lights-out too but less; and
    /// the card's); the glass flying higher than they stand; then the sight of each turn's special still on the page
    /// (the turn now, and the one before while its shots end), what the balls wear over their glass, and each such
    /// turn's target ring, its shots and its hits' sparks, whose light shines through a lights-out, while what is solid
    /// of them (a cover's fog, a dome's glass, ice, a charge's glyph) is dimmed as the room or the balls are; Boxing's
    /// glows, bloom, grade, vignette (the mood's) and scrim; over all, the special's banner.
    pub(crate) fn lit(&self, p: f64, card_t: Option<f64>, view: (f64, f64, f64)) -> Lit {
        let d = Draw { pic: self, p, view };
        let (mut img, balls) = world::draw(&lit::World::new(&d, card_t));
        let under = card_t
            .filter(|&t| self.screen.times.sheet(t) > 0.0)
            .map(|_| img.clone());
        let mut log = DrawLog::new();
        specials::banner(&mut img, &mut log, &d);
        Lit { img, log, balls, under }
    }

    /// The video's cover: frame 0, where the line-up card stands over the whole page.
    pub fn cover_frame(&self) -> Rgb8 {
        self.frame(0)
    }
}

/// A lit page ([`BarPicture::lit`]): the frame, its draw log, the balls it shows and, while the line-up card's sheet
/// shows, the frame as the kit drew it.
pub(crate) struct Lit {
    pub img: Rgb8,
    pub log: DrawLog,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the kit reports the balls a frame shows; only the tests read them"
        )
    )]
    pub balls: Vec<ShownBall>,
    /// The frame as the kit drew it, before the banner, while the line-up card's sheet shows (with the cards' time):
    /// what is written on the card goes on the finished frame, and the card first covers what went over it as much as
    /// it shows ([`BarPicture::screen`]).
    pub under: Option<Rgb8>,
}

/// A ball a frame shows ([`Lit::balls`]), as the kit drew it: which ball, its middle on the screen (`s`), the radius it
/// is drawn at (pixels, `rp`), and whether it is the line-up card's (standing on the card's sheet, or flying to or
/// from it) rather than standing on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ShownBall {
    pub ball: usize,
    pub s: (f64, f64),
    pub rp: f64,
    pub on_card: bool,
}

/// A frame being drawn: the picture, the picture's time and the camera.
pub(crate) struct Draw<'a> {
    pic: &'a BarPicture,
    /// The picture's time.
    p: f64,
    /// The camera: the page point it looks at and its zoom.
    view: (f64, f64, f64),
}

impl Draw<'_> {
    /// The match.
    fn m(&self) -> &Match {
        &self.pic.m
    }

    /// The bar's length, in seconds.
    fn bar(&self) -> f64 {
        self.pic.m.clock.bar
    }

    /// The zoom: screen pixels a page unit.
    fn z(&self) -> f64 {
        self.view.2
    }

    /// The page point (`x`, `y`) on the screen.
    fn at(&self, x: f64, y: f64) -> (f64, f64) {
        camera::to_screen(self.view, x, y)
    }

    /// The side's colour, to draw with.
    fn color(&self, side: Side) -> V3 {
        self.pic.art.colors[side.index()].map(f64::from)
    }

    /// The turns still on the page at the picture's time, in order: those that have aimed and ended less than a bar
    /// ago (the shots of a turn may fly on a little past its end).
    fn turns(&self) -> impl Iterator<Item = usize> + '_ {
        let (p, bar) = (self.p, self.bar());
        (self.m().turns.iter().enumerate())
            .filter(move |(_, turn)| turn.t_aim <= p && p < turn.t_end + bar)
            .map(|(k, _)| k)
    }
}

/// The target ring round the turn's aim when it has closed in, as (`x`, `y`, `r`) (design 5.5, AB3): as big as the
/// shot's reach. A blast's ring is its blast's size (an area shot's, the normal attack a shield or a cover special
/// fires included), a big ring's and a crash's the ring they leave on the page; every other shot's the record's ring
/// round the ball. `None` where the turn aimed at nothing.
pub(crate) fn ring_of(m: &Match, turn: &Turn) -> Option<[f64; 3]> {
    let aim = turn.aim.as_ref()?;
    let attack = kit::kit(&m.names[turn.side.index()]).map(|k| k.attack.landing);
    let reach = match &turn.play {
        Play::Special {
            form: Form::BigRing | Form::Crash,
            ..
        } => turn.marks.iter().map(|k| k.r).fold(0.0, f64::max),
        Play::Shot
        | Play::Open
        | Play::Special {
            form: Form::Shield | Form::Cover,
            ..
        } => match attack {
            Some(Landing::Area { r }) => r,
            _ => 0.0,
        },
        _ => 0.0,
    };
    Some([aim.x, aim.y, reach.max(aim.ring)])
}

/// Where the head of the shot flying `trace` is at `t`, in a turn whose first hit lands on the one at `one`, its bars
/// `bar` seconds long; `None` before the shot leaves, and for a way with no points (a search's record keeps none).
///
/// The head leaves the way's first point (the shooter's rim) [`flight::beats`] beats before its first contact and
/// flies to it at one speed, so the first contact lands on its own eighth of the hit bar: the one, for a turn's own
/// shot (its first trace), which leaves at `one - beats * beat`. It meets each later contact on that contact's own
/// eighth, but those that share an eighth with the contact before (a long way's last ones, which the engine lands on
/// the bar's last eighth, or a beam's) it meets one after another flying on at its first speed, so it never jumps
/// along the way. Past its last contact it flies on at that speed to the way's end, where it stays. A way that
/// touched nothing it flies whole by the one.
///
/// A way that starts at a hit rather than at a shooter (a chain's jump, a split's piece) leaves when the hit it starts
/// from lands, which its trace does not say: [`leaves`] says when, and [`way_pos`] flies it.
pub(crate) fn shot_pos(trace: &Trace, one: f64, bar: f64, t: f64) -> Option<[f64; 2]> {
    let along = lengths(&trace.path.pts);
    let s = flown(trace, &along, one, bar, t)?;
    Some(point_along(&trace.path.pts, &along, s))
}

/// The page point the head of the turn's own shot is at at the picture's time `t` ([`shot_pos`] of its first way):
/// `None` before it leaves and for a turn whose blows fly no way.
pub fn shot_head(m: &Match, turn: &Turn, t: f64) -> Option<[f64; 2]> {
    shot_pos(turn.traces.first()?, turn.t_one, m.clock.bar, t)
}

/// When the head of a way a turn's shot flies leaves the way's first point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leaves {
    /// From the shooter, its flight's beats before its first contact ([`shot_pos`]).
    Shooter,
    /// From a hit: on the eighth `from` of the hit bar, flying at one speed to its way's end, where it lands, on the
    /// eighth `to`.
    Hit { from: u8, to: u8 },
}

/// When each of the turn's ways leaves ([`Leaves`]), in the order of its traces. A chain's jumps (its landing's, the
/// normal attack's a shield or a cover special fires included, or a chain special's) leave from the ball the chain
/// left on the eighth before the one they land on; a split's pieces leave from where the shot hit on the one, each
/// landing on its own eighth (a piece that touched nothing reaches its way's end on the eighth 2, with the middle
/// piece). Every other way, the shot's own first, leaves from the shooter.
pub(crate) fn leaves(m: &Match, turn: &Turn) -> Vec<Leaves> {
    let then = lands_as(m, turn);
    (turn.traces.iter().enumerate())
        .map(|(k, tr)| {
            let slot = tr.contacts.first().map(|&(_, slot)| slot);
            match (k, then) {
                (0, _) => Leaves::Shooter,
                (_, Some(Landing::Chain)) => {
                    let to = slot.unwrap_or(1);
                    Leaves::Hit {
                        from: to.saturating_sub(1),
                        to,
                    }
                }
                (_, Some(Landing::Split)) => Leaves::Hit {
                    from: 0,
                    to: slot.unwrap_or(2),
                },
                _ => Leaves::Shooter,
            }
        })
        .collect()
}

/// How the turn's shot lands where it sends ways on from a hit: its kit's landing for its normal attack (which a shield
/// or a cover special fires too), a chain for a chain special; `None` for every other special and where nothing shot.
pub(crate) fn lands_as(m: &Match, turn: &Turn) -> Option<Landing> {
    match &turn.play {
        Play::Shot
        | Play::Open
        | Play::Special {
            form: Form::Shield | Form::Cover,
            ..
        } => kit::kit(&m.names[turn.side.index()]).map(|k| k.attack.landing),
        Play::Special { form: Form::Chain, .. } => Some(Landing::Chain),
        _ => None,
    }
}

/// Where the head of the way `trace` is at `t`, its head leaving as `leaves` says, in a turn whose first hit lands on
/// the one at `one`, its bars `bar` seconds long: [`shot_pos`] for a way from the shooter; for one from a hit, `None`
/// before it leaves, then at one speed along it to its end, where it stays. (The shots draw from [`way_flown`].)
#[cfg(test)]
pub(crate) fn way_pos(trace: &Trace, leaves: Leaves, one: f64, bar: f64, t: f64) -> Option<[f64; 2]> {
    let along = lengths(&trace.path.pts);
    let s = way_flown(trace, &along, leaves, one, bar, t)?;
    Some(point_along(&trace.path.pts, &along, s))
}

/// How far along its way the head of `trace` is at `t` ([`way_pos`]), `along` its way's points' distances
/// ([`lengths`]): `None` before it leaves and for a way with no points.
fn way_flown(trace: &Trace, along: &[f64], leaves: Leaves, one: f64, bar: f64, t: f64) -> Option<f64> {
    let Leaves::Hit { from, to } = leaves else {
        return flown(trace, along, one, bar, t);
    };
    let total = *along.last()?;
    let eighth = bar / 8.0;
    let (t0, t1) = (one + f64::from(from) * eighth, one + f64::from(to) * eighth);
    if t < t0 || t.is_nan() {
        return None;
    }
    let u = if t1 > t0 { ((t - t0) / (t1 - t0)).min(1.0) } else { 1.0 };
    Some(total * u)
}

/// How far along its way the head of the shot flying `trace` is at `t` ([`shot_pos`]), `along` its way's points'
/// distances ([`lengths`]).
fn flown(trace: &Trace, along: &[f64], one: f64, bar: f64, t: f64) -> Option<f64> {
    let total = *along.last()?;
    let eighth = bar / 8.0;
    let fly = flight::beats(trace.flight) * bar / 4.0;
    // how far along each contact lies (on its point of the way exactly)
    let at = |share: f64| snap(along, share * total);
    let first = trace.contacts.first().map_or(total, |&(share, _)| at(share));
    // its speed to the first contact, and on from there (a way that touches something at its very start flies on at
    // the speed that would take it the whole way)
    let speed = first / fly;
    let pace = if speed > 0.0 { speed } else { total / fly };
    // each contact as how far along it lies and when the head meets it
    let mut keys: Vec<(f64, f64)> = Vec::with_capacity(trace.contacts.len());
    for &(share, slot) in &trace.contacts {
        let (s, due) = (at(share), one + f64::from(slot) * eighth);
        let met = match keys.last() {
            Some(&(s0, t0)) if due <= t0 => t0 + if pace > 0.0 { (s - s0) / pace } else { 0.0 },
            _ => due,
        };
        keys.push((s, met));
    }
    let (first_t, last) = match (keys.first(), keys.last()) {
        (Some(&(_, t0)), Some(&k)) => (t0, k),
        _ => (one, (total, one)),
    };
    let launch = first_t - fly;
    if t < launch || t.is_nan() {
        return None;
    }
    if t < first_t {
        return Some(speed * (t - launch));
    }
    // the last contact it met by `t`, and the next
    let k = keys.partition_point(|&(_, kt)| kt <= t);
    Some(match (k.checked_sub(1).map(|j| keys[j]), keys.get(k)) {
        (Some((s0, t0)), Some(&(s1, t1))) => s0 + (s1 - s0) * (t - t0) / (t1 - t0),
        _ => (last.0 + pace * (t - last.1)).min(total).max(last.0),
    })
}

/// How far along the way `pts` each of its points lies, summed point to point as the engine sums it (so a contact's
/// share of the whole is its point's share exactly).
fn lengths(pts: &[[f64; 2]]) -> Vec<f64> {
    let mut along = Vec::with_capacity(pts.len());
    let mut s = 0.0;
    for (i, p) in pts.iter().enumerate() {
        if i > 0 {
            let (dx, dy) = (p[0] - pts[i - 1][0], p[1] - pts[i - 1][1]);
            s += (dx * dx + dy * dy).sqrt();
        }
        along.push(s);
    }
    along
}

/// `s` moved onto the point of the way it is within a millionth of a unit of (a contact's share times the way's length
/// can miss its point by a rounding), else `s` itself.
fn snap(along: &[f64], s: f64) -> f64 {
    let k = along.partition_point(|&a| a < s);
    [k.checked_sub(1), Some(k)]
        .into_iter()
        .flatten()
        .filter_map(|i| along.get(i).copied())
        .find(|a| (a - s).abs() <= 1e-6)
        .unwrap_or(s)
}

/// The point `s` along the way `pts` (`along` its points' distances): its first point before the way, its last past
/// it.
fn point_along(pts: &[[f64; 2]], along: &[f64], s: f64) -> [f64; 2] {
    let k = along.partition_point(|&a| a <= s);
    let Some(i) = k.checked_sub(1) else {
        return pts[0];
    };
    match pts.get(i + 1) {
        Some(q) if along[i] < s => {
            let (p, u) = (pts[i], (s - along[i]) / (along[i + 1] - along[i]));
            [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u]
        }
        _ => pts[i],
    }
}
