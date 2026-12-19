use super::*;

const FIRST: [[u8; 2]; 2] = [[6, 5], [2, 3]];
const SECOND: [[u8; 2]; 2] = [[2, 6], [3, 6]];

fn order(g: &mut Engagement, side: Side, action: Action) {
    let mut seat = g.seat(side);
    seat.submit(seat.view().revision, action).unwrap();
}

fn reject(g: &mut Engagement, side: Side, action: Action) {
    let before = g.clone();
    let mut seat = g.seat(side);
    assert!(seat.submit(seat.view().revision, action).is_err());
    assert_eq!(g, &before);
}

fn balances(g: &mut Engagement, side: Side, cp: u32, ammo: u32, fuel: u32, toe: u8) {
    let f = g.seat(side).view().own;
    let s = f.supply.unwrap().unit;
    assert_eq!((s.ammo, s.fuel, f.gun.toe), (ammo, fuel, toe));
    for b in [f.foot, f.gun] {
        assert_eq!(b.allowance.spent_half_cp(), cp * 2);
        assert!(!b.pinned);
    }
}

fn position(g: &mut Engagement, sides: [Side; 2]) {
    let before = g.seat(sides[1]).view();
    assert_eq!(before.prompt, Prompt::Forward);
    assert!(before.targets.is_empty() && !before.forward);
    order(g, sides[0], Action::Forward);
    assert_eq!(g.seat(sides[1]).view(), before);
    reject(g, sides[0], Action::Forward);
    order(g, sides[1], Action::Forward);
}

fn gun(view: &View) -> Target {
    assert_eq!(view.prompt, Prompt::Plot);
    assert!(view.forward && view.own_plot.is_none() && view.announcements.is_none());
    assert_eq!(view.targets.len(), 2);
    let gun = Target {
        hex: view.enemy_hex,
        class: Class::Gun,
        number: "1",
    };
    assert!(view.targets.contains(&gun));
    gun
}

fn commit(g: &mut Engagement, sides: [Side; 2]) -> [u16; 2] {
    position(g, sides);
    let before = g.seat(sides[1]).view();
    let target = gun(&g.seat(sides[0]).view());
    reject(
        g,
        sides[0],
        Action::Plot(Target {
            class: Class::Infantry,
            ..target
        }),
    );
    reject(
        g,
        sides[0],
        Action::Plot(Target {
            number: "2",
            ..target
        }),
    );
    order(g, sides[0], Action::Plot(target));
    assert_eq!(g.seat(sides[1]).view(), before);
    assert_eq!(g.seat(sides[0]).view().own_plot, Some(target));
    reject(g, sides[0], Action::Plot(target));
    assert_eq!(g.draw(before.revision, FIRST), Err(Reject::OutsideWindow));
    order(g, sides[1], Action::Plot(gun(&before)));
    let pair = g.seat(Axis).view().announcements.unwrap();
    assert_eq!(g.seat(Commonwealth).view().announcements, Some(pair));
    pair.map(|shot| shot.actual_points)
}

#[test]
fn clear_contact_two_live_windows_and_paid_handover() {
    let mut g = Engagement::practice();
    assert_eq!(g.seat(Axis).view().enemy_control, None);
    reject(&mut g, Commonwealth, Action::Move("B1222"));
    reject(&mut g, Axis, Action::Move("B1221"));
    order(&mut g, Axis, Action::Move("B1220"));
    assert_eq!(g.seat(Axis).view().enemy_control, Some(true));
    assert_eq!(g.seat(Commonwealth).view().enemy_control, None);
    balances(&mut g, Axis, 2, 8, 3, 6);
    balances(&mut g, Commonwealth, 0, 8, 4, 6);
    for to in ["B1219", "B1121", "B1221"] {
        reject(&mut g, Axis, Action::Move(to));
    }
    reject(&mut g, Axis, Action::Finish);
    assert_eq!(commit(&mut g, [Axis, Commonwealth]), [11, 11]);
    balances(&mut g, Axis, 2, 8, 3, 6);
    let first = g.clock().revision();
    g.draw(first, FIRST).unwrap();
    let result = g.settlements()[0];
    assert!(result.held_off);
    assert_eq!(
        result.shots.map(|s| (s.column, s.lost, s.pinned)),
        [(Some(11), 2, false), (Some(11), 1, false)]
    );
    balances(&mut g, Axis, 7, 4, 3, 5);
    balances(&mut g, Commonwealth, 3, 6, 4, 4);
    reject(&mut g, Commonwealth, Action::Repeat);
    order(&mut g, Axis, Action::Repeat);
    assert_eq!(g.clock().cycle(), Some(2));
    balances(&mut g, Axis, 7, 4, 3, 5);
    assert_eq!(commit(&mut g, [Commonwealth, Axis]), [9, 7]);
    assert_eq!(g.draw(first, FIRST), Err(Reject::Stale));
    g.draw(g.clock().revision(), SECOND).unwrap();
    let result = g.settlements()[1];
    assert!(result.held_off);
    assert_eq!(
        result.shots.map(|s| (s.column, s.lost)),
        [(Some(9), 0), (Some(7), 0)]
    );
    balances(&mut g, Axis, 12, 0, 3, 5);
    balances(&mut g, Commonwealth, 6, 4, 4, 4);
    assert_eq!(g.seat(Axis).view().own.foot.allowance.cohesion(), -2);
    reject(&mut g, Axis, Action::Repeat);
    order(&mut g, Axis, Action::Finish);
    let b = g.seat(Commonwealth).view();
    assert_eq!(
        (b.phasing, b.enemy_control, b.cycle),
        (Some(Commonwealth), Some(true), Some(1))
    );
    reject(&mut g, Commonwealth, Action::Move("B1121"));
    reject(&mut g, Commonwealth, Action::Move("B1220"));
    order(&mut g, Commonwealth, Action::Move("B1222"));
    balances(&mut g, Commonwealth, 10, 4, 3, 4);
    balances(&mut g, Axis, 12, 0, 3, 5);
    reject(&mut g, Commonwealth, Action::Repeat);
    order(&mut g, Commonwealth, Action::Finish);
    assert_eq!(g.clock().stage(), Some(Stage::Second));
    assert_eq!(g.clock().required(), Required::ChooseOrder(Axis));
    balances(&mut g, Axis, 0, 0, 3, 5);
    balances(&mut g, Commonwealth, 0, 4, 3, 4);
    for (side, hex) in [(Axis, "B1220"), (Commonwealth, "B1222")] {
        let v = g.seat(side).view();
        assert_eq!(
            (v.prompt, v.own.hex, v.own.foot.allowance.stage()),
            (Prompt::Done, hex, 2)
        );
    }
    assert_eq!(g.seat(Axis).view().own.foot.allowance.cohesion(), -2);
    assert_eq!(Engagement::replay(g.events()), Ok(g));
}

