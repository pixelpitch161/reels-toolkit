//! Stage Dive's picture: a recorded [`Match`] drawn as the 61 s video, 360 x 640, a pure function of the frame
//! number, with Boxing's look ([`crate::boxlook`]) at a festival of its own: a raised stage of glossy boards at dusk,
//! an LED wall, a truss of lights and the crowd in front, seen from 45 degrees above.
//!
//! What is worked out once from the match: the camera and the hit stop ([`camera`]), where every fighter stands
//! ([`places`]), the fighters moving ([`fighters`]), the floor's marks and walls ([`floor`]), the powers striking
//! ([`powers`], drawn by [`shapes`] and [`push`] with the strikes' engine [`fx`], and each special's picture,
//! [`specials`]), the crowd's part
//! ([`crowd`]), the specials' names ([`banner`]), the top bar ([`hud`]) and the cards ([`cards`]).
//!
//! A frame, in order ([`DivePicture::frame_logged`]): the moment ([`Now`]: the time, the camera, the show's lights,
//! [`show`]); the LED wall's page ([`led`]); the stage's top ([`sheet`]), where the marks, the strikes and the
//! fighters' rings lie flat; then the look kit draws the place ([`festival`]), the walls, the crowd and the balls
//! through one camera, with the picture's own parts drawn by [`scene`]; and last, on the finished picture, the wall's
//! words, the side banner, the cards and the top bar, all logged.
//!
//! The stage is measured in floor units ([`geo`]): a square is 100 x 100 and the back left corner is (0, 0).

pub mod air;
pub mod banner;
// (the old picture's camera, until the new record is drawn; `camera.rs` is the new one)
#[path = "old_camera.rs"]
pub mod camera;
pub mod cards;
pub mod crowd;
pub mod cue;
mod fans;
mod feats;
pub mod festival;
pub mod fighters;
pub mod floor;
pub mod fx;
pub mod geo;
pub mod hud;
pub mod led;
mod life;
pub mod lines;
mod neon;
#[path = "camera.rs"]
pub mod new_camera;
mod old_floor;
pub mod pen;
pub mod people;
pub mod places;
pub mod powers;
mod props;
mod push;
pub mod rounds;
mod runs;
pub mod scene;
pub mod shapes;
pub mod sheet;
pub mod show;
mod signs;
mod skin;
pub mod specials;
mod squares;
mod sweeps;
mod victory;
mod waves;

use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use bf_core::grid::Grid;
use bf_stagedive::lineup::Kind;
use bf_stagedive::record::Match;
use bf_stagedive::time::VIDEO;

pub use self::camera::{CamKey, Shakes, cam_at, cam_plan, picture_time};
pub use self::cards::RequestArt;
pub use self::scene::Now;

use self::banner::Banners;
use self::cards::Cards;
use self::crowd::Crowd;
use self::cue::Extras;
use self::festival::Festival;
use self::fighters::Fighters;
use self::fx::{Fx, Struck};
use self::geo::Geo;
use self::hud::{InBall, Paint, TopBar};
use self::led::Led;
use self::old_floor::FloorMarks;
use self::people::People;
use self::places::Places;
use self::powers::Powers;
use self::scene::Scene;
use self::sheet::Sheet;
use self::show::ShowNow;
use self::victory::Victory;
use crate::boxlook::{Ball, BallArt, Kit, KitError, PostNow, Shot};
use crate::camera::V3;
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
    /// Frames a second: 30 or 60.
    pub fps: u32,
}

/// One Stage Dive video: the match, its art, and what is worked out from them once.
#[derive(Clone)]
pub struct DivePicture {
    m: Arc<Match>,
    art: DiveArt,
    geo: Geo,
    kit: Arc<Kit>,
    place: Festival,
    /// The stage's top with nothing on it.
    boards: Sheet,
    cam: Vec<CamKey>,
    shakes: Shakes,
    places: Places,
    fighters: Fighters,
    floor: FloorMarks,
    powers: Powers,
    crowd: Crowd,
    people: People,
    banners: Banners,
    top_bar: TopBar,
    cards: Cards,
    /// The winners' show, when someone wins.
    victory: Option<Victory>,
    /// Each fighter's colour and its side's ring colour, by fighter.
    colors: Vec<V3>,
    rings: Vec<V3>,
    /// The colours of the lights on the left and on the right.
    sides: [[u8; 3]; 2],
    /// How each fighter's instrument stands in its ball.
    stands: Vec<InBall>,
    /// What is on the stage beside the fighters and their attacks.
    extras: Extras,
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

/// Every dive and fall of `m`: who, when the record lands it, and when a viewer sees it land, both in the video's time (the
/// second at the first or later: one struck late, or with a long way round to its seat, flies on past the grid's time).
pub fn landings(m: &Match) -> Vec<(usize, f64, f64)> {
    let fighters = Fighters::new(m, &Geo::new(m.stage));
    let outs = m.turns.iter().flat_map(|t| &t.outs);
    outs.map(|o| (o.who, o.t, fighters.lands_shown(o.who, o.t))).collect()
}

/// When the cover's frame is, in bars.
const COVER: f64 = 0.58;

impl DivePicture {
    /// The video of the recorded match `m` with `art` and `balls`, each fighter's glass ball in the match's fighter
    /// order; an error when the look kit cannot draw them.
    pub fn new(m: Arc<Match>, art: DiveArt, balls: Vec<BallArt>) -> Result<DivePicture, KitError> {
        let geo = Geo::new(m.stage);
        DivePicture::staged(m, art, balls, geo, Extras::default())
    }

    /// The same on the stage `geo`, with everything of `extras` on it.
    pub fn staged(
        m: Arc<Match>,
        art: DiveArt,
        mut balls: Vec<BallArt>,
        geo: Geo,
        extras: Extras,
    ) -> Result<DivePicture, KitError> {
        let stands = InBall::of(&mut balls, Geo::options().sprite_max);
        let grid = Grid::new(240.0 / m.clock.bar).at_fps(art.fps.max(1));
        let kit = Kit::new(geo.floor_spec(), grid, balls, Geo::options())?;
        let (colors, rings): (Vec<V3>, Vec<V3>) = (0..m.fighters.len()).map(|f| colours(&m, &art, f)).unzip();
        let sides = lights(&m, &art);
        let cam = cam_plan(&m, &geo);
        let mut cards = Cards::new(&m, &geo, &art.names, &colors, art.request.as_ref());
        let mut fighters = Fighters::new(&m, &geo);
        let (from, until) = cards.on_stage();
        fighters.show_between(from, until);
        fighters.filmed(&cam);
        let places = Places::new(&m);
        cards.plan_flights(&cam, &fighters, &places);
        cards.wait_for_dives(&m, &fighters);
        cards.plan_wall(&cam, &fighters);
        cards.plan_photo(&cam, &fighters);
        Ok(DivePicture {
            victory: Victory::new(&m, &fighters, &rings),
            place: Festival::new(&geo),
            kit: Arc::new(kit),
            boards: Sheet::boards(&geo),
            top_bar: TopBar::new(&m, &art.names, &fighters),
            floor: FloorMarks::new(&m, &geo),
            powers: Powers::new(&m, &geo),
            crowd: Crowd::new(&m, &geo, &fighters),
            people: People::new(&geo, sides),
            banners: Banners::new(&m, &geo, &cam, &fighters),
            places,
            cards,
            fighters,
            cam,
            shakes: Shakes::new(&m),
            colors,
            rings,
            sides,
            stands,
            extras,
            geo,
            m,
            art,
        })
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
        let t = f.min(self.nf() - 1) as f64 / f64::from(self.fps());
        let mut led = self.led(t);
        let now = self.now(t, led.mean());
        self.speak(&mut led, &now);
        let mut img = self.world(&now, &led);
        let mut log = DrawLog::new();
        self.screen(&mut img, &mut log, &now);
        (img, log)
    }

    /// The cover: the line-up card, a moment after the coin has landed in the middle of bar 1 and says who starts.
    pub fn cover_frame(&self) -> Rgb8 {
        let f = (self.m.clock.bar * COVER * f64::from(self.fps())).round() as usize;
        self.frame(f)
    }

    /// The moment `t`: the clocks, the camera and the show's lights (`wall` the LED wall's mean colour).
    fn now(&self, t: f64, wall: V3) -> Now {
        let tp = picture_time(&self.m, t);
        let beat = self.m.clock.bar / 4.0;
        let cam = cam_at(&self.cam, t);
        let mut show = ShowNow::new(&self.kit, &self.geo, self.sides, t, beat, wall, (cam.0, cam.1));
        if let Some(cue) = self.powers.cue(tp)
            && let Some((at, _)) = self.fighters.ball(cue.who, tp)
        {
            let of = |all: &[V3]| all.get(cue.who).copied().unwrap_or([200.0; 3]);
            show.answer(at, sweeps::strong(of(&self.colors), of(&self.rings)), cue);
        }
        if let Some((at, k)) = self.fighters.mover(tp) {
            show.follow(at, k);
        }
        props::aim_spots(&mut show, &self.extras, tp, &self.geo);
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

    /// The LED wall's page at `t`: the music's bars, the flashes, a special's colours and the K.O.'s gold.
    fn led(&self, t: f64) -> Led {
        let mut led = Led::rest(&self.geo, t, self.m.clock.bar / 4.0, self.sides.map(v3));
        let size = led.size();
        let mut pen = led.pen();
        self.floor.draw_bumps(&mut pen, size, t);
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

    /// The stage's top at this moment: the boards, the floor's marks, the strikes and the fighters' rings, which come out
    /// whole whatever a strike paints (nor does it paint over a hole); and what the strikes and marks show off the boards.
    fn sheet(&self, now: &Now) -> (Sheet, Struck) {
        let (tp, colors, rings) = (now.tp, &self.colors, &self.rings);
        let mut sheet = self.boards.clone();
        self.place.draw_rims(&mut sheet, now.pulse());
        for cell in &self.extras.cells {
            squares::draw(&mut sheet, &self.geo, cell, cell.k.at(tp), now.pulse());
        }
        self.floor.draw(&mut sheet, tp, &self.fighters, colors, rings);
        let marked = sheet.clone();
        let mut struck = self.powers.draw(&mut sheet, tp, &self.fighters, colors, rings);
        for at in self.ringed(tp) {
            sheet.put_back(&marked, at, Geo::BALL_R * fighters::RING.1 + 1.5);
        }
        let mut fx = Fx::new(&mut sheet, &self.geo, Vec::new());
        self.floor.draw_air(&mut fx, tp, &self.fighters, rings);
        self.floor.draw_stickies(&mut fx, tp, &self.fighters, rings);
        props::draw_spots(&mut fx, &self.extras, tp, &self.geo);
        props::draw(&mut fx, &self.extras, now, &self.fighters, &self.geo);
        if let Some(v) = &self.victory {
            v.draw(&mut fx, tp, &self.fighters);
        }
        struck.join(fx.done());
        // (nor does a shadow lie on them)
        for corner in self.floor.open(tp) {
            sheet.put_back_square(&marked, corner);
        }
        self.fighters.draw_rings(&mut sheet, tp, rings);
        (sheet, struck)
    }

    /// The floor points round which the fighters' rings lie at `tp`: one who falls off the stage has none.
    fn ringed(&self, tp: f64) -> impl Iterator<Item = (f64, f64)> + '_ {
        let fs = &self.fighters;
        (0..self.m.fighters.len())
            .filter(move |&f| fs.pose(f, tp).is_some_and(|p| p.fall.is_none() && p.lift >= 0.0))
            .filter_map(move |f| Some(fs.ball(f, tp)?.0))
    }

    /// The world through the camera: the place, the stage, the walls, the crowd and the balls.
    fn world(&self, now: &Now, led: &Led) -> Rgb8 {
        let (sheet, struck) = self.sheet(now);
        // (copied only while there are walls between squares)
        let walls = self.floor.walls(now.tp);
        let solids = match walls.is_empty() {
            true => Cow::Borrowed(self.place.solids()),
            false => Cow::Owned([self.place.solids(), &walls].concat()),
        };
        let on_stage = self.fighters.balls(now.tp, now.t);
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
            .map(|(f, ball)| Ball {
                // (drawn from the model at every size, as on the cards: a look's own sprite may end at a small one)
                art: self.stands.get(f).map_or(ball.art, |s| s.big),
                ..ball
            })
            .collect();
        let sign = self.art.request.as_ref().map(|r| (r, self.backs_right(r)));
        let scene = Scene {
            kit: &self.kit,
            place: &self.place,
            sheet: &sheet,
            led,
            now,
            crowd: Some(
                self.crowd
                    .audience(now, &self.people, &self.fighters, &self.colors, &self.rings, sign),
            ),
            struck: &struck,
            rings: self.ringed(now.tp).map(|at| air::RingAt::new(&now.view, at)).collect(),
            balls: &balls,
            open: 1.0 - self.top_bar.shown(now.t),
            heat,
            hold,
            glints: self.victory.as_ref().map_or(Vec::new(), |v| v.glints(now.tp)),
        };
        let surfaces = self.place.surfaces();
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
        self.kit.draw(&shot, &scene).img
    }

    /// What stands on the finished picture `img`: the wall's words, the side banner, the cards
    /// and the top bar.
    fn screen(&self, img: &mut Rgb8, log: &mut DrawLog, now: &Now) {
        let (t, view, rings) = (now.t, &now.view, &self.rings);
        self.banners.note_wall_name(log, view, t);
        self.cards.note_wall_name(log, view, t);
        let paint = Paint {
            colors: &self.colors,
            rings,
            kit: Some(&self.kit),
            stands: &self.stands,
        };
        self.banners.draw_banner(img, log, t, &paint);
        self.cards.draw(img, log, t, view, &self.fighters, &self.places, &paint);
        // over a card's light, and over a fighter that lands on a square under it
        self.top_bar.draw(img, log, t, &self.places, &paint);
    }

    /// Whether the request's sign is held up on the right: the fighter it backs stands on the right half.
    fn backs_right(&self, request: &RequestArt) -> bool {
        request
            .pick
            .and_then(|f| self.m.fighters.get(f))
            .is_some_and(|f| 2 * i32::from(f.start.c) >= i32::from(self.m.stage))
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::pen::View as Flat;
    use super::*;
    use crate::boxlook::View;
    use crate::config::{H, W};
    use crate::img::Img;
    use crate::sprite::{Face, Mesh};
    use bf_core::dmath;
    use bf_stagedive::kit::Size;
    use bf_stagedive::lineup::{Formation, Kind};
    use bf_stagedive::play::{Setup, run};
    use bf_stagedive::power::What;
    use bf_stagedive::record::{FighterInfo, Floor, Out, TimedEvent, Turn, TurnPlay};
    use bf_stagedive::stage::Sq;
    use bf_stagedive::time::Clock;
    use bf_stagedive::world::MoveEnd;
    use std::sync::OnceLock;

    /// Recorded matches of every kind, head count and several bar counts, for the picture's tests.
    pub(crate) fn matches() -> &'static [Match] {
        static MATCHES: OnceLock<Vec<Match>> = OnceLock::new();
        MATCHES.get_or_init(|| {
            let line = |kind: Kind, sides: &[&[&str]], bars: u32, seed: u64| {
                let names: Vec<Vec<String>> = sides
                    .iter()
                    .map(|s| s.iter().map(|n| n.to_string()).collect())
                    .collect();
                let clock = Clock::of_tempo(f64::from(bars) * 240.0 / VIDEO);
                let setup = Setup::new(kind, &names, None, None, Formation::Line, clock, seed).unwrap();
                run(&setup, true)
            };
            let mut all = Vec::new();
            for seed in 0..3 {
                all.push(line(Kind::Duel, &[&["BASS TRUMPET"], &["TRUMPET"]], 24, seed));
                all.push(line(Kind::Squads, &[&["FLUTE"; 3], &["EUPHONIUM"; 3]], 30, seed));
                all.push(line(
                    Kind::Pairs,
                    &[&["FLUTE", "CLARINET"], &["TUBA", "TRUMPET"]],
                    37,
                    seed,
                ));
                all.push(line(Kind::FreeForAll, &[&["FLUTE"], &["TUBA"], &["TRUMPET"]], 44, seed));
                all.push(line(
                    Kind::FreeForAll,
                    &[&["FLUTE"], &["TUBA"], &["TRUMPET"], &["CELLO"], &["HARP"], &["VIOLA"]],
                    42,
                    seed,
                ));
            }
            all
        })
    }

    /// A recorded Free For All whose floor cracks and gives way, with fighters falling in.
    pub(crate) fn cracking() -> &'static Match {
        static MATCH: OnceLock<Match> = OnceLock::new();
        MATCH.get_or_init(|| {
            let names: Vec<Vec<String>> = ["TIMPANI", "MARIMBA", "SOUSAPHONE", "UKULELE"]
                .iter()
                .map(|n| vec![n.to_string()])
                .collect();
            let clock = Clock::of_tempo(42.0 * 240.0 / VIDEO);
            (0..200)
                .map(|seed| {
                    let setup = Setup::new(Kind::FreeForAll, &names, None, None, Formation::Line, clock, seed).unwrap();
                    run(&setup, true)
                })
                .find(|m| m.turns.iter().any(|t| t.outs.iter().any(|o| o.hole)))
                .expect("a seed where someone falls into a hole")
        })
    }

