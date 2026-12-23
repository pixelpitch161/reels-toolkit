//! Pictures of a Stage Dive's stage seen from above, in the app's own look (not the video's): the setup sheet's big map
//! ([`stage_map`]), the small picture of a stage in the menu ([`thumb`]), and the squares both and the stage builder
//! (`widgets::stage_paint`) draw with.
//!
//! The big map has the LED wall along the back edge at the top, the crowd all round and in the gaps, and each fighter on
//! its start square as a disc in its colour, ringed in its team's. A fighter is dragged square to square: while it is,
//! the free squares of floor are ringed; let go on one of them it moves there, let go on another fighter the two change
//! places, and let go on a gap or beside the stage it stays where it was.

use egui::accesskit::Role;
use egui::{Align2, Color32, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2};

use bf_dive::stage::{Sq, StageMap};

use crate::model::stage_builder::Cell;
use crate::theme::{
    FAINT, GROUND, HAIRLINE, LINE, MUTED, ON_LIGHT, RADIUS, RAISED, SELECTED, TEXT, TEXT_STRONG, rgb, small,
};

/// The LED wall's band at the top and the crowd's room at the foot.
const WALL_H: f32 = 30.0;
const CROWD_H: f32 = 40.0;
/// The room round the stage and between it and the wall.
const PAD: f32 = 12.0;
/// The largest a square is drawn.
const CELL_MOST: f32 = 84.0;
/// A fighter's disc, as a share of a square.
const DISC: f32 = 0.33;
/// How far apart the LED wall's lamps are, and its rows.
const LAMP: f32 = 20.0;
const LAMP_ROWS: usize = 3;
/// How far apart the crowd's heads are.
const HEAD: f32 = 26.0;
/// A small picture's squares are this large where a stage of the largest size still fits its height.
const THUMB_ROWS: f32 = 12.0;

/// One fighter on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct MapFighter {
    /// The fighter's shown name.
    pub name: String,
    pub color: [u8; 3],
    /// Its team's colour; `None` where everybody fights alone.
    pub team: Option<[u8; 3]>,
    /// Its start square, `[column, row]`.
    pub square: [u8; 2],
}

/// What the map shows: the stage, and the fighters on it by their spots.
#[derive(Clone, Debug, PartialEq)]
pub struct MapView {
    pub stage: StageMap,
    pub fighters: Vec<MapFighter>,
}

/// A fighter let go on another square of floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moved {
    pub spot: usize,
    pub to: [u8; 2],
}

/// What `stage` has at column `c` and row `r`.
pub(crate) fn cell_of(stage: &StageMap, c: usize, r: usize) -> Cell {
    let at = |x: usize| i8::try_from(x).unwrap_or(-1);
    let s = Sq::new(at(c), at(r));
    match (stage.on(s), stage.bridge(s)) {
        (false, _) => Cell::Gap,
        (true, true) => Cell::Bridge,
        (true, false) => Cell::Floor,
    }
}

impl MapView {
    /// Whether the fighter of `spot` may be let go on `to`: another square of floor. Whoever stands there changes places
    /// with it.
    pub fn may_go(&self, spot: usize, to: [u8; 2]) -> bool {
        let floor = cell_of(&self.stage, to[0].into(), to[1].into()) != Cell::Gap;
        floor && self.fighters.get(spot).is_some_and(|f| f.square != to)
    }
}

/// Where a sheet of squares lies on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Squares {
    pub origin: Pos2,
    /// A square's side.
    pub cell: f32,
    pub cols: usize,
    pub rows: usize,
}

impl Squares {
    /// `cols` by `rows` squares in the middle of `rect`, as large as they fit but `most` at the most.
    pub(crate) fn within(rect: Rect, cols: usize, rows: usize, most: f32) -> Squares {
        let (w, h) = (cols.max(1) as f32, rows.max(1) as f32);
        let cell = (rect.width() / w).min(rect.height() / h).min(most).floor().max(1.0);
        let origin = rect.center() - vec2(w, h) * cell / 2.0;
        Squares {
            origin: pos2(origin.x.round(), origin.y.round()),
            cell,
            cols,
            rows,
        }
    }

    pub(crate) fn rect(&self) -> Rect {
        Rect::from_min_size(self.origin, vec2(self.cols as f32, self.rows as f32) * self.cell)
    }

    /// The square at column `c` and row `r`.
    pub(crate) fn square(&self, c: usize, r: usize) -> Rect {
        Rect::from_min_size(
            self.origin + vec2(c as f32, r as f32) * self.cell,
            Vec2::splat(self.cell),
        )
    }

