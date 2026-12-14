//! The Match-up step's workspace (interface reference, 5.1): the left corner card, the roster and the right corner
//! card side by side, and under them the bottom strip with the theme, the tempo and the pair rules.
//!
//! Layout. The three columns are 250, the rest, and 250 wide, with 1 px `LINE_SOFT` lines drawn on the roster's
//! edges. The roster's grid has as many columns as fit with every name whole beside its "Left" or "Right" (ruling
//! M2-R24: three at the reference window, two at the minimum). Each column scrolls by itself when its content does
//! not fit, and then shows a solid scroll bar without being hovered (the roster does at the minimum window). The
//! bottom strip (a 1 px `LINE_SOFT` line above it, padded 12 x 16, rows 26 tall and 8 apart) holds its rows:
//! "Theme", "Arena" (with "Mood" while the Main Event is chosen), "Tempo" with "Swap sides" and "Balance this
//! match-up" at the right, "Request", and "Pair rules", one line per rule
//! (the strip grows 18 for each rule after the first). When the pair cannot fight, the reason stands between the
//! columns and the strip in `TEXT_STRONG`, and "Balance this match-up" is disabled with it. A corner card's ability
//! lines wrap inside the card.
//!
//! The screen reads the view model and pushes actions: a chip's click picks the left corner and its right-click the
//! right (`PickFighter`; picking the fighter in the other corner swaps, which the state does), the dropdown picks a
//! theme (`SetTheme`), the slider and the value field set the tempo in whole bars (`SetBars`), and the two buttons
//! push `SwapSides` and `Go(Balance)`. It keeps nothing of its own beyond egui's widget memory.

use egui::{Align, Frame, Label, Layout, Margin, Rect, RichText, ScrollArea, Sense, Stroke, Ui, UiBuilder, pos2, vec2};

use crate::model::draft::Draft;
use crate::model::roster::{PixelMask, Roster, RosterEntry, Section};
use crate::model::{Step, View};
use crate::screens::theme_picker::theme_picker;
use crate::state::{Action, ViewModel};
use crate::theme::{
    CONTROL_H, LABEL_W, LINE_SOFT, MUTED, RADIUS, TEXT, TEXT_STRONG, body, rgb, section, small, strong, value,
};
use crate::widgets::buttons;
use crate::widgets::chips::{portrait, roster_chip};
use crate::widgets::fields::{Unit, text_line, value_field};
use crate::widgets::pixel::{fit_scale, pixel_text};
use crate::widgets::slider::bar_slider;
use crate::wording;

/// A corner card's width.
pub const CARD_W: f32 = 250.0;
/// A corner card's padding: 12 at the sides, 14 at the top and bottom; and the gap between its blocks.
const CARD_PAD: (i8, i8) = (12, 14);
const CARD_GAP: f32 = 14.0;
/// The portrait's size and the gap after it.
const PORTRAIT: f32 = 52.0;
const PORTRAIT_GAP: f32 = 12.0;
/// The largest pixel scale of a corner card's name (28 tall), and the one it drops to when that does not fit (21
/// tall): every roster name is drawn at one of the two.
const NAME_SCALE: u32 = 4;
const NAME_SMALL: u32 = 3;
/// The pixel letters' advance (5 wide and a gap of 1) and the gap between the two lines of a name, in font pixels.
const LETTER_ADV: usize = 6;
const LINE_GAP: usize = 1;
/// The width of an ability's tag column and of a fact's label column.
const TAG_W: f32 = 30.0;
const FACT_W: f32 = 92.0;
/// The height of one line of body text in a card's rows.
const LINE_H: f32 = 18.0;
/// The colour swatch.
const SWATCH: f32 = 12.0;
/// The gap between a weapon and its paragraph, and between rows inside a card's block.
const SMALL_GAP: f32 = 4.0;
const ROW_GAP: f32 = 6.0;

/// The roster's padding: 16 at the sides, 14 at the top and bottom; the gap between its blocks.
const ROSTER_PAD: (i8, i8) = (16, 14);
const ROSTER_GAP: f32 = 10.0;
/// The gap under a section's name, between chips side by side and between rows of chips.
const SECTION_GAP: f32 = 4.0;
const CHIP_GAP_X: f32 = 6.0;
const CHIP_GAP_Y: f32 = 3.0;
/// The narrowest chip plus the gap after it: a column takes this much.
const CHIP_STEP: f32 = 126.0;
/// The gap between the roster's count and its hint when both fit on one line.
const HINT_GAP: f32 = 16.0;
/// What the roster's header says about the mouse.
const HINT: &str = "Click for the left corner, right-click for the right";

/// The bottom strip: its padding, the gap between its rows, the dropdown, the slider at most, the value field.
const STRIP_PAD: (f32, f32) = (16.0, 12.0);
const STRIP_GAP: f32 = 8.0;
const STRIP_ROWS: f32 = 5.0;
/// The "Request" row: the handles, the pick and the count; the comment takes the room left, this much at least.
const REQUEST_BY_W: f32 = 190.0;
const REQUEST_PICK_W: f32 = 170.0;
const REQUEST_COUNT_W: f32 = 96.0;
const REQUEST_COMMENT_MIN_W: f32 = 90.0;
/// The height of each pair rule after the first.
const RULE_H: f32 = 18.0;
const THEME_W: f32 = 220.0;
/// The Main Event's "Mood" dropdown.
const MOOD_W: f32 = 170.0;
const SLIDER_MAX_W: f32 = 220.0;
const SLIDER_MIN_W: f32 = 40.0;
const FIELD_W: f32 = 86.0;
/// The space a row's items keep between them.
const ITEM_GAP: f32 = 8.0;
/// A button's side padding (as the buttons widget pads its label).
const BUTTON_PAD_X: f32 = 10.0;
/// The two buttons of the tempo row.
const SWAP: &str = "Swap sides";
const BALANCE: &str = "Balance this match-up";
/// The padding around the fight problem's text.
const PROBLEM_PAD: (f32, f32) = (16.0, 8.0);