    /// Each of the 49 kits as a squad of 2 against two TUBAs (30 bars, the first seed where the kit's side plays its
    /// own power), in the kits' order.
    pub(crate) fn every_kit() -> &'static [Match] {
        static MATCHES: OnceLock<Vec<Match>> = OnceLock::new();
        MATCHES.get_or_init(|| {
            let clock = Clock::of_tempo(30.0 * 240.0 / VIDEO);
            bf_stagedive::kit::KITS
                .iter()
                .map(|k| {
                    let names = vec![vec![k.fighter.to_string(); 2], vec!["TUBA".to_string(); 2]];
                    // the first seed where the kit's side plays its own power at least once
                    (0..50)
                        .map(|seed| {
                            let setup =
                                Setup::new(Kind::Squads, &names, None, None, Formation::Line, clock, seed).unwrap();
                            run(&setup, true)
                        })
                        .find(|m| {
                            m.turns
                                .iter()
                                .any(|t| t.mover.is_some_and(|f| m.fighters[f].side == 0) && t.play == TurnPlay::Move)
                        })
                        .unwrap_or_else(|| panic!("{}: a seed where it plays its own power", k.fighter))
                })
                .collect()
        })
    }

    /// The clock of the hand-made matches: 30 bars.
    pub(crate) fn hand_clock() -> Clock {
        Clock::of_tempo(30.0 * 240.0 / VIDEO)
    }

    /// A hand-made turn `n` of side `side`, played by `mover` with its own power: `events` land on the one (an event
    /// that puts someone out is struck a beat before), and `outs` (who, by, over) dive in on it.
    pub(crate) fn hand_turn(
        n: u32,
        side: u8,
        mover: usize,
        events: Vec<What>,
        outs: &[(usize, usize, (i8, i8))],
    ) -> Turn {
        let clock = hand_clock();
        let (t_one, beat) = (clock.t_one(n), clock.bar / 4.0);
        let events = events
            .into_iter()
            .map(|what| {
                let out = matches!(&what, What::Moved(mv) | What::Thrown(mv) if matches!(mv.end, MoveEnd::Out { .. }));
                TimedEvent {
                    t: t_one,
                    t_strike: if out { t_one - beat } else { t_one },
                    what,
                }
            })
            .collect();
        Turn {
            n,
            round: 1,
            side,
            mover: Some(mover),
            t_start: clock.t_aim(n),
            t_one,
            t_end: clock.t_end(n),
            play: TurnPlay::Move,
            pops: Vec::new(),
            steps: Vec::new(),
            events,
            falls: Vec::new(),
            outs: outs
                .iter()
                .map(|&(who, by, (c, r))| Out {
                    t: t_one,
                    who,
                    by: Some(by),
                    over: Sq::new(c, r),
                    hole: false,
                    friendly: false,
                })
                .collect(),
            on_stage: Vec::new(),
            teetering: Vec::new(),
            floor: Floor::default(),
        }
    }

    /// A hand-made match of `kind` on a 5 x 5 stage: the `fighters` (name, side, start square) and the `turns`.
    pub(crate) fn hand_made(kind: Kind, fighters: &[(&str, u8, (i8, i8))], turns: Vec<Turn>) -> Match {
        Match {
            kind,
            stage: 5,
            seed: 0,
            clock: hand_clock(),
            fighters: fighters
                .iter()
                .map(|&(name, side, (c, r))| FighterInfo {
                    side,
                    name: name.to_string(),
                    size: Size::Medium,
                    start: Sq::new(c, r),
                })
                .collect(),
            order: (0..fighters.iter().map(|f| f.1 + 1).max().unwrap_or(0)).collect(),
            turns,
            unlocks: Vec::new(),
            rounds: Vec::new(),
            winner: None,
            ko_turn: None,
            t_ko: None,
        }
    }

    /// The flat page the floor's shapes are drawn on alone in the tests: a floor of up to 8 squares on a 360 x 640
    /// picture.
    pub(crate) fn flat_page() -> Flat {
        Flat::frame(350.0, 350.0, 0.4)
    }

    /// What `sheet` shows of what was drawn on it, on the page of [`flat_page`].
    pub(crate) fn flat_sheet(sheet: &Sheet, geo: &Geo) -> Rgb8 {
        let mut img: Rgb8 = Img::new(360, 640, 3);
        for y in 0..img.h {
            for x in 0..img.w {
                let p = flat_floor(x, y);
                if (0.0..geo.side()).contains(&p.0) && (0.0..geo.side()).contains(&p.1) {
                    img.px_mut(x, y)
                        .copy_from_slice(&sheet.shown(p.0 as usize, p.1 as usize));
                }
            }
        }
        img
    }

    /// The powers alone at `t`, on a black stage: the stage's top on the page of [`flat_page`], and the rest.
    pub(crate) fn flat_powers(
        m: &Match,
        (pw, fs): (&Powers, &Fighters),
        t: f64,
        cols: &[V3],
        rings: &[V3],
    ) -> (Rgb8, Struck) {
        let geo = Geo::new(m.stage);
        let mut sheet = Sheet::black(&geo);
        let struck = pw.draw(&mut sheet, t, fs, cols, rings);
        (flat_sheet(&sheet, &geo), struck)
    }

    /// The pixels of `img` that are not black.
    pub(crate) fn lit(img: &Rgb8) -> usize {
        img.data.chunks(3).filter(|p| p.iter().any(|&v| v > 0)).count()
    }

    /// A ball's floor point and radius on the page of [`flat_page`].
    pub(crate) fn flat_ball((at, r): ((f64, f64), f64)) -> ((f64, f64), f64) {
        let v = flat_page();
        (v.at(at), r * v.z)
    }

    /// The floor point under the middle of pixel `(x, y)` of the page of [`flat_page`].
    pub(crate) fn flat_floor(x: usize, y: usize) -> (f64, f64) {
        let v = flat_page();
        let back = |p: usize, half: f64, c: f64| (p as f64 + 0.5 - half) / v.z + c;
        (back(x, v.w / 2.0, v.cx), back(y, v.h / 2.0, v.cy))
    }

