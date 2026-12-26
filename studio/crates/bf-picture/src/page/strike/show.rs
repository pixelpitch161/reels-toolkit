//! A fighter's show ([`Show`]): how its four attacks are drawn, and which show draws which turn.

use bf_barfight::kit::Level;
use bf_barfight::world::StatusKind;
use bf_barfight::{HitKind, Match, Play};

use super::fx::{Fx, Pose};
use super::hit::{self, Hit};
use super::scene::{self, Kept, Strike, Worn};
use super::{Eye, LAST, signs};
use crate::page::camera::{Wants, Wish};
use crate::page::{Draw, camera, hops};

use super::fx::Struck;
use super::geom::seg;

/// How one of a fighter's attacks is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Act {
    /// Draws the turn: called for every frame of it, from its aim to half a beat past its end.
    draw: Option<fn(&mut Fx, &Strike)>,
    /// Draws what it leaves on the page: called for every frame from the one to the end of the match.
    marks: Option<fn(&mut Fx, &Strike)>,
    /// How its hits look.
    hit: Hit,
    /// Whether what it bites out of the page is burnt: the paper scorched round it, embers along its rim.
    burns: bool,
    /// Draws what the balls it hit keep of it to the end of the match.
    keeps: Option<fn(&mut Fx, &Kept)>,
    /// What it wants of the camera besides its blows.
    wish: Option<Wish>,
}

impl Act {
    /// Not drawn by a show yet: the page draws it by its form, as it did before there were shows.
    pub const OLD: Act = Act {
        draw: None,
        marks: None,
        hit: Hit::FULL,
        burns: true,
        keeps: None,
        wish: None,
    };

    /// An attack drawn by `draw`, its hits the shared ones, its mark (a special's) today's.
    pub const fn new(draw: fn(&mut Fx, &Strike)) -> Act {
        Act {
            draw: Some(draw),
            marks: None,
            hit: Hit::FULL,
            burns: true,
            keeps: None,
            wish: None,
        }
    }

    /// The mark it leaves on the page is drawn by `marks`, in place of today's: paint and stains on the paper
    /// ([`Fx::paper`], [`Fx::stain`]), nothing in the air and no light, for it is drawn to the end of the match.
    pub const fn marks(mut self, marks: fn(&mut Fx, &Strike)) -> Act {
        self.marks = Some(marks);
        self
    }

    /// Its hits look as `hit` says.
    pub const fn hit(mut self, hit: Hit) -> Act {
        self.hit = hit;
        self
    }

    /// It burns nothing: the notes it goes through are cut, with no scorch on the paper and no embers along the cut (a wire,
    /// a blade, water).
    pub const fn cold(mut self) -> Act {
        self.burns = false;
        self
    }

    /// Every ball it hits keeps something of it, drawn by `keeps` ([`Kept`]): a medal, a hat, small and at the ball's rim, for
    /// it is there to the end of the match. Of all the acts of a show the one that hit a ball last draws all it has.
    pub const fn keeps(mut self, keeps: fn(&mut Fx, &Kept)) -> Act {
        self.keeps = Some(keeps);
        self
    }

    /// The camera has what `wants` names in its picture from the beat `from` to the beat `to` (0 is the one), where its blows
    /// leave it the time: a second act that plays away from the ball it struck, which nobody would see else.
    pub const fn camera(mut self, wants: Wants, from: f64, to: f64) -> Act {
        self.wish = Some(Wish { wants, from, to });
        self
    }

    /// What it wants of the camera.
    pub fn wish(&self) -> Option<Wish> {
        self.wish
    }

    /// Whether a show draws it.
    pub fn drawn(&self) -> bool {
        self.draw.is_some()
    }
}

/// How a fighter's attacks are drawn: its ordinary one and its three specials.
#[derive(Clone, Copy, Debug)]
pub struct Show {
    pub ordinary: Act,
    pub lv2: Act,
    pub lv3: Act,
    pub low: Act,
    /// Draws what its attacks leave on a ball (a dome, ice, a charge) for as long as it lasts and as it ends, in place
    /// of today's: called for every frame of it.
    pub wears: Option<fn(&mut Fx, &Worn)>,
}