/// How the value field writes a tempo: "133.77 bpm".
const BPM: Unit<'static> = Unit {
    prefix: "",
    suffix: " bpm",
    decimals: 2,
};
/// The value field's name.
pub const TEMPO_FIELD: &str = "Tempo in bpm";

/// What a roster chip keeps around its name, as `widgets/chips.rs` lays it out: 34 before it (`CHIP_DISC_LEFT` 12,
/// `CHIP_DISC` 14, `CHIP_GAP` 8), and after it the gap `CHIP_GAP` 8 before "Left" or "Right", that label, and the
/// side padding `PAD_X` 10. One point more covers the label's rounding to a whole point.
const CHIP_BEFORE_NAME: f32 = 34.0;
const CHIP_AFTER_NAME: f32 = 8.0 + 10.0 + 1.0;

/// How many columns of chips fit in `width`: `(width + 6) / 126` rounded down, kept in 2 to 4 (2 for a width that
/// is not a number).
pub fn columns_for(width: f32) -> usize {
    let columns = ((width + CHIP_GAP_X) / CHIP_STEP).floor();
    if columns.is_nan() {
        return 2;
    }
    columns.clamp(2.0, 4.0) as usize
}

/// How many columns the roster's grid has in `width` when its widest chip needs `widest` (ruling M2-R24): as many
/// as `columns_for` allows, but never so many that a chip is narrower than `widest`; at least 1.
pub fn grid_columns(width: f32, widest: f32) -> usize {
    let fit = ((width + CHIP_GAP_X) / (widest + CHIP_GAP_X)).floor();
    let fit = if fit.is_nan() { 1 } else { fit.clamp(1.0, 4.0) as usize };
    columns_for(width).min(fit)
}

/// The width a roster chip needs so that the longest name, drawn as a chosen chip draws it (Plex Sans Medium), and
/// the longer of "Left" and "Right" both fit whole.
fn widest_chip(ui: &Ui, roster: &Roster) -> f32 {
    let name = roster
        .fighters
        .iter()
        .map(|f| text_width(ui, &f.display, strong()))
        .fold(0.0, f32::max);
    let side = text_width(ui, "Left", small()).max(text_width(ui, "Right", small()));
    (CHIP_BEFORE_NAME + name + CHIP_AFTER_NAME + side).ceil()
}

/// A vertical scroll area with the app's scroll look (`buttons::scrolled`): its bar is drawn whenever its content
/// overflows, not only on hover, and nothing fades at a scrolled edge.
fn column_scroll(ui: &mut Ui, salt: impl egui::AsIdSalt, add: impl FnOnce(&mut Ui)) {
    buttons::scrolled(ui, ScrollArea::vertical().id_salt(salt).auto_shrink(false), add);
}

/// A section's name as the roster shows it.
pub(crate) fn section_name(section: Section) -> &'static str {
    match section {
        Section::Woodwinds => "Woodwinds",
        Section::Brass => "Brass",
        Section::Strings => "Strings",
        Section::Keys => "Keys and electronics",
        Section::Percussion => "Percussion",
    }
}

/// The sections in the order they are shown.
const SECTIONS: [Section; 5] = [
    Section::Woodwinds,
    Section::Brass,
    Section::Strings,
    Section::Keys,
    Section::Percussion,
];

