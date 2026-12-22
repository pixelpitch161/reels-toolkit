//! The hull log (`bf_picture::hull::log_calls`, `take_log`, `logged`) while the episode draws: each thread keeps
//! its own frame's calls. With FLUTE's and TROMBONE's looks the only hull is the ring's spot beam, one a frame.

use std::sync::Arc;

use bf_content::build_picture;
use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_picture::hull;
use bf_picture::ring::Picture;
use bf_testdata::reference;

fn picture() -> Picture {
    let ff = FightFile::parse(include_str!("../../../fights/flute_vs_trombone.toml")).expect("the episode");
    let rec = Recording::read(&reference("fights/flute_vs_trombone/ep392.bfrec")).expect("ep392");
    build_picture(Arc::new(rec), &ff).expect("the picture")
}

#[test]
fn the_log_is_the_drawing_threads_own() {
    let pic = picture();
    // off: nothing is kept
    hull::log_calls(false);
    let _ = pic.frame(900);
    assert!(hull::take_log().is_empty());
    // two frames on two threads at once, each logging: each thread holds its own frame's one call
    let (a, b) = std::thread::scope(|s| {
        let one = s.spawn(|| {
            hull::log_calls(true);
            let _ = pic.frame(300);
            let calls = hull::take_log();
            hull::log_calls(false);
            calls
        });
        let two = s.spawn(|| {
            hull::log_calls(true);
            let _ = pic.frame(1200);
            let calls = hull::take_log();
            hull::log_calls(false);
            calls
        });
        (one.join().expect("thread one"), two.join().expect("thread two"))
    });
    assert_eq!((a.len(), b.len()), (1, 1));
    let (_, alone_a) = hull::logged(|| pic.frame(300));
    let (_, alone_b) = hull::logged(|| pic.frame(1200));
    assert_eq!((a, b), (alone_a, alone_b));
    // a thread that never turned its log on keeps nothing, while another thread logs
    std::thread::scope(|s| {
        s.spawn(|| {
            hull::log_calls(true);
            let other = s.spawn(|| {
                let _ = pic.frame(600);
                hull::take_log()
            });
            assert!(other.join().expect("the other thread").is_empty());
            assert!(hull::take_log().is_empty(), "nothing was drawn on this thread");
            hull::log_calls(false);
        });
    });
}
