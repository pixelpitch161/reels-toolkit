//! Stage Dive's picture: a recorded [`Match`] drawn as the 61 s video, 360 x 640, a pure function of the frame
//! number, with Boxing's look ([`crate::boxlook`]) at a festival of its own: a raised stage of glossy boards at dusk,
//! an LED wall, a truss of lights and the crowd in front, seen from 45 degrees above.
//!
//! What is worked out once from the match: the cue sheet, everything the show has to play ([`cue`], written by the
//! [`director`]); the camera and the hit stop ([`camera`]), where every fighter stands ([`places`]), the fighters
//! moving ([`fighters`]), what the fight leaves on the floor ([`floor`]), the crowd's part ([`crowd`]), the specials'
//! names ([`banner`]), the top bar ([`hud`]), the health bars and the numbers ([`numbers`]) and the cards ([`cards`]).
//!
//! How a move looks is told by its fighter's own drawings ([`moves`]). They are given to the picture from outside
//! ([`DiveArt::moves`]) and draw with [`fx`] (what a move throws, lights and leaves in the air, [`air`]) and [`tricks`]
//! (what it does to the picture itself: a card, a moved stage, no colour).
//!
//! A frame, in order ([`DivePicture::frame_logged`]): the moment ([`Now`]: the time, the camera, the show's lights,
//! [`show`]); the LED wall's page ([`led`]); the stage's top ([`sheet`]), where the marks, the moves and the fighters'
//! rings lie flat; then the look kit draws the place ([`festival`]), the crowd and the balls through one camera, with
//! the picture's own parts drawn by [`scene`]; and last, on the finished picture, the wall's words, the side banner,
//! the cards and the top bar, all logged.
//!
//! The stage is measured in floor units ([`geo`]): a square is 100 x 100 and the back left corner is (0, 0).

pub mod air;
mod banner;
mod camera;
mod cards;
mod crowd;
pub mod cue;
pub mod director;
mod festival;
mod fighters;
#[cfg(test)]
mod fixtures;
mod floor;
pub mod fx;
pub mod geo;
mod hud;
mod led;
mod life;
mod moments;
pub mod moves;
mod neon;
mod numbers;
pub mod pen;
mod people;
mod pits;
mod places;
mod runs;
mod scene;
mod sheet;
mod show;
#[cfg(test)]
mod tests;
pub mod tricks;
mod victory;

use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use bf_core::grid::Grid;
use bf_dive::clock::VIDEO;
use bf_dive::lineup::Kind;
use bf_dive::record::Match;

pub use self::cards::RequestArt;

use self::banner::Banners;
use self::camera::{CamKey, Shakes, cam_at, cam_plan, picture_time};
use self::cards::Cards;
use self::crowd::Crowd;
use self::cue::Cues;
use self::director::direct;
use self::festival::Festival;
use self::fighters::Fighters;
use self::floor::FloorMarks;
use self::fx::{Fx, Struck};
use self::geo::Geo;
use self::hud::{InBall, Paint, TopBar};
use self::led::Led;
use self::moves::{Arts, Script};
use self::numbers::{BarLook, Numbers, OnScreen};
use self::people::People;
use self::places::Places;
use self::scene::{Keeps, Now, Scene};
use self::sheet::Sheet;
use self::show::ShowNow;
use self::tricks::piece::Parts;
use self::tricks::whole::Shown;
use self::tricks::{Pictures, Tricks};
use self::victory::Victory;
use crate::boxlook::{Ball, BallArt, Kit, KitError, PostNow, Shot, View};
use crate::camera::V3;
use crate::config::{H, W};
use crate::img::Rgb8;
use crate::ui::DrawLog;

