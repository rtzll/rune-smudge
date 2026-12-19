use super::*;
use rune::{Env, Runtime};

fn moved(l: &Letter) -> bool {
    !l.fixed && (l.pos != l.home || l.angle != 0.)
}

#[test]
fn fast_swipe_hits_the_middle_and_preserves_surroundings() {
    let mut print = Print::new();
    stroke(
        &mut print.letters,
        Tool::Rub,
        [-210., 344.],
        [210., 344.],
        false,
    );
    assert!(
        print
            .letters
            .iter()
            .any(|l| l.home[0].abs() < 10. && moved(l))
    );
    assert!(
        print
            .letters
            .iter()
            .filter(|l| (l.home[1] - 344.).abs() > 56.)
            .all(|l| !moved(l))
    );
    let intact = print
        .letters
        .iter()
        .filter(|l| l.fixed)
        .copied()
        .collect::<Vec<_>>();
    stroke(
        &mut print.letters,
        Tool::Rub,
        [-215., 675.],
        [220., 675.],
        false,
    );
    for (now, before) in print.letters.iter().filter(|l| l.fixed).zip(intact) {
        assert_eq!(now.pos, before.pos);
        assert_eq!(now.angle, before.angle);
    }
}

#[test]
fn repair_finds_the_gap_and_the_stray() {
    let mut print = Print::new();
    let letters = &mut print.letters[..3];
    for (i, l) in letters.iter_mut().enumerate() {
        l.pos = [0., 500. + 100. * i as f32];
    }
    let gap = letters[0].home;
    letters[1].home = [200., 200.];
    letters[2].home = [200., 400.];
    stroke(letters, Tool::Mend, gap, gap, true);
    stroke(letters, Tool::Mend, [0., 600.], [0., 600.], true);
    for _ in 0..120 {
        for l in &mut *letters {
            l.step(1. / 60., false);
        }
    }
    assert!(!moved(&letters[0]));
    assert!(!moved(&letters[1]));
    assert!(moved(&letters[2]));
    assert!(letters.iter().all(|l| !l.mending));
}

#[test]
fn drag_rubs_shift_repairs_and_cap_resets() {
    let mut s = Bottle::new();
    s.print.letters.iter_mut().for_each(Letter::clean);
    let mut rt = Runtime::new(s, view, (760., 920.), Env::default());
    rt.frame(0.);
    let swipe = |rt: &mut Runtime<Bottle>, y| {
        rt.pointer_move(222., y);
        rt.pointer_down(222., y);
        rt.pointer_move(535., y);
        rt.pointer_up(535., y);
        rt.frame(0.016);
    };
    swipe(&mut rt, 344.);
    assert!(rt.state.print.letters.iter().filter(|l| moved(l)).count() > 50);
    assert!(rt.state.gesture == Gesture::Idle);
    rt.physical_input(rune::PhysicalInput::Modifiers(rune::Mods {
        shift: true,
        ..Default::default()
    }));
    swipe(&mut rt, 344.);
    assert!(rt.state.print.letters.iter().any(|l| moved(l) && l.mending));
    rt.physical_input(rune::PhysicalInput::Modifiers(Default::default()));
    swipe(&mut rt, 200.);
    assert!(
        rt.state
            .print
            .letters
            .iter()
            .any(|l| moved(l) && !l.mending)
    );
    swipe(&mut rt, 860.);
    assert!(
        rt.state
            .print
            .letters
            .iter()
            .any(|l| moved(l) && !l.mending)
    );
    rt.pointer_move(380., 860.);
    rt.pointer_down(380., 860.);
    rt.pointer_up(380., 860.);
    rt.frame(0.016);
    for l in &mut rt.state.print.letters {
        assert!(!l.step(0.016, true));
        assert!(!moved(l));
    }
}

#[test]
fn cancel_or_cross_the_cap_without_resetting() {
    let mut rt = Runtime::new(Bottle::new(), view, (760., 920.), Env::default());
    rt.frame(0.);
    rt.pointer_move(380., 860.);
    rt.pointer_down(380., 860.);
    rt.frame(0.016);
    assert!(rt.state.gesture == Gesture::Cap);
    rt.cancel_pointer();
    rt.frame(0.016);
    assert!(rt.state.gesture == Gesture::Idle);
    rt.pointer_move(380., 610.);
    rt.pointer_down(380., 610.);
    rt.pointer_move(380., 860.);
    rt.pointer_up(380., 860.);
    rt.frame(0.016);
    assert!(rt.state.gesture == Gesture::Idle);
    assert!(!rt.state.print.letters.iter().any(|l| l.mending));
}

#[test]
fn worn_pattern_is_repeatable_after_a_full_repair() {
    let mut s = Bottle::new();
    let before = s.print.letters.clone();
    stroke(
        &mut s.print.letters,
        Tool::Rub,
        [-210., 344.],
        [210., 344.],
        false,
    );
    s.restore();
    for (l, original) in s.print.letters.iter_mut().zip(before) {
        for _ in 0..120 {
            l.step(1. / 60., false);
        }
        assert!(!l.step(1. / 60., false));
        assert!(!moved(l));
        l.weather();
        assert_eq!(l.pos, original.pos);
        assert_eq!(l.angle, original.angle);
    }
}