#[test]
fn bad_second_roll_preserves_both_disclosures_and_reservations() {
    let mut g = Engagement::practice();
    order(&mut g, Axis, Action::Move("B1220"));
    commit(&mut g, [Commonwealth, Axis]);
    let frozen = g.clone();
    let revision = g.clock().revision();
    for bad in [[[0, 1], [6, 5]], [[6, 5], [2, 7]]] {
        assert_eq!(g.draw(revision, bad), Err(Reject::InvalidDraw));
        assert_eq!(g, frozen);
        for side in [Axis, Commonwealth] {
            let target = g.seat(side).view().own_plot.unwrap();
            reject(&mut g, side, Action::Plot(target));
            reject(&mut g, side, Action::Forward);
        }
    }
    assert_eq!(Engagement::replay(g.events()), Ok(frozen));
    g.draw(revision, FIRST).unwrap();
    assert_eq!(g.draw(revision, FIRST), Err(Reject::Stale));
    balances(&mut g, Axis, 7, 4, 3, 5);
    order(&mut g, Axis, Action::Finish);
    order(&mut g, Commonwealth, Action::Move("B1222"));
    balances(&mut g, Commonwealth, 7, 6, 3, 4);
    assert_eq!(Engagement::replay(g.events()), Ok(g));
}

#[test]
fn side_bound_dice_survive_reverse_commit_order_and_stale_plot() {
    let run = |sides| {
        let mut g = Engagement::practice();
        order(&mut g, Axis, Action::Move("B1220"));
        commit(&mut g, sides);
        let old = g.seat(Axis).view();
        g.draw(old.revision, [[1, 1], [6, 5]]).unwrap();
        order(&mut g, Axis, Action::Repeat);
        position(&mut g, sides);
        let before = g.clone();
        assert_eq!(
            g.seat(Axis)
                .submit(old.revision, Action::Plot(old.own_plot.unwrap())),
            Err(Reject::Stale)
        );
        assert_eq!(before, g);
        for side in sides {
            let target = gun(&g.seat(side).view());
            order(&mut g, side, Action::Plot(target));
        }
        assert_eq!(
            g.seat(Axis)
                .view()
                .announcements
                .unwrap()
                .map(|s| s.actual_points),
            [7, 11]
        );
        g.draw(g.clock().revision(), SECOND).unwrap();
        (g.forces, g.settlements, g.clock)
    };
    assert_eq!(run([Axis, Commonwealth]), run([Commonwealth, Axis]));
}

#[test]
fn short_ammo_prevents_opening_and_empty_fuel_prevents_entry() {
    for (i, ammo) in [(0, 3), (1, 1)] {
        let mut g = Engagement::practice();
        g.forces[i].supply.as_mut().unwrap().unit.ammo = ammo;
        order(&mut g, Axis, Action::Move("B1220"));
        order(&mut g, Axis, Action::Forward);
        reject(&mut g, Commonwealth, Action::Forward);
        assert!(g.settlements().is_empty());
    }
    let mut g = Engagement::practice();
    g.forces[0].supply.as_mut().unwrap().unit.fuel = 0;
    reject(&mut g, Axis, Action::Move("B1220"));
}

#[test]
fn reverse_chart_order_uses_the_same_pre_loss_announcements() {
    use crate::fire::{lookup, Cover};
    let mut g = Engagement::practice();
    order(&mut g, Axis, Action::Move("B1220"));
    for (window, dice) in [FIRST, SECOND].into_iter().enumerate() {
        if window == 1 {
            order(&mut g, Axis, Action::Repeat);
        }
        commit(&mut g, [Axis, Commonwealth]);
        let announced = g.seat(Axis).view().announcements.unwrap();
        let mut survivors = g.forces.each_ref().map(|f| f.gun.toe);
        let [b, a] = [1, 0].map(|i| lookup(announced[i], Cover::Clear, dice[i]).unwrap());
        survivors[0] -= b.lost;
        survivors[1] -= a.lost;
        g.draw(g.clock().revision(), dice).unwrap();
        assert_eq!(g.settlements()[window].shots, [a, b]);
        assert_eq!(g.forces.each_ref().map(|f| f.gun.toe), survivors);
    }
}