/// Draws it into `ui` from `vm`, pushing what the owner does to `out`. Nothing is drawn until the roster arrives.
pub fn show(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let Some(roster) = &vm.roster else {
        return;
    };
    let area = ui.max_rect();
    let line = Stroke::new(1.0, LINE_SOFT);

    let more_rules = vm.pair_rules.len().saturating_sub(1) as f32 * RULE_H;
    let strip_h = 1.0 + 2.0 * STRIP_PAD.1 + STRIP_ROWS * CONTROL_H + (STRIP_ROWS - 1.0) * STRIP_GAP + more_rules;
    let strip = Rect::from_min_max(pos2(area.min.x, (area.max.y - strip_h).max(area.min.y)), area.max);
    let problem_h = vm.fight_problem.as_ref().map_or(0.0, |problem| {
        let wrap = (area.width() - 2.0 * PROBLEM_PAD.0).max(0.0);
        let galley = ui.painter().layout(problem.clone(), body(), TEXT_STRONG, wrap);
        1.0 + 2.0 * PROBLEM_PAD.1 + galley.size().y
    });
    let problem_rect = Rect::from_min_max(
        pos2(area.min.x, (strip.min.y - problem_h).max(area.min.y)),
        pos2(area.max.x, strip.min.y),
    );
    let columns = Rect::from_min_max(area.min, pos2(area.max.x, problem_rect.min.y));
    let card_w = CARD_W.min(columns.width() / 3.0);
    let left = Rect::from_min_max(columns.min, pos2(columns.min.x + card_w, columns.max.y));
    let right = Rect::from_min_max(pos2(columns.max.x - card_w, columns.min.y), columns.max);
    let middle = Rect::from_min_max(pos2(left.max.x, columns.min.y), pos2(right.min.x, columns.max.y));

    region(ui, left, left, |ui| corner_card(ui, vm, 0));
    region(ui, middle, middle, |ui| roster_column(ui, vm, roster, out));
    region(ui, right, right, |ui| corner_card(ui, vm, 1));
    if let Some(problem) = &vm.fight_problem {
        let inner = problem_rect.shrink2(vec2(PROBLEM_PAD.0, PROBLEM_PAD.1));
        let inner = Rect::from_min_max(pos2(inner.min.x, inner.min.y + 1.0), inner.max);
        region(ui, inner, problem_rect, |ui| {
            let text = RichText::new(problem).font(body()).color(TEXT_STRONG);
            ui.add(Label::new(text).selectable(false).wrap());
        });
    }
    let inner = Rect::from_min_max(
        pos2(strip.min.x + STRIP_PAD.0, strip.min.y + 1.0 + STRIP_PAD.1),
        pos2(strip.max.x - STRIP_PAD.0, strip.max.y - STRIP_PAD.1),
    );
    region(ui, inner, strip, |ui| bottom_strip(ui, vm, roster, out));

    let painter = ui.painter();
    painter.vline(middle.min.x + 0.5, columns.y_range(), line);
    painter.vline(middle.max.x - 0.5, columns.y_range(), line);
    if vm.fight_problem.is_some() {
        painter.hline(area.x_range(), problem_rect.min.y + 0.5, line);
    }
    painter.hline(area.x_range(), strip.min.y + 0.5, line);
}

/// Runs `add` in a child of `ui` that fills `rect`, top to bottom, clipped to `clip` (the whole region the content
/// sits in, padding included, so a focus ring 4 px outside a control at the padding's edge is not cut off).
fn region(ui: &mut Ui, rect: Rect, clip: Rect, add: impl FnOnce(&mut Ui)) {
    ui.scope_builder(
        UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_clip_rect(clip.intersect(ui.clip_rect()));
            add(ui);
        },
    );
}

/// One line of text that is read, not clicked or selected, cut short with an ellipsis when it does not fit.
fn line(ui: &mut Ui, text: RichText) {
    ui.add(Label::new(text).selectable(false).truncate());
}

/// One line of text in a column `width` wide and `height` tall, cut short when it does not fit.
fn cell(ui: &mut Ui, width: f32, height: f32, text: RichText) {
    ui.allocate_ui_with_layout(vec2(width, height), Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_size(vec2(width, height));
        line(ui, text);
    });
}

/// A 1 px `LINE_SOFT` line across `ui`.
fn divider(ui: &mut Ui) {
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), 1.0));
    ui.painter()
        .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, LINE_SOFT));
}

/// A corner card: "Left corner" or "Right corner", the portrait and the name in pixel letters, the weapon, the three
/// abilities, and the range, what the fighter usually plays and its colour. It scrolls when it does not fit.
fn corner_card(ui: &mut Ui, vm: &ViewModel, side: usize) {
    column_scroll(ui, ("matchup corner", side), |ui| {
        Frame::new()
            .inner_margin(Margin::symmetric(CARD_PAD.0, CARD_PAD.1))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(ITEM_GAP, 0.0);
                let corner = if side == 0 { "Left corner" } else { "Right corner" };
                line(ui, RichText::new(corner).font(small()).color(MUTED));
                let Some(fighter) = vm.fighter(side) else {
                    return;
                };
                ui.add_space(CARD_GAP);
                name_row(ui, fighter);
                let Some(card) = &fighter.card else {
                    return;
                };
                ui.add_space(CARD_GAP);
                line(ui, RichText::new(&card.weapon).font(section()).color(TEXT));
                ui.add_space(SMALL_GAP);
                let paragraph = RichText::new(&card.text).font(body()).color(MUTED);
                ui.add(Label::new(paragraph).selectable(false).wrap());
                ui.add_space(CARD_GAP);
                divider(ui);
                ui.add_space(CARD_GAP);
                line(ui, RichText::new("Abilities").font(section()).color(TEXT));
                for ability in &card.abilities {
                    ui.add_space(ROW_GAP);
                    ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                        cell(
                            ui,
                            TAG_W,
                            LINE_H,
                            RichText::new(&ability.tag).font(value()).color(MUTED),
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            line(ui, RichText::new(&ability.name).font(body()).color(TEXT));
                            let text = RichText::new(&ability.text).font(small()).color(MUTED);
                            ui.add(Label::new(text).selectable(false).wrap());
                        });
                    });
                }
                ui.add_space(CARD_GAP);
                divider(ui);
                ui.add_space(CARD_GAP);
                fact(ui, "Range", |ui| {
                    line(ui, RichText::new(&card.range).font(body()).color(TEXT))
                });
                ui.add_space(ROW_GAP);
                fact(ui, "Usually plays", |ui| {
                    line(ui, RichText::new(&card.usually_plays).font(body()).color(TEXT));
                });
                ui.add_space(ROW_GAP);
                fact(ui, "Colour", |ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(SWATCH, SWATCH), Sense::hover());
                    ui.painter().rect_filled(rect, RADIUS, rgb(fighter.color));
                    line(ui, RichText::new(&card.colour_name).font(body()).color(TEXT));
                });
            });
    });
}

