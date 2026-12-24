//! The setup sheet's stage builder: the canvas on the right (`widgets::stage_paint`), painted with the brush and the
//! mirror chosen on the left; under them the islands by plus and minus, and Surprise me; then what the stage is, what is
//! wrong with it, with a button that joins what can't be reached, its name and Save. The stage that is saved is the
//! fight's.
//!
//! What a stroke, a dial or a roll makes of the stage is `model::stage_builder`'s.

use bf_dive::stage::Mirror;
use egui::{Rect, RichText, Ui, UiBuilder};

use super::match_sheet::{GAP, heading, push, stepper, title, two_parts, words};
use super::stage_menu::BACK;
use crate::model::stage_builder::{Brush, Builder, Dial, MIRRORS};
use crate::state::match_sheet::{BuildAction, LEAST, MatchAction};
use crate::state::{Action, ViewModel};
use crate::theme::{MUTED, TEXT, TEXT_STRONG, body, small};
use crate::widgets::buttons;
use crate::widgets::fields::text_line;
use crate::widgets::stage_paint::{Stroked, stage_paint};

/// The page's title for a new stage and for one of the user's.
pub const NEW: &str = "Build a stage";
pub const CHANGE: &str = "Change your stage";
/// How the brush works.
pub const HINT: &str = "Hold the button down and paint on the stage.";
/// The button that joins the islands nobody can reach.
pub const LINK_UP: &str = "Link them up";
/// The fewest and the most fighters a stage is measured for.
const HEADS: std::ops::RangeInclusive<usize> = 2..=8;

/// The page, in `inner`.
pub fn show(ui: &mut Ui, vm: &ViewModel, b: &Builder, inner: Rect, out: &mut Vec<Action>) {
    let right = two_parts(ui, inner, |ui| controls(ui, vm, b, out));
    let mut c = ui.new_child(UiBuilder::new().id_salt("stage builder canvas").max_rect(right));
    match stage_paint(&mut c, b, right.size()) {
        Some(Stroked::Over(square)) => build(out, BuildAction::Paint(square)),
        Some(Stroked::Lifted) => build(out, BuildAction::Lift),
        None => {}
    }
}

fn build(out: &mut Vec<Action>, action: BuildAction) {
    push(out, MatchAction::Build(action));
}

/// The mirrors to choose from: the half turn only while it is on, or when it is the only one the stage has.
fn mirrors(b: &Builder) -> Vec<(Option<Mirror>, &'static str)> {
    let turned = b.mirror == Some(Mirror::Turned) || b.map().mirror() == Some(Mirror::Turned);
    (MIRRORS.into_iter())
        .filter(|(m, _)| turned || *m != Some(Mirror::Turned))
        .collect()
}