/// What the picture needs beside the match and the balls, made outside it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiveArt {
    /// Each fighter's name as the video writes it, in the match's fighter order.
    pub names: Vec<String>,
    /// Each fighter's colour.
    pub colors: Vec<[u8; 3]>,
    /// Each side's ring colour.
    pub rings: Vec<[u8; 3]>,
    /// The request's texts, if the fight was asked for.
    pub request: Option<RequestArt>,
    /// Each fighter's wins and losses for the line-up card, or empty to show none.
    pub records: Vec<[u32; 2]>,
    /// Frames a second: 30 or 60.
    pub fps: u32,
    /// The drawings of the fighters' moves.
    pub moves: Arts,
}

/// One Stage Dive video: the match, its art, and what is worked out from them once.
#[derive(Clone)]
pub struct DivePicture {
    m: Arc<Match>,
    cues: Arc<Cues>,
    art: DiveArt,
    geo: Geo,
    kit: Arc<Kit>,
    place: Festival,
    /// The stage's top with nothing on it.
    boards: Sheet,
    cam: Vec<CamKey>,
    shakes: Shakes,
    fighters: Fighters,
    script: Arc<Script>,
    floor: FloorMarks,
    crowd: Crowd,
    people: People,
    banners: Banners,
    top_bar: TopBar,
    numbers: Numbers,
    cards: Cards,
    /// The winners' show, when somebody wins.
    victory: Option<Victory>,
    /// Each fighter's colour and its side's ring colour, by fighter.
    colors: Vec<V3>,
    rings: Vec<V3>,
    /// The colours of the lights on the left and on the right.
    sides: [[u8; 3]; 2],
    /// How each fighter's instrument stands in its ball.
    stands: Vec<InBall>,
}

impl fmt::Debug for DivePicture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DivePicture")
            .field("m", &self.m)
            .field("art", &self.art)
            .finish_non_exhaustive()
    }
}

/// A colour as the shapes take it.
fn v3(c: [u8; 3]) -> V3 {
    c.map(f64::from)
}

/// The grey of a fighter or side without a colour.
const GREY: [u8; 3] = [200, 200, 210];

/// Fighter `f`'s colour and its side's ring colour.
fn colours(m: &Match, art: &DiveArt, f: usize) -> (V3, V3) {
    let side = m.fighters.get(f).map_or(0, |i| usize::from(i.side));
    (
        v3(art.colors.get(f).copied().unwrap_or(GREY)),
        v3(art.rings.get(side).copied().unwrap_or(GREY)),
    )
}

/// The lights' colours, left and right: the two sides' ring colours, or the festival's own two in a Free For All.
fn lights(m: &Match, art: &DiveArt) -> [[u8; 3]; 2] {
    if m.kind == Kind::FreeForAll {
        return [festival::LINE, festival::LINE2].map(|c| c.map(|v| v.round() as u8));
    }
    [0, 1].map(|s| art.rings.get(s).copied().unwrap_or(GREY))
}

/// Where fighter `f`'s ball is on the screen of `view` at the picture's time `tp`, if it is anywhere.
fn ball_on(fighters: &Fighters, view: &View, f: usize, tp: f64) -> Option<OnScreen> {
    let (at, r) = fighters.drawn3(f, tp)?;
    Some(geo::on_screen(view, at, r))
}

/// When the cover's frame is, in bars.
const COVER: f64 = 0.58;