/// How a corner card draws a fighter's name in `beside` points beside the portrait or `under` points on a line of
/// its own: the mask, its scale, and whether it goes under the portrait.
#[derive(Clone, Debug, PartialEq)]
pub struct NameLayout {
    pub mask: PixelMask,
    pub scale: u32,
    pub under: bool,
}

/// The names whose words make no two lines that fit a corner card at 21 (the 14 letters of SUB-CONTRABASS are wider
/// than the card), and how many letters their first line takes instead: "SUB-CONTRA" over "BASS SAX".
const HAND_SPLITS: &[(&str, usize)] = &[("SUB-CONTRABASS SAX", 10)];

/// The corner card's name (interface reference 5.1: 28 tall when it fits, 21 when it does not): on one line beside
/// the portrait at 28 or 21; else, for a name of two words or more, on two lines beside it at 21 (split at the space
/// nearest its middle: "BASS" over "CLARINET"); else on a line of its own under the portrait, at 21 when that fits,
/// or, when even that is too wide, on two lines under it at 21 ("CONTRABASS" over "CLARINET").
/// `name` is the roster name the mask spells, one mask column group of `LETTER_ADV` per letter.
pub fn name_layout(mask: &PixelMask, name: &str, beside: f32, under: f32) -> NameLayout {
    let fits = |w: usize, scale: u32, room: f32| (w * scale as usize) as f32 <= room;
    for scale in [NAME_SCALE, NAME_SMALL] {
        if fits(mask.w, scale, beside) {
            return NameLayout {
                mask: mask.clone(),
                scale,
                under: false,
            };
        }
    }
    let chars: Vec<char> = name.chars().collect();
    let middle = chars.len() as f32 / 2.0;
    let split = chars
        .iter()
        .enumerate()
        .filter(|(_, c)| **c == ' ')
        .map(|(i, _)| i)
        .min_by(|a, b| (*a as f32 - middle).abs().total_cmp(&(*b as f32 - middle).abs()));
    // a name whose words make no two lines that fit has its split written out
    let hand = HAND_SPLITS.iter().find(|(n, _)| *n == name).map(|(_, at)| *at);
    // two lines at the space nearest the middle; a single word too long for a line of its own under the portrait
    // (CONTRABASSOON) splits at its middle letter instead ("CONTRA" over "BASSOON")
    let halves = match split {
        _ if hand.is_some() => hand.map(|at| (at, 0)),
        Some(at) => Some((at, 1)),
        None if !fits(mask.w, NAME_SMALL, under) && chars.len() > 1 => Some((chars.len() / 2, 0)),
        None => None,
    };
    if let Some((at, gap)) = halves {
        let two = two_lines(mask, at, chars.len() - at - gap, gap);
        if fits(two.w, NAME_SMALL, beside) && two.h * NAME_SMALL as usize <= PORTRAIT as usize {
            return NameLayout {
                mask: two,
                scale: NAME_SMALL,
                under: false,
            };
        }
        // too long for one line under it at 21 (CONTRABASS CLARINET): two lines under it at 21
        if !fits(mask.w, NAME_SMALL, under) && fits(two.w, NAME_SMALL, under) {
            return NameLayout {
                mask: two,
                scale: NAME_SMALL,
                under: true,
            };
        }
    }
    NameLayout {
        scale: fit_scale(mask.w, NAME_SMALL, under),
        mask: mask.clone(),
        under: true,
    }
}

/// `mask` (one line of pixel letters) as two lines: the `first` letters, then the `rest` after the `gap` letters
/// that follow them (1 for a space, 0 inside a word), `LINE_GAP` font pixels apart, both from the left.
fn two_lines(mask: &PixelMask, first: usize, rest: usize, gap: usize) -> PixelMask {
    let line_w = |n: usize| (n * LETTER_ADV).saturating_sub(1);
    let (w1, w2) = (line_w(first), line_w(rest));
    let from2 = (first + gap) * LETTER_ADV;
    let w = w1.max(w2).max(1);
    let h = 2 * mask.h + LINE_GAP;
    let at = |x: usize, y: usize| x < mask.w && mask.on.get(y * mask.w + x).copied().unwrap_or(false);
    let mut on = vec![false; w * h];
    for y in 0..mask.h {
        for x in 0..w1 {
            on[y * w + x] = at(x, y);
        }
        for x in 0..w2 {
            on[(y + mask.h + LINE_GAP) * w + x] = at(from2 + x, y);
        }
    }
    PixelMask { w, h, on }
}

/// The portrait (a 52 disc, or the sprite) and the name in pixel letters as [`name_layout`] places it.
fn name_row(ui: &mut Ui, fighter: &RosterEntry) {
    let under = ui.available_width();
    let beside = (under - PORTRAIT - PORTRAIT_GAP).max(0.0);
    let layout = name_layout(&fighter.mask, bf_core::roster::shown_name(&fighter.name), beside, under);
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), PORTRAIT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = PORTRAIT_GAP;
            let sprite = fighter.card.as_ref().and_then(|c| c.portrait.as_ref());
            let name = format!("Portrait of {}", fighter.display);
            portrait(ui, fighter.color, sprite, PORTRAIT, &name);
            if !layout.under {
                pixel_text(ui, &layout.mask, layout.scale, TEXT, &fighter.display);
            }
        },
    );
    if layout.under {
        ui.add_space(SMALL_GAP);
        pixel_text(ui, &layout.mask, layout.scale, TEXT, &fighter.display);
    }
}

