//! What each of the six moods changes: the colours, the print on the canvas, the hem of the cloth, the floor, the lamps of
//! the boards, the light, what the crowd wears and holds, what is in the air and what falls at the K.O.

use super::super::entrance::px::Px;
use crate::ring::venue::Mood;

/// What lies round the ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ground {
    Mats,
    Marble,
    Planks,
}

/// What is printed in the middle of the canvas; the double circle is always there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Print {
    Star,
    Sun,
    Snow,
    Laurel,
    Badge,
    Clover,
}

/// The lower edge of all cloth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hem {
    Tassel,
    Flame,
    Ice,
    Fringe,
    Valance,
    Scallop,
}

/// How the boards round the ring write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lamps {
    Plain,
    Neon,
    Frost,
    Bulb,
    Paint,
    Rails,
}

/// What the house lights do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Show {
    /// Two pools of light wander over the people.
    Pools,
    /// The whole hall breathes with the beat.
    Pulse,
    /// Two crossed beams.
    Beams,
    /// The spots of a mirror ball.
    Mirror,
    /// One cone from above.
    Cone,
    /// A band of light walks up the rows.
    Wave,
}

/// What some of the fans hold up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hold {
    Nothing,
    Flag,
    Scarf,
    Sparkler,
    Hat,
    Stick,
}

/// What comes down for the winner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fall {
    Paper,
    Embers,
    Flakes,
    Gold,
    Hats,
    Silver,
}

/// What is in the air all the time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Air {
    Haze,
    Embers,
    Snow,
    Gold,
    Smoke,
    Fireflies,
}

/// One mood of the arena.
#[derive(Debug)]
pub(super) struct Look {
    /// The dark behind everything, the steps' tops and fronts, their lit edges, the aisles.
    pub hall: Px,
    pub tread: Px,
    pub riser: Px,
    pub nose: Px,
    pub aisle: Px,
    /// The floor round the ring, its seams and its painted line.
    pub floor: Px,
    pub seam: Px,
    pub line: Px,
    pub ground: Ground,
    /// The canvas, the strip outside the ropes, its outer edge, and the colour it is printed in.
    pub canvas: Px,
    pub rim: Px,
    pub edge: Px,
    pub mark: Px,
    pub print: Print,
    /// How much of its fighter's colour lies on a corner of the canvas.
    pub warm: f64,
    /// The metal of every frame, and the trim of every cloth, dark to light.
    pub metal: [Px; 5],
    pub trim: [Px; 4],
    pub hem: Hem,
    /// The cloth round the ring where it is the house's own.
    pub apron: Option<Px>,
    /// The cushions of the near and the far post.
    pub pad: Px,
    /// The boards' dark lamps, and how they write.
    pub led: Px,
    pub lamps: Lamps,
    /// The house's own letters: their face, their thickness, their outer line.
    pub gold: [Px; 5],
    pub gold_side: Px,
    pub gold_line: Px,
    /// The house's own cloth.
    pub cloth: Px,
    /// The light on the ring: all round, from the spot, the colour of its beam, and the tint of the whole picture.
    pub amb: [f64; 3],
    pub spot: [f64; 3],
    pub beam: [f64; 3],
    pub tint: [f64; 3],
    /// The small lamps in the hall.
    pub lamp: Px,
    pub light: Show,
    /// The index of the crowd's outfit in the atlas.
    pub outfit: usize,
    /// The light on the crowd: its edges, all round, from the ring.
    pub folk_rim: Px,
    pub folk_amb: [f64; 3],
    pub folk_key: [f64; 3],
    pub hold: Hold,
    pub fall: Fall,
    /// The paper streamers that come down with it.
    pub streamers: Option<Px>,
    pub air: Air,
}

static PURPLE: Look = Look {
    hall: [9, 7, 17],
    tread: [50, 40, 78],
    riser: [27, 21, 48],
    nose: [126, 108, 176],
    aisle: [104, 92, 142],
    floor: [58, 48, 88],
    seam: [34, 27, 56],
    line: [150, 134, 200],
    ground: Ground::Mats,
    canvas: [108, 100, 150],
    rim: [66, 54, 102],
    edge: [226, 216, 238],
    mark: [168, 154, 214],
    print: Print::Star,
    warm: 1.0,
    metal: [
        [14, 11, 24],
        [38, 33, 58],
        [78, 70, 108],
        [142, 132, 176],
        [228, 222, 244],
    ],
    trim: [[62, 42, 30], [150, 104, 50], [236, 188, 98], [255, 240, 190]],
    hem: Hem::Tassel,
    apron: None,
    pad: [206, 196, 232],
    led: [20, 14, 34],
    lamps: Lamps::Plain,
    gold: [
        [255, 252, 238],
        [255, 240, 200],
        [255, 214, 120],
        [240, 168, 60],
        [206, 120, 40],
    ],
    gold_side: [120, 50, 40],
    gold_line: [255, 240, 206],
    cloth: [96, 70, 168],
    amb: [0.38, 0.35, 0.46],
    spot: [1.05, 1.0, 0.96],
    beam: [1.0, 0.965, 0.902],
    tint: [1.0, 1.0, 1.0],
    lamp: [255, 236, 200],
    light: Show::Pools,
    outfit: 0,
    folk_rim: [222, 206, 248],
    folk_amb: [0.74, 0.66, 0.82],
    folk_key: [0.4, 0.36, 0.34],
    hold: Hold::Nothing,
    fall: Fall::Paper,
    streamers: Some([236, 188, 98]),
    air: Air::Haze,
};

