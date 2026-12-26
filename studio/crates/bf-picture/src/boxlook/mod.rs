//! The Boxing look kit: a game draws **its own arena and its own view in Boxing's art style**, with none of
//! Boxing's place (no venues, no ring, ropes or posts, no HUD layout).
//!
//! A game gives the kit its floor ([`FloorSpec`]) and its fighters' ball art ([`BallArt`]) once ([`Kit::new`]);
//! each frame it gives the camera ([`Kit::view`]), the lights ([`Kit::rig`]), what stands in the world
//! ([`Surface`], [`Solid`]) and a few [`Hooks`], and gets back the 360 x 640 picture ([`Kit::draw`]).
//!
//! # Coordinates
//!
//! - **Floor units**: the game's own. A floor point is `(x, y, h)`: `x` to the right, `y` toward the camera (down
//!   the screen), `h` the height above the floor's top. The floor is the rectangle `w x d` with `(0, 0)` its
//!   back-left corner. Points off the floor and below it are fine.
//! - **World**: Boxing's (`y` up, the camera on `+z`, the floor's top at `y = 0`). The floor is centred on the
//!   world's origin, square to the screen, and scaled so that a ball of [`FloorSpec::ball_r`] is Boxing's ball
//!   (`scene::R_BALL`, 0.6 world units).
//! - **Screen**: 360 x 640 internal pixels.
//!
//! # The frame's order
//!
//! Boxing's `ring::frame::render`, with the game's world in place of the ring and venue:
//!
//! 1. [`Hooks::backdrop`] on a frame of [`KitOptions::bg`] (depth far).
//! 2. Each surface per pixel, the nearest winning a pixel ([`Surface`]: Boxing's canvas light with the spot's
//!    shadow mask, lit on each pixel's normal with its gloss, occlusion and self-shadow from [`Hooks::surface`]'s
//!    [`SurfaceOut`]; the shadow mask holds the solids', the hooks' casters' ([`Caster`]) and the balls' shadows,
//!    each with its own soft edge; the balls' contact shadows), then [`Hooks::surface_overlay`].
//! 3. The painter, far to near (a stable sort on camera depth): the solids' faces facing the camera (each sorted at
//!    its centre, each pixel depth-tested against what the frame holds, so a nearer surface or face hides it and a
//!    surface wins a tie, and its depth written for what comes later), the people ([`Person`], each at its head's
//!    depth less 0.3 world units as Boxing sorts its crowd, drawn by Boxing's own person: see "The crowd"), the
//!    hooks' items ([`Hooks::items`]) and the glass balls ([`Ball`], each at its centre: Boxing's ball pixels with a
//!    depth test against what is already drawn, so a ball behind a stage's front, under a floor or behind a wall is
//!    hidden where they cover it).
//! 4. [`Hooks::over_world`] (where a game draws its [`fx::trail`]s and other effects), the shatters' glass
//!    ([`Shot::shatters`], [`Shatter`]), the sparks the game filed ([`Shot::sparks`], [`fx::sparks`]: after the
//!    shards, as Boxing's), the particles ([`Shot::particles`], lit by the attack lights).
//! 5. The post chain ([`PostNow`]): lens (if on), glows (the rig's beat glows, each glowing ball's glow as Boxing's,
//!    [`Hooks::glows`]), the spot's beam from its can ([`PostNow::beam`], a perspective view only), [`Hooks::air`],
//!    clip, bloom (225, 0.22), grade (0.18, 1.18), tint, vignette (0.45, 0.55, 0.5, 0.47) x top scrim (0.45, 100,
//!    90).
//! 6. [`Hooks::after_grade`], the fringes ([`Shot::fringes`]), the bursts ([`Shot::bursts`]) (Boxing's `post_fx`
//!    order); cut to bytes.
//!
//! The attack lights ([`Shot::flares`]) join the rig's point lights for the whole frame (the surfaces, the solids,
//! the hooks' rig), as Boxing's join its lights.
//!
//! # Views
//!
//! [`Kit::view`] is Boxing's perspective camera (at `KitOptions::pitch` 90 it looks straight down, its basis built
//! by the kit); [`Kit::ortho_view`] is a straight-down orthographic one. Every per-pixel pass (the surfaces, the
//! backdrop, the solids' per-pixel depth) follows the view's own rays ([`View::ray`]). A ball is shaded the same in
//! either: Boxing's ball is drawn in screen space for its portrait camera, and the view gives only its centre,
//! radius and depth (see [`Ball`]).
//!
//! # Shadows
//!
//! The spot casts every shadow onto the surfaces (Boxing's `canvas_shadows`, one mask per surface's plane): a
//! solid's faces with its [`Solid::soft`] edge, the hooks' [`Caster`]s with theirs, and each ball with
//! [`Ball::shadow`] as Boxing's 12-point circle round its radius at its centre's height. A ball resting on a surface
//! has Boxing's crisp 0.7 px edge; the higher it floats the larger and softer its shadow (Bar Fight's look spike 2:
//! its edge from 0.45 to 1.3 of its radius on the surface once it is 0.7 radii clear). A ball with [`Ball::contact`]
//! also darkens the surface right under it by `0.5 x (1 - gap / (contact_fade r))`, gone once it is
//! [`KitOptions::contact_fade`] radii clear.
//!
//! # The crowd
//!
//! [`crowd_rows`] stands people in rows as Boxing's stands do; [`Shot::people`] can hold any people the game
//! places. Each is drawn by Boxing's own drawing of one person of its original arena's crowd (body, head, rim
//! light, arms, phone, flashbulb), its head 0.15 world units across at its depth, hopping on the kit's beat
//! ([`CrowdNow`]). People are lit as Boxing's are: the body is its shirt x [`Person::tone`] x (the rig's
//! [`Rig::spill`] + [`CrowdNow::points`] x its [`Rig::points`] at the head) x `(1 + 0.9 tint)`, the tint being the
//! attack lights' ([`Shot::flares`]) at the head. Boxing's side lights reach its crowd through the tone
//! ([`side_tone`]); the point lights are kit-only and off by default ([`CrowdNow::points`] 0: Boxing's crowd, lit by
//! spill, tone and flares only). A game with coloured lights over its crowd (a stage's cans) raises
//! [`CrowdNow::points`] so they light the heads near them, each with the surfaces' falloff
//! `0.8 / (1 + (d / r)^2)`; [`side_tone`] already stands for [`Kit::rig`]'s side lights, so a game that gives the
//! people [`side_tone`] and raises it lights the people near those side lights by both. People write no depth and
//! are not depth-tested: as in Boxing, the painter's order alone puts a ball dropped among them over the people
//! behind it and under the people in front.
//!
//! # Effects
//!
//! [`fx`] has Boxing's spray of sparks ([`fx::sparks`], the spray Boxing's spark pass draws per event), its K.O.
//! shatter at any point and time over any ground ([`Shatter`]: Boxing's flight, the shards landing on the ground the
//! game gives under each point and bouncing off the sides of higher ground and off its walls), a trail of light
//! ([`fx::trail`]), an LED face ([`fx::led_panel`]), a requester's held sign ([`fx::held_sign`]) and the backdrop
//! ([`fx::sky_wall`]). Boxing's spot's beam ([`PostNow::beam`]) is Boxing's own (`ring::frame::spot_beam`).
//!
//! The module also has Boxing's own effects and drawing helpers as they are, for a game's hooks ([`fx::Flares`],
//! [`fx::Bursts`], [`fx::Particles`], [`fx::Shake`], [`fx::fringe`], [`fx::px`], [`fx::blob`], [`fx::Frame`], the
//! bold palette, [`fx::SLOWMO`], ...).
//!
//! # Text and panels
//!
//! [`text`] draws a game's own HUD and cards at Boxing's quality on the finished bytes ([`Drawn::img`]): Boxing's
//! outlined pixel font ([`text::label()`]), its dark panels ([`text::panel`]), its big outlined text
//! ([`text::big_text`]) and its hit numbers ([`text::draw_number`]) as they are, and five drawing helpers in the look
//! of Boxing's HUD: a bar row ([`text::bar`]: well, lit fill, drain trail, low colour), a lit pill with text
//! ([`text::pill`]), a lit pip ([`text::pip`]), an additive glow ([`text::glow_add`]) and a see-through panel
//! ([`text::panel_clear`]). They take rectangles, points and colours; none is a layout. The kit has no HP bars of its
//! own, no numbers on the balls, no VS card and no count-in: each game designs its HUD for its own view.
//!
//! [`Kit::ball_on`] draws a fighter's glass ball on the finished bytes at any screen point and radius (a HUD token, a
//! card's fighter), shaded by the same code as the balls in the world.
//!
//! # The hooks
//!
//! Each of [`Hooks`]' methods is called at the point of the frame where Boxing calls the hook it mirrors:
//!
//! | Hook | When | Boxing's |
//! | --- | --- | --- |
//! | [`Hooks::backdrop`] | before anything | the venue's far layers (`render`'s background) |
//! | [`Hooks::surface`] | each surface's pixels, before the light | `Look::canvas_albedo` (the canvas colour) |
//! | [`Hooks::surface_light`] | each surface's light, before it multiplies the albedo | `Look::canvas` |
//! | [`Hooks::surface_overlay`] | over the lit surfaces | `Look::canvas_overlay` |
//! | [`Hooks::casters`] | the shadow masks | `canvas_shadows`' casters (the posts, the skirt, the balls) |
//! | [`Hooks::items`], [`Hooks::draw_item`] | in the painter, by depth | the arena painter's items |
//! | [`Hooks::over_world`] | over the world, before the lens | `Look::over_ring` |
//! | [`Hooks::glows`] | the glows, after the lens, before the bloom | `Look::glows` |
//! | [`Hooks::air`] | before the clip and the bloom | the venue's air (`venue_air`) |
//! | [`Hooks::after_grade`] | over the graded picture | `Look::after_grade` |
//!
//! # What the kit leaves to the game
//!
//! The rules, the fight and its timing; the camera plan ([`Kit::view`] and [`Kit::ortho_view`] take a floor point
//! and a zoom each frame; [`Kit::zoom_to_fit`] helps, and an [`Eye`] gives the same views before the game has any ball
//! art); the place (the game builds its arena out of [`Surface`]s,
//! [`Solid`]s, [`Person`]s and its hooks: the kit has no venue, ring, ropes or posts); where each ball is and how it
//! moves (sink, squash, roll, glow, tint); when a ball shatters ([`Shatter`]) and what happens after (no reassembly,
//! no glide home); which effects to file on a [`Shot`] and when; the attack lights' and bursts' clocks; the lens's
//! subject ([`PostNow::lens`]); the HUD, the cards and the captions (drawn with [`text`]); the upscale to 1080 x 1920
//! (`bf_picture::upscale3`) and the encoding.
//!
//! # What it costs
//!
//! Measured with `bf-content`'s `boxlook_sheet` `timings` (ignored: `-- --ignored --nocapture timings`): one thread,
//! a 360 x 640 frame, each stage of [`Kit::draw`] timed through [`Kit::draw_laps`], the mean of 30 frames, eight
//! real fighters and 300 people in the shot. Boxing's own frame (`golden_frames`' `timings`, 122 frames), measured
//! just before and just after on the same machine: 148 to 152 ms, about 54 % of it the lens. (On a quieter run of
//! the same machine Boxing's frame was 122 ms and the stage's 224 ms: the ratios hold.) The times in this section vary by
//! about a quarter from run to run; compare them with Boxing's frame from the same run.
//!
//! | Stage | The stage (pitch 58, lens on) | The page (ortho 1.0, no lens) | What it scales with |
//! | --- | --- | --- | --- |
//! | Backdrop (`fx::sky_wall`) | 9.6 ms | 0.9 ms (none) | a ray per pixel |
//! | Surface rays | 11.4 ms | 8.6 ms | pixels x surfaces |
//! | `Hooks::surface` | 7.9 ms | 389 ms (the sheet's own ink: a height-map march per pixel) | the game's per-pixel work |
//! | Shadow masks | 20.4 ms (650,000 cells) | 8.0 ms | the area the spot lights and the eye sees, at Boxing's 0.03 world units a cell |
//! | Surface light | 37.9 ms (about 7 ms matte) | 14.9 ms | pixels; gloss ([`SurfaceOut::spec`]) costs about 60 ns a glossy pixel a light |
//! | Dither, depth, overlay | 5.2 ms | 7.5 ms | pixels |
//! | Solids (5) | 1.5 ms | none | a depth-tested fill per face facing the camera |
//! | People (300) | 0.4 ms | 0.4 ms | about 1 µs each (two or three ellipses) |
//! | Balls (8) | 3.9 ms | 2.0 ms | under 0.5 ms each; each new sprite (art, radius, 6-degree yaw step, roll) drawn once and kept |
//! | Over the world | 1.6 ms | 1.6 ms | what the game files |
//! | Lens | 171 ms | off | about 28 to 40 ms a blur level, one level for each of `lens::LEVELS` up to the frame's widest circle of confusion: a frame reaching from a close stage to a far field and sky runs all six; off, nothing |
//! | Glows, beam, bloom, grade, vignette, bytes | 15.1 ms | 15.9 ms | pixels |
//! | **The frame** | **286 ms** (115 ms without the lens) | **449 ms** (60 ms without the sheet's hook) | |
//!
//! So without the lens a kit frame costs about what Boxing's does (0.8 of it for the stage, 0.4 for the page with a
//! cheap hook). With the lens on a frame whose depths span a stage, a field and a sky runs every blur level, twice
//! the lens of a Boxing frame: Boxing's own lens (`lens::dof`), which the kit does not change (a game shortens it by
//! a wider sharp zone round its subject, [`PostNow::lens`], or turns it off). A whole 61 s at 30 fps (1,830 frames)
//! of the stage with the lens, its eight balls moving, on 4 threads: 129 s (70 ms a frame; 103 s on the quieter run),
//! 215 sprites cached by its end (a sprite is `(2 r + 7)^2` RGBA bytes, about 9 KB at a radius of 20 px); 61 s of
//! the page with the zoom sweeping from 0.5 to 1.8 (ball radii about 11 to 40 px) caches 1,065, at most about 30 KB
//! each. A ball's roll ([`Ball::roll`]) is part of its sprite's key as it is: a game that turns it every frame draws
//! and keeps a new sprite every frame. The worst shadow mask measured (an endless field under a spot whose
//! cone reaches the horizon: 880,000 cells) costs 31 ms; a mask is never more than 2,400 cells a side. A [`Shatter`]
//! takes under 1 ms to fly and holds about 650 KB (24 shards x 841 steps of four numbers).
//!
//! Determinism is Boxing's: `bf_core::dmath` for every sine, cosine, logarithm, exponential and `hypot`; `f64::sqrt`
//! (correctly rounded, as Boxing's canvas pass and `v3::norm` use it) for square roots; no `HashMap` iteration;
//! every painter sort stable on `f64::total_cmp`; and a frame a pure function of what it is given.