/// A fact row: `label` in `MUTED`, 92 wide, then what `add` lays out.
fn fact(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), LINE_H),
        Layout::left_to_right(Align::Center),
        |ui| {
            cell(ui, FACT_W, LINE_H, RichText::new(label).font(body()).color(MUTED));
            add(ui);
        },
    );
}

/// The roster: its header, then one block per section with a grid of chips. It scrolls when it does not fit.
fn roster_column(ui: &mut Ui, vm: &ViewModel, roster: &Roster, out: &mut Vec<Action>) {
    let widest = widest_chip(ui, roster);
    column_scroll(ui, "matchup roster", |ui| {
        Frame::new()
            .inner_margin(Margin::symmetric(ROSTER_PAD.0, ROSTER_PAD.1))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(ITEM_GAP, 0.0);
                roster_header(ui, roster);
                for section in SECTIONS {
                    let fighters: Vec<&RosterEntry> = roster.fighters.iter().filter(|f| f.section == section).collect();
                    if fighters.is_empty() {
                        continue;
                    }
                    ui.add_space(ROSTER_GAP);
                    line(ui, RichText::new(section_name(section)).font(small()).color(MUTED));
                    ui.add_space(SECTION_GAP);
                    chip_grid(ui, vm, &fighters, widest, out);
                }
            });
    });
}

/// "Roster", the count ("30 fighters", or "29 of 30 ready" when some are not built yet) and the hint, which moves to
/// a line of its own when the three do not fit on one.
fn roster_header(ui: &mut Ui, roster: &Roster) {
    let total = roster.fighters.len() as u64;
    let ready = roster.fighters.iter().filter(|f| f.available).count() as u64;
    let count = if ready == total {
        wording::plural(total, "fighter", "fighters")
    } else {
        format!("{} of {} ready", wording::thousands(ready), wording::thousands(total))
    };
    let width = |text: &str, font| ui.painter().layout_no_wrap(text.to_owned(), font, TEXT).size().x;
    let needed = width("Roster", section()) + ITEM_GAP + width(&count, small()) + HINT_GAP + width(HINT, small());
    let one_line = needed <= ui.available_width();
    ui.horizontal(|ui| {
        line(ui, RichText::new("Roster").font(section()).color(TEXT));
        line(ui, RichText::new(&count).font(small()).color(MUTED));
        if one_line {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                line(ui, RichText::new(HINT).font(small()).color(MUTED));
            });
        }
    });
    if !one_line {
        ui.add_space(SECTION_GAP);
        line(ui, RichText::new(HINT).font(small()).color(MUTED));
    }
}

/// The chips of one section, as many columns as fit with every name whole (1 to 4, see `grid_columns`), 6 apart side by side and 3 between rows.
fn chip_grid(ui: &mut Ui, vm: &ViewModel, fighters: &[&RosterEntry], widest: f32, out: &mut Vec<Action>) {
    let width = ui.available_width();
    let columns = grid_columns(width, widest);
    let chip_w = ((width - CHIP_GAP_X * (columns as f32 - 1.0)) / columns as f32).floor();
    // How many uploaded fights the Left fighter has had with each other fighter (nothing with the corner empty).
    let counts = vm.history.uploaded_counts(&vm.draft.fighters[0]);
    for (i, row) in fighters.chunks(columns).enumerate() {
        if i > 0 {
            ui.add_space(CHIP_GAP_Y);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = CHIP_GAP_X;
            for fighter in row {
                let side = vm.draft.fighters.iter().position(|name| name == &fighter.name);
                let count = counts.get(&fighter.name).copied();
                let got = roster_chip(
                    ui,
                    &fighter.display,
                    fighter.color,
                    side,
                    count,
                    fighter.available,
                    chip_w,
                );
                for (picked, corner) in [(got.left, 0), (got.right, 1)] {
                    if picked {
                        out.push(Action::PickFighter {
                            side: corner,
                            name: fighter.name.clone(),
                        });
                    }
                }
            }
        });
    }
}

/// The theme's bar range and the recommended bar count for the draft's pair in its theme, as the tempo controls
/// take them.
pub(crate) fn tempo_range(vm: &ViewModel, roster: &Roster) -> ((u32, u32), Option<u32>) {
    let draft = &vm.draft;
    let range = vm.theme().map_or((draft.bars, draft.bars), |t| t.bars);
    let suggested = roster
        .recommended_bpm(&draft.fighters, &draft.theme)
        .map(|bpm| nearest_bars(draft, (range.0.min(range.1), range.0.max(range.1)), bpm));
    (range, suggested)
}

/// The tempo of `bars` bars, by the draft's own rule.
fn tempo_of(draft: &Draft, bars: u32) -> f64 {
    Draft { bars, ..draft.clone() }.tempo_bpm()
}

/// The bar count in `range` whose tempo is nearest `bpm` (the lower one on a tie).
fn nearest_bars(draft: &Draft, range: (u32, u32), bpm: f64) -> u32 {
    (range.0..=range.1)
        .min_by(|&a, &b| {
            let (da, db) = ((tempo_of(draft, a) - bpm).abs(), (tempo_of(draft, b) - bpm).abs());
            da.total_cmp(&db)
        })
        .unwrap_or(draft.bars)
}