static RED_HOT: Look = Look {
    hall: [15, 4, 6],
    tread: [88, 32, 32],
    riser: [46, 14, 17],
    nose: [222, 112, 80],
    aisle: [142, 66, 54],
    floor: [92, 36, 34],
    seam: [50, 15, 17],
    line: [236, 146, 106],
    ground: Ground::Mats,
    canvas: [104, 50, 50],
    rim: [84, 22, 28],
    edge: [255, 224, 198],
    mark: [240, 150, 112],
    print: Print::Sun,
    warm: 1.0,
    metal: [[20, 7, 9], [58, 23, 24], [114, 54, 44], [196, 112, 82], [255, 216, 180]],
    trim: [[92, 24, 14], [196, 70, 24], [255, 148, 52], [255, 228, 160]],
    hem: Hem::Flame,
    apron: None,
    pad: [238, 196, 172],
    led: [32, 7, 9],
    lamps: Lamps::Neon,
    gold: [
        [255, 253, 228],
        [255, 238, 152],
        [255, 186, 64],
        [248, 110, 38],
        [200, 50, 28],
    ],
    gold_side: [104, 16, 20],
    gold_line: [255, 226, 170],
    cloth: [178, 36, 30],
    amb: [0.46, 0.31, 0.31],
    spot: [1.1, 0.97, 0.91],
    beam: [1.0, 0.831, 0.69],
    tint: [1.03, 0.97, 0.95],
    lamp: [255, 190, 110],
    light: Show::Pulse,
    outfit: 6,
    folk_rim: [255, 196, 150],
    folk_amb: [0.84, 0.62, 0.62],
    folk_key: [0.46, 0.34, 0.28],
    hold: Hold::Flag,
    fall: Fall::Embers,
    streamers: Some([255, 196, 90]),
    air: Air::Embers,
};

static ICE_BLUE: Look = Look {
    hall: [4, 8, 18],
    tread: [40, 66, 104],
    riser: [18, 32, 58],
    nose: [146, 196, 236],
    aisle: [84, 122, 164],
    floor: [42, 68, 104],
    seam: [17, 31, 56],
    line: [174, 218, 246],
    ground: Ground::Mats,
    canvas: [78, 114, 160],
    rim: [38, 68, 114],
    edge: [234, 247, 255],
    mark: [184, 220, 246],
    print: Print::Snow,
    warm: 1.0,
    metal: [
        [9, 17, 32],
        [28, 48, 80],
        [72, 106, 148],
        [150, 188, 220],
        [240, 251, 255],
    ],
    trim: [[40, 62, 94], [122, 154, 190], [208, 230, 247], [255, 255, 255]],
    hem: Hem::Ice,
    apron: None,
    pad: [196, 222, 244],
    led: [7, 16, 33],
    lamps: Lamps::Frost,
    gold: [
        [255, 255, 255],
        [226, 245, 255],
        [166, 214, 250],
        [94, 156, 224],
        [56, 104, 180],
    ],
    gold_side: [24, 46, 100],
    gold_line: [236, 248, 255],
    cloth: [44, 92, 160],
    amb: [0.31, 0.38, 0.49],
    spot: [0.97, 1.02, 1.09],
    beam: [0.831, 0.925, 1.0],
    tint: [0.97, 1.0, 1.04],
    lamp: [212, 240, 255],
    light: Show::Beams,
    outfit: 5,
    folk_rim: [206, 236, 255],
    folk_amb: [0.66, 0.74, 0.9],
    folk_key: [0.34, 0.36, 0.4],
    hold: Hold::Scarf,
    fall: Fall::Flakes,
    streamers: Some([206, 230, 250]),
    air: Air::Snow,
};

static BLACK_GOLD: Look = Look {
    hall: [7, 6, 6],
    tread: [54, 46, 37],
    riser: [25, 21, 18],
    nose: [220, 172, 88],
    aisle: [116, 92, 56],
    floor: [47, 41, 35],
    seam: [18, 15, 13],
    line: [222, 176, 92],
    ground: Ground::Marble,
    canvas: [98, 89, 82],
    rim: [146, 104, 44],
    edge: [255, 234, 172],
    mark: [212, 166, 84],
    print: Print::Laurel,
    warm: 1.0,
    metal: [
        [12, 10, 9],
        [42, 34, 24],
        [112, 84, 42],
        [210, 162, 74],
        [255, 234, 166],
    ],
    trim: [[70, 44, 14], [166, 114, 36], [238, 186, 88], [255, 245, 202]],
    hem: Hem::Fringe,
    apron: None,
    pad: [64, 57, 54],
    led: [15, 12, 10],
    lamps: Lamps::Bulb,
    gold: [
        [255, 252, 238],
        [255, 240, 200],
        [255, 214, 120],
        [240, 168, 60],
        [206, 120, 40],
    ],
    gold_side: [96, 54, 20],
    gold_line: [255, 236, 176],
    cloth: [48, 41, 38],
    amb: [0.4, 0.36, 0.31],
    spot: [1.1, 1.03, 0.9],
    beam: [1.0, 0.902, 0.69],
    tint: [1.03, 1.0, 0.94],
    lamp: [255, 224, 150],
    light: Show::Mirror,
    outfit: 3,
    folk_rim: [255, 222, 150],
    folk_amb: [0.72, 0.66, 0.62],
    folk_key: [0.44, 0.38, 0.28],
    hold: Hold::Sparkler,
    fall: Fall::Gold,
    streamers: None,
    air: Air::Gold,
};