mod crowd;
mod floor;
pub mod fx;
mod glass;
mod post;
mod rig;
mod solid;
mod surface;
pub mod text;

#[cfg(test)]
mod tests;

use bf_core::grid::Grid;

pub use self::crowd::{CrowdNow, MAX_ROW_PLACES, Person, crowd_rows, side_tone};
pub use self::floor::{Eye, Floor, FloorSpec, View};
pub use self::fx::{Shard, Shatter};
pub use self::glass::{Ball, BallArt, BallOn};
pub use self::post::PostNow;
pub use self::rig::{Rig, Spot};
pub use self::solid::{Solid, fill_poly};
pub use self::surface::{Caster, Surface, SurfaceOut, SurfacePx};
pub use crate::camera::{Cam, V3};
pub use crate::fx::{Bursts, Flares, Particles};
pub use crate::img::{Img, Rgb8};
pub use crate::look::{DrawnBall, Pic};
pub use crate::raster::Frame;
pub use crate::ring::FrameReport;

use crate::lighting::Lights;
use crate::scene::R_BALL;
use crate::sprite::SpriteCache;

/// The most ball arts a kit takes.
pub const MAX_BALLS: usize = 32;

/// The stages [`Kit::draw_laps`] names, in the order a frame first reaches them: the backdrop; the casters (the
/// solids' faces in the world, the shadow casters, the balls as the surfaces see them); the surface pass's rays and
/// nearest hits, the hooks' [`Hooks::surface`], the shadow masks, the light, the dither and depth (with
/// [`Hooks::surface_light`] and the contact shadows); [`Hooks::surface_overlay`]; the painter's sort; each solid
/// face, person, item and ball as it is drawn; everything over the world (effects, shatters, sparks, particles); then
/// the post chain: lens, glows, beam, air and clip, bloom, grade (the grade, tint, vignette and scrim), after grade
/// (with the fringes and bursts) and bytes.
pub const LAPS: [&str; 22] = [
    "backdrop",
    "casters",
    "surface rays",
    "surface hooks",
    "shadow masks",
    "surface light",
    "surface dither",
    "surface overlay",
    "painter sort",
    "solids",
    "people",
    "items",
    "balls",
    "over the world",
    "lens",
    "glows",
    "beam",
    "air",
    "bloom",
    "grade",
    "after grade",
    "bytes",
];

