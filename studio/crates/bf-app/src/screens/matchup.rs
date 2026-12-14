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

use egui::{Align, Label, Layout, RichText, Ui, vec2};

use crate::model::draft::Draft;
use crate::model::roster::{PixelMask, Roster, Section};
use crate::state::{Action, ViewModel};
use crate::theme::{CONTROL_H, MUTED, body, small};
use crate::widgets::buttons;
use crate::widgets::fields::{Unit, text_line, value_field};
use crate::widgets::slider::bar_slider;
use crate::wording;

const SLIDER_MAX_W: f32 = 220.0;
const SLIDER_MIN_W: f32 = 40.0;
const FIELD_W: f32 = 86.0;

/// How the value field writes a tempo: "133.77 bpm".
const BPM: Unit<'static> = Unit {
    prefix: "",
    suffix: " bpm",
    decimals: 2,
};
/// The value field's name.
pub const TEMPO_FIELD: &str = "Tempo in bpm";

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

/// How a corner card draws a fighter's name in `beside` points beside the portrait or `under` points on a line of
/// its own: the mask, its scale, and whether it goes under the portrait.
#[derive(Clone, Debug, PartialEq)]
pub struct NameLayout {
    pub mask: PixelMask,
    pub scale: u32,
    pub under: bool,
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

/// The recipe's Music row's tempo, on two lines. The first: "Tempo" in a column `label_w` wide, the slider over the
/// theme's `bars` range in whole bars (as wide as the line allows, at most 220) and the value field in bpm. The
/// second, under the slider: the note "{bars} bars fit in 61 seconds", or, when the recommended bar count `suggested`
/// differs from the draft's, the flat button "Use {bpm} bpm" that sets it ([`use_tempo_label`]). Items keep the
/// caller's item spacing between them.
pub(crate) fn tempo_controls(
    ui: &mut Ui,
    draft: &Draft,
    range: (u32, u32),
    suggested: Option<u32>,
    label_w: f32,
    out: &mut Vec<Action>,
) {
    let range = (range.0.min(range.1), range.0.max(range.1));
    let suggested = suggested.filter(|&b| b != draft.bars && (range.0..=range.1).contains(&b));
    let gap = ui.spacing().item_spacing.x;
    let full = ui.available_width();
    let slider_w = (full - label_w - gap - gap - FIELD_W)
        .clamp(SLIDER_MIN_W, SLIDER_MAX_W)
        .floor();
    let mut wanted = None;
    ui.allocate_ui_with_layout(vec2(full, CONTROL_H), Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = gap;
        cell(ui, label_w, CONTROL_H, RichText::new("Tempo").font(body()).color(MUTED));
        let mut bars = f64::from(draft.bars);
        let moved = bar_slider(
            ui,
            "Tempo",
            &mut bars,
            (f64::from(range.0), f64::from(range.1)),
            1.0,
            slider_w,
        );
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
    });
    ui.allocate_ui_with_layout(vec2(full, CONTROL_H), Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.add_space(label_w + gap);
        match suggested {
            Some(bars) => {
                let label = use_tempo_label(tempo_of(draft, bars));
                if buttons::flat(ui, &label).on_hover_text(USE_TEMPO_HINT).clicked() {
                    out.push(Action::SetBars(bars));
                }
            }
            None => {
                let note = format!("{} bars fit in 61 seconds", draft.bars);
                let w = ui.available_width();
                cell(ui, w, CONTROL_H, RichText::new(note).font(small()).color(MUTED));
            }
        }
    });
    if let Some(bars) = wanted
        && bars != draft.bars
    {
        out.push(Action::SetBars(bars));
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