    /// The square under `p`, if it is on the sheet.
    pub(crate) fn at(&self, p: Pos2) -> Option<(usize, usize)> {
        let (c, r) = ((p.x - self.origin.x) / self.cell, (p.y - self.origin.y) / self.cell);
        let on = c >= 0.0 && r >= 0.0 && c < self.cols as f32 && r < self.rows as f32;
        on.then_some((c as usize, r as usize))
    }
}

/// Draws a square of floor, or of a bridge with its planks across the way it leads (`sideways`: from left to right).
/// Nothing for a gap.
pub(crate) fn paint_cell(painter: &Painter, rect: Rect, cell: Cell, sideways: bool) {
    match cell {
        Cell::Gap => {}
        Cell::Floor => {
            painter.rect_filled(rect, 0.0, RAISED);
            painter.rect_stroke(rect, 0.0, Stroke::new(1.0, LINE), StrokeKind::Middle);
        }
        Cell::Bridge => {
            painter.rect_filled(rect, 0.0, HAIRLINE);
            let planks = Stroke::new((rect.width() / 14.0).clamp(1.0, 4.0), LINE);
            for i in 1..4 {
                let along = i as f32 / 4.0;
                if sideways {
                    painter.vline(rect.min.x + along * rect.width(), rect.y_range(), planks);
                } else {
                    painter.hline(rect.x_range(), rect.min.y + along * rect.height(), planks);
                }
            }
            painter.rect_stroke(rect, 0.0, Stroke::new(1.0, LINE), StrokeKind::Middle);
        }
    }
}

/// Whether the bridge at `(c, r)` leads from left to right, going by what `cell` has beside it.
pub(crate) fn sideways(cell: impl Fn(usize, usize) -> Cell, c: usize, r: usize) -> bool {
    let on = |c: Option<usize>, r: Option<usize>| c.zip(r).is_some_and(|(c, r)| cell(c, r) != Cell::Gap);
    let beside = on(c.checked_sub(1), Some(r)) || on(Some(c + 1), Some(r));
    let along = on(Some(c), r.checked_sub(1)) || on(Some(c), Some(r + 1));
    beside && !along
}

/// Draws `stage` on `at`, its squares only.
fn paint_stage(painter: &Painter, at: &Squares, stage: &StageMap) {
    let cell = |c: usize, r: usize| cell_of(stage, c, r);
    for (c, r) in (0..at.rows).flat_map(|r| (0..at.cols).map(move |c| (c, r))) {
        paint_cell(painter, at.square(c, r), cell(c, r), sideways(cell, c, r));
    }
}

/// The LED wall: lamps in rows on a dark band.
pub(crate) fn paint_wall(painter: &Painter, wall: Rect) {
    painter.rect_filled(wall, RADIUS, Color32::from_rgb(0x14, 0x14, 0x18));
    let (across, step) = ((wall.width() / LAMP).floor().max(1.0), wall.height() / LAMP_ROWS as f32);
    for (row, i) in (0..LAMP_ROWS).flat_map(|row| (0..across as usize).map(move |i| (row, i))) {
        let c = wall.min + vec2((i as f32 + 0.5) * wall.width() / across, (row as f32 + 0.5) * step);
        let lit = (i + row) % 3 == 0;
        painter.circle_filled(c, step * 0.22, if lit { MUTED } else { LINE });
    }
    painter.rect_stroke(wall, RADIUS, Stroke::new(1.0, LINE), StrokeKind::Inside);
    let words = painter.layout_no_wrap("LED wall".to_string(), small(), TEXT);
    let at = Align2::CENTER_CENTER.anchor_size(wall.center(), words.size());
    painter.rect_filled(at.expand2(vec2(8.0, 2.0)), RADIUS, Color32::from_rgb(0x14, 0x14, 0x18));
    painter.galley(at.min, words, TEXT);
}

/// The crowd: rows of heads in `rect`, wherever no square of the stage lies over them.
pub(crate) fn paint_crowd(painter: &Painter, rect: Rect) {
    let (across, down) = (
        (rect.width() / HEAD).floor().max(1.0),
        (rect.height() / HEAD).floor().max(1.0),
    );
    let (dx, dy) = (rect.width() / across, rect.height() / down);
    for (row, i) in (0..down as usize).flat_map(|row| (0..across as usize).map(move |i| (row, i))) {
        let shift = if row % 2 == 1 { 0.75 } else { 0.25 };
        let c = rect.min + vec2((i as f32 + shift) * dx, (row as f32 + 0.5) * dy);
        painter.circle_filled(c, HEAD * 0.2, HAIRLINE);
    }
}

