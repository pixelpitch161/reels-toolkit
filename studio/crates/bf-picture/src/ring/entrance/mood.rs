//! What each of the six moods changes: not only the colours, but the entrance itself, the cloth, what the fountains
//! throw and what comes down for the winner, how the crowd is dressed and what it holds.

use super::px::{Px, Ramp, mixc};
use crate::ring::venue::Mood;

/// The entrance a fighter comes out of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Gate {
    /// Tunnels made of light.
    Light,
    /// An iron gate with a furnace behind it.
    Forge,
    /// Crystals grown round a cold light.
    Ice,
    /// Stepped golden arches in black stone.
    Deco,
    /// Velvet curtains, wood and warm bulbs.
    Curtain,
    /// A white arch with snow on its roof and garlands of lamps.
    Gala,
}

/// The cut of the hanging cloth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cut {
    Swallow,
    Torn,
    Point,
    Fringe,
    Flat,
    Scarf,
}

/// What the fountains throw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fount {
    Sparks,
    Flame,
    Jet,
    Glitter,
    Paper,
    Snow,
}

/// What comes down for the winner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fall {
    Paper,
    Embers,
    Silver,
    Foil,
    Tape,
    Flakes,
}

/// What floats in the hall all the time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Weather {
    Clear,
    Embers,
    Glints,
    Dust,
    Smoke,
    Snow,
}

/// What the fans hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hold {
    Flag,
    Stick,
    Pennant,
    Nothing,
}

/// What is printed on the canvas besides its rings and its star.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Print {
    Plain,
    Rays,
    Facets,
    Fan,
    Laced,
    Flake,
}

/// How the thick letters are painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Face {
    Plain,
    Hot,
    Gold,
    Paint,
}

/// One mood of the hall.
#[derive(Debug)]
pub(super) struct Look {
    pub gate: Gate,
    /// The building's material, eight tones from its darkest corner to white.
    pub hall: [Px; 8],
    /// Its metal.
    pub metal: &'static Ramp,
    pub canvas: Px,
    /// The colour the canvas is printed in, and its outer line.
    pub mark: Px,
    pub edge: Px,
    /// The light on the ring: all round, from the spot; and the colour of the spot's beam.
    pub amb: [f64; 3],
    pub spot: [f64; 3],
    pub beam: [f64; 3],
    /// The light on the crowd's edges, and the tint of the light on the crowd.
    pub rim: Px,
    pub air: [f64; 3],
    pub fog: Px,
    pub haze: Px,
    /// How strong the light out of the tunnels is, and the beams from above.
    pub glow: f64,
    pub beams: f64,
    pub cut: Cut,
    pub fount: Fount,
    pub fall: Fall,
    pub weather: Weather,
    pub hold: Hold,
    pub print: Print,
    pub face: Face,
    /// The index of the crowd's outfit in the atlas.
    pub outfit: usize,
    /// VS on the boards, and a locked special on a sign: its name, its tag.
    pub vs: Px,
    pub dim: [Px; 2],
    /// The board a fan holds up.
    pub paper: Px,
    /// The boards round the ring when they are pale ones, with dark letters.
    pub board: Option<Px>,
    /// How dark and how light a fighter's pattern is on cloth.
    pub cloth: (f64, f64),
    /// Black cloth with the pattern in gold, instead of cloth in the fighter's colour.
    pub gold_cloth: bool,
    /// The cloth round the ring and the strip outside the ropes, where they are the house's and not the fighters'.
    pub skirt: Option<&'static Ramp>,
    pub rim_cloth: Option<Px>,
    pub post: [Px; 5],
    /// The letters of the house's own words.
    pub ask: [Px; 7],
    /// The outline of every thick letter.
    pub ink: Px,
    /// Snow lies on the letters.
    pub caps: bool,
}