/// Options. `Default` is Boxing's values.
#[derive(Clone, Debug, PartialEq)]
pub struct KitOptions {
    /// The camera's distance at zoom 1, world units (Boxing: 27.5, where a ball's radius is about 21.5 px, 43 px
    /// across).
    pub dist1: f64,
    /// Pitch (degrees; Boxing: 58).
    pub pitch: f64,
    /// Field of view (degrees; Boxing: 36).
    pub fov: f64,
    /// The optical centre's screen row (Boxing: 288).
    pub sy: f64,
    /// The height the camera aims at over its floor point, world units (Boxing: 0.25).
    pub aim_h: f64,
    /// Largest sprite radius before the instrument stops growing (Boxing clamps at 30 px; the kit's default is 56,
    /// for the 1.8 close-ups).
    pub sprite_max: u32,
    /// Smallest radius, px, the instrument sprite inside a ball is rendered at, however small the ball is drawn (the
    /// kit's default 6; a whole-page view sets about 8 so a thin instrument still reads).
    pub sprite_min: u32,
    /// Balls drawn with a radius under this many px are drawn at twice the size and box-filtered down (default 16).
    pub supersample_below: f64,
    /// Height, in ball radii over the surface under it, where a ball's contact shadow has faded to nothing (its
    /// darkness is 0.5 x (1 - h / (contact_fade R)), `h` the gap under the ball; default 1.9).
    pub contact_fade: f64,
    /// The colour where nothing is drawn (Boxing: [10, 8, 18]).
    pub bg: [f64; 3],
}

