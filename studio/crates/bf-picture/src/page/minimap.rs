//! The mini-map (design 6.1, CM1): the whole page, small, in the bottom left corner of the safe zone (x 22 to 118,
//! y 414 to 499), at two fifteenths of its size: the page as it is now, bitten, scorched, marked and written on, lit
//! flat by the frame's own light ([`super::lit::flat_view`]: its pool, its shots' light and a lights-out's dark), a lit
//! bead in its side's colour for each ball standing on the page, and the camera's view as a red box, all of it set
//! into an ink panel ([`super::skin::ink_panel`], [`super::skin::inset`]).
//!
//! It shows while the match does, with the top bar, as far as the camera lets it ([`Fade`]): by its zoom (ruling R48),
//! whole while the view is zoomed in, gone where the view shows the whole page or nearly all of it (a view that needs
//! no map, and whose balls in the corner the map would hide), eased between with the camera's glides; and gone wherever
//! a ball the camera frames is under it (ruling R53): a shooter, its target, a ball hit, the K.O.'s close-up; or what a
//! turn puts on its own side's balls, while it shows ([`super::specials::own_side`]): a dome, a cover's fog, HP given
//! back.

use bf_barfight::Match;
use bf_barfight::page::BALL_R;

use super::balls::drawn_r;
use super::camera::{CamKey, PUSH, WHOLE, Z_MIN, to_page, to_screen};
use super::hud::{RED, SEE, layer, note, number_foot, shaded};
use super::lit::{self, World, glass_lamp, lifted};
use super::relief::FS;
use super::specials::{self, Put};
use super::{BarPicture, Draw, paper, skin};
use crate::config::{H, W, ease, lerp};
use crate::img::Rgb8;
use crate::ui::{DrawLog, Kind};

/// Where the map is on the screen: (`x0`, `y0`, `x1`, `y1`).
pub(crate) const MAP: [i32; 4] = [22, 414, 118, 500];
/// The camera that shows the page in the map's place: the page's corner (0, 0) at (22, 414), 2/15 of a pixel a page
/// unit, so the page's 720 by 640 fill 96 by 85.
const VIEW: (f64, f64, f64) = (1185.0, -705.0, 2.0 / 15.0);

/// The zoom at and below which the map is gone (ruling R48): a view there shows five sixths of the page's width or
/// more, and all of its height, nearly all of the page, which needs no map.
const GONE: f64 = 0.6;
/// The zoom from which the map is whole: where a shot followed from the whole page ends its follow (the whole page's
/// zoom and the follow's push), so the punch on its hit never changes the map.
const WHOLE_AT: f64 = Z_MIN + PUSH;

/// How much of the map shows through a view at the zoom `z` (ruling R48): none at [`GONE`] and below, all of it from
/// [`WHOLE_AT`], eased between.
pub(crate) fn by_zoom(z: f64) -> f64 {
    ease((z - GONE) / (WHOLE_AT - GONE))
}

/// Whether the map hides the ball standing at the page point (`x`, `y`) through the camera `view` (ruling R53): any of
/// the ball's disc as it is drawn ([`drawn_r`]) under it, or the foot of the damage number that jumps off the ball.
pub(crate) fn hides(view: (f64, f64, f64), x: f64, y: f64) -> bool {
    let [x0, y0, x1, y1] = MAP.map(f64::from);
    let (sx, sy) = to_screen(view, x, y);
    let r = drawn_r(view.2);
    // from the ball's middle to the map's nearest point
    let (dx, dy) = (sx - sx.clamp(x0, x1), sy - sy.clamp(y0, y1));
    let (fx, fy) = number_foot(view, x, y);
    dx * dx + dy * dy <= r * r || ((x0..x1).contains(&fx) && (y0..y1).contains(&fy))
}

/// How much of the map the follow cam lets show over the video: at each of the camera's keys as much as its zoom lets
/// ([`by_zoom`], ruling R48), but none where a ball the camera frames there is under it ([`hides`], ruling R53), or
/// something a turn puts on its own side ([`specials::own_side`]) which shows while the camera is there, and between
/// two keys eased from the one to the other with the camera's glide, so the map comes and goes only as the camera
/// moves, as smoothly as it moves. A hold keeps what shows. The punch on a hit, a sixteenth, is part of the hit:
/// through it and the hold after it the map shows what it showed as the punch started, and it moves on with the
/// camera's next glide, so it never comes or goes in the blink the punch takes; so where the punch's end frames a ball
/// under the map, the map has gone by the punch's start.
pub(crate) struct Fade {
    /// Each key's time, and how much of the map shows there.
    keys: Vec<(f64, f64)>,
}

