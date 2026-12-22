//! BASS TROMBONE's card: what the Match-up corner card and the Music screen say about it. Written for the Studio (the
//! brainstorm of Dec 22, 2026).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Tombstones",
    text: "The biggest trombone, at the bottom of the chord that speaks for the dead: in Mozart's Don Giovanni the \
           trombones play only when the statue talks. It is the politest fighter in the ring, and it is arranging your \
           funeral while you are still fighting. Your own grave slides after you, locks, and a row of gravestones \
           falls like dominoes, the biggest one on you.",
    abilities: [
        "Condolences.: a stone funeral wreath thrown over the enemy like a quoit; it wobbles round them like a coin on \
         a table, faster and faster, and claps flat",
        "Mind the step.: stone drums raise the enemy on its own monument, and are shot out from under it one at a time",
        "Last laugh!: two rows of gravestones wake a giant of stone behind the ring; it nods, and its arm runs out like \
         a trombone's slide and brings its hand down on the enemy, below 250 HP",
    ],
    colour: "Moonstone",
    usually_plays: "Bass",
    music_title: "Bass trombone, the stone guest",
    music_text: "The widest bore and bell of the trombones and two valves for the bottom notes: dark, weighty and slow \
                 to speak, a growl when pushed, down to the pedal notes under every other horn.",
    can_play_bass: true,
    emoji: "\u{1FAA6}",
    tags: &["#basstrombone", "#trombone", "#dongiovanni"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}