impl Default for KitOptions {
    /// Boxing's camera (`ring::state::camera_keys`' first key and `AIM`'s height) and background.
    fn default() -> KitOptions {
        KitOptions {
            dist1: 27.5,
            pitch: 58.0,
            fov: 36.0,
            sy: 288.0,
            aim_h: 0.25,
            sprite_max: 56,
            sprite_min: 6,
            supersample_below: 16.0,
            contact_fade: 1.9,
            bg: [10.0, 8.0, 18.0],
        }
    }
}

/// Why a kit cannot be made.
#[derive(Clone, Debug, PartialEq)]
pub enum KitError {
    /// A floor size or ball radius that is not > 0 or not finite.
    Floor(String),
    /// A ball art whose model has no faces (its index).
    Mesh(usize),
    /// More than 8 ball arts, or none.
    Balls(usize),
}

impl std::fmt::Display for KitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KitError::Floor(what) => write!(f, "the floor: {what}"),
            KitError::Mesh(i) => write!(f, "ball art {i} has a model with no faces"),
            KitError::Balls(n) => write!(f, "{n} ball arts: 1 to {MAX_BALLS}"),
        }
    }
}

impl std::error::Error for KitError {}

/// Everything worked out once: the floor's mapping, the music's grid, the ball art, the options and the sprite cache.
pub struct Kit {
    /// The floor's mapping and the options: the camera's half of the kit.
    eye: Eye,
    grid: Grid,
    balls: Vec<BallArt>,
    /// The balls' instrument sprites drawn so far (a `BTreeMap` behind a lock: a sprite is a pure function of its
    /// key, so the frames are the same whichever thread draws it first).
    sprites: SpriteCache,
    /// The 1x sprites doubled for supersampled balls whose look caps its sprite's size, under their 1x key.
    doubled: SpriteCache,
}

