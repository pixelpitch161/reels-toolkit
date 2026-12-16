/// The first use of an ability in a fight.
#[derive(Clone, Debug, PartialEq)]
pub struct AbilityMark {
    /// Seconds into the video, as the story's other times.
    pub t: f32,
    /// Which fighter (0 or 1).
    pub who: usize,
    /// The ability's name as shown ("Snake dance").
    pub name: String,
}

/// What the interface shows about one seed's fight.
#[derive(Clone, Debug, PartialEq)]
pub struct StoryView {
    pub seed: u64,
    pub winner: Option<usize>,
    pub t_ko: Option<f64>,
    pub winner_hp: f64,
    pub lead_changes: u32,
    pub score: f64,
    pub fits: bool,
    pub misses: Vec<String>,
    pub t_fight: f64,
    /// (seconds, hp[0] - hp[1]) after each hit.
    pub lead: Vec<(f32, f32)>,
    pub firsts: Vec<AbilityMark>,
    /// How many shown HP one engine HP is (the fight file's `hp_shown`: 10 in a rework fight, else 1).
    pub hp_x: f64,
    /// When each counted lead change happened, in seconds of the video (the engine's `lc_t`).
    pub lc_t: Vec<f32>,
}

/// A word for what kind of fight a story is (US12), shown on its fight card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StoryTag {
    /// The winner was 120 shown HP or more behind.
    Comeback,
    /// Won with 10 shown HP or less.
    PhotoFinish,
    /// Four lead changes or more.
    BackAndForth,
    /// The last lead change came 3 s or less before the K.O.
    LastSecondSwing,
}

impl StoryTag {
    pub const ALL: [StoryTag; 4] = [
        StoryTag::Comeback,
        StoryTag::PhotoFinish,
        StoryTag::BackAndForth,
        StoryTag::LastSecondSwing,
    ];

    pub fn words(self) -> &'static str {
        match self {
            StoryTag::Comeback => "Comeback",
            StoryTag::PhotoFinish => "Photo finish",
            StoryTag::BackAndForth => "Back and forth",
            StoryTag::LastSecondSwing => "Last-second swing",
        }
    }
}

/// Shown HP the winner must have been behind for a comeback.
const COMEBACK: f64 = 120.0;
/// Shown HP the winner may have left for a photo finish.
const PHOTO_FINISH: f64 = 10.0;
/// Lead changes for back and forth.
const BACK_AND_FORTH: u32 = 4;
/// Seconds before the K.O. the last lead change must come for a last-second swing.
const LAST_SECOND: f32 = 3.0;
/// Room for rounding when a time or a lead sits on one of the lines above.
const EPS: f32 = 1e-4;

/// The tags `s` earns, in [`StoryTag::ALL`]'s order.
pub fn tags(s: &StoryView) -> Vec<StoryTag> {
    StoryTag::ALL
        .into_iter()
        .filter(|tag| match tag {
            StoryTag::Comeback => deficit(s) >= COMEBACK - f64::from(EPS),
            StoryTag::PhotoFinish => s.winner.is_some() && s.winner_hp <= PHOTO_FINISH,
            StoryTag::BackAndForth => s.lead_changes >= BACK_AND_FORTH,
            StoryTag::LastSecondSwing => match (ko(s), s.lc_t.last()) {
                (Some(ko), Some(&last)) => last.is_finite() && ko - last <= LAST_SECOND + EPS,
                _ => false,
            },
        })
        .collect()
}

/// The winner's biggest deficit, in shown HP: how far the lead ran against them at worst (0 when it never did, and
/// with no winner).
pub fn deficit(s: &StoryView) -> f64 {
    let leads = s.lead.iter().map(|&(_, l)| l).filter(|l| l.is_finite());
    let behind = match s.winner {
        Some(0) => leads.fold(0.0f32, |worst, l| worst.max(-l)),
        Some(1) => leads.fold(0.0f32, |worst, l| worst.max(l)),
        _ => 0.0,
    };
    f64::from(behind) * s.hp_x
}

/// The K.O. time, when there is a usable one.
fn ko(s: &StoryView) -> Option<f32> {
    let ko = s.t_ko? as f32;
    (ko.is_finite() && ko > 0.0).then_some(ko)
}

