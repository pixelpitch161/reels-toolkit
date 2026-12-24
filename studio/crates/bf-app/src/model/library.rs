//! The Library (videos already made) and the state of the output folder.

/// One video folder found under the output folder.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryEntry {
    pub folder: std::path::PathBuf,
    /// "Flute vs Trombone".
    pub title: String,
    /// The two fighters' colours, left then right.
    pub colors: [[u8; 3]; 2],
    pub seed: Option<u64>,
    /// When the video was made, in seconds since 1970 (UTC).
    pub modified: u64,
    /// The fight file in the folder, if there is one: what reopening it loads.
    pub fight_path: Option<std::path::PathBuf>,
    /// Why this video cannot be reopened, in words ("Made by a newer version of the app.").
    pub problem: Option<String>,
    /// The texts to post it with, from its fight file; `None` when that could not be read.
    pub post: Option<PostTexts>,
    /// The fight its fight file holds, for a folder the history has no row for (Episodes ticks it in with this);
    /// `None` when the file could not be read.
    pub fight: Option<FolderFight>,
}

/// The fight a video's fight file holds, as the history keeps one (Task 15).
#[derive(Clone, Debug, PartialEq)]
pub struct FolderFight {
    /// The roster names, left then right.
    pub fighters: [String; 2],
    pub details: crate::model::history::FightDetails,
    /// A Bar Fight's page (balls a side, cover, note heads); none in boxing.
    pub page: Option<bf_core::fightfile::BarSettings>,
    /// The arena (a `picture.venue` word) and, in the Main Event, its mood.
    pub venue: String,
    pub mood: Option<String>,
}

/// What the post panel copies for one video, from its fight file (Task 13).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct PostTexts {
    /// The Shorts title (`shorts[0]`).
    pub youtube_title: String,
    /// The Shorts description (`shorts[1]`), a blank line, its tags (`shorts[2]`).
    pub youtube_description: String,
    /// The caption, a blank line, the Instagram tags: exactly `caption.txt`.
    pub instagram: String,
    /// The caption, a blank line, the TikTok tags.
    pub tiktok: String,
}

/// What the app knows about the output folder (or a video's folder in it).
#[derive(Clone, Debug, PartialEq)]
pub enum FolderState {
    /// Not checked yet.
    Unknown,
    /// It can be written; `taken` when the asked-for name is already in use.
    Ok {
        taken: bool,
    },
    Missing,
    /// It cannot be written, with the reason in words.
    NotWritable(String),
}
