//! The stage builder's canvas: the sheet a stage is painted on, seen from above with the LED wall along the back at the
//! top and the crowd at the foot. The brush paints every square it comes over while the button is held; the square
//! opposite in the mirror gets the same, so both are ringed under the pointer. The mirror's line lies over the stage.
//! What a stroke does is the builder's (`model::stage_builder::Builder`).

use egui::accesskit::Role;
use egui::{Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2};

use bf_dive::stage::Mirror;

use crate::model::stage_builder::{Builder, COLS, Cell, ROWS};
use crate::theme::{FAINT, GROUND, HAIRLINE, MUTED, RADIUS, TEXT_STRONG, small};
use crate::widgets::stage_map::{Squares, paint_cell, paint_wall, sideways};

/// The LED wall's band, the room round the sheet and the crowd's word at the foot.
const WALL_H: f32 = 30.0;
const PAD: f32 = 12.0;
const FOOT: f32 = 20.0;

/// What a stroke did this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroked {
    /// The brush came over this square (column, row); the first one begins the stroke.
    Over((usize, usize)),
    /// The stroke ended.
    Lifted,
}

/// Draws the stage `b` is building in a rect of `size` and takes the strokes of its brush.
pub fn stage_paint(ui: &mut Ui, b: &Builder, size: Vec2) -> Option<Stroked> {
    let (rect, response) = ui.allocate_exact_size(size, Sense::drag());
    let label = format!("The stage you are painting: {}", b.words());
    response.widget_info(|| WidgetInfo::labeled(Role::Canvas, true, &label));
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, RADIUS, GROUND);
    let room = Rect::from_min_max(
        rect.min + vec2(PAD, 2.0 * PAD + WALL_H),
        rect.max - vec2(PAD, FOOT + PAD / 2.0),
    );
    let at = Squares::within(room, COLS, ROWS, f32::INFINITY);
    let sheet = at.rect();
    let wall = Rect::from_min_size(
        pos2(sheet.min.x, sheet.min.y - PAD - WALL_H),
        vec2(sheet.width(), WALL_H),
    );
    paint_wall(&painter, wall);
    for i in 0..=COLS {
        painter.vline(at.square(i, 0).min.x, sheet.y_range(), Stroke::new(1.0, HAIRLINE));
    }
    for i in 0..=ROWS {
        painter.hline(sheet.x_range(), at.square(0, i).min.y, Stroke::new(1.0, HAIRLINE));
    }
    let cell = |c: usize, r: usize| if c < COLS && r < ROWS { b.cell(c, r) } else { Cell::Gap };
    let all = || (0..ROWS).flat_map(|r| (0..COLS).map(move |c| (c, r)));
    for (c, r) in all() {
        paint_cell(&painter, at.square(c, r), cell(c, r), sideways(cell, c, r));
    }
    let on = all().filter(|&(c, r)| cell(c, r) != Cell::Gap);
    if let (Some(mirror), Some(stage)) = (b.mirror, on.map(|(c, r)| at.square(c, r)).reduce(|a, b| a.union(b))) {
        painter.extend(mirror_line(mirror, stage));
    }
    painter.text(
        pos2(sheet.min.x, rect.max.y - PAD / 2.0),
        egui::Align2::LEFT_BOTTOM,
        "Crowd",
        small(),
        MUTED,
    );

    if let Some(square) = response.hover_pos().and_then(|p| at.at(p)) {
        for (i, (c, r)) in b.painted_at(square).into_iter().enumerate() {
            let ring = Stroke::new(if i == 0 { 2.0 } else { 1.0 }, TEXT_STRONG);
            painter.rect_stroke(at.square(c, r).shrink(1.0), RADIUS, ring, StrokeKind::Inside);
        }
    }
    if response.drag_stopped() {
        return Some(Stroked::Lifted);
    }
    let p = response.interact_pointer_pos().filter(|_| response.dragged())?;
    // a brush that rests on its square has nothing new to paint
    let was = (!response.drag_started())
        .then(|| at.at(p - ui.input(|i| i.pointer.delta())))
        .flatten();
    at.at(p).filter(|&now| was != Some(now)).map(Stroked::Over)
}

/// The line `mirror` goes by on a stage that lies in `stage`; a small cross in its middle for the half turn.
fn mirror_line(mirror: Mirror, stage: Rect) -> Vec<Shape> {
    let line = |a: Pos2, b: Pos2| Shape::dashed_line(&[a, b], Stroke::new(1.5, FAINT), 6.0, 5.0);
    let (c, over) = (stage.center(), 10.0);
    match mirror {
        Mirror::Across => line(pos2(c.x, stage.min.y - over), pos2(c.x, stage.max.y + over)),
        Mirror::Deep => line(pos2(stage.min.x - over, c.y), pos2(stage.max.x + over, c.y)),
        Mirror::Turned => {
            let arm = |d: Vec2| Shape::line_segment([c - d, c + d], Stroke::new(1.5, FAINT));
            vec![arm(vec2(over, 0.0)), arm(vec2(0.0, over))]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mirror's line runs through the middle of the stage: down it for left and right, across it for front and back.
    #[test]
    fn the_mirrors_line_is_in_the_middle() {
        let stage = Rect::from_min_size(pos2(100.0, 50.0), vec2(200.0, 80.0));
        let bounds = |m: Mirror| {
            (mirror_line(m, stage).iter())
                .map(Shape::visual_bounding_rect)
                .reduce(|a, b| a.union(b))
                .unwrap()
        };
        let down = bounds(Mirror::Across);
        assert!((down.center().x - 200.0).abs() < 1.0 && down.width() < 3.0 && down.height() > 80.0);
        let across = bounds(Mirror::Deep);
        assert!((across.center().y - 90.0).abs() < 1.0 && across.height() < 3.0 && across.width() > 200.0);
        assert!((bounds(Mirror::Turned).center() - stage.center()).length() < 1.0);
    }
}