impl Kit {
    /// The kit for one video. `grid` is the music's (`bf_core::grid::Grid::new(bpm).at_fps(fps)`): the side lights
    /// pulse on its beat. `balls`: one to [`MAX_BALLS`] arts, each with a model that has faces.
    pub fn new(floor: FloorSpec, grid: Grid, balls: Vec<BallArt>, opts: KitOptions) -> Result<Kit, KitError> {
        let eye = Eye::new(floor, opts)?;
        if balls.is_empty() || balls.len() > MAX_BALLS {
            return Err(KitError::Balls(balls.len()));
        }
        if let Some(i) = balls.iter().position(|b| b.mesh.faces.is_empty()) {
            return Err(KitError::Mesh(i));
        }
        Ok(Kit {
            eye,
            grid,
            balls,
            sprites: SpriteCache::new(),
            doubled: SpriteCache::new(),
        })
    }

    /// The floor's mapping.
    pub fn floor(&self) -> &Floor {
        self.eye.floor()
    }

    /// The kit's camera on its own (what [`Kit::view`] and [`Kit::zoom_to_fit`] ask).
    pub fn eye(&self) -> &Eye {
        &self.eye
    }

    /// The options the kit was made with.
    pub fn options(&self) -> &KitOptions {
        &self.eye.opts
    }

    /// How many instrument sprites the kit holds so far (each drawn once and kept for the video: one per art,
    /// radius, 6-degree yaw step and roll asked for, plus the doubled ones of supersampled balls whose look caps its
    /// sprite). See the module's "What it costs".
    pub fn sprites_cached(&self) -> usize {
        self.sprites.len() + self.doubled.len()
    }

    /// The frame (see the module's "The frame's order"). Pure: the same shot gives the same bytes on any thread.
    pub fn draw(&self, shot: &Shot<'_>, hooks: &dyn Hooks) -> Drawn {
        self.draw_laps(shot, hooks, &mut |_| {})
    }

