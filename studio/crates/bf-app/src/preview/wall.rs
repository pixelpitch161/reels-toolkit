//! The review wall's three players (UR3): each plays one of the pair's fights, all muted but the one heard, and
//! a muted one that the PC cannot keep up with shows its three card frames instead ([`too_slow`]).
//!
//! The state says what to do through [`WallCmd`]s; the app makes the players on the first one and ticks them once
//! a frame, as it ticks the desk's player.

use std::sync::Arc;
use std::time::Duration;

use crate::model::take::{Frame, PlayerCmd, TransportAction, TransportView};
use crate::preview::audio::AudioOut;
use crate::preview::player::{Player, PlayerStats};
use crate::seam::Waker;
use crate::state::review::WallCmd;

/// How long each card frame stays up while a slot shows its stills.
pub const STILL: Duration = Duration::from_millis(1500);
/// How many seconds of frame counts are kept for [`too_slow`].
const WINDOW: usize = 4;

/// Whether the muted players are too slow: `window` holds `(shown, late)` frames per second, newest last, and the
/// last two seconds each had more than a quarter of their frames late.
pub fn too_slow(window: &[(u64, u64)]) -> bool {
    window.len() >= 2
        && window[window.len() - 2..]
            .iter()
            .all(|&(shown, late)| late * 4 > shown + late)
}

/// A slot showing its card frames: which is up, and since when.
struct Stills {
    times: [f32; 3],
    at: usize,
    since: Duration,
}

/// The wall's three players.
pub struct WallPlayers {
    players: [Player; 3],
    stills: [Option<Stills>; 3],
    heard: Option<usize>,
    paused: bool,
    now: Arc<dyn Fn() -> Duration + Send + Sync>,
    /// `(shown, late)` of the muted players per second, newest last.
    window: Vec<(u64, u64)>,
    /// When the current second began, and each player's counts then.
    second: Option<(Duration, [PlayerStats; 3])>,
}

impl WallPlayers {
    /// Three players of `threads` drawing threads each, each with its own sound output from `audio`.
    pub fn new(
        threads: usize,
        audio: [Box<dyn AudioOut>; 3],
        now: Arc<dyn Fn() -> Duration + Send + Sync>,
        waker: Waker,
    ) -> WallPlayers {
        let players = audio.map(|out| {
            let now = now.clone();
            Player::new(threads, out, Box::new(move || now()), waker.clone())
        });
        WallPlayers::with(players, now)
    }

    fn with(players: [Player; 3], now: Arc<dyn Fn() -> Duration + Send + Sync>) -> WallPlayers {
        WallPlayers {
            players,
            stills: [None, None, None],
            heard: None,
            paused: false,
            now,
            window: Vec::new(),
            second: None,
        }
    }

    /// Carries out one of the state's commands.
    pub fn run(&mut self, cmd: WallCmd) {
        match cmd {
            WallCmd::Load {
                slot,
                take,
                frames,
                moments,
            } => {
                let Some(player) = self.players.get_mut(slot) else {
                    return;
                };
                self.stills[slot] = None;
                player.run(PlayerCmd::Load {
                    take,
                    frames,
                    start: 0,
                    autoplay: !self.paused,
                });
                if moments.is_some() {
                    self.moments(slot, moments);
                }
            }
            WallCmd::Sound { slot, take, audio } => {
                if let Some(player) = self.players.get_mut(slot) {
                    player.run(PlayerCmd::Sound { take, audio });
                }
            }
            WallCmd::Listen(heard) => {
                self.heard = heard;
                for (i, player) in self.players.iter_mut().enumerate() {
                    player.run(PlayerCmd::Mute(Some(i) != heard));
                }
            }
            WallCmd::Pause(paused) => {
                self.paused = paused;
                for slot in 0..3 {
                    if self.stills[slot].is_none() {
                        self.set_playing(slot, !paused);
                    }
                }
            }
            WallCmd::Moments { slot, moments } => {
                if slot < 3 && self.stills[slot].is_none() {
                    self.moments(slot, moments);
                }
            }
            WallCmd::Stills { slot, times } => {
                if slot >= 3 {
                    return;
                }
                self.set_playing(slot, false);
                self.stills[slot] = Some(Stills {
                    times,
                    at: 0,
                    since: (self.now)(),
                });
                self.scrub(slot, times[0]);
            }
            WallCmd::Clear => {
                for player in &mut self.players {
                    player.run(PlayerCmd::Clear);
                }
                self.stills = [None, None, None];
                self.window.clear();
                self.second = None;
            }
        }
    }

