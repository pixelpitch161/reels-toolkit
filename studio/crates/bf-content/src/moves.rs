//! Which fighters each game has moves for.
//!
//! A new fighter goes to Boxing first and joins another game only when that game gets its moves. So a game offers only
//! the fighters it has moves for, and every place that offers, picks, searches or makes a fight asks the one question
//! here ([`has_moves`]): the app's roster carries its answer, and the engine, the render jobs and the command line ask
//! it of a fight file ([`check_moves`]). Nothing works the answer out for itself.

use bf_barfight::BarError;
use bf_core::fightfile::{FightFile, Game, NameStatus};

use crate::{ContentError, available, name_status, roster};

/// Whether `game` has moves for the fighter `name` (its roster name, "FLUTE"; "VOICE" for the Mic).
///
/// Whoever adds a game answers for it here, with a line of its own (there is no catch-all, so a new game does not
/// build without one): a look in the table that the game itself plays its moves from, as Bar Fight's kits are. Never a
/// list of names kept here, which would have to be kept in step with that table. A name the game does not know has no
/// moves in it. The two sentences that say so ([`no_moves`], and the app's `wording::no_moves`) need the game's words
/// too, and do not build without them.
pub fn has_moves(game: Game, name: &str) -> bool {
    match game {
        // the roster is Boxing's own table: every fighter comes with its weapon and its three abilities
        Game::Boxing => roster().iter().any(|f| f.name == name),
        Game::BarFight => bf_barfight::kit::kit(name).is_some(),
    }
}

/// The first of `fighters` that `game` has no moves for, or `None` when it has moves for all of them. A name that the
/// roster does not hold is passed over: it is no fighter in any game, and [`crate::validate`] says so.
pub fn without_moves(game: Game, fighters: &[String]) -> Option<&str> {
    (fighters.iter().map(String::as_str))
        .filter(|name| name_status(name) == NameStatus::Known)
        .find(|name| !has_moves(game, name))
}

/// The fighters that `game` offers: those the app offers that it has moves for, in roster order.
pub fn offered(game: Game) -> Vec<&'static str> {
    available().into_iter().filter(|name| has_moves(game, name)).collect()
}

/// That `game` has no moves for the fighter `name`, in the words of the lines about a fight file.
fn no_moves(game: Game, name: &str) -> String {
    match game {
        Game::Boxing => format!("{name} has no Boxing moves yet"),
        Game::BarFight => BarError::NoKit(name.to_string()).to_string(),
    }
}

/// Whether the fight file `ff` can be played as far as moves go: its game has moves for each of its fighters. Asked
/// before any work on a fight file ([`crate::validate`] does not: a file is opened, and a draft saved, whoever its
/// game has moves for).
///
/// # Errors
/// The first fighter its game has no moves for ("fighters: TARGET DUMMY has no Bar Fight moves yet").
pub fn check_moves(ff: &FightFile) -> Result<(), ContentError> {
    match without_moves(ff.game, &ff.fighters) {
        Some(name) => Err(ContentError::field("fighters", no_moves(ff.game, name))),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use bf_barfight::kit::KITS;

    use super::*;

    /// The developer fighter: on the roster, with no Bar Fight kit.
    const DUMMY: &str = crate::fighters::DEV[0];

    /// Each game answers from its own moves: Boxing for every fighter of the roster, Bar Fight for the fighters of its
    /// table and nobody else. A name nobody has is in neither.
    #[test]
    fn each_game_answers_from_its_own_moves() {
        for f in roster() {
            assert!(has_moves(Game::Boxing, &f.name), "{} boxes", f.name);
            let kits = KITS.iter().filter(|k| k.fighter == f.name).count();
            assert_eq!(has_moves(Game::BarFight, &f.name), kits == 1, "{}: {kits} kits", f.name);
        }
        assert!(has_moves(Game::BarFight, "FLUTE"));
        assert!(!has_moves(Game::BarFight, DUMMY), "{DUMMY} has no kit");
        for game in [Game::Boxing, Game::BarFight] {
            assert!(!has_moves(game, "NOBODY"), "{game:?}");
            assert!(!has_moves(game, "Flute"), "{game:?}: a roster name is in capitals");
        }
    }

    /// Boxing offers what the app offers. Every other game offers the fighters of that list it has moves for, in the
    /// same order.
    #[test]
    fn a_game_offers_the_fighters_it_has_moves_for() {
        assert_eq!(offered(Game::Boxing), available());
        let mut all = available().into_iter();
        let bar = offered(Game::BarFight);
        assert!(bar.contains(&"FLUTE") && !bar.contains(&DUMMY), "{bar:?}");
        for name in &bar {
            assert!(all.any(|n| n == *name), "{name} is out of the roster's order");
        }
    }

    /// The fighter a pair fails on is named: the left one first, and nobody where both have moves. A name the roster
    /// does not hold is passed over: that it is no fighter is said elsewhere, and is the truer thing to say.
    #[test]
    fn the_first_fighter_without_moves_is_named() {
        let pair = |a: &str, b: &str| [a.to_string(), b.to_string()];
        assert_eq!(without_moves(Game::BarFight, &pair("FLUTE", "TUBA")), None);
        assert_eq!(without_moves(Game::BarFight, &pair("FLUTE", DUMMY)), Some(DUMMY));
        assert_eq!(without_moves(Game::BarFight, &pair(DUMMY, "NOBODY")), Some(DUMMY));
        assert_eq!(without_moves(Game::Boxing, &pair("FLUTE", DUMMY)), None);
        for game in [Game::Boxing, Game::BarFight] {
            assert_eq!(without_moves(game, &pair("NOBODY", "TUBA")), None, "{game:?}");
        }
        assert_eq!(without_moves(Game::BarFight, &pair("NOBODY", DUMMY)), Some(DUMMY));
    }

    /// A fight file of a fighter its game has no moves for is refused by its name, on the fighters' field. The same two
    /// box.
    #[test]
    fn a_fight_file_without_moves_is_refused_in_words() {
        let mut ff = crate::starter("FLUTE", "TROMBONE")
            .expect("the pair's written fight")
            .clone();
        assert_eq!(check_moves(&ff), Ok(()));
        ff.game = Game::BarFight;
        assert_eq!(check_moves(&ff), Ok(()));
        ff.fighters[1] = DUMMY.to_string();
        assert_eq!(
            check_moves(&ff).map_err(|e| e.to_string()),
            Err("fighters: TARGET DUMMY has no Bar Fight moves yet".to_string())
        );
        ff.game = Game::Boxing;
        assert_eq!(check_moves(&ff), Ok(()));
        // who is no fighter at all is `validate`'s to say
        ff.game = Game::BarFight;
        ff.fighters[1] = "NOBODY".to_string();
        assert_eq!(check_moves(&ff), Ok(()));
        assert!(crate::validate(&ff).is_err_and(|e| e.to_string().contains("NOBODY")));
    }
}