/// Draws `view` in a rect of `size` and takes the drags of its fighters; returns the one let go on another square of
/// floor this frame.
pub fn stage_map(ui: &mut Ui, view: &MapView, size: Vec2) -> Option<Moved> {
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let label = format!(
        "The stage, {} by {}: drag a fighter to move it",
        view.stage.w(),
        view.stage.h()
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &label));
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, RADIUS, GROUND);
    let room = Rect::from_min_max(rect.min + vec2(PAD, 2.0 * PAD + WALL_H), rect.max - vec2(PAD, CROWD_H));
    let at = Squares::within(room, view.stage.w().into(), view.stage.h().into(), CELL_MOST);
    // (the stage stands against the wall, the crowd has the rest)
    let at = Squares {
        origin: pos2(
            at.origin.x,
            room.min.y.max(at.origin.y.min(room.min.y + 2.0 * HEAD)).round(),
        ),
        ..at
    };
    let stage = at.rect();
    let wide = stage.width().max(280.0).min(rect.width() - 2.0 * PAD);
    let wall = Rect::from_min_size(
        pos2(stage.center().x - wide / 2.0, stage.min.y - PAD - WALL_H),
        vec2(wide, WALL_H),
    );
    let crowd = Rect::from_min_max(pos2(rect.min.x, wall.max.y), rect.max).shrink(PAD / 2.0);
    paint_crowd(&painter, crowd);
    paint_wall(&painter, wall);
    paint_stage(&painter, &at, &view.stage);
    let words = painter.layout_no_wrap("Crowd".to_string(), small(), MUTED);
    let spot = Rect::from_min_size(pos2(rect.min.x + PAD, rect.max.y - PAD - words.size().y), words.size());
    painter.rect_filled(spot.expand2(vec2(6.0, 2.0)), RADIUS, GROUND);
    painter.galley(spot.min, words, MUTED);

    // The fighters, each draggable; the one dragged is drawn last, under the pointer.
    let to_square = |p: Pos2| at.at(p).map(|(c, r)| [c as u8, r as u8]);
    let (mut moved, mut dragged) = (None, None);
    for (spot, f) in view.fighters.iter().enumerate() {
        let sq = at.square(f.square[0].into(), f.square[1].into());
        let id = ui.scope_id().with(("stage map fighter", spot));
        let r = ui.interact(sq, id, Sense::drag());
        let words = format!("{}, column {}, row {}", f.name, f.square[0] + 1, f.square[1] + 1);
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &words));
        let r = r.on_hover_text(&f.name);
        if r.dragged()
            && let Some(p) = r.interact_pointer_pos()
        {
            dragged = Some((spot, p));
        } else if r.drag_stopped()
            && let Some(to) = r.interact_pointer_pos().and_then(to_square)
            && view.may_go(spot, to)
        {
            moved = Some(Moved { spot, to });
        }
        if dragged.is_none_or(|(other, _)| other != spot) {
            disc(&painter, sq.center(), at.cell, f, false);
        }
    }
    if let Some((spot, p)) = dragged {
        let taken = |to: [u8; 2]| view.fighters.iter().any(|f| f.square == to);
        for (c, r) in (0..at.rows).flat_map(|r| (0..at.cols).map(move |c| (c, r))) {
            let to = [c as u8, r as u8];
            if view.may_go(spot, to) && !taken(to) {
                let ring = at.square(c, r).shrink(3.0);
                painter.rect_stroke(ring, RADIUS, Stroke::new(1.0, FAINT), StrokeKind::Inside);
            }
        }
        if let Some(to) = to_square(p).filter(|&to| view.may_go(spot, to)) {
            let ring = at.square(to[0].into(), to[1].into()).shrink(2.0);
            painter.rect_stroke(ring, RADIUS, Stroke::new(2.0, TEXT_STRONG), StrokeKind::Inside);
        }
        disc(&painter, p, at.cell, &view.fighters[spot], true);
    }
    moved
}

/// A fighter's disc at `centre`: its colour, a ring in its team's, and two letters of its name.
fn disc(painter: &Painter, centre: Pos2, cell: f32, f: &MapFighter, lifted: bool) {
    let radius = (cell * DISC * if lifted { 1.1 } else { 1.0 }).max(4.0);
    if let Some(team) = f.team {
        painter.circle_filled(centre, radius + 4.0, rgb(team));
    }
    painter.circle_filled(centre, radius + 1.5, GROUND);
    painter.circle_filled(centre, radius, rgb(f.color));
    if lifted {
        painter.circle_stroke(centre, radius + 5.0, Stroke::new(1.5, TEXT_STRONG));
    }
    if radius >= 9.0 {
        painter.text(centre, Align2::CENTER_CENTER, mark(&f.name), small(), ON_LIGHT);
    }
}

/// The two letters on a fighter's disc: the first of both words of its name, or the first two of its one word.
fn mark(name: &str) -> String {
    let first = |word: &str| word.chars().next();
    let mut words = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty());
    match (words.next(), words.next()) {
        (Some(one), Some(two)) => first(one)
            .into_iter()
            .chain(first(two))
            .flat_map(char::to_uppercase)
            .collect(),
        (one, _) => one.unwrap_or_default().chars().take(2).collect(),
    }
}