/// A row of the bottom strip, 26 tall and as wide as `ui`, laid out left to right.
fn strip_row(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), CONTROL_H),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_min_size(vec2(ui.available_width(), CONTROL_H));
            add(ui);
        },
    );
}

/// The bottom strip's five rows: the theme, the arena, the tempo with the two buttons, the request, the pair rules.
fn bottom_strip(ui: &mut Ui, vm: &ViewModel, roster: &Roster, out: &mut Vec<Action>) {
    ui.spacing_mut().item_spacing = vec2(ITEM_GAP, STRIP_GAP);
    let draft = &vm.draft;
    let theme = vm.theme();

    strip_row(ui, |ui| {
        cell(ui, LABEL_W, CONTROL_H, RichText::new("Theme").font(body()).color(MUTED));
        // only the themes this pair can be set in (ruling M3-R2), recommended first, then by category
        if let Some(picked) = theme_picker(ui, roster, &draft.fighters, &draft.theme, THEME_W) {
            out.push(Action::SetTheme(picked));
        }
        if let Some(theme) = theme {
            line(ui, RichText::new(&theme.text).font(small()).color(MUTED));
        }
    });

    strip_row(ui, |ui| arena(ui, draft, out));

    strip_row(ui, |ui| {
        // Laid out left to right, so the keyboard reaches the tempo before the buttons; the buttons' room is kept
        // at the right end first.
        let button_w = |label: &str| (text_width(ui, label, body()) + 2.0 * BUTTON_PAD_X).ceil();
        let buttons_w = button_w(SWAP) + ITEM_GAP + button_w(BALANCE);
        let (range, suggested) = tempo_range(vm, roster);
        tempo_controls(ui, draft, range, suggested, buttons_w, out);
        ui.add_space((ui.available_width() - buttons_w).max(0.0));
        if buttons::boxed(ui, SWAP).clicked() {
            out.push(Action::SwapSides);
        }
        match &vm.fight_problem {
            Some(problem) => {
                buttons::disabled(ui, BALANCE, problem);
            }
            None => {
                if buttons::primary(ui, BALANCE).clicked() {
                    out.push(Action::Go(View::Step(Step::Balance)));
                }
            }
        }
    });

    strip_row(ui, |ui| request(ui, draft, out));

    pair_rules(ui, &vm.pair_rules);
}

use crate::model::draft::{MOOD_NAMES, VENUE_NAMES};

/// The "Arena" row (2026-12-09): where the fight is drawn, and the Main Event's mood while it is chosen. Only the
/// picture changes; the fight and its seeds stay the same.
fn arena(ui: &mut Ui, draft: &Draft, out: &mut Vec<Action>) {
    use bf_core::fightfile::{VENUE_MOODS, VENUES};
    cell(ui, LABEL_W, CONTROL_H, RichText::new("Arena").font(body()).color(MUTED));
    let names: Vec<String> = VENUE_NAMES.iter().map(|n| n.to_string()).collect();
    let chosen = VENUES.iter().position(|v| *v == draft.venue).unwrap_or(0);
    if let Some(i) = buttons::dropdown(ui, "Arena", &names, chosen, THEME_W)
        && i != chosen
    {
        out.push(Action::SetVenue(VENUES[i].to_string()));
    }
    if draft.venue == VENUES[1] {
        let moods: Vec<String> = MOOD_NAMES.iter().map(|n| n.to_string()).collect();
        let chosen = VENUE_MOODS.iter().position(|v| *v == draft.venue_mood).unwrap_or(0);
        if let Some(i) = buttons::dropdown(ui, "Mood", &moods, chosen, MOOD_W)
            && i != chosen
        {
            out.push(Action::SetVenueMood(VENUE_MOODS[i].to_string()));
        }
    }
}

/// The "Request" row: who asked for this fight (their handles), their comment, who they said would win, and how
/// many asked. All of it is optional; what is filled in shows on the video's opening, and nothing does when the
/// handles are empty.
fn request(ui: &mut Ui, draft: &Draft, out: &mut Vec<Action>) {
    cell(
        ui,
        LABEL_W,
        CONTROL_H,
        RichText::new("Request").font(body()).color(MUTED),
    );
    request_by(ui, draft, REQUEST_BY_W.min(ui.available_width()), out);
    let rest = REQUEST_PICK_W + REQUEST_COUNT_W + 2.0 * ITEM_GAP;
    let comment_w = (ui.available_width() - rest).max(REQUEST_COMMENT_MIN_W);
    request_comment(ui, draft, comment_w, out);
    request_pick(ui, draft, REQUEST_PICK_W, out);
    request_count(ui, draft, REQUEST_COUNT_W, out);
}

/// The request's "Requested by" field, `width` wide (the Match-up strip and the desk's Request section).
pub(crate) fn request_by(ui: &mut Ui, draft: &Draft, width: f32, out: &mut Vec<Action>) {
    let mut by = draft.request.by.clone();
    if text_line(ui, "Requested by", &mut by, "@handle, @handle", width)
        .on_hover_text("Who asked for this fight. The video's opening credits them.")
        .changed()
    {
        out.push(Action::SetRequestBy(by));
    }
}

/// The request's "Their comment" field, `width` wide.
pub(crate) fn request_comment(ui: &mut Ui, draft: &Draft, width: f32, out: &mut Vec<Action>) {
    let mut comment = draft.request.comment.clone();
    if text_line(ui, "Their comment", &mut comment, "Their comment", width)
        .on_hover_text("Shown in a speech bubble on the intro card. Short comments read best.")
        .changed()
    {
        out.push(Action::SetRequestComment(comment));
    }
}