impl Fade {
    /// The fade over the follow cam's keys `keys` (in time order) of the match `m`, each framing the balls `frames`
    /// gives it ([`framed_plan`](super::camera::framed_plan)).
    pub(crate) fn new(m: &Match, keys: &[CamKey], frames: &[Vec<usize>]) -> Fade {
        let bar = m.clock.bar;
        let own: Vec<Put> = (m.turns.iter()).flat_map(|turn| specials::own_side(m, turn)).collect();
        // until when the camera keeps its key's view: to the next key where that one holds it, else as it passes
        let until = |k: usize| match keys.get(k + 1) {
            Some(next) if next.view() == keys[k].view() => next.t,
            Some(_) => keys[k].t,
            None => f64::INFINITY,
        };
        let mut shows: Vec<(f64, f64)> = Vec::with_capacity(keys.len());
        let mut i = 0;
        while i < keys.len() {
            // the run of keys from a glide's end that show one share: on through each hold, and through the punch,
            // the camera's one glide of a sixteenth (every other takes an eighth or more)
            let mut j = i + 1;
            while j < keys.len()
                && (keys[j - 1].view() == keys[j].view() || keys[j].t - keys[j - 1].t <= bar / 16.0 + 1e-9)
            {
                j += 1;
            }
            let hidden = (i..j).any(|k| {
                let framed = (frames[k].iter().filter_map(|&b| m.balls.get(b))).map(|b| (b.x, b.y));
                let put = (own.iter().filter(|s| s.from < until(k) && keys[k].t < s.to)).map(|s| s.at);
                framed.chain(put).any(|(x, y)| hides(keys[k].view(), x, y))
            });
            let share = if hidden { 0.0 } else { by_zoom(keys[i].z) };
            shows.extend(keys[i..j].iter().map(|key| (key.t, share)));
            i = j;
        }
        Fade { keys: shows }
    }

    /// How much of the map shows at the video's time `t`: before the first key as much as there, after the last as
    /// much as there, and between two keys eased from the first's to the second's as the camera eases
    /// ([`cam_at`](super::cam_at)); none without keys (the whole page).
    pub(crate) fn at(&self, t: f64) -> f64 {
        let k = self.keys.partition_point(|&(kt, _)| kt <= t);
        match (k.checked_sub(1).map(|i| self.keys[i]), self.keys.get(k)) {
            (Some((t0, a)), Some(&(t1, b))) => lerp(a, b, ease((t - t0) / (t1 - t0))),
            (Some((_, a)), None) => a,
            (None, Some(&(_, b))) => b,
            (None, None) => by_zoom(WHOLE.2),
        }
    }
}

/// The panel's frame round the map's page: its edge, a dark line of the panel and the ink line the page lies in. It
/// covers the page's margin alone: a ball stands 60 page units off the page's edge at the least, 8 pixels here.
const FRAME: i32 = 3;
/// A pixel of the map in the relief's samples, across and down: the page's first sample is the map's first pixel's.
const SAMPLES: usize = (FS * 7.5) as usize;

/// The mini-map's bare page, drawn once.
pub(crate) struct MiniMap {
    /// The bare page through [`VIEW`]: the whole screen, the page in the map's place.
    bare: Rgb8,
}

impl MiniMap {
    /// The map of the page `paper`.
    pub(crate) fn new(paper: &paper::Paper) -> MiniMap {
        MiniMap {
            bare: paper.bare_view(VIEW),
        }
    }

    /// The map at the picture's time `p`, the camera looking through `view`, at strength `a`.
    pub(crate) fn draw(
        &self,
        img: &mut Rgb8,
        log: &mut DrawLog,
        pic: &BarPicture,
        p: f64,
        view: (f64, f64, f64),
        a: f64,
    ) {
        if a <= 0.0 {
            return;
        }
        let [x0, y0, x1, y1] = MAP;
        // the page as the frame's world lights it, inside the panel's frame
        let d = Draw { pic, p, view };
        let w = World::new(&d, None);
        let cover = pic.scene.relief.small(p, SAMPLES);
        let ink = |x: usize, y: usize| f64::from(cover.px(x + FRAME as usize, y + FRAME as usize)[0]);
        let inside = [x0 + FRAME, y0 + FRAME, x1 - FRAME, y1 - FRAME];
        let mut page = lit::flat_view(&w, VIEW, &self.bare, ink, inside.map(|v| v as usize));
        // each ball standing, as big as the page is small (the floor is the screen's, not the map's)
        let lamp = glass_lamp(w.dim);
        for b in &w.balls {
            let c = to_screen(VIEW, b.at.0, b.at.1);
            let col = lifted(pic.art.colors[b.side.index()].map(f64::from));
            skin::bead(&mut page, c, BALL_R * VIEW.2, col, lamp);
        }
        // the camera's view over it, cut to the inside of the panel's edge so all four of its edges show at every zoom
        // (the whole page's view boxes the map just inside that edge)
        let corner = |sx: f64, sy: f64| {
            let (x, y) = to_page(view, sx, sy);
            to_screen(VIEW, x, y)
        };
        let ((l, t), (r, b)) = (corner(0.0, 0.0), corner(W as f64, H as f64));
        // its first and last columns and rows, each a pixel inside the edge at least
        let held = |v: f64, lo: i32, hi: i32| (v.round() as i32).clamp(lo + 1, hi - 2);
        let (vl, vt) = (held(l, x0, x1), held(t, y0, y1));
        let (vr, vb) = (held(r - 1.0, x0, x1).max(vl), held(b - 1.0, y0, y1).max(vt));
        // onto the screen as one, at its strength
        layer(img, a, shaded(MAP), |f| {
            skin::ink_panel(f, MAP, SEE);
            skin::inset(f, &page, inside);
            skin::band(f, [vl, vt, vr + 1, vb + 1], 1, RED, 0.9);
        });
        note(log, MAP, Kind::Panel, "mini-map");
    }
}
