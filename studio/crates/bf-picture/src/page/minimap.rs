//! The mini-map (design 6.1, CM1): the whole page, small, in the bottom left corner of the safe zone (x 22 to 118,
//! y 414 to 499), at two fifteenths of its size: the page as printed with the holes and the written cover as they are,
//! a dot in its side's colour for each ball standing on the page, and the camera's view as a red box inside the map's
//! ink frame. It shows while the match does, with the top bar, as far as the camera's zoom lets it (ruling R48,
//! [`Fade`]): whole while the view is zoomed in, gone where the view shows the whole page or nearly all of it (a view
//! that needs no map, and whose balls in the corner the map would hide), eased between with the camera's glides.

use bf_barfight::page::BALL_R;

use super::camera::{CamKey, PUSH, WHOLE, Z_MIN, to_page, to_screen};
use super::hud::{RED, note, rect};
use super::looks::INK_COL;
use super::{BarPicture, Draw, cards, paper};
use crate::bold::px;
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

/// How much of the map the follow cam lets show over the video (ruling R48): at each of the camera's keys as much as
/// its zoom lets ([`by_zoom`]), and between two keys eased from the one to the other with the camera's glide, so the
/// map comes and goes only as the camera moves, as smoothly as it moves. The punch on a hit, a sixteenth, is part of
/// the hit: through it and the hold after it the map shows what it showed as the punch started, and it moves on with
/// the camera's next glide, so it never comes or goes in the blink the punch takes.
pub(crate) struct Fade {
    /// Each key's time, and how much of the map shows there.
    keys: Vec<(f64, f64)>,
}

impl Fade {
    /// The fade over the follow cam's keys `keys` (in time order) of a match whose bars are `bar` seconds long.
    pub(crate) fn new(keys: &[CamKey], bar: f64) -> Fade {
        let mut shows: Vec<(f64, f64)> = Vec::with_capacity(keys.len());
        for (i, key) in keys.iter().enumerate() {
            let share = match i.checked_sub(1) {
                // a hold keeps what shows, and so does the punch, the camera's one glide of a sixteenth (every other
                // takes an eighth or more)
                Some(j) if keys[j].view() == key.view() || key.t - keys[j].t <= bar / 16.0 + 1e-9 => shows[j].1,
                _ => by_zoom(key.z),
            };
            shows.push((key.t, share));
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

/// The mini-map's printed page, drawn once.
pub(crate) struct MiniMap {
    /// The page through [`VIEW`]: the whole screen, the page in the map's place.
    printed: Rgb8,
}

impl MiniMap {
    /// The map of the page `paper`.
    pub(crate) fn new(paper: &paper::Paper) -> MiniMap {
        MiniMap {
            printed: paper.view(VIEW),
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
        let mut page = self.printed.clone();
        let d = Draw { pic, p, view: VIEW };
        pic.scene.page.settle(&mut page, &d).ink(&mut page, &d);
        let [x0, y0, x1, y1] = MAP;
        for (i, b) in pic.m.balls.iter().enumerate() {
            if !cards::on_page(pic, i, p) || pic.scene.lives.popped(i).is_some_and(|t| t <= p) {
                continue;
            }
            let c = to_screen(VIEW, b.x, b.y);
            let r = (BALL_R * VIEW.2).max(2.0);
            px::disc(&mut page, c, r + 1.0, INK_COL, 1.0);
            px::disc(&mut page, c, r, pic.art.colors[b.side.index()].map(f64::from), 1.0);
        }
        // an ink frame on its edge
        for band in [
            [x0, y0, x1, y0 + 1],
            [x0, y1 - 1, x1, y1],
            [x0, y0, x0 + 1, y1],
            [x1 - 1, y0, x1, y1],
        ] {
            rect(&mut page, band, INK_COL, 1.0);
        }
        // the camera's view over it, cut to the inside of the frame so all four of its edges show at every zoom (the
        // whole page's view boxes the map just inside its frame)
        let corner = |sx: f64, sy: f64| {
            let (x, y) = to_page(view, sx, sy);
            to_screen(VIEW, x, y)
        };
        let ((l, t), (r, b)) = (corner(0.0, 0.0), corner(W as f64, H as f64));
        // its first and last columns and rows, each a pixel inside the frame at least
        let inside = |v: f64, lo: i32, hi: i32| (v.round() as i32).clamp(lo + 1, hi - 2);
        let (vl, vt) = (inside(l, x0, x1), inside(t, y0, y1));
        let (vr, vb) = (inside(r - 1.0, x0, x1).max(vl), inside(b - 1.0, y0, y1).max(vt));
        for band in [
            [vl, vt, vr + 1, vt + 1],
            [vl, vb, vr + 1, vb + 1],
            [vl, vt, vl + 1, vb + 1],
            [vr, vt, vr + 1, vb + 1],
        ] {
            rect(&mut page, band, RED, 0.9);
        }
        // onto the screen as one, at its strength
        for y in y0..y1 {
            for x in x0..x1 {
                let c = page.px(x as usize, y as usize);
                px::Surface::mix(img, x, y, [c[0], c[1], c[2]].map(f64::from), a);
            }
        }
        note(log, MAP, Kind::Panel, "mini-map");
    }
}