    /// [`Kit::draw`], calling `lap` with each stage's name as the stage ends ([`LAPS`] lists them in the order
    /// they first come; the painter's come once per thing drawn), so a caller can time the stages (the module's
    /// "What it costs"). The kit reads no clock: the picture is [`Kit::draw`]'s, whatever `lap` does.
    pub fn draw_laps(&self, shot: &Shot<'_>, hooks: &dyn Hooks, lap: &mut dyn FnMut(&'static str)) -> Drawn {
        let view = &shot.view;
        // the attack lights join the rig as point lights (Boxing's `lights`: `FL.apply(L, tc)` after the base rig);
        // the people take them through their tint instead (see "The crowd")
        let mut rig = shot.rig.clone();
        if let Some((fl, tc)) = shot.flares {
            rig.points.extend(fl.at(tc));
        }
        let l: Lights = rig.lights(view);
        let mut fr = Frame::new(self.eye.opts.bg);
        // ---------------- backdrop, surfaces (per pixel)
        let (mut arr, mut depth) = (fr.array(), fr.depth());
        hooks.backdrop(&mut arr, &mut depth, view);
        lap("backdrop");
        let world_faces: Vec<Vec<solid::WorldFace>> = shot
            .solids
            .iter()
            .map(|s| {
                (0..s.faces.len())
                    .map(|i| solid::world_face(self.floor(), s, i))
                    .collect()
            })
            .collect();
        let mut casters: Vec<Caster> = Vec::new();
        for (s, faces) in shot.solids.iter().zip(&world_faces) {
            if s.shadow {
                casters.extend(faces.iter().filter(|f| f.q.len() >= 3).map(|f| Caster {
                    pts: f.q.clone(),
                    soft: s.soft,
                }));
            }
        }
        casters.extend(hooks.casters(view));
        // the balls the painter draws, as the surfaces see them: Boxing's shadow circle is cast by a ball of scale
        // 0.3 or more (`canvas_shadows`), at its point (a sink does not move it)
        let shades: Vec<surface::BallShade> = shot
            .balls
            .iter()
            .filter(|b| b.art < self.balls.len() && b.visible && b.scale >= 0.05)
            .map(|b| surface::BallShade {
                c: self.floor().to_world(b.at.0, b.at.1, b.at.2),
                r: R_BALL * b.scale,
                spot: b.shadow && b.scale >= 0.3,
                contact: b.contact,
            })
            .filter(|b| b.c.iter().all(|v| v.is_finite()) && b.r.is_finite())
            .collect();
        lap("casters");
        surface::draw(
            view,
            &rig,
            &l,
            shot.t,
            shot.surfaces,
            &casters,
            &shades,
            self.eye.opts.contact_fade,
            hooks,
            &mut arr,
            &mut depth,
            lap,
        );
        hooks.surface_overlay(&mut arr, view);
        put(&mut fr, &arr, depth);
        drop(arr);
        lap("surface overlay");
        // ---------------- the painter, far to near
        enum Entry {
            Face(usize, usize),
            Person(usize),
            Item(Item),
            Ball(usize),
        }
        let mut entries: Vec<(f64, Entry)> = Vec::new();
        for (si, faces) in world_faces.iter().enumerate() {
            let view = hooks.seen(Thing::Solid(si)).unwrap_or(view);
            for (fi, f) in faces.iter().enumerate() {
                if solid::faces_camera(view, f) {
                    entries.push((view.world_depth(f.ctr), Entry::Face(si, fi)));
                }
            }
        }
        // the people, at their heads less 0.3 (`items.append((d - 0.3, ('person', j)))`)
        let crowd = self.crowd(shot);
        for j in 0..shot.people.len() {
            entries.push((crowd.sort_depth(j), Entry::Person(j)));
        }
        for item in hooks.items(view) {
            let (x, y, h) = item.at;
            let view = hooks.seen(Thing::Item(&item)).unwrap_or(view);
            entries.push((view.depth(x, y, h), Entry::Item(item)));
        }
        let mut report = FrameReport::default();
        for (k, b) in shot.balls.iter().enumerate() {
            if b.art >= self.balls.len() {
                report.missing_art += 1;
                continue;
            }
            // `if not st['vis'] or st['scale'] < 0.05: continue`, as Boxing's painter
            if !b.visible || b.scale < 0.05 {
                continue;
            }
            let (x, y, h) = b.at;
            let view = hooks.seen(Thing::Ball(k)).unwrap_or(view);
            entries.push((view.depth(x, y, h), Entry::Ball(k)));
        }
        // items.sort(key=lambda it: -it[0]): a stable sort, far to near, as Boxing's painter
        entries.sort_by(|a, b| (-a.0 + 0.0).total_cmp(&(-b.0 + 0.0)));
        lap("painter sort");
        let mut drawn: Vec<DrawnBall> = Vec::new();
        for (_, e) in &entries {
            match e {
                Entry::Ball(k) => {
                    let view = hooks.seen(Thing::Ball(*k)).unwrap_or(view);
                    drawn.extend(self.draw_ball(&mut fr, view, *k, &shot.balls[*k]));
                    lap("balls");
                }
                Entry::Face(si, fi) => {
                    let view = hooks.seen(Thing::Solid(*si)).unwrap_or(view);
                    solid::draw_face(&mut fr, view, &l, &shot.solids[*si], &world_faces[*si][*fi]);
                    lap("solids");
                }
                Entry::Person(j) => {
                    self.draw_person(&mut fr, shot, &crowd, *j);
                    lap("people");
                }
                Entry::Item(item) => {
                    let view = hooks.seen(Thing::Item(item)).unwrap_or(view);
                    hooks.draw_item(item, &mut fr, view, &rig);
                    lap("items");
                }
            }
        }
        // ---------------- over the world: the game's effects, the shatters' glass, the sparks, the particles
        let (mut arr, mut depth) = (fr.array(), fr.depth());
        hooks.over_world(&mut arr, &mut depth, view, &drawn);
        for &(sh, since, col) in shot.shatters {
            fx::draw_shatter(&mut arr, &depth, view, sh, since, col);
        }
        // Boxing's frame: `draw_shards`, then the spark pass
        for sp in shot.sparks {
            fx::sparks(&mut arr, view, sp.at, sp.dt, sp.seed, sp.spark, sp.flash);
        }
        if let Some((pa, tc)) = shot.particles {
            // attack lights colour the particles too: light = lambda P: 1.0 + 0.6 * FL.tint(P, tc_)
            let light = |pts: &[V3]| -> Vec<V3> {
                match shot.flares {
                    Some((fl, tf)) => fl.tint(pts, tf, 1.0).iter().map(|c| c.map(|v| 1.0 + 0.6 * v)).collect(),
                    None => vec![[1.0; 3]; pts.len()],
                }
            };
            if let Some(new) = pa.draw(&arr, &view.fx_cam(), tc, Some(&light)) {
                arr = new;
            }
        }
        put(&mut fr, &arr, depth);
        drop(arr);
        lap("over the world");
        // ---------------- the post chain
        let img = post::chain(self, &mut fr, shot, &rig, hooks, &drawn, &mut report, lap);
        Drawn {
            img,
            balls: drawn,
            report,
        }
    }
}