impl DivePicture {
    /// The video of the recorded match `m` with `art` and `balls`, each fighter's glass ball in the match's fighter
    /// order; an error when the look kit cannot draw them.
    pub fn new(m: Arc<Match>, art: DiveArt, mut balls: Vec<BallArt>) -> Result<DivePicture, KitError> {
        let geo = Geo::of(&m.stage);
        let stands = InBall::of(&mut balls, Geo::options().sprite_max);
        let grid = Grid::new(240.0 / m.clock.bar).at_fps(art.fps.max(1));
        let kit = Kit::new(geo.floor_spec(), grid, balls, Geo::options())?;
        let (colors, rings): (Vec<V3>, Vec<V3>) = (0..m.fighters.len()).map(|f| colours(&m, &art, f)).unzip();
        let sides = lights(&m, &art);
        let mut cues = direct(&m, &geo, &rings);
        let cam = cam_plan(&cues, &geo);
        crowd::carry_off(&mut cues, &geo, &cam);
        let places = Places::new(&cues);
        let mut fighters = Fighters::new(&cues, &geo, &places);
        let script = Arc::new(Script::new(&m, &cues, art.moves, &colors, &rings));
        fighters.moved_by(script.clone());
        let ko = cues.ko().map(|o| o.lands);
        let mut cards = Cards::new(&m, &geo, &art.names, &colors, art.request.as_ref(), &art.records, ko);
        let (from, until) = cards.on_stage();
        fighters.show_between(from, until);
        fighters.filmed(&cam);
        cards.plan(&cam, &|f, t| fighters.drawn3(f, picture_time(&cues, t)));
        let ball = |f, then, view: &View| ball_on(&fighters, view, f, picture_time(&cues, then));
        let banners = Banners::new(&m, &geo, &cam, ko, |f, t| {
            ball(f, t, &geo.view(cam_at(&cam, t), (0.0, 0.0)))
        });
        // (a number that the picture's edge holds doesn't shake with the others: they get their places as they are drawn)
        let shakes = Shakes::new(&cues);
        let drawn = |t| geo.view(cam_at(&cam, t), shakes.shake_at(t));
        let mut numbers = Numbers::new(&m, ko);
        numbers.place(
            |t| banners.name_at(&drawn(t), t),
            |f, then, now| ball(f, then, &drawn(now)),
        );
        Ok(DivePicture {
            victory: Victory::new(&m, ko, &fighters, &rings),
            place: Festival::new(&geo, sides),
            kit: Arc::new(kit),
            boards: Sheet::boards(&geo),
            top_bar: TopBar::new(&m, &art.names, ko),
            numbers,
            cards,
            floor: FloorMarks::new(&cues, &geo),
            crowd: Crowd::new(&cues, &geo),
            people: People::new(&geo, sides),
            banners,
            shakes,
            cues: Arc::new(cues),
            fighters,
            script,
            cam,
            colors,
            rings,
            sides,
            stands,
            geo,
            m,
            art,
        })
    }

    /// What it plays: the director's cue sheet.
    pub fn cues(&self) -> &Cues {
        &self.cues
    }

    /// The number of frames: 61 s at the art's frame rate.
    pub fn nf(&self) -> usize {
        (VIDEO * f64::from(self.fps())).round() as usize
    }

    fn fps(&self) -> u32 {
        self.art.fps.max(1)
    }

    /// Frame `f`, 360 x 640; a number at or past [`DivePicture::nf`] gives the last frame.
    pub fn frame(&self, f: usize) -> Rgb8 {
        self.frame_logged(f).0
    }

    /// Frame `f` with its draw log: every label and panel box drawn on the screen, for the safe-zone check.
    pub fn frame_logged(&self, f: usize) -> (Rgb8, DrawLog) {
        self.drawn(f, true)
    }

    /// Goes through frame `f` without filming the world, which takes nearly all of a frame's time: what is worked out for it,
    /// and what is drawn on the boards, the wall and the screen. So a test soon sees whether whole fights can be drawn.
    pub fn rehearse(&self, f: usize) {
        self.drawn(f, false);
    }

    /// Frame `f`, on black when the world isn't `filmed`.
    fn drawn(&self, f: usize, filmed: bool) -> (Rgb8, DrawLog) {
        let t = f.min(self.nf() - 1) as f64 / f64::from(self.fps());
        let mut led = self.led(t);
        let mut now = self.now(t, led.mean());
        let mut top = self.sheet(&now);
        let tricks = std::mem::take(&mut top.1.tricks);
        // (the moment the world is shown at: this one, but for a move that plays another one again)
        let mut shown = None;
        if tricks != Tricks::default() {
            shown = self.other(&tricks, &mut led, &mut now);
            if let Some(shown) = &shown
                && tricks.again.is_some()
            {
                top = self.sheet(shown);
            }
        }
        self.speak(&mut led, &now);
        let name = self.banners.name_at(&now.view, t);
        tricks
            .lamps
            .page(&mut led, &now.view, &self.geo, &self.pictures(), name);
        let shown = shown.as_ref().unwrap_or(&now);
        let mut parts = Parts::new(&tricks, &self.geo, &now.view);
        let (mut img, kept) = self.world(shown, &led, &top, &tricks, parts.as_mut(), filmed);
        tricks.over(
            &mut img,
            &Shown {
                view: &now.view,
                geo: &self.geo,
                pics: self.pictures(),
                kept: &kept,
                t,
            },
        );
        let mut log = DrawLog::new();
        self.screen(&mut img, &mut log, &now, shown, &tricks, parts.as_ref());
        (img, log)
    }

