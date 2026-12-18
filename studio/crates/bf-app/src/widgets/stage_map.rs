//! The setup sheet's big stage map (Task 22; design 8.2): a Stage Dive's stage seen from above, the LED wall drawn
//! along its back edge at the top and the crowd below its front edge, its squares, and each fighter on its start square
//! as a disc in its colour. A fighter is dragged square to square: inside its own side's half for two sides (the
//! middle column of an odd stage is nobody's), anywhere on the stage in a Free For All, never onto another fighter.
//! While a fighter is dragged the squares it may go to are ringed; it is let go on one of them to move there, anywhere
//! else to stay. The map draws in the app's own look (the Ball Studio look), not the video's.

use egui::accesskit::Role;
use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2};

use crate::theme::{
    FAINT, GROUND, HAIRLINE, LINE, MUTED, ON_LIGHT, PANEL, RADIUS, RAISED, TEXT, TEXT_STRONG, rgb, small,
};

/// The LED wall's band at the top and the crowd's band at the foot.
const WALL_H: f32 = 30.0;
const CROWD_H: f32 = 44.0;
/// The room round the stage and between it and the bands.
const PAD: f32 = 10.0;
/// A fighter's disc, as a share of a square.
const DISC: f32 = 0.34;
/// The LED wall's lamps a row, and its rows.
const LAMPS: usize = 24;
const LAMP_ROWS: usize = 3;
/// The crowd's heads a row, and its rows.
const HEADS: usize = 18;
const HEAD_ROWS: usize = 2;

/// One fighter on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct MapFighter {
    /// The fighter's shown name ("Flute"; "Add" for a place nobody fills yet).
    pub name: String,
    pub color: [u8; 3],
    /// Its start square, `[column, row]`.
    pub square: [u8; 2],
    /// Its side for two sides (0 the left half, 1 the right); `None` in a Free For All.
    pub side: Option<u8>,
}

/// What the map shows: the stage's side in squares and the fighters on it.
#[derive(Clone, Debug, PartialEq)]
pub struct StageMap {
    pub n: u8,
    pub fighters: Vec<MapFighter>,
}

/// A fighter let go on a square it may go to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moved {
    /// The fighter, in line-up order.
    pub fighter: usize,
    pub to: [u8; 2],
}

impl StageMap {
    /// Whose half square `sq` is in: 0 the left, 1 the right, `None` the middle column of an odd stage.
    fn half_of(&self, sq: [u8; 2]) -> Option<u8> {
        let (twice, last) = (2 * i16::from(sq[0]), i16::from(self.n) - 1);
        match twice.cmp(&last) {
            std::cmp::Ordering::Less => Some(0),
            std::cmp::Ordering::Greater => Some(1),
            std::cmp::Ordering::Equal => None,
        }
    }

    /// Whether fighter `fighter` may be let go on `to`: on the stage, free, and in its own half for two sides.
    pub fn may_go(&self, fighter: usize, to: [u8; 2]) -> bool {
        let Some(f) = self.fighters.get(fighter) else {
            return false;
        };
        let on = to.iter().all(|&x| x < self.n);
        let free = self.fighters.iter().all(|other| other.square != to);
        on && free && f.side.is_none_or(|side| self.half_of(to) == Some(side))
    }
}

/// Where the stage's squares go in `rect`: the stage's top-left corner and a square's side.
fn stage_frame(rect: Rect, n: u8) -> (Pos2, f32) {
    let room_h = rect.height() - WALL_H - CROWD_H - 4.0 * PAD;
    let room_w = rect.width() - 2.0 * PAD;
    let side = room_w.min(room_h).max(f32::from(n));
    let cell = (side / f32::from(n.max(1))).floor();
    let side = cell * f32::from(n);
    let x = rect.center().x - side / 2.0;
    let y = rect.min.y + PAD + WALL_H + PAD;
    (pos2(x.round(), y.round()), cell)
}

/// The square under `p`, if it is on the stage.
fn square_at(origin: Pos2, cell: f32, n: u8, p: Pos2) -> Option<[u8; 2]> {
    let c = ((p.x - origin.x) / cell).floor();
    let r = ((p.y - origin.y) / cell).floor();
    let inside = |v: f32| v >= 0.0 && v < f32::from(n);
    (inside(c) && inside(r)).then_some([c as u8, r as u8])
}