pub(super) const HOT: [Px; 7] = [
    [60, 8, 8],
    [130, 20, 10],
    [206, 48, 12],
    [246, 100, 20],
    [255, 164, 44],
    [255, 220, 110],
    [255, 248, 206],
];
pub(super) const ICE: [Px; 7] = [
    [8, 28, 58],
    [20, 64, 112],
    [48, 118, 176],
    [104, 178, 224],
    [170, 222, 246],
    [222, 246, 255],
    [255, 255, 255],
];
pub(super) const VELVET: [Px; 7] = [
    [36, 6, 12],
    [74, 12, 20],
    [120, 22, 28],
    [168, 36, 36],
    [206, 64, 50],
    [236, 116, 84],
    [255, 196, 160],
];
/// The warm room behind the curtain.
pub(super) const STAGE: [Px; 5] = [
    [20, 10, 8],
    [56, 28, 18],
    [120, 66, 34],
    [200, 130, 66],
    [250, 206, 130],
];
pub(super) const GOLD_FACE: [Px; 7] = [
    [70, 42, 20],
    [120, 78, 32],
    [176, 124, 50],
    [222, 170, 78],
    [248, 212, 126],
    [255, 240, 190],
    [255, 252, 232],
];
pub(super) const CREAM: [Px; 7] = [
    [120, 90, 64],
    [170, 136, 98],
    [208, 178, 134],
    [236, 212, 170],
    [250, 234, 200],
    [255, 246, 222],
    [255, 252, 240],
];
const GOLD: [Px; 7] = [
    [28, 13, 17],
    [58, 28, 22],
    [104, 58, 26],
    [158, 98, 36],
    [210, 148, 56],
    [246, 206, 112],
    [255, 244, 198],
];
const BRASS: [Px; 7] = [
    [64, 40, 30],
    [120, 78, 40],
    [180, 122, 52],
    [228, 170, 72],
    [250, 206, 110],
    [255, 232, 160],
    [255, 250, 220],
];
const RED_CLOTH: [Px; 7] = [
    [38, 6, 12],
    [78, 12, 20],
    [124, 22, 28],
    [166, 34, 36],
    [204, 62, 50],
    [238, 128, 92],
    [255, 214, 176],
];
const WHITE_POST: [Px; 5] = [
    [58, 50, 84],
    [112, 104, 146],
    [176, 170, 206],
    [226, 222, 242],
    [255, 254, 255],
];

const PURPLE: Look = Look {
    gate: Gate::Light,
    hall: [
        [9, 6, 18],
        [17, 12, 33],
        [30, 22, 56],
        [48, 36, 86],
        [76, 58, 128],
        [118, 94, 184],
        [174, 150, 232],
        [236, 226, 255],
    ],
    metal: &[
        [18, 14, 34],
        [44, 36, 72],
        [84, 72, 122],
        [136, 124, 176],
        [192, 182, 222],
        [240, 236, 252],
    ],
    canvas: [112, 96, 168],
    mark: [226, 206, 255],
    edge: [232, 222, 246],
    amb: [0.40, 0.36, 0.50],
    spot: [1.02, 0.98, 0.98],
    beam: [236.0, 220.0, 255.0],
    rim: [188, 160, 248],
    air: [1.0, 0.96, 1.06],
    fog: [190, 170, 235],
    haze: [120, 84, 214],
    glow: 1.0,
    beams: 1.0,
    cut: Cut::Swallow,
    fount: Fount::Sparks,
    fall: Fall::Paper,
    weather: Weather::Clear,
    hold: Hold::Flag,
    print: Print::Plain,
    face: Face::Plain,
    outfit: 0,
    vs: [255, 226, 150],
    dim: [[150, 138, 190], [112, 102, 152]],
    paper: [236, 226, 244],
    board: None,
    cloth: (0.26, 0.74),
    gold_cloth: false,
    skirt: None,
    rim_cloth: None,
    post: WHITE_POST,
    ask: BRASS,
    ink: [12, 7, 20],
    caps: false,
};