/// The request's "Their pick" dropdown, `width` wide.
pub(crate) fn request_pick(ui: &mut Ui, draft: &Draft, width: f32, out: &mut Vec<Action>) {
    let picks: Vec<String> = std::iter::once("They picked nobody".to_string())
        .chain(
            draft
                .fighters
                .iter()
                .map(|name| format!("Picked {}", wording::display_name(name))),
        )
        .collect();
    let chosen = draft.request.pick.map_or(0, |side| side + 1);
    if let Some(i) = buttons::dropdown(ui, "Their pick", &picks, chosen, width)
        && i != chosen
    {
        out.push(Action::SetRequestPick(i.checked_sub(1)));
    }
}

/// The request's "How many asked" field, `width` wide.
pub(crate) fn request_count(ui: &mut Ui, draft: &Draft, width: f32, out: &mut Vec<Action>) {
    let mut count = draft.request.count.map(|n| n.to_string()).unwrap_or_default();
    if text_line(ui, "How many asked", &mut count, "How many", width)
        .on_hover_text("How many people asked for this fight, if you know.")
        .changed()
    {
        let digits: String = count.chars().filter(char::is_ascii_digit).take(6).collect();
        out.push(Action::SetRequestCount(digits.parse().ok()));
    }
}

/// "Pair rules" and the rules, one per line: the first level with the label in a 26 tall row, each further one 18 tall
/// under it; each is cut short with an ellipsis on its own when it does not fit. "None for this pair" when there are
/// none.
fn pair_rules(ui: &mut Ui, rules: &[String]) {
    let height = CONTROL_H + rules.len().saturating_sub(1) as f32 * RULE_H;
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), height),
        Layout::left_to_right(Align::Min),
        |ui| {
            cell(
                ui,
                LABEL_W,
                CONTROL_H,
                RichText::new("Pair rules").font(body()).color(MUTED),
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let width = ui.available_width();
                if rules.is_empty() {
                    let none = RichText::new("None for this pair").font(body()).color(MUTED);
                    cell(ui, width, CONTROL_H, none);
                }
                for (i, rule) in rules.iter().enumerate() {
                    let row_h = if i == 0 { CONTROL_H } else { RULE_H };
                    cell(ui, width, row_h, RichText::new(rule).font(body()).color(TEXT));
                }
            });
        },
    );
}

/// The width of `text` in `font`.
fn text_width(ui: &Ui, text: &str, font: egui::FontId) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), font, TEXT).size().x
}

/// "Tempo", the slider over the theme's `bars` range in whole bars, the value field in bpm and the note "{bars} bars
/// fit in 61 seconds" (or, when the recommended bar count `suggested` differs from the draft's, the flat button
/// "Use {bpm} bpm" that sets it: [`use_tempo_label`]), leaving `keep` (and the gap before it) free at the row's right end. The slider is as wide as
/// the row allows, at most 220; the note is cut short when even the narrowest slider leaves it too little room.
pub(crate) fn tempo_controls(
    ui: &mut Ui,
    draft: &Draft,
    range: (u32, u32),
    suggested: Option<u32>,
    keep: f32,
    out: &mut Vec<Action>,
) {
    let range = (range.0.min(range.1), range.0.max(range.1));
    let suggested = suggested.filter(|&b| b != draft.bars && (range.0..=range.1).contains(&b));
    let note = format!("{} bars fit in 61 seconds", draft.bars);
    let use_label = suggested.map(|b| use_tempo_label(tempo_of(draft, b)));
    let note_w = match &use_label {
        Some(label) => (text_width(ui, label, body()) + 2.0 * BUTTON_PAD_X).ceil(),
        None => text_width(ui, &note, small()).ceil(),
    };
    let room = ui.available_width() - keep - ITEM_GAP;
    let fixed = LABEL_W + ITEM_GAP + ITEM_GAP + FIELD_W + ITEM_GAP;
    let slider_w = (room - fixed - note_w - ITEM_GAP)
        .clamp(SLIDER_MIN_W, SLIDER_MAX_W)
        .floor();
    let note_cell = (room - fixed - slider_w - ITEM_GAP).max(0.0);

    cell(ui, LABEL_W, CONTROL_H, RichText::new("Tempo").font(body()).color(MUTED));
    let mut bars = f64::from(draft.bars);
    let moved = bar_slider(
        ui,
        "Tempo",
        &mut bars,
        (f64::from(range.0), f64::from(range.1)),
        1.0,
        slider_w,
    );
    let mut wanted = None;
    if moved.changed {
        wanted = Some(bars.round() as u32);
    }
    let shown = draft.tempo_bpm();
    let mut bpm = shown;
    let ends = (tempo_of(draft, range.0), tempo_of(draft, range.1));
    value_field(ui, TEMPO_FIELD, &mut bpm, ends, BPM, FIELD_W);
    if bpm != shown {
        wanted = Some(nearest_bars(draft, range, bpm));
    }
    if let Some(bars) = wanted
        && bars != draft.bars
    {
        out.push(Action::SetBars(bars));
    }
    match (suggested, use_label) {
        (Some(bars), Some(label)) => {
            if buttons::flat(ui, &label).on_hover_text(USE_TEMPO_HINT).clicked() {
                out.push(Action::SetBars(bars));
            }
        }
        _ => cell(ui, note_cell, CONTROL_H, RichText::new(note).font(small()).color(MUTED)),
    }
}