    /// Once per repaint: the card frames move on, each player gives its new picture (if any), and the muted
    /// players' frame counts are taken each second.
    pub fn tick(&mut self) -> [Option<Frame>; 3] {
        let now = (self.now)();
        for slot in 0..3 {
            let next = match &mut self.stills[slot] {
                Some(s) if now.saturating_sub(s.since) >= STILL => {
                    s.at = (s.at + 1) % 3;
                    s.since = now;
                    Some(s.times[s.at])
                }
                _ => None,
            };
            if let Some(t) = next {
                self.scrub(slot, t);
            }
        }
        let frames = [0, 1, 2].map(|i| self.players[i].tick());
        let counts = [0, 1, 2].map(|i| self.players[i].stats());
        match self.second {
            Some((from, before)) if now.saturating_sub(from) >= Duration::from_secs(1) => {
                self.window.push(self.muted_since(&before, &counts));
                if self.window.len() > WINDOW {
                    self.window.remove(0);
                }
                self.second = Some((now, counts));
            }
            Some(_) => {}
            None => self.second = Some((now, counts)),
        }
        frames
    }

    /// The muted players' video is too slow (they should show their card frames).
    pub fn too_slow(&self) -> bool {
        too_slow(&self.window)
    }

    /// Whether slot `i` has a picture to show.
    pub fn has_picture(&self, i: usize) -> bool {
        self.players.get(i).is_some_and(Player::has_picture)
    }

    /// Slot `i`'s transport, as of now.
    pub fn view(&self, i: usize) -> TransportView {
        self.players[i].view()
    }

    /// Any of the three is playing, waiting for a frame or showing card frames.
    pub fn wants_repaint(&self) -> bool {
        self.players.iter().any(Player::wants_repaint) || self.stills.iter().any(Option::is_some)
    }

    /// `(shown, late)` between the counts `before` and `now` of the players muted and playing video (not those
    /// showing card frames). Each one's own difference: which players are muted changes when another fight is heard.
    fn muted_since(&self, before: &[PlayerStats; 3], now: &[PlayerStats; 3]) -> (u64, u64) {
        (0..3)
            .filter(|&i| Some(i) != self.heard && self.stills[i].is_none())
            .fold((0, 0), |(shown, late), i| {
                (
                    shown + now[i].shown - before[i].shown,
                    late + now[i].late - before[i].late,
                )
            })
    }

    fn moments(&mut self, slot: usize, moments: Option<Vec<(f32, f32)>>) {
        self.players[slot].run(PlayerCmd::Transport(TransportAction::Highlights(moments)));
        if self.paused {
            // Highlights start playing; the wall stays paused.
            self.set_playing(slot, false);
        }
    }

    /// Plays or pauses slot `slot`, when it has a take.
    fn set_playing(&mut self, slot: usize, on: bool) {
        let view = self.players[slot].view();
        if view.enabled && view.playing != on {
            self.players[slot].run(PlayerCmd::Transport(TransportAction::PlayPause));
        }
    }