const RED_HOT: Look = Look {
    gate: Gate::Forge,
    hall: [
        [12, 4, 7],
        [24, 8, 11],
        [46, 14, 17],
        [78, 23, 22],
        [124, 40, 30],
        [182, 72, 46],
        [242, 142, 88],
        [255, 226, 184],
    ],
    metal: &[
        [16, 9, 12],
        [40, 26, 29],
        [72, 50, 52],
        [112, 82, 78],
        [168, 132, 118],
        [240, 214, 192],
    ],
    canvas: [132, 45, 44],
    mark: [255, 190, 150],
    edge: [255, 214, 190],
    amb: [0.46, 0.34, 0.34],
    spot: [1.06, 0.96, 0.90],
    beam: [255.0, 200.0, 170.0],
    rim: [255, 150, 96],
    air: [1.08, 0.90, 0.88],
    fog: [200, 110, 80],
    haze: [200, 52, 30],
    beams: 1.2,
    cut: Cut::Torn,
    fount: Fount::Flame,
    fall: Fall::Embers,
    weather: Weather::Embers,
    print: Print::Rays,
    face: Face::Hot,
    outfit: 1,
    vs: [255, 214, 120],
    dim: [[176, 128, 118], [136, 92, 86]],
    paper: [250, 226, 206],
    cloth: (0.20, 0.74),
    ask: HOT,
    ink: [22, 6, 8],
    ..PURPLE
};

const ICE_BLUE: Look = Look {
    gate: Gate::Ice,
    hall: [
        [4, 8, 19],
        [8, 18, 38],
        [14, 34, 64],
        [24, 58, 102],
        [44, 96, 150],
        [90, 156, 208],
        [166, 218, 246],
        [234, 250, 255],
    ],
    metal: &[
        [10, 20, 38],
        [34, 58, 88],
        [76, 110, 146],
        [130, 168, 200],
        [192, 220, 238],
        [244, 252, 255],
    ],
    canvas: [84, 126, 172],
    mark: [230, 250, 255],
    edge: [236, 250, 255],
    amb: [0.36, 0.42, 0.50],
    spot: [0.94, 1.0, 1.04],
    beam: [210.0, 236.0, 255.0],
    rim: [130, 214, 255],
    air: [0.88, 1.0, 1.12],
    fog: [190, 226, 250],
    haze: [40, 120, 210],
    glow: 0.8,
    beams: 1.35,
    cut: Cut::Point,
    fount: Fount::Jet,
    fall: Fall::Silver,
    weather: Weather::Glints,
    hold: Hold::Stick,
    print: Print::Facets,
    outfit: 2,
    vs: [180, 240, 255],
    dim: [[122, 160, 192], [84, 118, 152]],
    paper: [226, 244, 255],
    ask: ICE,
    ink: [4, 12, 28],
    ..PURPLE
};

const BLACK_GOLD: Look = Look {
    gate: Gate::Deco,
    hall: [
        [7, 6, 8],
        [14, 12, 14],
        [26, 22, 22],
        [44, 37, 32],
        [84, 66, 40],
        [150, 112, 54],
        [222, 176, 90],
        [255, 238, 182],
    ],
    metal: &GOLD,
    canvas: [58, 51, 45],
    mark: [236, 190, 100],
    edge: [246, 206, 120],
    amb: [0.46, 0.42, 0.38],
    spot: [1.10, 1.02, 0.90],
    beam: [255.0, 226.0, 160.0],
    rim: [255, 212, 130],
    air: [1.02, 0.94, 0.84],
    fog: [150, 124, 84],
    haze: [120, 84, 30],
    cut: Cut::Fringe,
    fount: Fount::Glitter,
    fall: Fall::Foil,
    weather: Weather::Dust,
    hold: Hold::Nothing,
    print: Print::Fan,
    face: Face::Gold,
    outfit: 3,
    dim: [[164, 140, 104], [120, 100, 72]],
    paper: [250, 236, 204],
    cloth: (0.12, 0.72),
    gold_cloth: true,
    post: [
        [70, 42, 20],
        [136, 92, 38],
        [204, 152, 66],
        [244, 208, 124],
        [255, 246, 214],
    ],
    ink: [10, 7, 6],
    ..PURPLE
};