/// What hovering the recommended tempo's button says.
pub const USE_TEMPO_HINT: &str = "The tempo recommended for this pair in this theme";

/// The recommended tempo's button: "Use 132 bpm".
pub fn use_tempo_label(bpm: f64) -> String {
    format!("Use {bpm:.0} bpm")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::base;

    /// The room a corner card gives a name: 250 less 12 of padding each side, and beside the portrait 52 and its
    /// gap of 12 less again.
    const UNDER: f32 = CARD_W - 24.0;
    const BESIDE: f32 = UNDER - PORTRAIT - PORTRAIT_GAP;

    /// Every roster name is drawn 28 or 21 tall (scale 4 or 3) in a corner card: the 13-letter BASS CLARINET on two
    /// lines of 21 beside the portrait, the 10-letter single words (CONTRABASS, SOUSAPHONE) at 21 under it.
    #[test]
    fn every_name_fits_a_corner_card_at_21_or_more() {
        let r = crate::engine::content::roster();
        for f in &r.fighters {
            let l = name_layout(&f.mask, bf_core::roster::shown_name(&f.name), BESIDE, UNDER);
            assert!(l.scale >= NAME_SMALL, "{}: scale {}", f.name, l.scale);
            let room = if l.under { UNDER } else { BESIDE };
            assert!((l.mask.w * l.scale as usize) as f32 <= room, "{} fits", f.name);
            assert!(
                l.under || (l.mask.h * l.scale as usize) as f32 <= PORTRAIT,
                "{}",
                f.name
            );
            assert_eq!(l.mask.on.len(), l.mask.w * l.mask.h);
        }
        let get = |name: &str| {
            let f = r.fighters.iter().find(|f| f.name == name).expect(name);
            (f.mask.clone(), name_layout(&f.mask, name, BESIDE, UNDER))
        };
        let (_, flute) = get("FLUTE");
        assert_eq!((flute.scale, flute.under), (NAME_SCALE, false));
        let (one, bass_clarinet) = get("BASS CLARINET");
        assert_eq!(one.w, 13 * 6 - 1);
        assert_eq!((bass_clarinet.scale, bass_clarinet.under), (NAME_SMALL, false));
        assert_eq!(
            (bass_clarinet.mask.w, bass_clarinet.mask.h),
            (8 * 6 - 1, 15),
            "BASS over CLARINET"
        );
        // the lines are the letters of the one-line name: BASS from the left, CLARINET from column 30
        let lit = |m: &PixelMask, x: usize, y: usize| m.on[y * m.w + x];
        for y in 0..7 {
            for x in 0..23 {
                assert_eq!(lit(&bass_clarinet.mask, x, y), lit(&one, x, y));
            }
            for x in 0..47 {
                assert_eq!(lit(&bass_clarinet.mask, x, y + 8), lit(&one, 30 + x, y));
            }
            assert!((0..47).all(|x| !lit(&bass_clarinet.mask, x, 7)), "a blank line between");
        }
        let (_, contrabass) = get("CONTRABASS");
        assert_eq!((contrabass.scale, contrabass.under), (NAME_SMALL, true));
        // SUB-CONTRABASS SAX: no space gives two lines that fit, so "SUB-CONTRA" over "BASS SAX" under the portrait
        let (one, sub) = get("SUB-CONTRABASS SAX");
        assert_eq!((sub.scale, sub.under), (NAME_SMALL, true));
        assert_eq!((sub.mask.w, sub.mask.h), (10 * 6 - 1, 15));
        for y in 0..7 {
            for x in 0..47 {
                assert_eq!(
                    lit(&sub.mask, x, y + 8),
                    lit(&one, 60 + x, y),
                    "BASS SAX from column 60"
                );
            }
        }
    }

    #[test]
    fn columns_for_follows_its_rule() {
        assert_eq!(columns_for(498.0), 4);
        assert_eq!(columns_for(338.0), 2);
        assert_eq!(columns_for(2000.0), 4);
        assert_eq!(columns_for(372.0), 3, "(372 + 6) / 126 is exactly 3");
        assert_eq!(columns_for(371.9), 2);
        assert_eq!(columns_for(-50.0), 2);
        assert_eq!(columns_for(f32::NAN), 2);
        assert_eq!(columns_for(f32::INFINITY), 4);
    }

    #[test]
    fn grid_columns_never_make_a_chip_too_narrow() {
        assert_eq!(grid_columns(498.0, 120.0), 4);
        assert_eq!(grid_columns(498.0, 160.0), 3);
        assert_eq!(grid_columns(498.0, 250.0), 1);
        assert_eq!(grid_columns(324.0, 159.0), 2);
        assert_eq!(grid_columns(324.0, 160.0), 1);
        assert_eq!(grid_columns(f32::NAN, 160.0), 1);
    }

    #[test]
    fn a_typed_tempo_picks_the_nearest_bar_count() {
        let draft = base::vm().draft;
        assert_eq!(nearest_bars(&draft, (24, 42), 125.0), 32);
        assert_eq!(nearest_bars(&draft, (24, 42), draft.tempo_bpm()), 34);
        assert_eq!(nearest_bars(&draft, (24, 42), 300.0), 42);
        assert_eq!(nearest_bars(&draft, (24, 42), 1.0), 24);
        assert_eq!(nearest_bars(&draft, (34, 34), 1.0), 34);
    }
}