/// The controls' column.
fn controls(ui: &mut Ui, vm: &ViewModel, b: &Builder, out: &mut Vec<Action>) {
    let w = ui.available_width();
    let name = if b.was.is_some() { CHANGE } else { NEW };
    if title(ui, name, |ui| buttons::boxed(ui, BACK)) {
        push(out, MatchAction::Back);
    }

    heading(ui, "Brush");
    let options: Vec<(&str, Option<&str>)> = Brush::ALL.iter().map(|k| (k.name(), None)).collect();
    let chosen = Brush::ALL.iter().position(|&k| k == b.brush);
    if let Some(i) = buttons::segmented(ui, "Brush", &options, chosen, w) {
        build(out, BuildAction::Brush(Brush::ALL[i]));
    }
    words(ui, RichText::new(HINT).font(small()).color(MUTED));

    heading(ui, "Mirror");
    let mirrors = mirrors(b);
    let options: Vec<(&str, Option<&str>)> = mirrors.iter().map(|(_, name)| (*name, None)).collect();
    let chosen = mirrors.iter().position(|(m, _)| *m == b.mirror);
    if let Some(i) = buttons::segmented(ui, "Mirror", &options, chosen, w)
        && Some(i) != chosen
    {
        build(out, BuildAction::Mirror(mirrors[i].0));
    }

    // (a painted stage has no such numbers: a press starts it over, and Undo brings it back)
    heading(ui, "Or start from a shape");
    for dial in Dial::ALL {
        let idle = b.dials.islands == 1 && matches!(dial, Dial::Gap | Dial::Bridges);
        let value = if idle {
            "–".to_string()
        } else {
            b.dials.get(dial).to_string()
        };
        let can = |more: bool| b.dials.step(dial, more).is_some();
        if let Some(more) = stepper(ui, dial.name(), &value, can(false), can(true)) {
            build(out, BuildAction::Step { dial, more });
        }
    }
    const LIE: [(&str, Option<&str>); 2] = [("Front to back", None), ("Side by side", None)];
    let several = matches!(b.dials.islands, 2 | 3) && b.dialled;
    let chosen = several.then_some(usize::from(!b.dials.deep));
    if let Some(i) = buttons::segmented(ui, "Islands lie", &LIE, chosen, w) {
        build(out, BuildAction::Lie(i == 0));
    }
    ui.horizontal(|ui| {
        if buttons::boxed(ui, "Surprise me").clicked() {
            build(out, BuildAction::Roll);
        }
        if !b.can_undo() {
            buttons::disabled(ui, "Undo", "Nothing to take back");
        } else if buttons::boxed(ui, "Undo").clicked() {
            build(out, BuildAction::Undo);
        }
    });

    ui.add_space(GAP);
    words(ui, RichText::new(format!("{}.", b.words())).font(body()).color(TEXT));
    let problem = b.problem(LEAST);
    if let Some(line) = problem.as_deref().or(b.note.as_deref()) {
        words(ui, RichText::new(line).font(body()).color(TEXT_STRONG));
    } else {
        words(ui, RichText::new(room_words(vm, b)).font(body()).color(TEXT));
    }
    if b.in_pieces() && buttons::boxed(ui, LINK_UP).clicked() {
        build(out, BuildAction::LinkUp);
    }

    heading(ui, "Name");
    let mut typed = b.name.clone();
    if text_line(ui, "Name", &mut typed, "Its name", w).changed() {
        build(out, BuildAction::Name(typed.clone()));
    }
    let refused = vm.stages.refused(&typed, b.was.as_deref()).map(str::to_string);
    match problem.or(refused) {
        Some(why) => _ = buttons::disabled(ui, "Save", &why),
        None => {
            if buttons::primary(ui, "Save").clicked() {
                build(out, BuildAction::Save);
            }
        }
    }
}

/// How many the stage has room for, and what is worth knowing before it is saved: that it is too small for the fight on
/// the desk, or not the same for both sides.
fn room_words(vm: &ViewModel, b: &Builder) -> String {
    let most = HEADS.rev().find(|&n| b.problem(n).is_none()).unwrap_or(LEAST);
    let dive = &vm.draft.dive;
    if dive.heads() > most {
        return format!("Room for {most} fighters, too few for {}.", dive.fight_words());
    }
    if !b.equal() {
        return "The two sides are not equal.".to_string();
    }
    if most == *HEADS.end() {
        "Room for any fight.".to_string()
    } else {
        format!("Room for {most} fighters.")
    }
}

#[cfg(test)]
mod tests {
    use bf_dive::stage::StageMap;

    use super::*;
    use crate::model::draft::Kind;

    fn of(rows: &[&str]) -> Builder {
        Builder::of("My stage", &StageMap::parse(rows).unwrap())
    }

    /// The builder says how many fit, against the fight on the desk, and when the halves are not the same.
    #[test]
    fn the_room_in_words() {
        let mut vm = crate::fixtures::recipe::vm();
        let line = |vm: &ViewModel, b: &Builder| room_words(vm, b);
        assert_eq!(line(&vm, &Builder::new("My stage".to_string())), "Room for any fight.");
        let small = of(&["####", "####", "####"]);
        assert_eq!(line(&vm, &small), "Room for 4 fighters, too few for a 3 v 3.");
        vm.draft.dive.kind = Kind::Duel;
        assert_eq!(line(&vm, &small), "Room for 4 fighters.");
        let uneven = of(&["######", "######", "######", "####.."]);
        assert_eq!(line(&vm, &uneven), "The two sides are not equal.");
    }

    /// The half turn is only offered for a stage that has it.
    #[test]
    fn the_half_turn_shows_when_it_is_there() {
        let names = |b: &Builder| mirrors(b).iter().map(|(_, name)| *name).collect::<Vec<_>>();
        let square = of(&["####", "####", "####"]);
        assert_eq!(names(&square), ["Left and right", "Front and back", "Off"]);
        let turned = of(&["####..", "######", "######", "..####"]);
        assert!(names(&turned).contains(&"Half turn"));
    }
}