const CLASSIC: Look = Look {
    gate: Gate::Curtain,
    hall: [
        [14, 8, 7],
        [28, 17, 13],
        [50, 31, 22],
        [82, 52, 34],
        [124, 84, 52],
        [174, 126, 82],
        [224, 186, 134],
        [252, 234, 198],
    ],
    metal: &GOLD,
    canvas: [158, 149, 132],
    mark: [150, 40, 40],
    edge: [248, 236, 208],
    amb: [0.44, 0.40, 0.36],
    spot: [1.02, 0.94, 0.82],
    beam: [255.0, 226.0, 170.0],
    rim: [255, 206, 140],
    air: [1.02, 0.94, 0.82],
    fog: [190, 160, 120],
    haze: [130, 90, 44],
    cut: Cut::Flat,
    fount: Fount::Paper,
    fall: Fall::Tape,
    weather: Weather::Smoke,
    hold: Hold::Pennant,
    print: Print::Laced,
    face: Face::Paint,
    outfit: 4,
    vs: [200, 50, 44],
    board: Some([226, 208, 170]),
    dim: [[170, 146, 112], [126, 104, 78]],
    paper: [250, 238, 208],
    skirt: Some(&RED_CLOTH),
    rim_cloth: Some([150, 32, 34]),
    post: [
        [70, 58, 50],
        [130, 116, 100],
        [188, 176, 156],
        [232, 222, 200],
        [255, 252, 240],
    ],
    ink: [20, 10, 10],
    ..PURPLE
};

const WINTER_GALA: Look = Look {
    gate: Gate::Gala,
    hall: [
        [7, 9, 26],
        [13, 20, 50],
        [23, 37, 86],
        [40, 62, 130],
        [74, 104, 180],
        [130, 162, 222],
        [200, 220, 248],
        [255, 255, 255],
    ],
    metal: &[
        [14, 24, 56],
        [44, 66, 118],
        [92, 122, 180],
        [152, 180, 226],
        [208, 224, 250],
        [255, 255, 255],
    ],
    canvas: [90, 111, 168],
    mark: [246, 250, 255],
    edge: [255, 255, 255],
    amb: [0.42, 0.44, 0.52],
    spot: [0.98, 1.0, 1.02],
    beam: [226.0, 238.0, 255.0],
    rim: [190, 214, 255],
    air: [0.94, 1.0, 1.10],
    fog: [214, 228, 252],
    haze: [60, 92, 200],
    glow: 0.62,
    cut: Cut::Scarf,
    fount: Fount::Snow,
    fall: Fall::Flakes,
    weather: Weather::Snow,
    print: Print::Flake,
    outfit: 5,
    dim: [[140, 160, 206], [98, 118, 168]],
    paper: [244, 248, 255],
    ink: [8, 12, 34],
    caps: true,
    ..PURPLE
};

impl Look {
    pub(super) fn of(mood: Mood) -> &'static Look {
        match mood {
            Mood::Purple | Mood::Emerald => &PURPLE,
            Mood::RedHot => &RED_HOT,
            Mood::IceBlue => &ICE_BLUE,
            Mood::BlackGold => &BLACK_GOLD,
            Mood::Classic => &CLASSIC,
            Mood::WinterGala => &WINTER_GALA,
        }
    }

    /// The tones of a fighter's cloth: its own colour, or black cloth whose light threads are gold.
    pub(super) fn cloth_ramp(&self, own: &[Px; 7]) -> [Px; 7] {
        if !self.gold_cloth {
            return *own;
        }
        [
            [8, 7, 9],
            [18, 15, 17],
            [34, 28, 26],
            [92, 66, 34],
            [176, 130, 58],
            mixc(own[5], [250, 206, 110], 0.4),
            [255, 240, 190],
        ]
    }
}
