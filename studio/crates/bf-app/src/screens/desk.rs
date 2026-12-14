//! The desk frame (UR1, Task 8): the regions, the toolbar, the status bar, the keys, and the drawer frame with
//! its scrim.

use egui::{Context, Key, Modifiers};

use crate::model::desk::Drawer;
use crate::state::{Action, ViewModel};

/// The desk's letters and what each pushes; F (Theatre) and Enter depend on what is open.
const LETTERS: [(Key, Action); 6] = [
    (Key::R, Action::OpenDrawer(Drawer::Requests)),
    (Key::P, Action::OpenDrawer(Drawer::ToPost)),
    (Key::Q, Action::OpenDrawer(Drawer::Queue)),
    (Key::N, Action::NextRequest),
    (Key::H, Action::ToggleHighlights),
    (Key::S, Action::StarSelected),
];

/// The desk's keys (the plan's Global Constraints): R, P and Q open or close their drawers, N starts the next
/// request, H turns Highlights on or off, F goes in or out of Theatre, S stars the selected fight, Enter starts the
/// selected request while the Requests drawer is open and uses the selected fight while no drawer is, Ctrl+Enter adds
/// to the queue, Esc closes the drawer (then leaves Theatre, then closes More).
///
/// They are taken from the widgets (`consume_key`), so nothing else acts on them too. The letters and Enter are left
/// alone while a text field has the keyboard (`text_edit_focused`, as the shell's keys), so typing "s" into a search
/// types it; Enter is also left to any other focused control (a button Tab moved to clicks on Enter). Esc and
/// Ctrl+Enter act from a text field as well. A letter with Ctrl held is not the letter's key.
pub fn keys(ctx: &Context, vm: &ViewModel, out: &mut Vec<Action>) {
    ctx.input_mut(|i| {
        if i.consume_key(Modifiers::COMMAND, Key::Enter) {
            out.push(Action::AddToQueue);
        }
        if i.consume_key(Modifiers::NONE, Key::Escape) {
            out.push(Action::Escape);
        }
    });
    if ctx.text_edit_focused() {
        return;
    }
    ctx.input_mut(|i| {
        for (key, action) in LETTERS {
            if i.consume_key(Modifiers::NONE, key) {
                out.push(action);
            }
        }
        if i.consume_key(Modifiers::NONE, Key::F) {
            out.push(Action::Theatre(!vm.desk.theatre));
        }
    });
    if ctx.memory(|m| m.focused()).is_some() {
        return;
    }
    let enter = match vm.desk.drawer {
        None => Some(Action::UseSeed),
        Some(Drawer::Requests) => vm.requests.selected.map(Action::StartRequest),
        Some(Drawer::ToPost | Drawer::Queue) => None,
    };
    if let Some(action) = enter
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
    {
        out.push(action);
    }
}

#[cfg(test)]
mod tests {
    use egui::{Context, Event, Id, Key, Modifiers, RawInput, TextEdit};

    use super::keys;
    use crate::fixtures;
    use crate::model::desk::Drawer;
    use crate::state::{Action, ViewModel};

    /// What [`keys`] pushes for one press of `key` with `mods` held, with a text field holding the keyboard when
    /// `typing`.
    fn pressed(vm: &ViewModel, mods: Modifiers, key: Key, typing: bool) -> Vec<Action> {
        let ctx = Context::default();
        let field = Id::unique("a text field");
        let mut text = String::new();
        let mut draw = |mut out: Option<&mut Vec<Action>>, events: Vec<Event>| {
            let input = RawInput {
                events,
                ..RawInput::default()
            };
            let _ = ctx.run_ui(input, |ui| {
                if let Some(out) = out.as_mut() {
                    keys(ui.ctx(), vm, out);
                }
                let response = ui.add(TextEdit::singleline(&mut text).id(field));
                if typing {
                    response.request_focus();
                }
            });
        };
        draw(None, Vec::new());
        draw(None, Vec::new());
        let mut out = Vec::new();
        let press = Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: mods,
        };
        draw(Some(&mut out), vec![press]);
        out
    }

    fn press(vm: &ViewModel, key: Key) -> Vec<Action> {
        pressed(vm, Modifiers::NONE, key, false)
    }

    #[test]
    fn letters_open_the_drawers_and_act() {
        let mut vm = fixtures::desk::vm();
        assert_eq!(press(&vm, Key::R), [Action::OpenDrawer(Drawer::Requests)]);
        assert_eq!(press(&vm, Key::P), [Action::OpenDrawer(Drawer::ToPost)]);
        assert_eq!(press(&vm, Key::Q), [Action::OpenDrawer(Drawer::Queue)]);
        assert_eq!(press(&vm, Key::N), [Action::NextRequest]);
        assert_eq!(press(&vm, Key::H), [Action::ToggleHighlights]);
        assert_eq!(press(&vm, Key::S), [Action::StarSelected]);
        assert_eq!(press(&vm, Key::F), [Action::Theatre(true)]);
        vm.desk.theatre = true;
        assert_eq!(press(&vm, Key::F), [Action::Theatre(false)]);
        assert_eq!(press(&vm, Key::Escape), [Action::Escape]);
        assert!(
            press(&vm, Key::X).is_empty(),
            "a key the desk does not use does nothing"
        );
    }

    #[test]
    fn no_letter_acts_while_a_text_field_has_the_keyboard() {
        let vm = fixtures::desk::vm();
        for key in [Key::R, Key::P, Key::Q, Key::N, Key::H, Key::F, Key::S, Key::Enter] {
            assert!(
                pressed(&vm, Modifiers::NONE, key, true).is_empty(),
                "{key:?} typed into a field acted"
            );
        }
    }

    #[test]
    fn esc_and_ctrl_enter_also_act_from_a_field() {
        let vm = fixtures::desk::vm();
        for typing in [false, true] {
            assert_eq!(pressed(&vm, Modifiers::NONE, Key::Escape, typing), [Action::Escape]);
            assert_eq!(
                pressed(&vm, Modifiers::COMMAND, Key::Enter, typing),
                [Action::AddToQueue]
            );
        }
        assert!(
            pressed(&vm, Modifiers::COMMAND, Key::R, false).is_empty(),
            "Ctrl with a letter is not the letter's key"
        );
    }

    #[test]
    fn enter_starts_the_selected_request_or_uses_the_selected_fight() {
        let mut vm = fixtures::desk::vm();
        assert_eq!(
            press(&vm, Key::Enter),
            [Action::UseSeed],
            "no drawer: the selected fight"
        );
        vm.desk.drawer = Some(Drawer::Requests);
        assert!(press(&vm, Key::Enter).is_empty(), "no request selected");
        vm.requests.selected = Some(2);
        assert_eq!(press(&vm, Key::Enter), [Action::StartRequest(2)]);
        vm.desk.drawer = Some(Drawer::ToPost);
        assert!(press(&vm, Key::Enter).is_empty(), "the fights are under another drawer");
    }
}