    /// The picture of `m` with `art`, each fighter's instrument a plain box.
    /// The picture at 30 frames a second of a match the tests keep (a fixture, a kit's), built once and shared by
    /// every rule that looks at it: `full` with the request's art. A rule that changes a picture builds its own.
    pub(crate) fn kept(m: &'static Match, full: bool) -> &'static DivePicture {
        type Kept = (usize, bool, Arc<OnceLock<&'static DivePicture>>);
        static KEPT: std::sync::Mutex<Vec<Kept>> = std::sync::Mutex::new(Vec::new());
        let key = (std::ptr::from_ref(m) as usize, full);
        let cell = {
            let mut all = KEPT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            match all.iter().find(|k| (k.0, k.1) == key) {
                Some(k) => k.2.clone(),
                None => {
                    all.push((key.0, key.1, Arc::default()));
                    all[all.len() - 1].2.clone()
                }
            }
        };
        // (built outside the list's lock: two rules may build two pictures at once)
        cell.get_or_init(|| {
            let art = if full { full_art(m, 30) } else { art(m, 30) };
            Box::leak(Box::new(picture(m, art)))
        })
    }

    pub(crate) fn picture(m: &Match, art: DiveArt) -> DivePicture {
        let balls = art.colors.iter().map(|&c| plain_ball(c)).collect();
        DivePicture::new(Arc::new(m.clone()), art, balls).expect("the picture")
    }

    /// A glass ball in colour `color` with a box in it.
    pub(crate) fn plain_ball(color: [u8; 3]) -> BallArt {
        let mut mesh = Mesh { faces: Vec::new() };
        for axis in 0..3 {
            for side in [-1.0, 1.0] {
                let corner = |u: f64, v: f64| {
                    let mut p = [0.0; 3];
                    (p[axis], p[(axis + 1) % 3], p[(axis + 2) % 3]) = (0.45 * side, 0.45 * u, 0.45 * v);
                    p
                };
                let mut n = [0.0; 3];
                n[axis] = side;
                mesh.faces.push(Face {
                    p: vec![
                        corner(-1.0, -1.0),
                        corner(1.0, -1.0),
                        corner(1.0, 1.0),
                        corner(-1.0, 1.0),
                    ],
                    n,
                    rgb: [230.0, 190.0, 60.0],
                    two: true,
                    emit: false,
                    gid: 2,
                    spec: 0.0,
                });
            }
        }
        BallArt {
            look: Box::new(crate::look::DefaultLook),
            mesh,
            color,
            dark: color.map(|c| c / 3),
            view: (20.0, 10.0, 0.0),
        }
    }

    /// The camera of `pic` at `t`.
    fn view_at(pic: &DivePicture, t: f64) -> View {
        pic.geo.view(cam_at(&pic.cam, t), (0.0, 0.0))
    }

    /// The words and boxes of frame `f` of `pic`, drawn without the world under them.
    /// Every twelfth frame's words (at 30 a second) of fixture `i`'s picture with a request, the cracking floor's the
    /// last: drawn once, for the rules that look at a whole fight's words.
    fn words_of(i: usize) -> &'static [(usize, DrawLog)] {
        static WORDS: [OnceLock<Vec<(usize, DrawLog)>>; 32] = [const { OnceLock::new() }; 32];
        WORDS[i].get_or_init(|| {
            let pic = kept(matches().get(i).unwrap_or_else(|| cracking()), true);
            let frames = (0..pic.nf()).step_by(12);
            frames.map(|f| (f, log_of(pic, f))).collect()
        })
    }

    fn log_of(pic: &DivePicture, f: usize) -> DrawLog {
        let now = pic.now(f as f64 / f64::from(pic.fps()), [0.0; 3]);
        let mut log = DrawLog::new();
        pic.screen(&mut Img::new(W, H, 3), &mut log, &now);
        log
    }

    /// `job(i)` for every `i` below `n`, on four threads.
    fn on_threads(n: usize, job: impl Fn(usize) + Sync) {
        std::thread::scope(|s| {
            for k in 0..4 {
                let job = &job;
                s.spawn(move || (k..n).step_by(4).for_each(job));
            }
        });
    }

    /// The art with a request.
    fn full_art(m: &Match, fps: u32) -> DiveArt {
        let mut a = art(m, fps);
        a.request = Some(RequestArt {
            handles: vec!["@stagediver_99".to_string()],
            comment: "push them all off".to_string(),
            pick: Some(0),
        });
        a
    }

    /// The frames worth looking at in `m` at 30 fps: around every turn's wind-up, strike, one and end, and
    /// every dive and catch.
    fn key_frames(m: &Match) -> Vec<usize> {
        let beat = m.clock.bar / 4.0;
        let mut ts: Vec<f64> = vec![0.0, 60.98];
        for turn in &m.turns {
            ts.extend([turn.t_start - beat, turn.t_start + 1.5 * beat, turn.t_one - beat / 2.0]);
            ts.extend([turn.t_one + 0.05, turn.t_one + beat / 2.0, turn.t_end - 0.05]);
            for o in &turn.outs {
                ts.extend([o.t - 0.2, o.t + 0.1, o.t + 0.8, o.t + 3.0, o.t + 6.0]);
            }
        }
        let mut fs: Vec<usize> = ts
            .iter()
            .filter(|t| (0.0..61.0).contains(*t))
            .map(|t| (t * 30.0) as usize)
            .collect();
        fs.sort();
        fs.dedup();
        fs
    }

    pub(crate) fn art(m: &Match, fps: u32) -> DiveArt {
        let n = m.fighters.len();
        DiveArt {
            names: m.fighters.iter().map(|f| f.name.clone()).collect(),
            colors: (0..n).map(|i| [60 + 30 * i as u8, 120, 200 - 20 * i as u8]).collect(),
            rings: vec![
                [255, 214, 60],
                [176, 98, 255],
                [80, 220, 120],
                [255, 90, 90],
                [90, 200, 255],
                [240, 240, 240],
            ],
            request: None,
            fps,
        }
    }

    #[test]
    fn frames_are_the_frame_number_alone() {
        fn send_sync<T: Send + Sync>() {}
        send_sync::<DivePicture>();
        let m = &matches()[1];
        let pic = kept(m, true);
        assert_eq!(pic.nf(), 1830);
        // around a strike: the same on one thread twice, on four at once, and from another picture of the match
        let f = (m.turns[2].t_one * 30.0) as usize + 3;
        let a = pic.frame_logged(f);
        assert_eq!((a.0.w, a.0.h, a.0.c), (360, 640, 3));
        assert!(a == pic.frame_logged(f), "the same frame twice");
        let other = picture(m, full_art(m, 30));
        on_threads(4, |i| {
            // each thread comes to it from another frame
            other.frame(f + 7 * i + 1);
            assert!(a == other.frame_logged(f), "the same frame on thread {i}");
        });
        assert!(pic.frame(5000) == pic.frame(1829), "past the end: the last frame");
        assert_eq!(picture(m, art(m, 60)).nf(), 3660);
        assert!(pic.cover_frame() == pic.frame((m.clock.bar * COVER * 30.0).round() as usize));
    }

    /// Every fixture and every kit's own strikes and specials draw, on every size of stage, with a request and without.
    #[test]
    fn every_fixture_and_every_fighter_draws() {
        let mut jobs: Vec<(&Match, Vec<usize>)> = Vec::new();
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            jobs.push((m, key_frames(m).into_iter().skip(7 * i % 47).step_by(47).collect()));
        }
        // the biggest stage, full
        let names = ["FLUTE", "TUBA"].map(|n| vec![n.to_string(); 4]);
        let clock = Clock::of_tempo(30.0 * 240.0 / VIDEO);
        let big = Setup::new(Kind::Squads, &names, Some(8), None, Formation::Line, clock, 5).unwrap();
        let big = run(&big, true);
        assert_eq!((big.stage, big.fighters.len()), (8, 8));
        jobs.push((&big, key_frames(&big).into_iter().step_by(41).collect()));
        on_threads(jobs.len(), |i| {
            let (m, fs) = &jobs[i];
            // (every kit's own moves and the specials: `no_strike_whites_out_the_picture`)
            let pic = picture(m, if i % 2 == 0 { full_art(m, 30) } else { art(m, 30) });
            for &f in fs {
                let img = pic.frame(f);
                let first = img.px(0, 0);
                assert!(img.data.chunks(3).any(|p| p != first), "job {i} frame {f}: one colour");
            }
        });
    }

    /// Where the kit draws each fighter on the stage is where the camera puts it at the height it is drawn at (its bob
    /// counted in), within 2 pixels.
    #[test]
    fn fighters_are_drawn_where_the_camera_puts_them() {
        let mut seen = std::sync::atomic::AtomicUsize::new(0);
        on_threads(matches().len(), |i| {
            let m = &matches()[i];
            let pic = kept(m, false);
            let turn = &m.turns[(i % 3).min(m.turns.len() - 1)];
            let t = ((turn.t_end - 0.1) * 30.0).round() / 30.0;
            let now = pic.now(t, [0.0; 3]);
            let place = pic.kit.draw(
                &Shot {
                    balls: &pic
                        .fighters
                        .balls(now.tp, now.t)
                        .into_iter()
                        .map(|b| b.1)
                        .collect::<Vec<_>>(),
                    ..empty_shot(&now)
                },
                &Bare,
            );
            // (one the close view leaves out of the frame is not drawn)
            let want: Vec<_> = (0..m.fighters.len())
                .filter_map(|f| pic.fighters.drawn3(f, now.tp).map(|b| (f, b)))
                .filter(|&(_, (at, r))| {
                    let ((x, y), rp) = geo::on_screen(&now.view, at, r);
                    dmath::hypot(x - x.clamp(0.0, W as f64), y - y.clamp(0.0, H as f64)) < rp
                })
                .collect();
            assert!(!want.is_empty());
            assert!(
                place.balls.len() >= want.len(),
                "match {i}: every fighter in the frame is drawn"
            );
            for (f, (at, r)) in want {
                let ((x, y), rp) = geo::on_screen(&now.view, at, r);
                let b = near(&place.balls, (x, y));
                assert!(
                    (b.s.0 - x).abs() <= 2.0 && (b.s.1 - y).abs() <= 2.0 && (b.rp - rp).abs() <= 1.0,
                    "match {i}: fighter {f} at {:?} r {}, wanted ({x:.1}, {y:.1}) r {rp:.1}",
                    b.s,
                    b.rp
                );
                seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        });
        assert!(*seen.get_mut() > 40);
    }

    /// The ball of `drawn` nearest screen point `p`.
    fn near(drawn: &[crate::boxlook::DrawnBall], p: (f64, f64)) -> crate::boxlook::DrawnBall {
        let far = |b: &crate::boxlook::DrawnBall| (b.s.0 - p.0).abs() + (b.s.1 - p.1).abs();
        *drawn.iter().min_by(|a, b| far(a).total_cmp(&far(b))).expect("a ball")
    }

    /// A game with nothing of its own: the kit's defaults.
    struct Bare;
    impl crate::boxlook::Hooks for Bare {}

    /// The kit's frame of `now` with nothing in it.
    fn empty_shot(now: &Now) -> Shot<'_> {
        Shot {
            t: now.t,
            view: now.view.clone(),
            rig: now.show.rig.clone(),
            surfaces: &[],
            solids: &[],
            people: &[],
            crowd: Default::default(),
            balls: &[],
            shatters: &[],
            sparks: &[],
            flares: None,
            particles: None,
            bursts: None,
            fringes: &[],
            post: PostNow::default(),
        }
    }

    /// The stage's top of `pic` as a frame at rest shows it, with `rings` under the fighters or with nothing on it: no
    /// ball, no card, no bar.
    fn bare_stage(pic: &DivePicture, t: f64, rings: bool) -> (Rgb8, Now) {
        let led = Led::rest(&pic.geo, t, pic.m.clock.bar / 4.0, pic.sides.map(v3));
        let now = pic.now(t, led.mean());
        let mut sheet = pic.boards.clone();
        pic.place.draw_rims(&mut sheet, now.pulse());
        if rings {
            pic.fighters.draw_rings(&mut sheet, now.tp, &pic.rings);
        }
        let scene = Scene {
            glints: Vec::new(),
            kit: &pic.kit,
            place: &pic.place,
            sheet: &sheet,
            led: &led,
            now: &now,
            crowd: None,
            struck: &Struck::default(),
            rings: Vec::new(),
            balls: &[],
            open: 0.0,
            heat: Vec::new(),
            hold: Vec::new(),
        };
        let surfaces = pic.place.surfaces();
        let shot = Shot {
            surfaces: &surfaces,
            ..empty_shot(&now)
        };
        (pic.kit.draw(&shot, &scene).img, now)
    }

    /// The hue of a colour, degrees.
    fn hue([r, g, b]: V3) -> f64 {
        let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
        let d = (hi - lo).max(1e-9);
        let h = if hi == r {
            (g - b) / d
        } else if hi == g {
            2.0 + (b - r) / d
        } else {
            4.0 + (r - g) / d
        };
        (h * 60.0).rem_euclid(360.0)
    }

    /// The mean colour of the box of `reach` pixels round `(x, y)`.
    fn mean_at(img: &Rgb8, (x, y): (f64, f64), reach: i32) -> V3 {
        let (mut sum, mut n) = ([0.0; 3], 0.0);
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let p = img.px((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                for c in 0..3 {
                    sum[c] += f64::from(p[c]);
                }
                n += 1.0;
            }
        }
        sum.map(|v| v / n)
    }

    /// The fighters' rings keep their side's hue all round, whichever coloured light falls on them.
    #[test]
    fn rings_read_in_their_sides_colours_all_round() {
        let m = &matches()[1];
        // gold against violet, and two sides whose rings are nearly the same
        for sides in [[[255, 214, 60], [176, 98, 255]], [[80, 220, 120], [70, 214, 150]]] {
            rings_read(m, sides);
        }
    }