impl Show {
    /// A show nobody has written yet: all four attacks as they were.
    pub const STUB: Show = Show {
        ordinary: Act::OLD,
        lv2: Act::OLD,
        lv3: Act::OLD,
        low: Act::OLD,
        wears: None,
    };

    /// The act of the special of the level `level`, or of the ordinary attack.
    pub fn act(&self, level: Option<Level>) -> &Act {
        match level {
            None => &self.ordinary,
            Some(Level::Lv2) => &self.lv2,
            Some(Level::Lv3) => &self.lv3,
            Some(Level::Low) => &self.low,
        }
    }

    /// Whether it draws nothing at all.
    pub fn blank(&self) -> bool {
        self.wears.is_none()
            && [&self.ordinary, &self.lv2, &self.lv3, &self.low]
                .iter()
                .all(|a| !a.drawn() && a.marks.is_none())
    }
}

/// The two sides' shows, side A's first.
#[derive(Clone, Copy, Debug)]
pub struct Shows(pub [&'static Show; 2]);

impl Shows {
    /// Both sides drawn as they were before there were shows.
    pub const NONE: Shows = Shows([&Show::STUB, &Show::STUB]);
}

/// The same shows: the very same two.
impl PartialEq for Shows {
    fn eq(&self, other: &Shows) -> bool {
        (self.0.iter().zip(other.0)).all(|(a, b)| std::ptr::eq(*a, b))
    }
}

/// The show that draws the turn `k` of the match `m` and the level of the special in it: its fighter's own; for a
/// special that fires the enemy's last one back (IDENTITY CRISIS), the enemy's, at the level it copied.
pub(crate) fn show_of(shows: Shows, m: &Match, k: usize) -> Option<(&'static Show, Option<Level>)> {
    let turn = &m.turns[k];
    let side = turn.side.index();
    match &turn.play {
        Play::Shot => Some((shows.0[side], None)),
        Play::Special { .. } => m.fired(k).map(|f| (shows.0[f.of.index()], Some(f.special.level))),
        Play::Lost | Play::Over => None,
    }
}

/// A turn whose show draws what it left on balls: which it is, the level it was fired at, what draws it, and how many
/// things were in the air once its act was drawn.
type Leaves = (usize, Option<Level>, fn(&mut Fx, &Worn), usize);

/// Whether the show of the turn `k` of the frame `d`'s match draws what the turn leaves on balls itself.
pub(super) fn wears(d: &Draw, k: usize) -> bool {
    show_of(d.pic.art.shows, d.m(), k).is_some_and(|(show, level)| show.wears.is_some() && show.act(level).drawn())
}

/// The act that plays along where the turn `k` of the match `m` fires the enemy's last special back: the copying special's
/// own, which goes over the enemy's (a disguise for the time it plays the enemy), and its level.
fn copier(shows: Shows, m: &Match, k: usize) -> Option<(&'static Act, Level)> {
    let turn = &m.turns[k];
    let Play::Special { level, .. } = &turn.play else {
        return None;
    };
    m.fired(k).filter(|f| f.of != turn.side)?;
    Some((shows.0[turn.side.index()].act(Some(*level)), *level))
}

/// Everything the shows of the picture draw in the frame `d`, which the video has at its time `now`, the page's lamp
/// hanging over the page point `lamp`, and the shared blow of every hit, also of a turn no show draws.
pub(crate) fn gather(d: &Draw, now: f64, lamp: (f64, f64)) -> Struck {
    let shows = d.pic.art.shows;
    let m = d.m();
    let u = scene::unit(d);
    let (ox, oy) = camera::to_screen(d.view, 0.0, 0.0);
    let eye = Eye { rp: u * d.z(), ox, oy };
    let mut fx = Fx::new(eye, (lamp.0 / u, lamp.1 / u));
    let beat = d.bar() / 4.0;
    keepsakes(&mut fx, d, now, u, false);
    // the turns whose show draws what they left on balls, each with how much was in the air once its act was drawn
    let mut leaves = Vec::new();
    for (k, turn) in m.turns.iter().enumerate().take_while(|(_, turn)| turn.t_aim <= d.p) {
        let Some((show, level)) = show_of(shows, m, k) else {
            continue;
        };
        let act = show.act(level);
        let b = (d.p - turn.t_one) / beat;
        signs::aims(&mut fx, d, k, now, u);
        let live = act.draw.filter(|_| b < LAST);
        let marks = act.marks.filter(|_| b >= 0.0);
        if act.drawn() {
            fx.out.turns.push(k);
            // (HP coming back is part of the turn, nothing a ball wears after it)
            let given = |what| matches!(what, StatusKind::Healed(_) | StatusKind::Returned(_));
            let healed = (turn.status.iter()).filter(|st| given(st.what));
            fx.out.worn.extend(healed.map(|st| (st.ball, st.t)));
            if b >= 0.0 {
                // (its target ring has done its work: on the one the hit has the place to itself)
                fx.out.unringed.push(k);
            }
        }
        if act.marks.is_some() {
            fx.out.marks.push(k);
        }
        if !act.burns {
            fx.out.cold.push(k);
        }
        for (i, (at, way, age)) in hops::torn(d, k).into_iter().enumerate() {
            let seed = m.seed ^ (k as u64 * 6961 + i as u64 * 83 + 5);
            hit::tears(&mut fx, (at.0 / u, at.1 / u), way, age, &act.hit, seed);
        }
        let posed = fx.out.poses.len();
        // (a blow plays to its end, also past the turn's; a shot that a note takes lands within the bar)
        let blows = now >= turn.t_one && now < turn.t_one + d.bar() + hit::LASTS_S;
        if (live.is_some() || marks.is_some() || blows)
            && let Some(s) = scene::strike(d, now, k, level, u)
        {
            (fx.solid, fx.turn) = (1.0, k);
            if let Some(marks) = marks {
                marks(&mut fx, &s);
            }
            if let Some(draw) = live {
                // what is solid is gone by the end of the turn's stay; later where what it left goes off just then
                let goes = if scene::leaves_a_blow(m, k) { 4.25 } else { 4.0 };
                fx.solid = 1.0 - seg(s.b, goes, LAST);
                draw(&mut fx, &s);
                fx.solid = 1.0;
            }
            for b in &s.blows {
                hit::land(&mut fx, &s, b, &act.hit);
            }
            for shot in &s.shots {
                hit::blocked(&mut fx, &s, shot, &act.hit);
            }
        }
        // who fires the enemy's special back plays its own act over it
        if let Some((own, level)) = copier(shows, m, k)
            && own.drawn()
            && (b < LAST || own.marks.is_some())
            && let Some(s) = scene::strike(d, now, k, Some(level), u)
        {
            (fx.solid, fx.turn) = (1.0, k);
            if let Some(marks) = own.marks.filter(|_| b >= 0.0) {
                marks(&mut fx, &s);
            }
            if let Some(draw) = own.draw.filter(|_| b < LAST) {
                fx.solid = 1.0 - seg(s.b, 4.0, LAST);
                draw(&mut fx, &s);
                fx.solid = 1.0;
            }
        }
        // what it left on balls: it goes off with the shared hit, turns later
        if b > 0.0 && turn.status.iter().any(|st| st.t <= d.p) {
            let late = scene::late(d, now, k, u);
            if late.iter().any(|b| b.landed() && b.now < hit::LASTS_S)
                && let Some(s) = scene::strike(d, now, k, level, u)
            {
                for b in &late {
                    hit::land(&mut fx, &s, b, &act.hit);
                }
            }
        }
        // (a ball that the turn knocks to another place is out of its act's hands from then on)
        let away = |ball: usize| {
            let slid = d.pic.scene.lives.slid(ball, now);
            (turn.knocks.iter()).any(|knock| knock.ball == ball && slid.is_some_and(|s| s.t >= knock.t))
        };
        let poses = fx.out.poses.split_off(posed);
        (fx.out.poses).extend(poses.into_iter().filter(|(ball, _)| !away(*ball)));
        if let Some(wears) = show.wears.filter(|_| act.drawn()) {
            leaves.push((k, level, wears, fx.out.air.len()));
        }
    }
    wear(&mut fx, d, now, u, &leaves);
    keepsakes(&mut fx, d, now, u, true);
    fx.done(u)
}

/// A ball that an act draws smaller than this share of its size is gone from the page for as long: what it wears goes
/// with it.
const GONE: f64 = 0.2;

/// What the turns `leaves` left on balls (each: which turn, the level it was fired at, what draws it, and how much was in
/// the air once its act was drawn), drawn into `fx` once every act has said where its balls are: it goes with a ball that
/// is carried off, and is not there while the ball is swallowed. In the air it lies over its own turn's act and under
/// those of the turns after it.
fn wear(fx: &mut Fx, d: &Draw, now: f64, u: f64, leaves: &[Leaves]) {
    if leaves.is_empty() {
        return;
    }
    let poses: Vec<Option<Pose>> = (0..d.m().balls.len()).map(|ball| fx.out.pose(ball)).collect();
    let mut acts = std::mem::take(&mut fx.out.air).into_iter();
    let (mut air, mut taken) = (Vec::new(), 0);
    for &(k, level, wears, upto) in leaves {
        air.extend(acts.by_ref().take(upto - taken));
        taken = upto;
        (fx.solid, fx.turn) = (1.0, k);
        for (mut w, t0) in scene::worn(d, now, k, level, u) {
            fx.out.worn.push((w.ball, t0));
            let pose = poses[w.ball].unwrap_or(Pose::REST);
            if pose.size >= GONE {
                w.at = (w.at.0 + pose.off.0, w.at.1 + pose.off.1);
                wears(fx, &w);
            }
        }
        air.append(&mut fx.out.air);
    }
    air.extend(acts);
    fx.out.air = air;
}

/// What the balls keep of the shows' hits ([`Act::keeps`]), each on its ball as that stands in this frame. Those the turn
/// that is on hits or moves (`struck`) come last of all, when its show has moved them, those of the ball that shoots under
/// all that its act puts on it; the others first, under all that flies over them.
fn keepsakes(fx: &mut Fx, d: &Draw, now: f64, u: f64, struck: bool) {
    let m = d.m();
    let shows = d.pic.art.shows;
    let on = m.turns.iter().rev().find(|turn| turn.t_aim <= d.p);
    let moved =
        |ball: usize| on.is_some_and(|turn| turn.ball == Some(ball) || turn.hits.iter().any(|h| h.ball == ball));
    for ball in (0..m.balls.len()).filter(|&ball| moved(ball) == struck) {
        let mut had = Vec::new();
        let mut draws = None;
        for (k, turn) in m.turns.iter().enumerate().take_while(|(_, turn)| turn.t_one <= d.p) {
            let Some((level, keeps)) =
                show_of(shows, m, k).and_then(|(show, level)| Some((level, show.act(level).keeps?)))
            else {
                continue;
            };
            let hit = (turn.hits.iter()).find(|h| h.ball == ball && h.from_turn == turn.n && !h.shielded && h.t <= d.p);
            if let Some(hit) = hit.filter(|h| h.kind == HitKind::Own) {
                had.push((level, d.p - hit.t));
                draws = Some(keeps);
            }
        }
        if let Some(keeps) = draws
            && let Some(kept) = scene::kept(d, now, &fx.out, ball, had, u)
        {
            fx.solid = 1.0;
            let shoots = on.is_some_and(|turn| turn.ball == Some(ball));
            let over = if shoots {
                std::mem::take(&mut fx.out.air)
            } else {
                Vec::new()
            };
            keeps(fx, &kept);
            fx.out.air.extend(over);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nothing(_: &mut Fx, _: &Strike) {}

    #[test]
    fn a_stub_draws_nothing() {
        assert!(Show::STUB.blank());
        let one = Show {
            low: Act::new(nothing),
            ..Show::STUB
        };
        assert!(!one.blank());
        assert!(one.act(Some(Level::Low)).drawn() && !one.act(None).drawn());
        assert_eq!(Shows::NONE, Shows::NONE);
    }
}