/// Draws `stage` small in the middle of `rect`: floor light, bridges darker. Every stage's squares are the same size (a
/// twelfth of the height), so a large stage looks large, except one too wide for `rect`.
pub fn thumb(painter: &Painter, rect: Rect, stage: &StageMap, on: bool) {
    let at = Squares::within(
        rect,
        stage.w().into(),
        stage.h().into(),
        (rect.height() / THUMB_ROWS).max(1.0),
    );
    let floor = if on { MUTED } else { LINE };
    let bridge = if on { FAINT } else { SELECTED };
    for (c, r) in (0..at.rows).flat_map(|r| (0..at.cols).map(move |c| (c, r))) {
        let colour = match cell_of(stage, c, r) {
            Cell::Gap => continue,
            Cell::Floor => floor,
            Cell::Bridge => bridge,
        };
        let sq = at.square(c, r);
        painter.rect_filled(Rect::from_min_max(sq.min, sq.max - Vec2::splat(1.0)), 0.0, colour);
    }
}

#[cfg(test)]
mod tests {
    use bf_dive::stage::ready;

    use super::*;

    fn fighter(square: [u8; 2]) -> MapFighter {
        MapFighter {
            name: "Flute".to_string(),
            color: [1, 2, 3],
            team: None,
            square,
        }
    }

    /// Two letters tell the fighters on the map apart, also those whose names begin alike.
    #[test]
    fn a_disc_has_two_letters() {
        let marks = [
            "Flute",
            "Bass clarinet",
            "Bagpipes",
            "Contra-alto clarinet",
            "French horn",
        ]
        .map(mark);
        assert_eq!(marks, ["Fl", "BC", "Ba", "CA", "FH"]);
        assert_eq!(
            (mark("Pick one"), mark("X"), mark("")),
            ("PO".to_string(), "X".to_string(), String::new())
        );
    }

    /// The map's own rule matches the draft's: any other square of floor or bridge, never a gap or beside the stage.
    #[test]
    fn a_fighter_may_go_to_any_square_of_floor() {
        let stage = StageMap::parse(&["####", "=..=", "####"]).unwrap();
        let view = MapView {
            stage,
            fighters: vec![fighter([0, 0]), fighter([3, 2])],
        };
        assert!(view.may_go(0, [3, 0]) && view.may_go(1, [0, 2]));
        assert!(view.may_go(0, [0, 1]), "a bridge can be stood on");
        assert!(view.may_go(0, [3, 2]), "the two change places");
        assert!(!view.may_go(0, [0, 0]), "where it is");
        assert!(!view.may_go(0, [1, 1]), "a gap");
        assert!(!view.may_go(0, [0, 3]) && !view.may_go(0, [4, 0]), "beside the stage");
        assert!(!view.may_go(2, [0, 0]), "nobody");
    }

    #[test]
    fn squares_are_found_under_the_pointer() {
        let at = Squares::within(Rect::from_min_size(pos2(10.0, 20.0), vec2(100.0, 40.0)), 5, 2, 15.0);
        // (whole pixels, so its middle may be half a pixel off)
        assert_eq!((at.cell, at.rect().size()), (15.0, vec2(75.0, 30.0)));
        assert!((at.rect().center() - pos2(60.0, 40.0)).length() < 1.0);
        let corner = at.origin;
        assert_eq!(at.at(corner + vec2(1.0, 1.0)), Some((0, 0)));
        assert_eq!(at.at(corner + vec2(74.0, 29.0)), Some((4, 1)));
        assert_eq!(at.at(corner + vec2(76.0, 1.0)), None);
        assert_eq!(at.at(corner - vec2(1.0, 0.0)), None);
        // a sheet with no room left is still one
        let tight = Squares::within(Rect::from_min_size(pos2(0.0, 0.0), vec2(2.0, 2.0)), 10, 12, 50.0);
        assert_eq!(tight.cell, 1.0);
    }

    /// Planks lie across the way: the twin islands' bridges lead front to back, the side by side ones' left to right.
    #[test]
    fn planks_lie_across_the_way() {
        for (key, want) in [("twin", false), ("wide", true)] {
            let stage = ready(key).unwrap().map();
            let cell = |c: usize, r: usize| cell_of(&stage, c, r);
            let bridges: Vec<bool> = (0..usize::from(stage.h()))
                .flat_map(|r| (0..usize::from(stage.w())).map(move |c| (c, r)))
                .filter(|&(c, r)| cell(c, r) == Cell::Bridge)
                .map(|(c, r)| sideways(cell, c, r))
                .collect();
            assert!(
                !bridges.is_empty() && bridges.iter().all(|&s| s == want),
                "{key}: {bridges:?}"
            );
        }
    }
}