    fn rings_read(m: &Match, sides: [[u8; 3]; 2]) {
        let mut art = art(m, 30);
        art.rings[..2].copy_from_slice(&sides);
        let pic = picture(m, art);
        // the first turn's end: everyone stands, nobody winds up
        let t = m.clock.bar + 0.1;
        let (img, now) = bare_stage(&pic, t, true);
        let mut worst = 0.0f64;
        for f in 0..m.fighters.len() {
            let Some(((x, y), r)) = pic.fighters.ball(f, now.tp) else {
                continue;
            };
            for k in 0..6 {
                let a = std::f64::consts::TAU * (f64::from(k) + 0.5) / 6.0;
                let mid = r * fighters::ring_mid();
                let (fx, fy) = (x + mid * dmath::cos(a), y + mid * dmath::sin(a));
                let p = now.view.to_screen(fx, fy, 0.0);
                let on = 8.0..pic.geo.side() - 8.0;
                if !on.contains(&fx) || !on.contains(&fy) || p.0 < 2.0 || p.0 > 357.0 {
                    continue;
                }
                // the dither is a pattern of single pixels: the strongest of the small means round the point
                let got = [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]
                    .map(|d| mean_at(&img, (p.0 + d.0, p.1 + d.1), 1))
                    .into_iter()
                    .max_by(|a, b| {
                        let s = |c: &V3| c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]);
                        s(a).total_cmp(&s(b))
                    })
                    .unwrap();
                let off = (hue(got) - hue(pic.rings[f]) + 180.0).rem_euclid(360.0) - 180.0;
                worst = worst.max(off.abs());
                assert!(
                    off.abs() <= 20.0,
                    "fighter {f} point {k}: {got:?} is {off:.0} degrees off its side"
                );
            }
        }
        eprintln!("the rings' worst hue: {worst:.0} degrees off");
    }

    /// The whole-stage view of a stage `side` squares wide with everyone on it, at `t`: the world without the screen's bar
    /// and cards, and without the crowd, whose raised arms and phones stand before the stage's foot.
    fn whole_stage(side: u8, t: f64, kind: usize) -> (DivePicture, Now, Rgb8) {
        let mut m = matches()[kind].clone();
        m.stage = side;
        let mut pic = picture(&m, art(&m, 30));
        pic.people.all.clear();
        let mut now = pic.now(t, [40.0, 20.0, 90.0]);
        let (x, y, _) = pic.geo.whole();
        now.view = pic.geo.view((x, y, 1.0), (0.0, 0.0));
        let img = pic.world(&now, &pic.led(t));
        (pic, now, img)
    }

    /// The festival shows in the whole-stage view of every stage: its trees, tents, hanging speakers and festoons inside
    /// the frame and clear of the top bar, the footlights warm white, a horn apart from its box.
    #[test]
    fn the_festival_stands_in_the_frame() {
        on_threads(4, |i| {
            let side = 5 + i as u8;
            let (pic, now, img) = whole_stage(side, 3.0, 1);
            let wall_top = pic.geo.wall_box(&now.view).1;
            let mut seen: Vec<(&str, usize)> = Vec::new();
            for (what, p) in pic.place.landmarks() {
                let s = now.view.to_screen(p.0, p.1, p.2);
                let inside = s.0 >= 1.0 && s.0 < 359.0 && s.1 >= 1.0 && s.1 < 639.0;
                // (the bar's rows)
                let clear = !(95.0..153.0).contains(&s.1);
                if inside && clear {
                    match seen.iter_mut().find(|k| k.0 == what) {
                        Some(k) => k.1 += 1,
                        None => seen.push((what, 1)),
                    }
                }
                let at = || mean_at(&img, s, 0);
                match what {
                    "tree" | "tent" => {
                        assert!(inside && clear && s.1 < wall_top - 4.0, "{side}: a {what} at {s:?}");
                        // dark under its top, the bright sky beside it (clear of a tent's pole, whatever beam crosses)
                        let sum = |(x, y): (f64, f64)| mean_at(&img, (s.0 + x, s.1 + y), 0).iter().sum::<f64>();
                        let under = [(-3.0, 6.0), (0.0, 6.0), (3.0, 6.0)]
                            .map(sum)
                            .into_iter()
                            .fold(765.0, f64::min);
                        let sky = [(-8.0, -5.0), (8.0, -5.0)].map(sum).into_iter().fold(0.0, f64::max);
                        assert!(
                            under < 0.7 * sky,
                            "{side}: a {what} at {s:?}: {under} against the sky's {sky}"
                        );
                    }
                    "footlight" => {
                        let c = at();
                        assert!(
                            c[0] > 215.0 && c[1] > 175.0 && c[2] > 110.0 && c[0] >= c[1] && c[1] > c[2],
                            "{side}: a footlight at {s:?} is {c:?}"
                        );
                    }
                    _ => {}
                }
            }
            for (what, least) in [("tree", 1), ("tent", 2), ("speaker", 2), ("bulb", 12), ("footlight", 6)] {
                let n = seen.iter().find(|k| k.0 == what).map_or(0, |k| k.1);
                assert!(n >= least, "{side}: {n} of a {what} in the frame, wanted {least}");
            }
            // each horn against its own box's dark cone, on the boxes inside the frame's sides
            let marks = pic.place.landmarks();
            let on = |p: (f64, f64, f64)| now.view.to_screen(p.0, p.1, p.2);
            let mut pairs = 0;
            for k in 0..marks.len() - 1 {
                if marks[k].0 != "horn" {
                    continue;
                }
                let (horn, cone) = (on(marks[k].1), on(marks[k + 1].1));
                if [horn, cone].iter().any(|s| s.0 < 1.0 || s.0 > 358.0) {
                    continue;
                }
                let bright = |s| mean_at(&img, s, 0).iter().sum::<f64>();
                pairs += usize::from(bright(horn) > bright(cone) + 25.0);
            }
            assert!(pairs >= 2, "{side}: {pairs} horns show on their boxes");
        });
    }

    /// Whatever shines round it, the stage stays the brightest thing: the sky's strip and the ground beside the stage are
    /// darker than the boards in the middle of it.
    #[test]
    fn the_stage_is_the_brightest_thing() {
        on_threads(8, |i| {
            let (side, kind) = (5 + (i % 4) as u8, [1, 4][i / 4]);
            let (mut pic, mut now, _) = whole_stage(side, 3.0, kind);
            // the light follows the camera: here it is the one of the whole-stage view
            let (x, y, _) = pic.geo.whole();
            now.show = ShowNow::new(&pic.kit, &pic.geo, pic.sides, now.t, now.beat, now.show.wall, (x, y));
            if let Some((at, k)) = pic.fighters.mover(now.tp) {
                now.show.follow(at, k);
            }
            // the place alone: neither a strike's things and light (at this moment one swings a slide over the ground
            // beside the stage) nor, below, a ball is part of it
            pic.powers = Powers::new(&hand_made(Kind::Duel, &[], Vec::new()), &pic.geo);
            let img = pic.world(&now, &pic.led(now.t));
            let (w, u) = (pic.geo.side(), pic.geo.side() / 700.0);
            let luma = |s: (f64, f64)| {
                let p = mean_at(&img, s, 0);
                0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]
            };
            let mean = |all: Vec<f64>| all.iter().sum::<f64>() / all.len() as f64;
            let grid = |a: (f64, f64), b: (f64, f64)| {
                (0..900).map(move |k| {
                    let (i, j) = (f64::from(k % 30) + 0.5, f64::from(k / 30) + 0.5);
                    (a.0 + (b.0 - a.0) * i / 30.0, a.1 + (b.1 - a.1) * j / 30.0)
                })
            };
            let on = |p: (f64, f64), h: f64| now.view.to_screen(p.0, p.1, h);
            // (one may fly past the stage's edge)
            let balls = (0..matches()[kind].fighters.len()).filter_map(|f| pic.fighters.ball3(f, now.tp));
            let balls: Vec<_> = balls.map(|(at, r)| geo::on_screen(&now.view, at, r)).collect();
            let clear = |s: &(f64, f64)| balls.iter().all(|(c, r)| dmath::hypot(s.0 - c.0, s.1 - c.1) > 1.2 * r);
            let boards = grid((0.1 * w, 0.1 * w), (0.9 * w, 0.9 * w)).map(|p| on(p, 0.0));
            let stage = mean(boards.filter(clear).map(luma).collect());
            let edge = pic.geo.wall_box(&now.view).1;
            let sky = mean(grid((40.0, 1.0), (320.0, edge - 4.0)).map(luma).collect());
            // the field beside the stage, where the stage does not hide it, past its strip's own glow
            let ground = |x0: f64, x1: f64| {
                let spots = grid((x0, 0.15 * w), (x1, 0.85 * w)).map(|p| on(p, Geo::FIELD_H));
                let seen = |s: &(f64, f64)| {
                    let over = now.view.to_plane(s.0, s.1, 0.0).map_or(0.0, |p| p.0);
                    s.0 >= 1.0 && s.0 < 359.0 && !(-12.0..w + 12.0).contains(&over)
                };
                let seen: Vec<f64> = spots.filter(seen).filter(clear).map(luma).collect();
                assert!(seen.len() > 60, "{side}: {} points of the ground", seen.len());
                mean(seen)
            };
            let beside = ground(-90.0 * u, -34.0).max(ground(w + 34.0, w + 90.0 * u));
            assert!(
                sky < 0.85 * stage,
                "{side}: the sky {sky:.0} against the stage {stage:.0}"
            );
            assert!(
                beside < 0.65 * stage,
                "{side}: the ground {beside:.0} against the stage {stage:.0}"
            );
        });
    }

    /// The stage is lit from below in front: a warm pool under each footlight on the pit's floor, fading outward, the
    /// strip's cyan between the pools, and warm light on the low speakers' tops at the stage.
    #[test]
    fn the_stages_foot_is_lit() {
        on_threads(4, |i| {
            let side = 5 + i as u8;
            let (pic, now, img) = whole_stage(side, 3.0, 1);
            let (w, front) = (pic.geo.side(), pic.geo.front());
            let mean = |points: Vec<(f64, f64, f64)>| -> V3 {
                let n = points.len() as f64;
                let all = points
                    .into_iter()
                    .map(|(x, y, h)| mean_at(&img, now.view.to_screen(x, y, h), 0));
                all.fold([0.0; 3], |sum, c| std::array::from_fn(|k| sum[k] + c[k] / n))
            };
            // the pit between the low speakers, before the crowd's first row: under the lamps and between them
            let pit = |at: f64, d: f64| {
                let xs = (0..2 * u32::from(side)).map(|k| 50.0 * (f64::from(k) + at));
                let xs = xs.filter(|x| (0.26 * w..0.74 * w).contains(x));
                mean(xs.map(|x| (x, front + d, Geo::FIELD_H)).collect())
            };
            let (near, far, gap) = (pit(0.5, 5.0), pit(0.5, 18.0), pit(0.0, 5.0));
            let sum = |c: V3| c.iter().sum::<f64>();
            assert!(
                (10.0..=45.0).contains(&hue(near)),
                "{side}: the pit under the lamps is {near:?}"
            );
            assert!(
                sum(near) > 1.15 * sum(far),
                "{side}: {near:?} at the stage, {far:?} farther out"
            );
            assert!(
                (150.0..=220.0).contains(&hue(gap)),
                "{side}: the pit between the lamps is {gap:?}"
            );
            for [xa, xb, y0, y1, top] in pic.place.subs() {
                let at = |k: f64| {
                    let xs = (1..20).map(|i| xa + (xb - xa) * f64::from(i) / 20.0);
                    mean(xs.map(|x| (x, y0 + (y1 - y0) * k, top)).collect())
                };
                let (lit, edge) = (at(0.15), at(0.85));
                assert!(
                    (10.0..=45.0).contains(&hue(lit)),
                    "{side}: a low speaker's top is {lit:?}"
                );
                assert!(
                    sum(lit) > 1.4 * sum(edge),
                    "{side}: {lit:?} at the stage, {edge:?} at the front edge"
                );
            }
        });
    }

    /// Both sides' strips glow cyan as the front's does, brighter on the beat.
    #[test]
    fn the_sides_strips_glow_and_pulse() {
        let beat = matches()[1].clock.bar / 4.0;
        // on a beat, and just before the next
        let [on, off] = [8.0 * beat + 0.01, 9.0 * beat - 0.02].map(|t| whole_stage(7, t, 1));
        let w = on.0.geo.side();
        let light = |(_, now, img): &(DivePicture, Now, Rgb8), x: f64, y: f64| {
            let s = now.view.to_screen(x, y, 0.0);
            // the strip is two or three pixels wide: the most cyan of the row's few
            (-2..=2)
                .map(|d| mean_at(img, (s.0 + f64::from(d), s.1), 0))
                .max_by(|a, b| (a[1] + a[2] - 2.0 * a[0]).total_cmp(&(b[1] + b[2] - 2.0 * b[0])))
                .unwrap()
        };
        for x in [2.5, w - 2.5] {
            let (mut bright, mut dim) = (0.0, 0.0);
            for k in 1..10 {
                let y = w * f64::from(k) / 10.0;
                let (a, b) = (light(&on, x, y), light(&off, x, y));
                assert!((150.0..=200.0).contains(&hue(a)), "the strip at ({x}, {y}): {a:?}");
                assert!(a[1] > 170.0 && a[2] > 170.0, "the strip at ({x}, {y}): {a:?}");
                bright += a.iter().sum::<f64>();
                dim += b.iter().sum::<f64>();
            }
            assert!(
                bright > dim + 9.0,
                "the strip at {x} pulses: {bright:.0} on the beat, {dim:.0} off"
            );
        }
    }

    /// The gold and orange lamps and the sun read as gold and orange in the finished picture, never olive.
    #[test]
    fn warm_lights_stay_warm() {
        // a match of sides (gold on the left), and a Free For All (orange on the right)
        for (kind, lamps) in [(1, 0..3), (4, 3..6)] {
            let (pic, now, img) = whole_stage(7, 3.0, kind);
            for l in &now.show.lamps[lamps] {
                // between the lens' hot middle and its edge
                let s = now.view.to_screen(l.at.0, l.at.1, l.at.2);
                let r = 0.68 * 13.0 * now.view.px_per_unit(l.at.0, l.at.1, l.at.2);
                for d in [(-r, 0.0), (r, 0.0), (0.0, 0.72 * r)] {
                    let c = mean_at(&img, (s.0 + d.0, s.1 + d.1), 0);
                    assert!(
                        (25.0..=50.0).contains(&hue(c)),
                        "a lamp of match {kind} at {s:?} + {d:?}: {c:?}, hue {:.0}",
                        hue(c)
                    );
                    assert!(c[0] > 150.0, "a lamp of match {kind} burns: {c:?}");
                }
            }
            let sun = pic.place.sun_at();
            let s = now.view.to_screen(sun.0, sun.1, sun.2);
            let c = mean_at(&img, (s.0, s.1 - 6.0), 1);
            assert!(
                (25.0..=50.0).contains(&hue(c)) && c[0] > 200.0,
                "the sun: {c:?}, hue {:.0}",
                hue(c)
            );
        }
    }

    /// All the lamps' beams together lay at most 18 of 255 on what the bar's foot and the stage show, so no fighter is
    /// washed out, until they cross on the winners; over the bar they are stronger.
    #[test]
    fn beams_never_wash_out_a_fighter() {
        let mut over = 0.0f32;
        for kind in [1, 4] {
            let m = &matches()[kind];
            let pic = kept(m, false);
            for k in 0..61 {
                let now = pic.now(f64::from(k), [40.0, 20.0, 90.0]);
                let most = pic.place.beams_most(&now.view, &now.show, banner::TOP_BAR as usize..H);
                // (on the winners, the rest of the stage dark, they are to be seen)
                let limit = if m.t_ko.is_some_and(|ko| f64::from(k) > ko) {
                    88.001
                } else {
                    18.001
                };
                assert!(most <= limit, "match {kind} at {k}: a beam of {most}");
                over = over.max(pic.place.beams_most(&now.view, &now.show, 0..90));
            }
        }
        assert!(over > 40.0, "the beams show against the sky: {over}");
    }

    /// The rule from the first stills' review: on every hit's landing (and the 0.15 s after it) the finished frame still
    /// shows who was hit: its side's colour round it, its own colour and its instrument in it, never a blank disc.
    #[test]
    fn a_hit_fighter_stays_who_it_is() {
        let seen = std::sync::atomic::AtomicUsize::new(0);
        let fixtures = &matches()[..10];
        on_threads(fixtures.len(), |i| {
            let m = &fixtures[i];
            let mut art = art(m, 30);
            let own = [
                [200, 40, 40],
                [40, 150, 60],
                [40, 80, 200],
                [210, 110, 20],
                [120, 40, 190],
                [20, 140, 140],
            ];
            art.colors = (0..m.fighters.len()).map(|f| own[f % own.len()]).collect();
            let pic = picture(m, art);
            for h in pic.fighters.hit_times().into_iter().step_by(3) {
                let f0 = (h.1 * 30.0).ceil() as usize;
                for f in [f0, f0 + 2, f0 + 4] {
                    let (who, t) = (h.0, f as f64 / 30.0);
                    let now = pic.now(t, [0.0; 3]);
                    if now.tp < h.1 || now.tp >= h.1 + 0.15 || t >= pic.cards.on_stage().1 {
                        continue;
                    }
                    let stood = pic
                        .fighters
                        .pose(who, now.tp)
                        .filter(|p| p.fall.is_none() && p.lift == 0.0);
                    let (Some(_), Some((at, r))) = (stood, pic.fighters.ball3(who, now.tp)) else {
                        continue;
                    };
                    let ((x, y), rp) = geo::on_screen(&now.view, at, r);
                    let on = 45.0..=pic.geo.side() - 45.0;
                    if !on.contains(&at.0) || !on.contains(&at.1) {
                        continue;
                    }
                    if x < 1.4 * rp || x > 358.0 - 1.4 * rp || y < banner::TOP_BAR + 40.0 {
                        continue;
                    }
                    let img = pic.frame(f);
                    let px = |x: f64, y: f64| img.px(x.round() as usize, y.round() as usize);
                    // the ball: its own hue in the most of its inside, few pixels near white
                    let (mut washed, mut own, mut all) = (0, 0, 0);
                    for a in -9..=9 {
                        for b in -9..=9 {
                            let (a, b) = (f64::from(a) / 12.0, f64::from(b) / 12.0);
                            if a * a + b * b > 0.5 {
                                continue;
                            }
                            let p = v3([0, 1, 2].map(|c| px(x + a * rp, y + b * rp)[c]));
                            let off = (hue(p) - hue(pic.colors[who]) + 180.0).rem_euclid(360.0) - 180.0;
                            all += 1;
                            washed += usize::from(p.iter().all(|&v| v > 205.0));
                            // (the box inside is yellow: the instrument)
                            let gold = p[0] > p[2] + 60.0 && p[1] > p[2] + 40.0;
                            own += usize::from(off.abs() < 40.0 || gold);
                        }
                    }
                    assert!(
                        washed * 3 <= all && own * 2 >= all,
                        "match {i} frame {f}: fighter {who}: {washed} of {all} washed out, {own} in its own colours"
                    );
                    // the ring's near half (the ball hides the rest): its side's hue
                    // (a teammate's ring blinks red, CO2)
                    let side = if h.2 { fighters::FRIENDLY } else { pic.rings[who] };
                    // (nor do points behind another ball count)
                    let others: Vec<_> = (0..m.fighters.len())
                        .filter(|&o| o != who)
                        .filter_map(|o| pic.fighters.ball3(o, now.tp))
                        .map(|(c, r)| geo::on_screen(&now.view, c, r))
                        .collect();
                    let points: Vec<(f64, f64)> = (1..12)
                        .map(|k| {
                            let a = dmath::PI * f64::from(k) / 12.0;
                            let mid = Geo::BALL_R * fighters::ring_mid();
                            let on = (at.0 + mid * dmath::cos(a), at.1 + mid * dmath::sin(a));
                            now.view.to_screen(on.0, on.1, 0.0)
                        })
                        .filter(|s| {
                            let clear =
                                |&((x, y), r): &((f64, f64), f64)| dmath::hypot(s.0 - x, s.1 - y) > 1.15 * r + 2.0;
                            others.iter().all(clear)
                        })
                        .collect();
                    let near = points
                        .iter()
                        .filter(|s| {
                            [-1.0, 0.0, 1.0].iter().any(|d| {
                                let p = v3([0, 1, 2].map(|c| px(s.0, s.1 + d)[c]));
                                let off = (hue(p) - hue(side) + 180.0).rem_euclid(360.0) - 180.0;
                                let vivid = p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2]);
                                // (the sixth side's ring is white)
                                if side == [240.0; 3] {
                                    p.iter().all(|&v| v > 120.0)
                                } else {
                                    off.abs() <= 25.0 && vivid > 70.0
                                }
                            })
                        })
                        .count();
                    assert!(
                        near * 2 > points.len() || points.len() < 4,
                        "match {i} frame {f}: fighter {who}'s ring shows at {near} of {}",
                        points.len()
                    );
                    seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
        });
        let seen = seen.into_inner();
        assert!(seen > 40, "{seen} hit frames looked at");
    }

    /// [`landings`] says when each dive is over on the picture: a frame before it the fighter still flies, a frame after it
    /// is in the hands; some land later than the record has it.
    #[test]
    fn the_landings_are_the_pictures() {
        let (mut late, mut all) = (0, 0);
        for m in matches() {
            let fighters = Fighters::new(m, &Geo::new(m.stage));
            for (who, t, shown) in landings(m) {
                let falls = |t: f64| fighters.pose(who, picture_time(m, t)).is_some_and(|p| p.fall.is_some());
                assert!(
                    shown >= t && shown < t + 0.6,
                    "fighter {who}: {t:.3}, seen at {shown:.3}"
                );
                assert!(falls(shown - 0.02), "fighter {who} has landed before {shown:.3}");
                assert!(!falls(shown + 0.001), "fighter {who} still flies after {shown:.3}");
                all += 1;
                late += usize::from(shown > t + 0.1);
            }
        }
        assert!(late > 5 && late < all, "{late} of {all} late");
    }

    /// The mover's ring is its side's colour also as it strikes: across the ring's own width white is only the thin edge.
    #[test]
    fn a_strikers_ring_keeps_its_colour() {
        let seen = std::sync::atomic::AtomicUsize::new(0);
        on_threads(10, |i| {
            let m = &matches()[i];
            let pic = kept(m, false);
            for (who, strike) in pic.fighters.strike_times().into_iter().step_by(3) {
                let f0 = (strike * 30.0).ceil() as usize;
                for f in [f0, f0 + 2, f0 + 5] {
                    let t = f as f64 / 30.0;
                    let now = pic.now(t, [0.0; 3]);
                    let stood = pic.fighters.pose(who, now.tp);
                    let stood = stood.filter(|p| p.fall.is_none() && p.lift.abs() < 1.0);
                    let (Some(_), Some((at, r))) = (stood, pic.fighters.ball3(who, now.tp)) else {
                        continue;
                    };
                    if now.tp < strike - 1e-6 || t >= pic.cards.on_stage().1 || pic.rings[who] == [240.0; 3] {
                        continue;
                    }
                    let others: Vec<_> = (0..m.fighters.len())
                        .filter(|&o| o != who)
                        .filter_map(|o| pic.fighters.ball3(o, now.tp))
                        .map(|(c, r)| geo::on_screen(&now.view, c, r))
                        .collect();
                    let img = pic.world(&now, &pic.led(t));
                    // the ring's near half, a line of pixels across its width at each of eleven places
                    let (mut own, mut white, mut all) = (0, 0, 0);
                    for k in 1..12 {
                        let a = dmath::PI * f64::from(k) / 12.0;
                        let on = |out: f64| {
                            let (x, y) = (at.0 + r * out * dmath::cos(a), at.1 + r * out * dmath::sin(a));
                            now.view.to_screen(x, y, 0.0)
                        };
                        let mut line: Vec<(usize, usize)> = (0..20)
                            .map(|s| on(1.0 + 0.01 * f64::from(s)))
                            .filter(|s| s.0 >= 1.0 && s.0 < 359.0 && s.1 >= 153.0 && s.1 < 639.0)
                            .filter(|s| {
                                let clear =
                                    |&((x, y), r): &((f64, f64), f64)| dmath::hypot(s.0 - x, s.1 - y) > 1.15 * r + 2.0;
                                others.iter().all(clear)
                            })
                            .map(|s| (s.0 as usize, s.1 as usize))
                            .collect();
                        line.dedup();
                        for (x, y) in line {
                            let p = v3([0, 1, 2].map(|c| img.px(x, y)[c]));
                            let off = (hue(p) - hue(pic.rings[who]) + 180.0).rem_euclid(360.0) - 180.0;
                            let (hi, lo) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
                            own += usize::from(off.abs() <= 25.0 && hi - lo > 110.0);
                            white += usize::from(lo > 165.0);
                            all += 1;
                        }
                    }
                    // (a ring another ball hides says nothing)
                    if all < 25 {
                        continue;
                    }
                    // (the rest is the band's dark outline)
                    assert!(
                        own * 2 >= all && white * 4 <= own,
                        "match {i} frame {f}: fighter {who}'s ring: {own} of {all} pixels in its own colour, {white} white"
                    );
                    seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
        });
        let seen = seen.into_inner();
        assert!(seen > 40, "{seen} strikes looked at");
    }

    /// The squares read as squares: on the empty stage of either size, neighbours differ by at least 5 of 255.
    #[test]
    fn neighbouring_squares_differ() {
        for side in [matches()[1].stage, 8] {
            let mut m = matches()[1].clone();
            m.stage = side;
            squares_differ(&m);
        }
    }

    fn squares_differ(m: &Match) {
        let pic = picture(m, art(m, 30));
        let (img, now) = bare_stage(&pic, 0.0, false);
        let n = i32::from(m.stage);
        let square = |c: i32, r: i32| {
            let (mut sum, mut count) = (0.0, 0.0);
            for j in 0..12 {
                for i in 0..12 {
                    let at = pic.geo.tc(
                        f64::from(c) + (f64::from(i) - 5.5) / 14.0,
                        f64::from(r) + (f64::from(j) - 5.5) / 14.0,
                    );
                    let s = now.view.to_screen(at.0, at.1, 0.0);
                    let p = img.px((s.0 as usize).min(W - 1), (s.1 as usize).min(H - 1));
                    sum += p.iter().map(|&v| f64::from(v)).sum::<f64>() / 3.0;
                    count += 1.0;
                }
            }
            sum / count
        };
        // against the mean of the two neighbours it stands between, so the light's own fall across the stage is out
        // (the edge squares have a warmer colour of their own)
        for r in 0..n - 1 {
            for c in 2..n - 2 {
                let mid = square(c, r);
                let sides = (square(c - 1, r) + square(c + 1, r)) / 2.0;
                let up = if (c + r) % 2 == 0 { mid - sides } else { sides - mid };
                assert!(up >= 5.0, "square ({c}, {r}): {mid:.1} between {sides:.1}");
            }
        }
    }

    #[test]
    fn fallen_watch_from_their_stack() {
        let all: Vec<&Match> = matches().iter().chain([cracking()]).collect();
        let mut seen = 0;
        for (i, m) in all.into_iter().enumerate() {
            let pic = kept(m, false);
            let crowd = &pic.crowd;
            assert_eq!(
                crowd.catches.len(),
                m.turns.iter().map(|t| t.outs.len()).sum::<usize>(),
                "match {i}: every out is caught"
            );
            // the fallen leave over the last bar (Ruling 43)
            let last_bar = pic.cards.on_stage().1;
            for c in &crowd.catches {
                let side = m.fighters[c.who].side;
                let right = if m.kind == Kind::FreeForAll {
                    c.spot.0 > pic.geo.side() / 2.0
                } else {
                    side == 1
                };
                assert_eq!(
                    c.seat.0 > pic.geo.side() / 2.0,
                    right,
                    "match {i}: fighter {} watches from its own stack",
                    c.who
                );
                // some seconds on (the long way round the front rows takes four) it sits there, watching
                let t = c.t + 6.0;
                if t < c.end && t < last_bar {
                    assert_eq!(crowd.place(c, t), Some((c.seat, false)), "match {i}: fighter {}", c.who);
                    // nobody shares its seat
                    let others = crowd
                        .catches
                        .iter()
                        .filter(|o| o.who != c.who && crowd.place(o, t).is_some_and(|p| p.0 == c.seat));
                    assert_eq!(others.count(), 0, "match {i}: seat {:?} at {t:.2}", c.seat);
                    seen += 1;
                }
            }
            // in the last frame, as in the first, nobody is in the crowd (crowd.rs checks that they are drawn at
            // their seats until then)
            let t = (pic.nf() - 1) as f64 / 30.0;
            assert!(
                crowd.catches.iter().all(|c| crowd.place(c, t).is_none()),
                "match {i}: the fallen have left by the last frame"
            );
        }
        assert!(seen > 20, "{seen} fallen watched");
    }

    /// The box round the stage's top on the screen of `v`.
    fn floor_box(pic: &DivePicture, v: &View) -> (f64, f64, f64, f64) {
        let w = pic.geo.side();
        let (back, left, right) = (
            v.to_screen(0.0, 0.0, 0.0),
            v.to_screen(0.0, w, 0.0),
            v.to_screen(w, w, 0.0),
        );
        (left.0, back.1, right.0, right.1)
    }

    #[test]
    fn no_words_over_the_stage() {
        let mut words = 0;
        let all: Vec<&Match> = matches().iter().chain([cracking()]).collect();
        for (i, m) in all.into_iter().enumerate() {
            let pic = kept(m, true);
            for (f, log) in words_of(i) {
                let v = view_at(pic, *f as f64 / 30.0);
                let (x0, y0, x1, y1) = floor_box(pic, &v);
                // the play's words (the specials' banners); the screen's bar and cards stand on their own plates
                for b in log.boxes.iter().filter(|b| b.kind == crate::ui::Kind::Caption) {
                    words += 1;
                    let over =
                        f64::from(b.x1) > x0 && f64::from(b.x0) < x1 && f64::from(b.y1) > y0 && f64::from(b.y0) < y1;
                    assert!(
                        !over,
                        "match {i} frame {f}: {:?} over the floor {:?}",
                        b,
                        (x0, y0, x1, y1)
                    );
                }
            }
            // the requester's sign stands in the front rows, off the floor
            let (sx, sy) = pic.crowd.sign_spot(false);
            assert!(
                sy > pic.geo.front() && sx >= 0.0,
                "match {i}: the sign at {:?}",
                (sx, sy)
            );
        }
        assert!(words > 100, "{words} words drawn: the specials named their names");
    }

    /// The words and boxes at `t` seconds of `pic` at 30 fps.
    fn log_at(pic: &DivePicture, t: f64) -> DrawLog {
        log_of(pic, (t * 30.0).round() as usize)
    }

    fn infos(log: &DrawLog) -> Vec<&str> {
        log.boxes.iter().map(|b| b.info.as_str()).collect()
    }

    #[test]
    fn words_inside_safe_area() {
        let all: Vec<&Match> = matches().iter().chain([cracking()]).collect();
        let mut words = 0;
        for (i, m) in all.into_iter().enumerate() {
            assert!(words_of(i).len() * 12 >= (VIDEO * 30.0) as usize && m.fighters.len() > 1);
            for (f, log) in words_of(i) {
                let t = *f as f64 / 30.0;
                for b in &log.boxes {
                    words += 1;
                    assert_eq!(
                        crate::config::safe_overshoot(b.x0, b.y0, b.x1, b.y1),
                        0,
                        "match {i} at {t:.2}: {b:?} outside the safe zone"
                    );
                }
            }
        }
        assert!(words > 7_000, "{words} words checked");
    }

    #[test]
    fn cover_frame_is_the_line_up() {
        for (i, m) in matches().iter().enumerate() {
            let pic = kept(m, true);
            let f = (m.clock.bar * COVER * 30.0).round() as usize;
            let (img, log) = pic.frame_logged(f);
            assert!(pic.cover_frame() == img, "match {i}: the cover");
            let words = infos(&log);
            assert!(words.contains(&"STAGE DIVE"), "match {i}: {words:?}");
            assert!(
                words.contains(&"push them all off"),
                "match {i}: the pinned comment, {words:?}"
            );
            if m.kind == Kind::FreeForAll {
                for name in &pic.art.names {
                    assert!(
                        words.iter().any(|w| w.ends_with(name.as_str())),
                        "match {i}: {name} on the card"
                    );
                }
            } else {
                assert!(words.contains(&"VS"), "match {i}: {words:?}");
                for s in 0..2 {
                    let name = hud::side_name(m, &pic.art.names, s);
                    assert!(words.contains(&name.as_str()), "match {i}: {name} on the card");
                }
            }
            // the card's dark glass between its words and balls, whole: not half faded in or out
            let card = (110..430).flat_map(|y| (40..320).map(move |x| (x, y)));
            let dark = card.filter(|&(x, y)| img.px(x, y).iter().all(|&v| v < 70)).count();
            assert!(dark * 5 > 320 * 280, "match {i}: {dark} pixels of dark glass");
        }
    }

    #[test]
    fn ffa_card_shows_the_order() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate().filter(|(_, m)| m.kind == Kind::FreeForAll) {
            let pic = kept(m, true);
            let log = log_of(pic, pic.nf() / 1000);
            let rows: Vec<&crate::ui::Noted> = log
                .boxes
                .iter()
                .filter(|b| f64::from(b.y0) > banner::TOP_BAR)
                .filter(|b| b.info.split_once(' ').is_some_and(|(n, _)| n.parse::<usize>().is_ok()))
                .collect();
            let want: Vec<String> = m
                .order
                .iter()
                .enumerate()
                .map(|(k, &s)| {
                    let f = m.fighters.iter().position(|f| f.side == s).unwrap();
                    format!("{} {}", k + 1, pic.art.names[f])
                })
                .collect();
            let got: Vec<String> = rows.iter().map(|b| b.info.clone()).collect();
            assert_eq!(got, want, "match {i}: the card lists the drawn turn order");
            assert!(rows.windows(2).all(|w| w[0].y0 < w[1].y0), "match {i}: top to bottom");
            let card_vs = log
                .boxes
                .iter()
                .any(|b| b.info == "VS" && f64::from(b.y0) > banner::TOP_BAR);
            assert!(!card_vs, "match {i}: no VS and coin on a Free For All's card");
            seen += 1;
        }
        assert_eq!(seen, 6);
    }

    /// How many lamps of the wall's left tenth are `like`, and how many there are.
    fn share(led: &Led, like: impl Fn(V3) -> bool) -> (usize, usize) {
        let lamps = led.lamps();
        let across = (led.size().0 / (led.size().0 / 84.0)).round() as usize;
        let left = lamps.chunks(across).flat_map(|row| &row[..across / 10]);
        let (mut some, mut all) = (0, 0);
        for &p in left {
            all += 1;
            some += usize::from(like(p));
        }
        (some, all)
    }

    #[test]
    fn ko_wall_is_gold() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let pic = kept(m, false);
            let Some(k) = pic.fighters.ko_shown(m) else { continue };
            // a moment after the landing's flash, and again once the winners are named
            let last = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
            // (until the last bar, when it fades under the line-up card)
            for t in [k + 0.4, cards_close(m) + 0.5].into_iter().filter(|&t| t < last) {
                let f = (t * 30.0).round() as usize;
                let log = log_of(pic, f);
                // the wall carries the K.O.; the bar has none of its own (N4, N5)
                assert!(
                    log.boxes.iter().filter(|b| b.info == "K.O.").count() <= 1,
                    "match {i}: two K.O.s at {t:.2}"
                );
                // the wall alone, from dark: its left end (clear of its words) is gold
                let mut led = Led::dark(&pic.geo);
                let size = led.size();
                pic.cards.draw_ko_wall(&mut led.pen(), size, f as f64 / 30.0);
                // (deeper behind the winners' name, for the beams on them)
                let least = if t > k + 0.5 { 125.0 } else { 195.0 };
                let (gold, all) = share(&led, |p| {
                    // deep gold, brighter and darker where the light moves over it
                    let h = hue(p);
                    (32.0..=50.0).contains(&h) && p[0] >= least && p[2] <= 0.5 * p[0]
                });
                assert!(gold * 10 >= all * 9, "match {i} at {t:.2}: {gold} of {all} gold");
                seen += 1;
            }
        }
        assert!(seen >= 10, "{seen} K.O. walls seen");
    }

    /// The K.O.'s wall is gold on the finished frame too, after the lights, the haze and the grade: its mean over all
    /// of it round the words, once the bar has broken off it.
    #[test]
    fn the_finished_ko_wall_is_gold() {
        let (mut seen, mut hues) = (0, (f64::INFINITY, 0.0));
        for (i, m) in matches().iter().enumerate().step_by(3) {
            let pic = kept(m, false);
            let Some(k) =
                (pic.fighters.ko_shown(m)).filter(|&k| k + 0.6 < (f64::from(m.clock.bars) - 1.0) * m.clock.bar)
            else {
                continue;
            };
            for dt in [0.7, 0.8, 0.95] {
                let f = ((k + dt) * 30.0).round() as usize;
                let img = pic.frame(f);
                let v = view_at(pic, f as f64 / 30.0);
                let (x0, y0, x1, y1) = banner::wall_window(&pic.geo, &v, 0.0);
                let (mut sum, mut n) = ([0.0; 3], 0.0);
                let mut words = DrawLog::new();
                pic.cards.note_wall_name(&mut words, &v, f as f64 / 30.0);
                let on_words = |x: i32, y: i32| {
                    (words.boxes.iter()).any(|b| (b.x0..=b.x1).contains(&x) && (b.y0..=b.y1).contains(&y))
                };
                for y in y0 as usize + 4..y1 as usize - 3 {
                    for x in x0 as usize + 4..x1 as usize - 4 {
                        if on_words(x as i32, y as i32) {
                            continue;
                        }
                        let p = img.px(x, y);
                        for c in 0..3 {
                            sum[c] += f64::from(p[c]);
                        }
                        n += 1.0;
                    }
                }
                let mean = sum.map(|s| s / n);
                let sat = 1.0 - mean[2].min(mean[1]) / mean[0];
                assert!(
                    (35.0..=50.0).contains(&hue(mean)) && sat > 0.5,
                    "match {i}, {dt} s after the K.O.: {mean:?}, hue {:.0}, saturation {sat:.2}",
                    hue(mean)
                );
                hues = (hue(mean).min(hues.0), hue(mean).max(hues.1));
                seen += 1;
            }
        }
        eprintln!("the finished K.O. wall's hue: {:.1} to {:.1}", hues.0, hues.1);
        assert!(seen >= 6, "{seen} frames");
    }

    /// Ruling 59: on the finished frames where the LED wall is at its brightest (the K.O., the winners, the takeovers)
    /// and on the cards, every word on the screen stands out from what is round it at least 4.5 to 1: the lightest
    /// twentieth of its box against the darkest quarter, whichever of them the letters are; and, where its box is that of its
    /// letters, the letters' own pixels against those that touch them (review R4).
    #[test]
    fn every_word_reads_on_the_brightest_wall() {
        let mut seen = 0;
        let mut letters_seen = 0;
        for (i, m) in matches().iter().enumerate().step_by(2) {
            let pic = kept(m, true);
            let mut ts = vec![0.6 * m.clock.bar, 1.4 * m.clock.bar];
            ts.extend(m.t_ko.iter().flat_map(|&k| [k + 1.3, cards_close(m) + 0.8]));
            ts.extend(
                m.turns
                    .iter()
                    .filter(|t| matches!(t.play, TurnPlay::Special { .. }))
                    .take(2)
                    .map(|t| t.t_one + 0.6),
            );
            for t in ts.into_iter().filter(|&t| t < VIDEO) {
                let (img, log) = pic.frame_logged((t * 30.0).round() as usize);
                for b in log.boxes.iter().filter(|b| !b.info.is_empty()) {
                    // the comment's card and a winner's counts hold several colours each; a pill's flash is white
                    if b.info == "PUSH THEM ALL OFF" || b.info.contains("PUSHES ") || b.kind == crate::ui::Kind::Panel {
                        continue;
                    }
                    let mut px: Vec<V3> = (b.y0..b.y1)
                        .flat_map(|y| (b.x0..b.x1).map(move |x| (x as usize, y as usize)))
                        .map(|(x, y)| {
                            let p = img.px(x, y);
                            [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]
                        })
                        .collect();
                    px.sort_by(|a, b| neon::contrast(*a, [0.0; 3]).total_cmp(&neon::contrast(*b, [0.0; 3])));
                    let (dark, light) = (px[px.len() / 4], px[px.len() * 19 / 20]);
                    let scale = ((b.y1 - b.y0) / 7).max(1) as u32;
                    let letters = crate::font::text_mask(&b.info, scale);
                    if (letters.w as i32, letters.h as i32) == (b.x1 - b.x0, b.y1 - b.y0) {
                        let wide = crate::font::dilate(&letters, 1);
                        let (mut on, mut round) = (Vec::new(), Vec::new());
                        for y in 0..wide.h {
                            for x in 0..wide.w {
                                if wide.px(x, y)[0] == 0 {
                                    continue;
                                }
                                let is = (1..=letters.w).contains(&x)
                                    && (1..=letters.h).contains(&y)
                                    && letters.px(x - 1, y - 1)[0] != 0;
                                let (sx, sy) = (b.x0 + x as i32 - 1, b.y0 + y as i32 - 1);
                                let p = img.px(sx as usize, sy as usize);
                                let k = neon::contrast(std::array::from_fn(|c| f64::from(p[c])), [0.0; 3]);
                                if is { on.push(k) } else { round.push(k) }
                            }
                        }
                        on.sort_by(f64::total_cmp);
                        round.sort_by(f64::total_cmp);
                        let (a, z) = (on[on.len() / 2], round[round.len() / 2]);
                        assert!(
                            a.max(z) / a.min(z) >= 4.5,
                            "match {i} at {t:.2}: {} {a:.1} on what touches it {z:.1}",
                            b.info
                        );
                        letters_seen += 1;
                    }
                    let ratio = neon::contrast(light, dark);
                    assert!(
                        ratio >= 4.5,
                        "match {i} at {t:.2}: {} {light:?} on {dark:?}, {ratio:.2} to 1",
                        b.info
                    );
                    seen += 1;
                }
            }
        }
        assert!(letters_seen > 150, "{letters_seen} words' letters");
        assert!(seen > 300, "{seen} words");
    }

    /// The team photo keeps off every winner on the stage, all through the close-up, wherever the frame has room for
    /// it.
    #[test]
    fn the_team_photo_keeps_off_the_winners() {
        for asked in [false, true] {
            let (mut clear, mut all) = (0, 0);
            for (i, m) in matches().iter().chain(still_matches()).chain(every_kit()).enumerate() {
                let last = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
                if m.t_ko.is_none() || m.winner.is_none() || cards_close(m) + 0.6 >= last {
                    continue;
                }
                let geo = Geo::new(m.stage);
                let (cam, fighters) = (cam_plan(m, &geo), Fighters::new(m, &geo));
                let request = full_art(m, 30).request.filter(|_| asked);
                let mut cards = Cards::new(m, &geo, &[], &[], request.as_ref());
                cards.wait_for_dives(m, &fighters);
                cards.plan_wall(&cam, &fighters);
                cards.plan_photo(&cam, &fighters);
                let (x0, y0, x1, y1) = cards.photo_box();
                assert_eq!(
                    crate::config::safe_overshoot(x0 as i32, y0 as i32, x1 as i32, y1 as i32),
                    0,
                    "match {i}"
                );
                let mut off = true;
                let mut t = cards_close(m) + 0.4;
                while t < last {
                    let v = geo.view(cam_at(&cam, t), (0.0, 0.0));
                    for w in cards.winners() {
                        if let Some((at, r)) = fighters.ball3(w.who, t) {
                            let ((x, y), r) = geo::on_screen(&v, at, r);
                            off &= x + r <= x0 || x - r >= x1 || y + r <= y0 || y - r >= y1;
                        }
                    }
                    t += 0.2;
                }
                all += 1;
                clear += usize::from(off);
            }
            eprintln!("team photos clear of the winners (asked for: {asked}): {clear} of {all}");
            assert!(all > 20 && clear * 10 >= all * 9, "{clear} of {all} clear");
        }
    }

    /// Ruling 47: no frame of a side banner covers the floor, a catch or a live fighter (the ribbon's whole box
    /// against the floor's box and every ball with its ring, through the frame's camera), on the fixtures and the
    /// three still files' matches.
    #[test]
    fn banners_keep_off_the_floor_catches_and_fighters() {
        let mut frames = 0;
        for (i, m) in matches().iter().chain([cracking()]).chain(still_matches()).enumerate() {
            let pic = kept(m, false);
            for f in 0..pic.nf() {
                let t = f as f64 / 30.0;
                let Some((x0, y0, x1, y1)) = pic.banners.ribbon_at(t) else {
                    continue;
                };
                frames += 1;
                let tp = picture_time(m, t);
                let v = view_at(pic, t);
                let floor_top = floor_box(pic, &v).1;
                assert!(y1 <= floor_top, "match {i} at {t:.2}: the ribbon over the floor");
                let clear = |at: (f64, f64, f64), r: f64| {
                    let ((sx, sy), ring) = geo::on_screen(&v, at, r);
                    sx + ring <= x0 || sx - ring >= x1 || sy + ring <= y0 || sy - ring >= y1
                };
                for who in 0..m.fighters.len() {
                    if let Some((c, r)) = pic.fighters.ball3(who, tp) {
                        assert!(
                            clear(c, r),
                            "match {i} at {t:.2}: the ribbon {:?} over fighter {who} at {c:?} r {r:.1}",
                            (x0, y0, x1, y1)
                        );
                    }
                }
                for (who, ball) in pic.crowd.balls(tp) {
                    assert!(
                        clear(ball.at, Geo::BALL_R * ball.scale),
                        "match {i} at {t:.2}: the ribbon over fighter {who}'s catch"
                    );
                }
            }
        }
        eprintln!("banner frames checked: {frames}");
        assert!(frames > 1000, "{frames} banner frames");
    }

    /// Ruling 40 and 41 at the K.O., and review R4: the wall's K.O. and then the winners' whole name stand in the part of the
    /// wall the frame shows, inside the safe zone, filed whenever at least 30 pixels of the wall show; K.O. is big, at least
    /// 28 pixels high, for a second at least, and no fighter's ball stands before its letters; no side banner from it on.
    #[test]
    fn ko_is_read_before_the_winners_are_named() {
        // review R6: K.O. is whole, nothing of the bar before it, for a second at least, but where the last bar cuts it
        let (mut whole, mut cut) = (0, 0);
        for m in matches().iter().chain([cracking()]).chain(every_kit()) {
            let (pic, last) = (kept(m, false), (f64::from(m.clock.bars) - 1.0) * m.clock.bar);
            let (Some(k), Some(_)) = (pic.fighters.ko_shown(m), m.winner) else {
                continue;
            };
            let named = pic.cards.t_named();
            assert!(
                named >= (k + hud::PIECES_GONE + 1.0).min(last) - 1e-6,
                "{named:.2} after {k:.2}"
            );
            assert!(pic.top_bar.shown(k + hud::PIECES_GONE) <= 0.0);
            (whole, cut) = (whole + 1, cut + usize::from(named >= last));
        }
        eprintln!("{whole} K.O.s, {cut} until the last bar");
        assert!(whole > 20);
    }

    #[test]
    fn ko_words_stand_in_the_wall_below_the_bar() {
        let mut seen = 0;
        // the words' heights on the wall, K.O. and the winners' name apart
        let (mut ko_h, mut win_h): (Vec<i32>, Vec<i32>) = (Vec::new(), Vec::new());
        let mut over = 0;
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let pic = kept(m, false);
            let (Some(k), Some(_)) = (pic.fighters.ko_shown(m), m.winner) else {
                continue;
            };
            let last = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
            let mut f = (k * 30.0).ceil() as usize;
            while (f as f64) / 30.0 < last {
                let t = f as f64 / 30.0;
                let log = log_of(pic, f);
                f += 3;
                assert!(
                    log.boxes.iter().all(|b| b.kind != crate::ui::Kind::Caption),
                    "match {i} at {t:.2}: a side banner after the K.O."
                );
                let text = pic.cards.wall_text(t).to_string();
                // the wall's words, drawn alone through the frame's camera
                let v = view_at(pic, t);
                let mut wall_log = DrawLog::new();
                pic.cards.note_wall_name(&mut wall_log, &v, t);
                let wall: Vec<&crate::ui::Noted> = wall_log.boxes.iter().collect();
                assert!(
                    wall.iter().all(|b| b.info == text),
                    "match {i} at {t:.2}: {:?}",
                    infos(&wall_log)
                );
                for b in &wall {
                    assert!(log.boxes.contains(b), "match {i} at {t:.2}: the frame files {b:?}");
                }
                let (x0, y0, x1, y1) = banner::wall_window(&pic.geo, &v, 0.0);
                if y1 - y0 >= 30.0 && x1 - x0 >= 200.0 {
                    assert_eq!(
                        wall.len(),
                        1,
                        "match {i} at {t:.2}: {text} on the wall, {:?}",
                        infos(&log)
                    );
                }
                for b in &wall {
                    seen += 1;
                    if b.info == "K.O." {
                        assert!(b.y1 - b.y0 >= 28, "match {i} at {t:.2}: K.O. {} px high", b.y1 - b.y0);
                        for f in 0..m.fighters.len() {
                            let Some((at, r)) = pic.fighters.ball3(f, picture_time(m, t)) else {
                                continue;
                            };
                            let ((x, y), r) = geo::on_screen(&v, at, r);
                            let (dx, dy) = (
                                x - x.clamp(f64::from(b.x0), f64::from(b.x1)),
                                y - y.clamp(f64::from(b.y0), f64::from(b.y1)),
                            );
                            over += usize::from(dmath::hypot(dx, dy) < r);
                        }
                        ko_h.push(b.y1 - b.y0);
                    } else {
                        win_h.push(b.y1 - b.y0);
                    }
                    assert!(
                        f64::from(b.x0) >= x0
                            && f64::from(b.x1) <= x1
                            && f64::from(b.y0) >= y0
                            && f64::from(b.y1) <= y1,
                        "match {i} at {t:.2}: {b:?} in the wall {:?}",
                        (x0, y0, x1, y1)
                    );
                    assert_eq!(crate::config::safe_overshoot(b.x0, b.y0, b.x1, b.y1), 0);
                }
            }
        }
        for (what, hs) in [("K.O.", &mut ko_h), ("winners", &mut win_h)] {
            hs.sort_unstable();
            if let (Some(lo), Some(hi)) = (hs.first(), hs.last()) {
                eprintln!(
                    "the wall's {what}: {} frames, {lo}..{hi} px high (median {})",
                    hs.len(),
                    hs[hs.len() / 2]
                );
            }
        }
        assert!(
            over * 50 <= ko_h.len(),
            "a ball before K.O. in {over} of {} frames",
            ko_h.len()
        );
        assert!(seen > 200, "{seen} K.O. walls named");
    }

    /// Ruling 40 and 47 for the specials: each one's name shows once, filed: as its side banner just under the top
    /// bar where that shows, else in the part of the wall the frame shows below the top bar whenever it fits there.
    #[test]
    fn takeover_names_stand_in_the_wall_below_the_bar() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let pic = kept(m, false);
            for turn in m.turns.iter().filter(|t| m.t_ko.is_none_or(|k| t.t_one + 0.5 < k)) {
                let TurnPlay::Special { name, .. } = &turn.play else {
                    continue;
                };
                for t in [turn.t_one - 0.5, turn.t_one + 0.3, turn.t_one + 1.0]
                    .into_iter()
                    .filter(|&t| m.t_ko.is_none_or(|k| t < k))
                {
                    let log = log_at(pic, t);
                    let t = (t * 30.0).round() / 30.0;
                    let v = view_at(pic, t);
                    let (x0, y0, x1, y1) = banner::wall_window(&pic.geo, &v, banner::TOP_BAR);
                    let place = pic.banners.name_words_at(turn.t_one, &v);
                    let named: Vec<&crate::ui::Noted> = log.boxes.iter().filter(|b| &b.info == name).collect();
                    let wall: Vec<&crate::ui::Noted> = named
                        .iter()
                        .copied()
                        .filter(|b| b.kind == crate::ui::Kind::Label)
                        .collect();
                    if pic.banners.banner_at(turn.t_one) {
                        assert!(
                            wall.is_empty(),
                            "match {i} at {t:.2}: {name} on the wall and the banner"
                        );
                    }
                    assert!(named.len() <= 1, "match {i} at {t:.2}: {name} shown twice");
                    if place.is_some() {
                        assert_eq!(
                            named.len(),
                            1,
                            "match {i} at {t:.2} (one {:.2}): {name} on the wall {:?}, {:?}",
                            turn.t_one,
                            (x0, y0, x1, y1),
                            infos(&log)
                        );
                    }
                    seen += named.len();
                    for b in &wall {
                        assert!(
                            f64::from(b.x0) >= x0
                                && f64::from(b.x1) <= x1
                                && f64::from(b.y0) >= y0
                                && f64::from(b.y1) <= y1,
                            "match {i} at {t:.2}: {b:?} in the wall {:?}",
                            (x0, y0, x1, y1)
                        );
                    }
                }
            }
        }
        assert!(seen > 50, "{seen} takeover names seen");
    }

    /// A takeover by side A (the yellow ring of the fixtures' art) never turns the wall the K.O.'s gold, judged by
    /// hue and brightness ([`banner::reads_as_gold`]), not by distance in RGB (stills #17).
    #[test]
    fn side_a_takeover_is_not_ko_gold() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let pic = kept(m, false);
            for turn in &m.turns {
                let (TurnPlay::Special { .. }, Some(who)) = (&turn.play, turn.mover) else {
                    continue;
                };
                if m.fighters[who].side != 0 || m.t_ko.is_some_and(|k| turn.t_one + 0.6 >= k) {
                    continue;
                }
                let t = ((turn.t_one + 0.6) * 30.0).round() / 30.0;
                let mut led = Led::dark(&pic.geo);
                let size = led.size();
                pic.banners.draw_led(&mut led.pen(), size, t, &pic.colors, &pic.rings);
                let (gold, all) = share(&led, banner::reads_as_gold);
                if all > 0 {
                    seen += 1;
                    assert!(gold * 10 < all, "match {i} at {t:.2}: {gold} of {all} gold");
                }
            }
        }
        assert!(seen > 5, "{seen} side A takeovers");
    }

    /// Stills #3 and TB2: a Free For All's bar has one row with every fighter's token, in the drawn turn order from
    /// left to right, evenly spaced, through the play. Under the line-up card, at frame 0 and at the last, there is no bar:
    /// the card names everyone.
    #[test]
    fn ffa_bar_has_one_row_of_every_token() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate().filter(|(_, m)| m.kind == Kind::FreeForAll) {
            let pic = kept(m, false);
            let row: Vec<f64> = m
                .order
                .iter()
                .map(|&s| {
                    pic.top_bar
                        .token_x(m.fighters.iter().position(|f| f.side == s).unwrap())
                })
                .collect();
            assert!(row.windows(2).all(|w| w[1] > w[0] + 40.0), "match {i}: {row:?}");
            let steps: Vec<f64> = row.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(
                steps.iter().all(|d| (d - steps[0]).abs() < 1e-9),
                "match {i}: even, {row:?}"
            );
            assert!(row[0] >= 30.0 && row[row.len() - 1] <= 330.0, "match {i}: {row:?}");
            for f in [0, pic.nf() - 1] {
                assert_eq!(
                    pic.top_bar.shown(f as f64 / 30.0),
                    0.0,
                    "match {i} frame {f}: a bar over the card"
                );
            }
            for turn in m.turns.iter().take(3) {
                let f = ((turn.t_start + 0.2) * 30.0) as usize;
                let img = pic.frame(f);
                for (k, &s) in m.order.iter().enumerate() {
                    let who = m.fighters.iter().position(|x| x.side == s).unwrap();
                    if pic.places.at(who, f as f64 / 30.0).is_none() {
                        continue;
                    }
                    // its ring's colour round its token
                    let want = pic.art.rings[usize::from(s)];
                    let near = (-12..=12).any(|dx: i32| {
                        (110..=142).any(|y: usize| {
                            let p = img.px((row[k] as i32 + dx) as usize, y);
                            // (or the danger's red: one that stands at the edge)
                            [want, [255, 59, 59]]
                                .iter()
                                .any(|w| (0..3).all(|c| p[c].abs_diff(w[c]) <= 30))
                        })
                    });
                    assert!(
                        near,
                        "match {i} frame {f}: the token of {} (turn {})",
                        m.fighters[who].name,
                        k + 1
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 30, "{seen} tokens seen");
    }

    /// Stills #13: the bar's and the cards' words are at least as big as boxing's smallest HUD words (scale 1 with an
    /// ink edge, 9 pixels high), the pills' as big as the bar's names (scale 2, 14), the answer's and the starter's
    /// chips on their plates at least 7; and the pills keep apart.
    #[test]
    fn screen_words_are_readable() {
        let plated = ["LV2", "LV3", "LOW", "2", "3", "L"];
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let pic = kept(m, true);
            let paint = Paint {
                colors: &pic.colors,
                rings: &pic.rings,
                kit: Some(&pic.kit),
                stands: &pic.stands,
            };
            let mut t = 0.0;
            while t < VIDEO {
                let mut img: Rgb8 = Img::new(W, H, 3);
                let mut log = DrawLog::new();
                pic.top_bar.draw(&mut img, &mut log, t, &pic.places, &paint);
                pic.cards.draw(
                    &mut img,
                    &mut log,
                    t,
                    &view_at(pic, t),
                    &pic.fighters,
                    &pic.places,
                    &paint,
                );
                let pills: Vec<&crate::ui::Noted> =
                    log.boxes.iter().filter(|b| plated.contains(&b.info.as_str())).collect();
                for b in &log.boxes {
                    seen += 1;
                    let chip = b.info.starts_with("CALLED IT")
                        || b.info.starts_with("NOT TODAY")
                        || b.info.ends_with(" START");
                    if plated.contains(&b.info.as_str()) {
                        // (a spent one is small: it no longer counts)
                        assert!(
                            [7, 14].contains(&(b.y1 - b.y0)),
                            "match {i} at {t:.2}: {b:?} as big as the bar's names"
                        );
                    } else if chip {
                        assert!(b.y1 - b.y0 >= 7, "match {i} at {t:.2}: {b:?}");
                    } else {
                        assert!(b.y1 - b.y0 >= 9, "match {i} at {t:.2}: {b:?} too small to read");
                    }
                }
                for (a, p) in pills.iter().enumerate() {
                    for q in &pills[a + 1..] {
                        let apart = p.x1 + 3 <= q.x0 || q.x1 + 3 <= p.x0 || p.y1 <= q.y0 || q.y1 <= p.y0;
                        assert!(apart, "match {i} at {t:.2}: pills {p:?} and {q:?} run together");
                    }
                }
                t += 0.5;
            }
        }
        assert!(seen > 5000, "{seen} words");
    }

    /// When the camera has closed in on the winners in `m`.
    fn cards_close(m: &Match) -> f64 {
        let bar = m.clock.bar;
        ((m.t_ko.unwrap() / bar + 1e-9).floor() + 1.0) * bar
    }

    #[test]
    fn team_photo_has_every_winner() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let (Some(_), Some(w)) = (m.t_ko, m.winner) else {
                continue;
            };
            // a K.O. so late (outside the window) that the card is back before the photo is up
            if cards_close(m) + 0.6 >= (f64::from(m.clock.bars) - 1.0) * m.clock.bar {
                continue;
            }
            let pic = kept(m, true);
            let log = log_at(pic, cards_close(m) + 0.6);
            let words = infos(&log);
            let side: Vec<usize> = (0..m.fighters.len()).filter(|&f| m.fighters[f].side == w).collect();
            assert_eq!(pic.cards.winners().len(), side.len(), "match {i}");
            for &f in &side {
                // counted again from the record: the pushes it landed, the enemies it put out
                let pushes = m
                    .turns
                    .iter()
                    .filter(|t| t.mover == Some(f))
                    .flat_map(|t| &t.events)
                    .filter(|e| matches!(&e.what, What::Moved(mv) | What::Thrown(mv) if mv.who != f))
                    .count();
                let outs = m
                    .turns
                    .iter()
                    .flat_map(|t| &t.outs)
                    .filter(|o| o.by == Some(f) && m.fighters[o.who].side != w)
                    .count();
                let line = format!("{}: PUSHES {pushes}, PUT OUT {outs}", pic.art.names[f]);
                assert!(words.contains(&line.as_str()), "match {i}: {line} in {words:?}");
            }
            let won = m.fighters[0].side == w;
            let answer = if won {
                "CALLED IT, @STAGEDIVER_99"
            } else {
                "NOT TODAY, @STAGEDIVER_99"
            };
            assert!(words.contains(&answer), "match {i}: {answer} in {words:?}");
            assert!(words.contains(&cards::END_ASK), "match {i}: the end ask");
            seen += 1;
        }
        assert!(seen >= 10, "{seen} team photos");
    }

    /// The matches of the three still files (stills-check: squads seed 65, Free For All seed 179, one on one seed 3),
    /// as their fight files set them up.
    pub(crate) fn still_matches() -> &'static [Match] {
        static MATCHES: OnceLock<Vec<Match>> = OnceLock::new();
        MATCHES.get_or_init(set_stills)
    }

    fn set_stills() -> Vec<Match> {
        let set = |kind: Kind, sides: &[&[&str]], start: Formation, bpm: f64, seed: u64| {
            let names: Vec<Vec<String>> = sides
                .iter()
                .map(|s| s.iter().map(|n| n.to_string()).collect())
                .collect();
            run(
                &Setup::new(kind, &names, None, None, start, Clock::of_tempo(bpm), seed).unwrap(),
                true,
            )
        };
        vec![
            set(
                Kind::Squads,
                &[&["FLUTE"; 3], &["TROMBONE"; 3]],
                Formation::Line,
                132.0,
                65,
            ),
            set(
                Kind::FreeForAll,
                &[&["FLUTE"], &["TROMBONE"], &["TRUMPET"], &["CLARINET"], &["TUBA"]],
                Formation::Ring,
                132.0,
                179,
            ),
            set(Kind::Duel, &[&["EUPHONIUM"], &["TROMBONE"]], Formation::Line, 122.0, 3),
        ]
    }

    #[test]
    fn last_frame_meets_first() {
        for (i, m) in matches().iter().chain([cracking()]).chain(still_matches()).enumerate() {
            // (the two rates by turns, so that every kind of match has both)
            {
                let fps = [30, 60][(i + i / 4) % 2];
                let pic = picture(m, full_art(m, fps));
                let (a, b) = (pic.frame(0), pic.frame(pic.nf() - 1));
                let diff: f64 = a
                    .data
                    .iter()
                    .zip(&b.data)
                    .map(|(x, y)| f64::from(x.abs_diff(*y)))
                    .sum::<f64>()
                    / a.data.len() as f64;
                assert!(diff < 6.0, "match {i} at {fps} fps: mean difference {diff:.2}");
            }
        }
    }

    /// Every kit's own power and one special of each form, with the kits' matches: when each first strikes.
    fn first_strikes() -> Vec<(usize, Vec<f64>)> {
        let mut forms = Vec::new();
        (every_kit().iter().enumerate())
            .map(|(i, m)| {
                let powers = Powers::new(m, &Geo::new(m.stage));
                let mut own = false;
                let ts = (powers.plays().iter())
                    .filter(|p| match p.special {
                        Some(sp) if !forms.contains(&sp.form) => {
                            forms.push(sp.form);
                            true
                        }
                        Some(_) => false,
                        None => m.fighters[p.who].side == 0 && !std::mem::replace(&mut own, true),
                    })
                    .map(|p| p.strikes[0].t)
                    .collect();
                (i, ts)
            })
            .collect()
    }

    /// No strike whites out the picture: at most 4 % of its pixels are white as it lands.
    #[test]
    fn no_strike_whites_out_the_picture() {
        let shares = std::sync::Mutex::new(Vec::new());
        let strikes = first_strikes();
        on_threads(strikes.len(), |k| {
            let (i, ts) = &strikes[k];
            assert!(!ts.is_empty(), "{}: no own move", every_kit()[*i].fighters[0].name);
            let m = &every_kit()[*i];
            let pic = kept(m, false);
            for f in ts.iter().map(|t| ((t + 0.04) * 30.0).round() as usize) {
                let img = pic.frame(f);
                let white = img.data.chunks(3).filter(|p| p.iter().all(|&v| v > 250)).count();
                let share = white as f64 / (img.w * img.h) as f64;
                shares.lock().expect("the shares").push(share);
                let first = img.px(0, 0);
                assert!(img.data.chunks(3).any(|p| p != first), "kit {i} frame {f}: one colour");
                assert!(
                    share <= 0.04,
                    "{}, frame {f}: {:.1} % white",
                    m.fighters[0].name,
                    share * 100.0
                );
            }
        });
        let worst = shares.into_inner().expect("the shares").into_iter().fold(0.0, f64::max);
        eprintln!("the whitest strike frame: {:.1} %", worst * 100.0);
    }

    /// The stage's top at `now` without its strikes and rings.
    fn marked(pic: &DivePicture, now: &Now) -> Sheet {
        let mut sheet = pic.boards.clone();
        pic.place.draw_rims(&mut sheet, now.pulse());
        pic.floor
            .draw(&mut sheet, now.tp, &pic.fighters, &pic.colors, &pic.rings);
        sheet
    }

    /// A strike never paints over a standing fighter's ring: its band on the sheet is the same with the strikes and
    /// without them.
    #[test]
    fn a_strike_never_paints_over_a_ring() {
        let mut seen = 0;
        for (i, ts) in first_strikes().into_iter().step_by(4) {
            let m = &every_kit()[i];
            let pic = kept(m, false);
            for t in ts.iter().flat_map(|t| [0.02, 0.2].map(|d| t + d)) {
                let now = pic.now(t, [0.0; 3]);
                let (with, _) = pic.sheet(&now);
                let mut bare = marked(pic, &now);
                pic.fighters.draw_rings(&mut bare, now.tp, &pic.rings);
                for (x, y) in pic.ringed(now.tp) {
                    let mid = Geo::BALL_R * fighters::ring_mid();
                    for a in 0..32 {
                        let a = f64::from(a) * dmath::TAU / 32.0;
                        let p = (x + mid * dmath::cos(a), y + mid * dmath::sin(a));
                        if (0.0..pic.geo.side()).contains(&p.0) && (0.0..pic.geo.side()).contains(&p.1) {
                            let q = (p.0 as usize, p.1 as usize);
                            assert_eq!(
                                with.shown(q.0, q.1),
                                bare.shown(q.0, q.1),
                                "{} at {t:.2}",
                                m.fighters[0].name
                            );
                            seen += 1;
                        }
                    }
                }
            }
        }
        assert!(seen > 1000, "{seen} points looked at");
    }

    /// Nothing lies on a hole: what a strike paints over an open square is taken off again.
    #[test]
    fn a_strike_never_paints_over_a_hole() {
        let m = cracking();
        let pic = kept(m, false);
        let mut over = 0;
        let strikes = pic.powers.plays().iter().flat_map(|p| &p.strikes);
        // (as it lands, and once what rolls or slides on is under way)
        for t in strikes.flat_map(|s| [0.02, 0.25].map(|after| s.t + after)) {
            let now = pic.now(t, [0.0; 3]);
            let open = pic.floor.open(now.tp);
            if open.is_empty() {
                continue;
            }
            let mut bare = marked(pic, &now);
            let mut painted = bare.clone();
            pic.powers
                .draw(&mut painted, now.tp, &pic.fighters, &pic.colors, &pic.rings);
            pic.fighters.draw_rings(&mut bare, now.tp, &pic.rings);
            let (with, _) = pic.sheet(&now);
            for q in open {
                for i in 0..81 {
                    let (x, y) = (q.0 as usize + 10 + i % 9 * 10, q.1 as usize + 10 + i / 9 * 10);
                    assert_eq!(with.shown(x, y), bare.shown(x, y), "{q:?} at {t:.2}");
                    over += usize::from(painted.shown(x, y) != bare.shown(x, y));
                }
            }
        }
        assert!(over > 0, "a strike passes over a hole");
    }
}