    /// What `tricks` do to the lights of the moment `now` and to its LED wall; and the moment the world is shown at, if it is
    /// not this one.
    fn other(&self, tricks: &Tricks, led: &mut Led, now: &mut Now) -> Option<Now> {
        let mut lit = now.t;
        if let Some(still) = tricks.still {
            lit = still.clamp(0.0, VIDEO);
            *led = self.led(lit);
        }
        tricks.lamps.light(led);
        now.show = self.now(lit, led.mean()).show;
        if let Some(again) = tricks.again {
            let then = self.now(again.clamp(0.0, VIDEO), led.mean());
            return Some(Now {
                view: now.view.clone(),
                ..then
            });
        }
        tricks.still.map(|_| Now { t: lit, ..now.clone() })
    }

    /// What shows a fighter's picture anywhere.
    fn pictures(&self) -> Pictures<'_> {
        Pictures {
            kit: &self.kit,
            stands: &self.stands,
            colors: &self.colors,
        }
    }

    /// The cover: the line-up card, a moment after the coin has landed in the middle of bar 1 and says who starts.
    pub fn cover_frame(&self) -> Rgb8 {
        let f = (self.m.clock.bar * COVER * f64::from(self.fps())).round() as usize;
        self.frame(f)
    }

    /// The moment `t`: the clocks, the camera and the show's lights (`wall` the LED wall's mean colour).
    fn now(&self, t: f64, wall: V3) -> Now {
        let tp = picture_time(&self.cues, t);
        let beat = self.m.clock.beat();
        let cam = cam_at(&self.cam, t);
        let mut show = ShowNow::new(&self.kit, &self.geo, self.sides, t, beat, wall, (cam.0, cam.1));
        if let Some((at, k)) = self.fighters.mover(tp) {
            show.follow(at, k);
        }
        if let Some(v) = &self.victory {
            show.win(&v.at, v.rgb, v.on(tp), t);
        }
        Now {
            t,
            tp,
            beat,
            view: self.geo.view(cam, self.shakes.shake_at(t)),
            show,
        }
    }

    /// The LED wall's page at `t`: the music's bars, a special's colours and the K.O.'s gold.
    fn led(&self, t: f64) -> Led {
        let mut led = Led::rest(&self.geo, t, self.m.clock.beat(), self.sides.map(v3));
        let size = led.size();
        let mut pen = led.pen();
        self.banners.draw_led(&mut pen, size, t, &self.colors, &self.rings);
        self.cards.draw_ko_wall(&mut pen, size, t);
        led
    }

    /// The LED wall's words at this moment, where the camera shows them: a special's name, K.O. and the winners.
    fn speak(&self, led: &mut Led, now: &Now) {
        let said = [
            self.banners.wall_name(&now.view, now.t),
            self.cards.wall_name(&now.view, now.t),
        ];
        for (text, at, sign, a) in said.into_iter().flatten() {
            for (line, from) in at.lines(text) {
                led.speak(&sign, line, from, at.cell, a);
            }
        }
    }

    /// The stage's top at this moment: the boards with their edges' light and the floor's marks, what the moves draw on
    /// them, and the fighters' rings, which come out whole whatever a move paints; and what all of it shows off the
    /// boards.
    fn sheet(&self, now: &Now) -> (Sheet, Struck) {
        let tp = now.tp;
        let mut sheet = self.boards.clone();
        self.place.draw_rims(&mut sheet, now.pulse());
        self.floor.draw(&mut sheet, tp, &self.colors);
        sheet.matte(self.ringed(tp), Geo::BALL_R * fighters::RING.1 + 1.5);
        let mut struck = (self.script).draw(&mut sheet, &self.geo, &self.fighters, tp, self.pictures());
        let mut fx = Fx::new(&mut sheet, &self.geo, Vec::new());
        if let Some(v) = &self.victory {
            v.draw(&mut fx, tp, &self.fighters);
        }
        moments::draw(&mut fx, &self.cues.extras.moments, now, &self.fighters);
        struck.join(fx.done());
        self.fighters.draw_rings(&mut sheet, tp, &self.rings);
        (sheet, struck)
    }

    /// The floor points round which the fighters' rings lie at `tp`.
    fn ringed(&self, tp: f64) -> impl Iterator<Item = (f64, f64)> + '_ {
        let fs = &self.fighters;
        (0..self.m.fighters.len())
            .filter(move |&f| fs.pose(f, tp).is_some_and(|p| p.lift >= 0.0))
            .filter_map(move |f| Some(fs.ball(f, tp)?.0))
    }

    /// The world through the camera: the place, the stage with the top `(sheet, struck)`, the crowd and the balls;
    /// and which of its pixels keep their colour while `tricks` turn it grey. `parts` are the cameras of a stage that has
    /// moved. Black when it isn't `filmed`.
    fn world(
        &self,
        now: &Now,
        led: &Led,
        (sheet, struck): &(Sheet, Struck),
        tricks: &Tricks,
        mut parts: Option<&mut Parts>,
        filmed: bool,
    ) -> (Rgb8, Vec<bool>) {
        let mut surfaces = self.place.surfaces();
        let solids = match &mut parts {
            Some(parts) => {
                surfaces = parts.cut(surfaces);
                Cow::Owned(parts.solids(self.place.solids(), self.place.body(), &struck.solids))
            }
            // (copied only while a move has put some there)
            None if struck.solids.is_empty() => Cow::Borrowed(self.place.solids()),
            None => Cow::Owned([self.place.solids(), &struck.solids].concat()),
        };
        let parts = parts.as_deref();
        let ring = |at: (f64, f64)| air::RingAt::new(parts.and_then(|p| p.at(at)).unwrap_or(&now.view), at);
        let on_stage = self.fighters.balls(now.tp, now.t);
        let grey = (tricks.grey > 0.0).then(|| Keeps {
            balls: on_stage.iter().map(|b| tricks.keeps.contains(&b.0)).collect(),
            air: &tricks.kept,
            rings: (tricks.keeps.iter())
                .filter_map(|&f| Some(ring(self.fighters.ball(f, now.tp)?.0)))
                .collect(),
            noted: Default::default(),
            left: Default::default(),
        });
        let heat = on_stage.iter().map(|&(f, _)| self.fighters.heat(f, now.tp)).collect();
        let hold = on_stage
            .iter()
            .map(|&(f, _)| {
                (
                    self.fighters.hold(f, now.tp),
                    self.colors.get(f).copied().unwrap_or([200.0; 3]),
                )
            })
            .collect();
        let balls: Vec<Ball> = on_stage
            .into_iter()
            .chain(self.crowd.balls(now.tp))
            .chain(struck.balls.iter().map(|b| (b.art, b.clone())))
            .map(|(f, ball)| Ball {
                // (drawn from the model at every size, as on the cards: a look's own sprite may end at a small one)
                art: self.stands.get(f).map_or(ball.art, |s| s.big),
                ..ball
            })
            .collect();
        let sign = self.art.request.as_ref().map(|r| (r, self.backs_right(r)));
        let scene = Scene {
            pics: self.pictures(),
            place: &self.place,
            sheet,
            led,
            now,
            crowd: Some(
                self.crowd
                    .audience(now, &self.people, &self.fighters, &self.colors, &self.rings, sign),
            ),
            struck,
            rings: self.ringed(now.tp).map(ring).collect(),
            balls: &balls,
            open: 1.0 - self.top_bar.shown(now.t),
            heat,
            hold,
            glints: self.victory.as_ref().map_or(Vec::new(), |v| v.glints(now.tp)),
            grey,
            parts,
        };
        if !filmed {
            let kept = scene.grey.map_or(Vec::new(), |_| vec![false; W * H]);
            return (Rgb8::new(W, H, 3), kept);
        }
        let shot = Shot {
            t: now.t,
            view: now.view.clone(),
            rig: struck.rig(&now.show),
            surfaces: &surfaces,
            solids: &solids,
            people: self.place.people(),
            crowd: Default::default(),
            balls: &balls,
            shatters: &[],
            sparks: &struck.sprays,
            flares: None,
            particles: None,
            bursts: None,
            fringes: &[],
            post: PostNow::default(),
        };
        let img = self.kit.draw(&shot, &scene).img;
        let kept = scene.grey.and_then(|g| g.left.into_inner());
        (img, kept.unwrap_or_default())
    }

    /// What stands on the finished picture `img`: the bars over the balls and the numbers of the moment `shown`, the wall's
    /// words, the side banner, the cards and the top bar.
    fn screen(
        &self,
        img: &mut Rgb8,
        log: &mut DrawLog,
        now: &Now,
        shown: &Now,
        tricks: &Tricks,
        parts: Option<&Parts>,
    ) {
        let (t, view) = (now.t, &now.view);
        self.banners.note_wall_name(log, view, t);
        self.cards.note_wall_name(log, view, t);
        let paint = Paint {
            colors: &self.colors,
            rings: &self.rings,
            kit: Some(&self.kit),
            stands: &self.stands,
        };
        // (on a stage that has moved, where it has gone with it)
        let of = |at: (f64, f64)| parts.and_then(|p| p.at(at)).unwrap_or(view);
        let ball = |f: usize, tp: f64| {
            let at = self.fighters.drawn3(f, tp)?.0;
            ball_on(&self.fighters, of((at.0, at.1)), f, tp)
        };
        let size = (img.w, img.h);
        // (none over a ball that is right before whoever watches)
        let over: Vec<_> = (tricks.viewers.iter()).filter_map(|v| v.covers(view, size)).collect();
        let under = |b: &OnScreen| over.iter().any(|(at, r)| fx::dist(*at, (b.0.0, b.0.1 - b.1)) < *r);
        let balls: Vec<Option<OnScreen>> = (0..self.m.fighters.len())
            .map(|f| ball(f, shown.tp).filter(|b| !under(b)))
            .collect();
        let look = |f: usize| {
            let body = self.fighters.body(f, shown.tp);
            BarLook {
                a: body.bar,
                hang: body.hang,
                grey: if tricks.keeps.contains(&f) { 0.0 } else { tricks.grey },
            }
        };
        self.numbers
            .draw_bars(img, shown.t, &balls, self.banners.name_at(view, t), &paint, &look);
        for bar in &tricks.bars {
            bar.draw(img, of(bar.middle()));
        }
        self.numbers
            .draw(img, log, shown.t, |f, then, _| ball(f, picture_time(&self.cues, then)));
        self.banners.draw_banner(img, log, t, &paint);
        self.cards.draw(img, log, t, view, &paint);
        // over a card's light, and over a fighter that lands on a square under it
        self.top_bar.draw(img, log, t, &paint);
    }

    /// Whether the request's sign is held up on the right: the fighter it backs stands on the right half.
    fn backs_right(&self, request: &RequestArt) -> bool {
        request
            .pick
            .and_then(|f| self.m.fighters.get(f))
            .is_some_and(|f| 2 * i32::from(f.start.c) >= i32::from(self.geo.cols))
    }
}