/// A square's rect.
fn square_rect(origin: Pos2, cell: f32, sq: [u8; 2]) -> Rect {
    Rect::from_min_size(
        origin + vec2(f32::from(sq[0]) * cell, f32::from(sq[1]) * cell),
        Vec2::splat(cell),
    )
}

/// Draws `map` in a rect of `size` and takes the drags of its fighters; returns the fighter let go on a square it may
/// go to this frame.
pub fn stage_map(ui: &mut Ui, map: &StageMap, size: Vec2) -> Option<Moved> {
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let label = format!("The stage, {n} by {n}: drag a fighter to move it", n = map.n);
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &label));
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, RADIUS, GROUND);
    let n = map.n.max(1);
    let (origin, cell) = stage_frame(rect, n);
    let stage = Rect::from_min_size(origin, Vec2::splat(cell * f32::from(n)));

    // The LED wall along the back edge: lamps in rows, the stage's width and a little more.
    let wall = Rect::from_min_max(
        pos2(stage.min.x - PAD, stage.min.y - PAD - WALL_H),
        pos2(stage.max.x + PAD, stage.min.y - PAD / 2.0),
    );
    painter.rect_filled(wall, RADIUS, Color32::from_rgb(0x14, 0x14, 0x18));
    painter.rect_stroke(wall, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
    let lamp = vec2(wall.width() / LAMPS as f32, wall.height() / LAMP_ROWS as f32);
    for row in 0..LAMP_ROWS {
        for i in 0..LAMPS {
            let c = wall.min + vec2((i as f32 + 0.5) * lamp.x, (row as f32 + 0.5) * lamp.y);
            let lit = (i + row) % 3 == 0;
            painter.circle_filled(c, lamp.y.min(lamp.x) * 0.22, if lit { MUTED } else { LINE });
        }
    }
    painter.text(
        wall.left_center() + vec2(8.0, 0.0),
        Align2::LEFT_CENTER,
        "LED wall",
        small(),
        TEXT,
    );

    // The crowd below the front edge: rows of heads.
    let crowd = Rect::from_min_max(
        pos2(stage.min.x - PAD, stage.max.y + PAD),
        pos2(stage.max.x + PAD, stage.max.y + PAD + CROWD_H),
    );
    let head = vec2(crowd.width() / HEADS as f32, crowd.height() / (HEAD_ROWS as f32 + 1.0));
    for row in 0..HEAD_ROWS {
        let shift = if row % 2 == 1 { head.x / 2.0 } else { 0.0 };
        for i in 0..HEADS {
            let c = crowd.min + vec2((i as f32 + 0.5) * head.x + shift, (row as f32 + 0.6) * head.y);
            if c.x < crowd.max.x {
                painter.circle_filled(c, head.y.min(head.x) * 0.32, if row == 0 { LINE } else { HAIRLINE });
            }
        }
    }
    painter.text(
        crowd.left_bottom() + vec2(8.0, -4.0),
        Align2::LEFT_BOTTOM,
        "Crowd",
        small(),
        MUTED,
    );

    // The squares; with two sides, the middle column of an odd stage is nobody's.
    let two_sides = map.fighters.iter().any(|f| f.side.is_some());
    for c in 0..n {
        for r in 0..n {
            let sq = square_rect(origin, cell, [c, r]);
            let nobodys = two_sides && map.half_of([c, r]).is_none();
            painter.rect_filled(sq.shrink(0.5), 0.0, if nobodys { PANEL } else { RAISED });
        }
    }
    for i in 0..=n {
        let at = f32::from(i) * cell;
        let line = Stroke::new(1.0, LINE);
        painter.vline(origin.x + at, stage.y_range(), line);
        painter.hline(stage.x_range(), origin.y + at, line);
    }

    // The fighters, each draggable; the one dragged is drawn last, under the pointer.
    let mut moved = None;
    let mut dragged: Option<(usize, Pos2)> = None;
    for (i, f) in map.fighters.iter().enumerate() {
        let sq = square_rect(origin, cell, f.square);
        let id = ui.scope_id().with(("stage map fighter", i));
        let r = ui.interact(sq, id, Sense::drag());
        let words = format!("{}, column {}, row {}", f.name, f.square[0] + 1, f.square[1] + 1);
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &words));
        let r = r.on_hover_text(&f.name);
        if r.dragged()
            && let Some(p) = r.interact_pointer_pos()
        {
            dragged = Some((i, p));
        } else if r.drag_stopped()
            && let Some(to) = r.interact_pointer_pos().and_then(|p| square_at(origin, cell, n, p))
            && to != f.square
            && map.may_go(i, to)
        {
            moved = Some(Moved { fighter: i, to });
        }
        if dragged.is_none_or(|(j, _)| j != i) {
            disc(&painter, sq.center(), cell, f, false);
        }
    }
    if let Some((i, p)) = dragged {
        for c in 0..n {
            for r in 0..n {
                if map.may_go(i, [c, r]) {
                    let sq = square_rect(origin, cell, [c, r]).shrink(3.0);
                    painter.rect_stroke(sq, RADIUS, Stroke::new(1.0, FAINT), StrokeKind::Inside);
                }
            }
        }
        if let Some(to) = square_at(origin, cell, n, p).filter(|&to| map.may_go(i, to)) {
            let sq = square_rect(origin, cell, to).shrink(2.0);
            painter.rect_stroke(sq, RADIUS, Stroke::new(2.0, TEXT_STRONG), StrokeKind::Inside);
        }
        disc(&ui.painter_at(rect), p, cell, &map.fighters[i], true);
    }
    moved
}

