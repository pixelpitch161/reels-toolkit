//! A sample `requests.json` (format 1, `model::requests`): the top of the 11 December request sheet, with its
//! fights, kinds, counts, platforms and dates. The handles and the words are invented samples, never real
//! commenters'. The sample app, the fixtures and the guide pictures show it.

/// The sample list, in the sheet's order: most asked first, then New, Rematch and Not in app yet, newest first;
/// other ideas at the bottom.
pub const SAMPLE: &str = r#"{
  "format": 1,
  "updated": "2026-12-11T03:00:00Z",
  "requests": [
    {
      "fight": "French Horn vs Trombone",
      "kind": "Rematch",
      "people": 4,
      "asks": [
        { "platform": "YT", "handle": "@sample_lowbrass", "said": "Run it back, the horn was robbed" },
        { "platform": "TT", "handle": "@sample_slide.king", "said": "trombone again please", "pick": "Trombone" },
        { "platform": "TT", "handle": "@sample_hornet", "said": "Horn gets its revenge this time", "pick": "French Horn" },
        { "platform": "TT", "handle": "@sample_bandroom", "said": "one more round of these two" }
      ],
      "last_asked": "2026-12-08",
      "example": "Horn gets its revenge this time",
      "notes": "Made twice already."
    },
    {
      "fight": "Flute vs French Horn",
      "kind": "New",
      "people": 3,
      "asks": [
        { "platform": "IG", "handle": "@sample_piccola", "said": "flute vs horn when", "pick": "Flute" },
        { "platform": "TT", "handle": "@sample_mellow", "said": "Do flute against french horn" },
        { "platform": "TT", "handle": "@sample_marchingmom", "said": "Flute vs French Horn!!" }
      ],
      "last_asked": "2026-12-09",
      "example": "flute vs horn when",
      "notes": ""
    },
    {
      "fight": "Alto Sax vs French Horn",
      "kind": "New",
      "people": 3,
      "asks": [
        { "platform": "YT", "handle": "@sample_altoace", "said": "Alto sax vs french horn, sax wins", "pick": "Alto Sax" },
        { "platform": "IG", "handle": "@sample_reedy", "said": "can you do alto vs horn" },
        { "platform": "IG", "handle": "@sample_section4", "said": "horn vs alto sax next" }
      ],
      "last_asked": "2026-12-08",
      "example": "Alto sax vs french horn, sax wins",
      "notes": ""
    },
    {
      "fight": "Euphonium vs French Horn",
      "kind": "Rematch",
      "people": 3,
      "asks": [
        { "platform": "TT", "handle": "@sample_euphy", "said": "euph deserves a rematch", "pick": "Euphonium" },
        { "platform": "TT", "handle": "@sample_tenorclef", "said": "Euphonium vs horn again" },
        { "platform": "TT", "handle": "@sample_brasshat", "said": "rematch with the new euphonium" }
      ],
      "last_asked": "2026-12-08",
      "example": "euph deserves a rematch",
      "notes": "Made once."
    },
    {
      "fight": "Flute vs Tuba",
      "kind": "Rematch",
      "people": 3,
      "asks": [
        { "platform": "TT", "handle": "@sample_tubatime", "said": "Tuba flattens the flute this time", "pick": "Tuba" },
        { "platform": "TT", "handle": "@sample_windy", "said": "flute vs tuba part 2" },
        { "platform": "TT", "handle": "@sample_oompah", "said": "rematch the tuba one" }
      ],
      "last_asked": "2026-11-08",
      "example": "Tuba flattens the flute this time",
      "notes": "Made once."
    },
    {
      "fight": "Marimba vs Vibraphone",
      "kind": "Not in app yet",
      "people": 3,
      "asks": [
        { "platform": "IG", "handle": "@sample_mallets", "said": "marimba vs vibraphone, mallet war" },
        { "platform": "IG", "handle": "@sample_pitpercussion", "said": "add the vibraphone" },
        { "platform": "IG", "handle": "@sample_keyboardperc", "said": "vibes vs marimba please" }
      ],
      "last_asked": "2026-12-05",
      "example": "marimba vs vibraphone, mallet war",
      "notes": "Vibraphone is not in the app yet."
    },
    {
      "fight": "Marimba vs Snare Drum",
      "kind": "New",
      "people": 2,
      "asks": [
        { "platform": "YT", "handle": "@sample_drumline", "said": "snare vs marimba", "pick": "Snare Drum" },
        { "platform": "TT", "handle": "@sample_rudiments", "said": "Marimba against the snare drum" }
      ],
      "last_asked": "2026-12-11",
      "example": "snare vs marimba",
      "notes": ""
    },
    {
      "fight": "Bari Sax vs Bass Sax",
      "kind": "New",
      "people": 2,
      "asks": [
        { "platform": "IG", "handle": "@sample_lowreed", "said": "bari vs bass sax" },
        { "platform": "TT", "handle": "@sample_honk", "said": "Bass sax vs bari sax who wins" }
      ],
      "last_asked": "2026-12-11",
      "example": "bari vs bass sax",
      "notes": ""
    },
    {
      "fight": "Alto Sax vs Clarinet",
      "kind": "New",
      "people": 2,
      "asks": [
        { "platform": "IG", "handle": "@sample_licorice", "said": "clarinet vs alto sax", "pick": "Clarinet" },
        { "platform": "TT", "handle": "@sample_altoace2", "said": "Alto vs clarinet" }
      ],
      "last_asked": "2026-12-08",
      "example": "clarinet vs alto sax",
      "notes": ""
    },
    {
      "fight": "Bari Sax vs Sousaphone",
      "kind": "New",
      "people": 2,
      "asks": [
        { "platform": "TT", "handle": "@sample_sousa", "said": "sousaphone vs bari sax" },
        { "platform": "TT", "handle": "@sample_lowend", "said": "Bari sax against the sousaphone" }
      ],
      "last_asked": "2026-12-08",
      "example": "sousaphone vs bari sax",
      "notes": ""
    },
    {
      "fight": "Bari Sax vs Trumpet",
      "kind": "New",
      "people": 2,
      "asks": [
        { "platform": "IG", "handle": "@sample_highc", "said": "trumpet vs bari", "pick": "Trumpet" },
        { "platform": "TT", "handle": "@sample_barione", "said": "Bari sax vs trumpet" }
      ],
      "last_asked": "2026-12-07",
      "example": "trumpet vs bari",
      "notes": ""
    },
    {
      "fight": "Cornet vs Trumpet",
      "kind": "New",
      "people": 2,
      "asks": [
        { "platform": "TT", "handle": "@sample_cornetto", "said": "cornet vs trumpet, the cousins" },
        { "platform": "TT", "handle": "@sample_valves", "said": "Trumpet vs cornet!" }
      ],
      "last_asked": "2026-12-04",
      "example": "cornet vs trumpet, the cousins",
      "notes": ""
    },
    {
      "fight": "Everyone vs the band director",
      "kind": "Other idea",
      "people": 3,
      "asks": [
        { "platform": "IG", "handle": "@sample_firstchair", "said": "every instrument vs the band director" },
        { "platform": "TT", "handle": "@sample_podium", "said": "boss fight: the director" },
        { "platform": "TT", "handle": "@sample_tutti", "said": "all of them vs the conductor" }
      ],
      "last_asked": "2026-12-08",
      "example": "every instrument vs the band director",
      "notes": "Not a one-on-one fight."
    }
  ]
}"#;