    /// Shows slot `slot`'s frame at `t` seconds, paused.
    fn scrub(&mut self, slot: usize, t: f32) {
        let player = &mut self.players[slot];
        player.run(PlayerCmd::Transport(TransportAction::ScrubTo(t)));
        player.run(PlayerCmd::Transport(TransportAction::ScrubEnd));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;
    use crate::preview::audio::NoAudio;
    use crate::preview::scheduler::testing::TestSource;

    #[test]
    fn too_slow_needs_two_seconds_of_late_frames() {
        assert!(!too_slow(&[]));
        assert!(!too_slow(&[(20, 10)]), "one second is not enough");
        assert!(too_slow(&[(20, 10), (20, 10)]));
        assert!(too_slow(&[(30, 0), (20, 10), (22, 8)]), "the last two count");
        assert!(!too_slow(&[(20, 10), (30, 0)]), "the newest was in time");
        assert!(
            !too_slow(&[(20, 10), (15, 5), (15, 5)]),
            "a quarter exactly is not more"
        );
        assert!(!too_slow(&[(0, 0), (0, 0)]), "nothing played");
    }

    /// A wall with no sound device, and the clock it goes by (in nanoseconds).
    fn wall() -> (WallPlayers, Arc<AtomicU64>) {
        let t = Arc::new(AtomicU64::new(1_000_000_000));
        let t2 = t.clone();
        let now: Arc<dyn Fn() -> Duration + Send + Sync> =
            Arc::new(move || Duration::from_nanos(t2.load(Ordering::SeqCst)));
        let players = [0, 1, 2].map(|_| {
            let now = now.clone();
            Player::with_draw_ms(
                1,
                Box::new(NoAudio::new("No sound device in tests.")),
                Box::new(move || now()),
                Arc::new(|| {}),
                1.0,
            )
        });
        (WallPlayers::with(players, now), t)
    }

    /// Lets a gated source's draws finish when the test ends, however it ends (its player waits for them).
    struct Opens(Arc<TestSource>);

    impl Drop for Opens {
        fn drop(&mut self) {
            self.0.open();
        }
    }

    /// Hearing another fight changes which players are muted. Only what each muted one counted in that second counts:
    /// not what it counted before (while heard), and never one player's count less another's, which goes below zero.
    #[test]
    fn hearing_another_fight_is_no_second_of_late_frames() {
        let (mut wall, t) = wall();
        let source = TestSource::gated();
        let _open = Opens(source.clone());
        wall.run(WallCmd::Pause(true));
        wall.run(WallCmd::Listen(Some(0)));
        wall.run(WallCmd::Load {
            slot: 1,
            take: 7,
            frames: source,
            moments: None,
        });
        wall.tick();
        let late = |wall: &WallPlayers, i: usize| wall.players[i].stats().late;
        assert_eq!([0, 1, 2].map(|i| late(&wall, i)), [0, 1, 0], "its first frame is late");
        for heard in [1, 0, 2, 1] {
            wall.run(WallCmd::Listen(Some(heard)));
            t.fetch_add(1_000_000_000, Ordering::SeqCst);
            wall.tick();
        }
        assert_eq!(wall.window, [(0, 0); 4], "no frame was due in these seconds");
        assert!(!wall.too_slow());
    }

    #[test]
    fn stills_show_each_card_frame_in_turn() {
        let (mut wall, t) = wall();
        wall.run(WallCmd::Listen(Some(0)));
        wall.run(WallCmd::Load {
            slot: 1,
            take: 7,
            frames: TestSource::new(),
            moments: None,
        });
        assert!(wall.view(1).playing);
        wall.run(WallCmd::Stills {
            slot: 1,
            times: [1.0, 2.0, 3.0],
        });
        let frames = |wall: &mut WallPlayers| {
            wall.tick();
            (wall.view(1).frame, wall.view(1).playing)
        };
        assert_eq!(frames(&mut wall), (30, false));
        t.fetch_add(1_500_000_000, Ordering::SeqCst);
        assert_eq!(frames(&mut wall), (60, false));
        t.fetch_add(1_500_000_000, Ordering::SeqCst);
        assert_eq!(frames(&mut wall), (90, false));
        t.fetch_add(1_500_000_000, Ordering::SeqCst);
        assert_eq!(frames(&mut wall), (30, false), "from the first again");
        // Pausing and playing the wall leaves the stills alone; a new take ends them.
        wall.run(WallCmd::Pause(true));
        wall.run(WallCmd::Pause(false));
        assert!(!wall.view(1).playing);
        wall.run(WallCmd::Load {
            slot: 1,
            take: 8,
            frames: TestSource::new(),
            moments: None,
        });
        assert!(wall.view(1).playing);
    }
}