/// The highlight moments (UM5), in seconds of the video, sorted: each first special from 0.3 s before to 1.2 s
/// after, each lead change from 1 s before to 0.8 s after, and the last 3 s before the K.O.; spans 0.4 s apart or
/// closer are joined, and all are kept inside 0 to the K.O. Empty without a K.O.
pub fn highlights(s: &StoryView) -> Vec<(f32, f32)> {
    let Some(ko) = ko(s) else {
        return Vec::new();
    };
    let firsts = s.firsts.iter().map(|m| (m.t - 0.3, m.t + 1.2));
    let changes = s.lc_t.iter().map(|&t| (t - 1.0, t + 0.8));
    let mut spans: Vec<(f32, f32)> = firsts
        .chain(changes)
        .chain(std::iter::once((ko - 3.0, ko)))
        .filter(|(a, b)| a.is_finite() && b.is_finite())
        .map(|(a, b)| (a.clamp(0.0, ko), b.clamp(0.0, ko)))
        .filter(|(a, b)| b > a)
        .collect();
    spans.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut joined: Vec<(f32, f32)> = Vec::with_capacity(spans.len());
    for (a, b) in spans {
        match joined.last_mut() {
            Some(last) if a - last.1 <= 0.4 + EPS => last.1 = last.1.max(b),
            _ => joined.push((a, b)),
        }
    }
    joined
}

/// The three moments a fight card shows (UM4): the middle of the fight (halfway from the first hit to the K.O.;
/// halfway to the K.O. when no hit landed), the last lead change (three quarters of the way when there was none)
/// and the K.O. None without a K.O.
pub fn card_times(s: &StoryView) -> Option<[f32; 3]> {
    let ko = ko(s)?;
    let middle = match s.lead.first() {
        Some(&(t, _)) if t.is_finite() && t < ko => (t + ko) / 2.0,
        _ => ko / 2.0,
    };
    let change = match s.lc_t.last() {
        Some(&t) if t.is_finite() && t <= ko => t,
        _ => 0.75 * ko,
    };
    Some([middle, change, ko])
}

