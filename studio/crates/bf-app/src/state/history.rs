//! A video's Uploaded tick (To post, Episodes): every change to the history is saved at once
//! (`Effect::SaveHistory`); a tick for a row the history does not hold changes nothing and saves nothing.

use super::{Action, AppState, Effect};

impl AppState {
    pub(super) fn history_action(&mut self, action: Action, fx: &mut Vec<Effect>) {
        if let Action::SetUploaded { id, uploaded } = action
            && self.vm.history.fight(id).is_some_and(|row| row.uploaded != uploaded)
        {
            let was = self.card_facts();
            self.vm.history.set_uploaded(id, uploaded);
            fx.push(Effect::SaveHistory(self.vm.history.clone()));
            // the preview card of the draft's pairing follows its rematch and its records
            if was != self.card_facts() {
                self.redraw_card(fx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::Settings;
    use crate::model::queue::Queue;
    use crate::state::{Action, AppState, Effect};

    fn app() -> AppState {
        let settings = Settings {
            output_folder: "Videos".into(),
            workers: 1,
            encode: crate::model::EncodeChoice::Best,
            search_stop: crate::model::SearchStop::Fits1000,
            frame_rate: crate::model::FrameRate::Fps30,
            rematch_text: true,
            intro: Default::default(),
            number_size: 100,
            bar: Default::default(),
        };
        let (mut s, _) = AppState::new(settings, Queue::new(), Vec::new(), 1);
        s.vm.history = crate::store::history::starter();
        s.vm.history
            .record(["FLUTE".to_string(), "TROMBONE".to_string()], 2210, None, 1_794_744_000);
        s
    }

    fn saves(fx: &[Effect]) -> usize {
        fx.iter().filter(|e| matches!(e, Effect::SaveHistory(_))).count()
    }

    #[test]
    fn ticking_a_row_saves_it() {
        let mut s = app();
        let fx = s.dispatch(Action::SetUploaded { id: 27, uploaded: true });
        assert!(s.vm.history.fight(27).unwrap().uploaded);
        match fx.iter().find(|e| matches!(e, Effect::SaveHistory(_))) {
            Some(Effect::SaveHistory(h)) => assert!(h.fight(27).unwrap().uploaded),
            _ => panic!("{fx:?}"),
        }
    }

    #[test]
    fn an_unknown_row_changes_nothing() {
        let mut s = app();
        let before = s.vm.history.clone();
        assert_eq!(saves(&s.dispatch(Action::SetUploaded { id: 99, uploaded: true })), 0);
        assert_eq!(s.vm.history, before);
    }
}
