//! What a show is told of its turn, in words ([`told`]): the bench's `--told`, for whoever is about to write one and
//! wants to know what flies, when it leaves and lands, and what it hits.

use std::sync::{Arc, Mutex, PoisonError};

use bf_barfight::Match;
use bf_barfight::page::{PAGE_H, PAGE_W};
use bf_content::build_bar_picture_with;
use bf_core::fightfile::FightFile;
use bf_picture::config::FPS;
use bf_picture::page::strike::geom::P;
use bf_picture::page::strike::{Act, Fx, On, Show, Shows, Size, Strike, Wear};

/// A show that draws nothing and writes down what it is told.
static TELLS: Show = Show {
    ordinary: Act::new(tell),
    lv2: Act::new(tell),
    lv3: Act::new(tell),
    low: Act::new(tell),
    wears: None,
};

/// What the last frame's [`TELLS`] wrote down.
static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// What the show of the turn `k` of the match `m`, played from the fight file `ff`, is told on the one: a line for each
/// thing, its times in beats from the one, its lengths in balls.
///
/// # Errors
/// If the match cannot be drawn.
pub fn told(m: &Arc<Match>, ff: &FightFile, k: usize) -> Result<Vec<String>, String> {
    let pic = build_bar_picture_with(Arc::clone(m), ff, FPS, Shows([&TELLS, &TELLS])).map_err(|e| e.to_string())?;
    let mut lines = LINES.lock().unwrap_or_else(PoisonError::into_inner);
    lines.clear();
    drop(lines);
    pic.strikes_alone(m.turns[k].t_one, (PAGE_W / 2.0, PAGE_H / 2.0, 0.5));
    lines = LINES.lock().unwrap_or_else(PoisonError::into_inner);
    Ok(std::mem::take(&mut *lines))
}

fn tell(_: &mut Fx, s: &Strike) {
    let at = |p: P| format!("({:.1}, {:.1})", p.0, p.1);
    // (when something so many seconds old began)
    let when = |age: f64| format!("{:.2}", s.b - age / s.beat + 0.0);
    let mut out = vec![format!(
        "me: ball {} at {}, looking {:.2}; a beat is {:.2} s; {} foes and {} mates stand (me among them)",
        s.who,
        at(s.me),
        s.way,
        s.beat,
        s.foes.len(),
        s.mates.len(),
    )];
    out.push(match s.aim {
        Some(aim) => format!("aim: {}", at(aim)),
        None => format!("aim: none, it goes to {}", at(s.to)),
    });
    if s.reach > 0.0 {
        out.push(format!("reach: {:.1} round where it lands", s.reach));
    }
    for shot in &s.shots {
        out.push(format!(
            "shot {}: leaves {} at {}, lands on {} at {}, {:.1} balls on",
            shot.i,
            if shot.from_hit { "a hit" } else { "me" },
            when(shot.gone),
            match shot.on {
                On::Ball => "a ball",
                On::Dome => "a dome",
                On::Note => "a note",
                On::Page => "the bare page",
            },
            when(shot.age),
            shot.len,
        ));
    }
    for b in &s.blows {
        let size = match b.size {
            Size::Small => "small",
            Size::Middle => "middle",
            Size::Big => "big",
        };
        let from = if b.above {
            "from above".to_string()
        } else {
            format!("driving it {:.2}", b.way)
        };
        let mut line = format!(
            "blow {}: on ball {} at {} at {} (eighth {}), {from}, {size}",
            b.i,
            b.ball,
            at(b.at),
            when(b.age),
            b.slot
        );
        for (is, word) in [
            (b.popped && !b.knocked, ", pops it"),
            (b.knocked, ", knocks it away, mat and all (it is gone from there)"),
            (b.shell, ", bursts its glass (it goes on in the next one)"),
            (b.shielded, ", its dome takes it"),
            (b.friendly, ", one of its own"),
        ] {
            line.push_str(if is { word } else { "" });
        }
        out.push(line);
    }
    for m in &s.marks {
        out.push(format!("mark: {}, {:.1} round, from {}", at(m.at), m.r, when(m.age)));
    }
    for g in &s.given {
        let what = match g.what {
            Wear::Shield => "a dome",
            Wear::Frozen => "ice",
            Wear::Weak => "a weaker next shot",
            Wear::Left => "a charge that goes off later",
            Wear::Healed => "HP back",
        };
        out.push(format!("given: {what} to ball {} at {}", g.ball, when(g.age)));
    }
    for w in &s.walls {
        out.push(format!("wall: at {}, {:.1} round, from {}", at(w.at), w.r, when(w.age)));
    }
    (LINES.lock().unwrap_or_else(PoisonError::into_inner)).extend(out);
}