/// The seeds of `rows` (ranked best first) in the review wall's order (UR3): in groups of three, the best left,
/// then each time the best left whose winner or story tags differ from every one already in its group, else the
/// best left. The wall shows one group at a time, so its three fights tell three different stories when they can.
pub fn different_order(rows: &[StoryView]) -> Vec<u64> {
    let kind = |s: &StoryView| (s.winner, tags(s));
    let mut left: Vec<&StoryView> = rows.iter().collect();
    let mut group: Vec<(Option<usize>, Vec<StoryTag>)> = Vec::with_capacity(3);
    let mut out = Vec::with_capacity(rows.len());
    while !left.is_empty() {
        if group.len() == 3 {
            group.clear();
        }
        let at = left
            .iter()
            .position(|s| {
                let k = kind(s);
                group.iter().all(|g| *g != k)
            })
            .unwrap_or(0);
        let s = left.remove(at);
        group.push(kind(s));
        out.push(s.seed);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seed 890 of Flute vs Tuba as the 1.25.0 engine tells it: Flute wins by 4 shown HP at 50.8 s after four lead
    /// changes, the Tuba up by 98 shown HP at worst.
    fn seed_890() -> StoryView {
        let mark = |t: f32, who: usize, name: &str| AbilityMark {
            t,
            who,
            name: name.to_string(),
        };
        StoryView {
            seed: 890,
            winner: Some(0),
            t_ko: Some(50.8),
            winner_hp: 4.0,
            lead_changes: 4,
            score: 7.0,
            fits: true,
            misses: Vec::new(),
            t_fight: 3.6,
            lead: vec![
                (8.53, -2.0),
                (21.6, 3.0),
                (31.9, -9.8),
                (37.4, 2.5),
                (47.2, -1.0),
                (50.6, 0.4),
            ],
            firsts: vec![
                mark(8.53, 1, "Oompah"),
                mark(10.77, 0, "Flutter tongue"),
                mark(21.53, 0, "Snake dance"),
                mark(22.88, 1, "Brass wall"),
                mark(38.58, 1, "Subsonic"),
                mark(39.03, 0, "Piccolo"),
            ],
            hp_x: 10.0,
            lc_t: vec![21.2, 31.85, 37.35, 47.1],
        }
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 0.001
    }

    /// A ranked story won by `winner` with a deficit of `behind` shown HP at worst and `hp` shown HP left.
    fn ranked(seed: u64, winner: usize, behind: f32, hp: f64) -> StoryView {
        let lead = if winner == 0 { -behind / 10.0 } else { behind / 10.0 };
        StoryView {
            seed,
            winner: Some(winner),
            t_ko: Some(51.0),
            winner_hp: hp,
            lead_changes: 2,
            score: 1.0,
            fits: true,
            misses: Vec::new(),
            t_fight: 3.6,
            lead: vec![(20.0, lead), (30.0, -lead)],
            firsts: Vec::new(),
            hp_x: 10.0,
            lc_t: vec![25.0, 35.0],
        }
    }

    #[test]
    fn different_order_puts_three_different_stories_first() {
        let a = ranked(1, 0, 130.0, 40.0);
        let b = ranked(2, 0, 125.0, 60.0);
        let c = ranked(3, 1, 130.0, 40.0);
        let d = ranked(4, 0, 0.0, 5.0);
        let e = ranked(5, 0, 0.0, 50.0);
        assert_eq!(tags(&a), [StoryTag::Comeback]);
        assert_eq!(tags(&b), [StoryTag::Comeback]);
        assert_eq!(tags(&c), [StoryTag::Comeback]);
        assert_eq!(tags(&d), [StoryTag::PhotoFinish]);
        assert!(tags(&e).is_empty());
        assert_eq!(different_order(&[a, b, c, d, e]), [1, 3, 4, 2, 5]);
        assert!(different_order(&[]).is_empty());
        let same: Vec<StoryView> = (1..=4).map(|seed| ranked(seed, 0, 0.0, 50.0)).collect();
        assert_eq!(different_order(&same), [1, 2, 3, 4]);
    }

    #[test]
    fn seed_890s_tags() {
        let s = seed_890();
        assert_eq!(tags(&s), vec![StoryTag::PhotoFinish, StoryTag::BackAndForth]);
        assert!((deficit(&s) - 98.0).abs() < 1e-3, "{}", deficit(&s));
        let words: Vec<&str> = [
            StoryTag::Comeback,
            StoryTag::PhotoFinish,
            StoryTag::BackAndForth,
            StoryTag::LastSecondSwing,
        ]
        .iter()
        .map(|t| t.words())
        .collect();
        assert_eq!(
            words,
            ["Comeback", "Photo finish", "Back and forth", "Last-second swing"]
        );
    }

    #[test]
    fn a_comeback_needs_120_shown_hp() {
        let mut s = seed_890();
        s.lead[2].1 = -11.9;
        assert!(!tags(&s).contains(&StoryTag::Comeback));
        s.lead[2].1 = -12.0;
        assert!(tags(&s).contains(&StoryTag::Comeback));
        // The loser's lead is the winner's deficit only when the winner is the one behind.
        s.winner = Some(1);
        assert!(!tags(&s).contains(&StoryTag::Comeback));
        s.winner = None;
        assert_eq!(deficit(&s), 0.0);
    }

    #[test]
    fn last_second_swing_is_three_seconds() {
        let mut s = seed_890();
        *s.lc_t.last_mut().unwrap() = 50.8 - 3.0;
        assert!(tags(&s).contains(&StoryTag::LastSecondSwing));
        *s.lc_t.last_mut().unwrap() = 50.8 - 3.01;
        assert!(!tags(&s).contains(&StoryTag::LastSecondSwing));
        s.lc_t.clear();
        assert!(!tags(&s).contains(&StoryTag::LastSecondSwing));
    }

    #[test]
    fn seed_890s_highlights() {
        let spans = highlights(&seed_890());
        let want = [
            (8.23, 9.73),
            (10.47, 11.97),
            (20.2, 24.08),
            (30.85, 32.65),
            (36.35, 40.23),
            (46.1, 50.8),
        ];
        assert_eq!(spans.len(), want.len(), "{spans:?}");
        for (got, want) in spans.iter().zip(want) {
            assert!(near(got.0, want.0) && near(got.1, want.1), "{got:?} is not {want:?}");
        }
        let total: f32 = spans.iter().map(|(a, b)| b - a).sum();
        assert!((total - 17.26).abs() < 0.01, "{total}");
    }

    #[test]
    fn highlights_stay_inside_the_fight() {
        let mut s = seed_890();
        s.firsts[0].t = 0.1;
        let spans = highlights(&s);
        assert_eq!(spans[0].0, 0.0);
        assert!(spans.iter().all(|&(a, b)| a <= b && b <= 50.8));
    }

    #[test]
    fn no_ko_no_highlights_and_no_card_times() {
        let s = StoryView {
            t_ko: None,
            winner: None,
            ..seed_890()
        };
        assert!(highlights(&s).is_empty());
        assert_eq!(card_times(&s), None);
    }

    #[test]
    fn card_times_are_middle_last_change_and_ko() {
        let s = seed_890();
        let [middle, change, ko] = card_times(&s).expect("a K.O.");
        assert!(
            near(middle, 29.665) && near(change, 47.1) && near(ko, 50.8),
            "{middle} {change} {ko}"
        );
        // No hit and no lead change: the halfway point and three quarters of the way.
        let quiet = StoryView {
            lead: Vec::new(),
            lc_t: Vec::new(),
            ..seed_890()
        };
        let [middle, change, ko] = card_times(&quiet).expect("a K.O.");
        assert!(
            near(middle, 25.4) && near(change, 38.1) && near(ko, 50.8),
            "{middle} {change} {ko}"
        );
    }
}
