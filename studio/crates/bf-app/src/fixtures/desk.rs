//! The desk's base view models (Tasks 8 to 15): the base fixture with what the desk shows around it, the sample
//! request list (invented handles, `fixtures::requests::SAMPLE`) read against the sample roster, fetched at
//! [`FETCHED`], and every listed pair's health checked by the sample engine (`seam::sample::health`) for this
//! version. Each screen's own fixtures start from these.

use crate::model::health::{HealthBook, HealthRow};
use crate::model::requests::{Pair, parse_requests};
use crate::seam::sample;
use crate::state::ViewModel;
use crate::state::requests::RequestsView;

/// When the sample list was fetched: 2026-12-13 18:00 UTC, in seconds since 1970.
pub const FETCHED: u64 = 1_797_184_800;

/// The base fixture (`base::vm`) on the desk: the sample request list and its pairs' health; nothing open.
pub fn vm() -> ViewModel {
    on_desk(super::base::vm())
}

/// `vm` as the app opens: the pair waits for the owner.
pub fn waiting() -> ViewModel {
    ViewModel { waiting: true, ..vm() }
}

/// The base fixture with a take (`base::with_take`) on the desk, as `vm`.
pub fn with_take() -> ViewModel {
    on_desk(super::base::with_take())
}

fn on_desk(mut vm: ViewModel) -> ViewModel {
    let roster = vm.roster.clone().expect("the base fixture has the sample roster");
    let (rows, skipped) = parse_requests(super::requests::SAMPLE, &roster).expect("the sample list reads");
    let mut book = HealthBook::default();
    for row in &rows {
        if let Pair::Fighters(pair) = &row.pair
            && pair[0] != pair[1]
            && book.get(pair, &vm.health.version).is_none()
        {
            book.put(HealthRow {
                pair: pair.clone(),
                game: Default::default(),
                version: vm.health.version.clone(),
                handicap: [2.0, 0.4],
                stats: sample::health(pair),
                failed: None,
                checked: FETCHED,
                fed: "34 bars".to_string(),
                dive: None,
                shares: Vec::new(),
            });
        }
    }
    vm.health.done = book.rows.len();
    vm.health.total = book.rows.len();
    vm.health.book = book;
    vm.requests = RequestsView {
        rows,
        fetched: Some(FETCHED),
        skipped,
        ..Default::default()
    };
    vm
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::health::Health;

    #[test]
    fn the_desk_fixture_has_the_list_and_its_health() {
        let vm = vm();
        assert_eq!(vm.requests.rows.len(), 13);
        assert_eq!((vm.health.done, vm.health.total), (8, 8));
        let row = |fight: &str| vm.requests.rows.iter().find(|r| r.fight == fight).unwrap();
        assert!(matches!(
            vm.health_of(row("French Horn vs Trombone")),
            Health::CantMake { .. }
        ));
        assert_eq!(vm.health_of(row("Flute vs Tuba")), Health::Fair { left_share: 0.47 });
        assert_eq!(
            vm.health_of(row("Marimba vs Vibraphone")),
            Health::NotInApp {
                name: "Marimba".to_string()
            }
        );
        assert_eq!(vm.desk, Default::default());
        assert!(with_take().take.story.is_some());
    }
}