/// `Frame::set_array`: the picture `arr` cut to bytes, and its `depth`, put on the frame.
fn put(fr: &mut Frame, arr: &Img<f32>, depth: Img<f32>) {
    for (p, &v) in fr.pil.data.iter_mut().zip(&arr.data) {
        // (what is not a number is 0, as there)
        *p = v.clamp(0.0, 255.0) as u8;
    }
    fr.dep = depth;
}

/// One frame's input.
pub struct Shot<'a> {
    /// The time the world is drawn at (the game's picture time; the beat follows it).
    pub t: f64,
    pub view: View,
    pub rig: Rig,
    pub surfaces: &'a [Surface],
    pub solids: &'a [Solid],
    /// The crowd, drawn in the painter (see the module's "The crowd").
    pub people: &'a [Person],
    pub crowd: CrowdNow,
    /// The balls: each drawn in the painter, its spot shadow and contact shadow on the surfaces under it.
    pub balls: &'a [Ball],
    /// Shatters on screen: the shatter, its shard time (`since` of [`Shatter::parts_at`]), the ball's colour (0-255):
    /// each shard drawn as Boxing's glass over the world, after [`Hooks::over_world`].
    pub shatters: &'a [(&'a Shatter, f64, [f64; 3])],
    /// Sprays of sparks ([`fx::sparks`]), drawn over the world after the shatters' glass and before the particles, as
    /// Boxing draws its sparks after the shards.
    pub sparks: &'a [fx::Spray],
    /// Attack lights (`fx::Flares`) at their clock: they join the rig as point lights for the surfaces, the solids
    /// and [`Hooks::surface_light`] and [`Hooks::draw_item`]'s rig (Boxing's `FL.apply(L, tc)`), and tint the people
    /// (`1 + 0.9 FL.tint(heads)`) and the particles (`1 + 0.6 FL.tint(P)`), as in Boxing.
    pub flares: Option<(&'a Flares, f64)>,
    /// Particles (`fx::Particles`) at their clock, drawn over the world after the shatters (Boxing's
    /// `FX.pa.draw(arr, cam, tc, light)`; in an ortho view through [`View`]'s stand-in perspective camera).
    pub particles: Option<(&'a Particles, f64)>,
    /// Impact bursts (`fx::Bursts`) at their clock, last of all: after the grade, [`Hooks::after_grade`] and the
    /// fringes (Boxing's `post_fx`).
    pub bursts: Option<(&'a Bursts, f64)>,
    /// Fringe spots after the grade and [`Hooks::after_grade`], before the bursts: (screen x, y, radius, px, strength)
    /// (`fx::warp::fringe`).
    pub fringes: &'a [(f64, f64, f64, f64, f64)],
    pub post: PostNow,
}

/// A game's thing in the painter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    /// The floor point it is sorted at.
    pub at: (f64, f64, f64),
    /// The game's own key, handed back to `draw_item`.
    pub key: u64,
}

/// The frame.
pub struct Drawn {
    /// The finished picture, 360 x 640 bytes: the game's HUD goes on it.
    pub img: Rgb8,
    /// Where each visible ball was drawn (`k`: index into `shot.balls`), in the order they were drawn (far to
    /// near).
    pub balls: Vec<DrawnBall>,
    /// What went wrong but drew anyway (Boxing's `FrameReport`; the kit counts in it the balls whose art index is
    /// not one of the kit's, [`FrameReport::missing_art`], which are not drawn).
    pub report: FrameReport,
}

/// Something in the frame that may be seen through a view of its own ([`Hooks::seen`]): one of the shot's surfaces, solids
/// or balls, or one of the game's items.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing<'a> {
    Surface(usize),
    Solid(usize),
    Ball(usize),
    Item(&'a Item),
}

/// What the game draws itself, at Boxing's own points of the frame. Every method has a do-nothing default.
#[allow(unused_variables)] // the defaults do nothing with their arguments
pub trait Hooks: Sync {
    /// The view `what` is seen through, where that is not the frame's own: a part of the place that has moved is drawn where
    /// it rests, through [`View::moved`]. (None: the frame's.)
    fn seen(&self, what: Thing<'_>) -> Option<&View> {
        None
    }
    /// The background before anything: sky, a far wall, a backdrop (`fx::sky_wall` paints a sunset gradient on a
    /// far upright plane). `arr` starts as `KitOptions::bg`; `depth` as far.
    fn backdrop(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, view: &View) {}
    /// A surface's colour (albedo, 0-255) and own light (emission, added after lighting) at each of its pixels:
    /// planks, staff lines, a stage's squares, cracks, holes, wet squares, a field; and, if it likes, each pixel's
    /// normal, gloss, occlusion and self-shadow (raised ink, a bevel, a glossy stage). Boxing's `canvas_albedo`.
    /// `out` starts at its defaults ([`SurfaceOut`]): Boxing's canvas colour, no light of its own, flat, matte, open,
    /// lit.
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {}
    /// Extra light on a surface's pixels, before it multiplies the albedo (a wet square's sheen, a glow on the
    /// floor that must read as light), with the frame's rig. Boxing's `Look::canvas`.
    fn surface_light(&self, key: u32, px: &SurfacePx<'_>, rig: &Rig, light: &mut [V3]) {}
    /// Over the lit surfaces, before anything stands on them (crisp lines, marks that stay). Boxing's
    /// `Look::canvas_overlay`.
    fn surface_overlay(&self, arr: &mut Img<f32>, view: &View) {}
    /// The game's own shadow casters: world polygons, projected from the spot onto every surface (a heightfield's
    /// outline, a prop drawn as an item, a page lying on a desk), each with its own soft edge.
    fn casters(&self, view: &View) -> Vec<Caster> {
        Vec::new()
    }
    /// Things the game draws itself in the painter, among the solids, people and balls, by depth: a floor point and
    /// a key (catching hands, a carried fighter, an LED face's words, a heightfield prop).
    fn items(&self, view: &View) -> Vec<Item> {
        Vec::new()
    }
    /// Draws one of them ([`fill_poly`]: a depth-tested polygon, hidden behind nearer solids and surfaces;
    /// `raster::Frame::poly`, `bold::outlined_poly`, ...). A glow filed on `fr` is drawn with the frame's glows.
    fn draw_item(&self, item: &Item, fr: &mut Frame, view: &View, rig: &Rig) {}
    /// Over the whole world (effects at world points: `bold::px` shapes, trails, rings), before the lens.
    /// Boxing's `Look::over_ring`.
    fn over_world(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, view: &View, drawn: &[DrawnBall]) {}
    /// Glows (`Frame::glow`), added after the lens and caught by the bloom. Boxing's `Look::glows`.
    fn glows(&self, fr: &mut Frame, view: &View, drawn: &[DrawnBall]) {}
    /// Air over the picture before the clip and the bloom (haze, motes, confetti). Boxing's venue air goes here.
    fn air(&self, img: &mut Img<f64>, view: &View) {}
    /// Crisp marks over the graded picture (`bold::px` on a `Pic`). Boxing's `Look::after_grade`.
    fn after_grade(&self, img: &mut Pic, view: &View, drawn: &[DrawnBall]) {}
}