static CLASSIC: Look = Look {
    hall: [12, 8, 7],
    tread: [80, 59, 44],
    riser: [39, 28, 22],
    nose: [212, 166, 110],
    aisle: [128, 100, 72],
    floor: [112, 76, 48],
    seam: [52, 33, 22],
    line: [222, 188, 140],
    ground: Ground::Planks,
    canvas: [158, 150, 134],
    rim: [156, 36, 40],
    edge: [252, 242, 222],
    mark: [168, 74, 70],
    print: Print::Badge,
    warm: 0.7,
    metal: [
        [26, 13, 10],
        [70, 36, 23],
        [130, 76, 42],
        [204, 146, 84],
        [252, 226, 176],
    ],
    trim: [[96, 18, 22], [180, 150, 110], [244, 230, 200], [255, 253, 244]],
    hem: Hem::Valance,
    apron: Some([176, 34, 38]),
    pad: [238, 228, 204],
    led: [104, 18, 24],
    lamps: Lamps::Paint,
    gold: [
        [255, 254, 244],
        [252, 242, 214],
        [244, 222, 174],
        [230, 188, 122],
        [200, 146, 84],
    ],
    gold_side: [140, 22, 28],
    gold_line: [255, 246, 224],
    cloth: [178, 34, 38],
    amb: [0.43, 0.38, 0.33],
    spot: [1.12, 1.03, 0.88],
    beam: [1.0, 0.878, 0.651],
    tint: [1.03, 1.0, 0.93],
    lamp: [255, 218, 150],
    light: Show::Cone,
    outfit: 4,
    folk_rim: [255, 224, 174],
    folk_amb: [0.8, 0.7, 0.62],
    folk_key: [0.44, 0.38, 0.28],
    hold: Hold::Hat,
    fall: Fall::Hats,
    streamers: Some([250, 240, 214]),
    air: Air::Smoke,
};

static EMERALD: Look = Look {
    hall: [4, 10, 9],
    tread: [28, 68, 58],
    riser: [12, 33, 29],
    nose: [146, 214, 190],
    aisle: [76, 124, 110],
    floor: [27, 64, 55],
    seam: [9, 27, 23],
    line: [182, 226, 212],
    ground: Ground::Mats,
    canvas: [78, 142, 96],
    rim: [20, 56, 49],
    edge: [232, 244, 240],
    mark: [158, 212, 194],
    print: Print::Clover,
    warm: 1.0,
    metal: [
        [7, 18, 16],
        [24, 52, 46],
        [72, 110, 102],
        [164, 198, 190],
        [242, 252, 248],
    ],
    trim: [[42, 62, 60], [128, 154, 150], [214, 230, 226], [255, 255, 255]],
    hem: Hem::Scallop,
    apron: None,
    pad: [206, 226, 218],
    led: [5, 20, 17],
    lamps: Lamps::Rails,
    gold: [
        [255, 255, 255],
        [234, 246, 242],
        [190, 218, 210],
        [120, 166, 154],
        [66, 114, 102],
    ],
    gold_side: [12, 56, 46],
    gold_line: [238, 250, 245],
    cloth: [24, 104, 80],
    amb: [0.32, 0.42, 0.38],
    spot: [0.99, 1.06, 1.0],
    beam: [0.839, 1.0, 0.925],
    tint: [0.98, 1.02, 0.99],
    lamp: [204, 255, 230],
    light: Show::Wave,
    outfit: 1,
    folk_rim: [206, 255, 232],
    folk_amb: [0.66, 0.8, 0.74],
    folk_key: [0.34, 0.4, 0.36],
    hold: Hold::Stick,
    fall: Fall::Silver,
    streamers: Some([228, 242, 238]),
    air: Air::Fireflies,
};

impl Look {
    /// The look of this arena in `mood`; a mood it does not have is Purple.
    pub(super) fn of(mood: Mood) -> &'static Look {
        match mood {
            Mood::RedHot => &RED_HOT,
            Mood::IceBlue => &ICE_BLUE,
            Mood::BlackGold => &BLACK_GOLD,
            Mood::Classic => &CLASSIC,
            Mood::Emerald => &EMERALD,
            Mood::Purple | Mood::WinterGala => &PURPLE,
        }
    }
}