/// A fighter's disc at `centre`: its colour, ringed, with its name's first two letters on it.
fn disc(painter: &egui::Painter, centre: Pos2, cell: f32, f: &MapFighter, lifted: bool) {
    let radius = cell * DISC * if lifted { 1.1 } else { 1.0 };
    painter.circle_filled(centre, radius, rgb(f.color));
    let ring = if lifted { TEXT_STRONG } else { GROUND };
    painter.circle_stroke(centre, radius, Stroke::new(1.5, ring));
    let mark: String = f.name.chars().take(2).collect();
    painter.text(centre, Align2::CENTER_CENTER, mark, small(), ON_LIGHT);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fighter(square: [u8; 2], side: Option<u8>) -> MapFighter {
        MapFighter {
            name: "Flute".to_string(),
            color: [1, 2, 3],
            square,
            side,
        }
    }

    /// The map's own rule matches the sheet's: a fighter's own half only (never the odd stage's middle column), free
    /// squares only, on the stage only; a Free For All's anywhere free.
    #[test]
    fn a_fighter_may_go_to_a_free_square_of_its_half() {
        let map = StageMap {
            n: 7,
            fighters: vec![fighter([1, 1], Some(0)), fighter([5, 1], Some(1))],
        };
        assert!(map.may_go(0, [2, 6]));
        assert!(!map.may_go(0, [3, 1]), "the middle column");
        assert!(!map.may_go(0, [4, 1]), "the other half");
        assert!(!map.may_go(1, [1, 1]), "taken");
        assert!(!map.may_go(0, [0, 7]), "off the stage");
        assert!(!map.may_go(2, [0, 0]), "nobody");
        let free = StageMap {
            n: 6,
            fighters: vec![fighter([1, 1], None), fighter([4, 1], None), fighter([2, 3], None)],
        };
        assert!(free.may_go(0, [5, 5]) && !free.may_go(0, [2, 3]));
    }

    #[test]
    fn squares_are_found_under_the_pointer() {
        let origin = pos2(10.0, 20.0);
        assert_eq!(square_at(origin, 10.0, 5, pos2(15.0, 25.0)), Some([0, 0]));
        assert_eq!(square_at(origin, 10.0, 5, pos2(59.0, 69.0)), Some([4, 4]));
        assert_eq!(square_at(origin, 10.0, 5, pos2(61.0, 25.0)), None);
        assert_eq!(square_at(origin, 10.0, 5, pos2(5.0, 25.0)), None);
    }
}
