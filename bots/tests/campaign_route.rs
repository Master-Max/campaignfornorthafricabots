#[path = "../examples/campaign_route.rs"]
mod demo;

use cna_engine::{
    allowance::Action,
    campaign_route::{Error, Reject, Setup, Source},
    full_clock::{Required, Work},
    Side::{Axis, Commonwealth},
};
use demo::{
    opening,
    policy::{choose, Status},
    practice, replay, setup, Journal,
};

fn checked(inputs: Setup, goal: &str) -> Journal {
    let start = opening();
    assert!(matches!(
        start.view().required,
        Required::Host(Work::Movement { .. })
    ));
    assert_eq!(start.view().actor(), Some(Commonwealth));
    let saved = practice(start, inputs.clone(), Commonwealth, goal).unwrap();
    assert_eq!(
        replay(start, inputs.clone(), Commonwealth, &saved).unwrap(),
        saved
    );
    if let Some(Ok(receipt)) = &saved.outcome {
        assert_eq!(saved.clock.view().required, Required::Joint(Work::Position));
        assert_eq!(saved.after, receipt.after);
        assert_eq!(saved.after.revision, start.view().revision + 2);
        assert!(saved.after.closed);
        assert_eq!(choose(&saved.after, start.view().date, "C4120"), None);
    } else {
        assert_eq!(saved.clock, start);
        assert_eq!(saved.after.unit, inputs.unit);
        assert_eq!(saved.after.stock, inputs.stock);
        assert_eq!(saved.after.revision, start.view().revision);
        assert!(!saved.after.closed);
        assert_eq!(saved.after.repair, None);
        assert_eq!(saved.position(), None);
    }
    saved
}

#[test]
fn one_source_for_the_longest_affordable_prefix() {
    // §8.37 Road, Track, Clear, Track, Track. The last Track takes
    // movement from 4½ CP to 5½, crossing the §49.13 group boundary.
    let partial = checked(setup(2, 2), "C3718");
    let order = partial.order.as_ref().unwrap();
    assert_eq!(order.path, ["C4120", "C4020", "C4019", "C3919", "C3818"]);
    assert_eq!(order.source, Source::Onboard);
    let receipt = partial.outcome.as_ref().unwrap().as_ref().unwrap();
    assert_eq!(
        (receipt.cost.half_cp, receipt.cost.half_bp, receipt.spent_fp),
        (9, 17, 2)
    );
    assert_eq!(partial.after.unit.onboard, 0);
    assert_eq!(partial.after.stock, setup(2, 2).stock);
    assert_eq!(
        partial.position(),
        Some(Status::Mobile { usable_half_cp: 21 })
    );
    assert_eq!(partial.after.repair, None);

    let full = checked(setup(2, 5), "C3718");
    let order = full.order.as_ref().unwrap();
    assert_eq!(
        order.path,
        ["C4120", "C4020", "C4019", "C3919", "C3818", "C3718"]
    );
    assert_eq!(order.source, Source::External("01".into()));
    let receipt = full.outcome.as_ref().unwrap().as_ref().unwrap();
    assert_eq!(
        (receipt.cost.half_cp, receipt.cost.half_bp, receipt.spent_fp),
        (11, 21, 4)
    );
    assert_eq!(full.after.unit.onboard, 2);
    let stock = full.after.stock.as_ref().unwrap();
    assert_eq!((stock.hex.as_str(), stock.points), ("C4120", 1));
    assert_eq!(full.after.unit.allowance.remaining_half_cp(), 19);
    assert_eq!(full.after.usable_half_cp(), 0);
    let Some(Status::Broken(marker)) = full.position() else {
        panic!("missing §21.42 marker")
    };
    assert_eq!(marker.marker_id, "007");
    assert_eq!(marker.location, "C3718");
    assert_eq!(marker.broken_toe_points, 1);
}

#[test]
fn actual_cp_and_goal_change_the_order_without_charging_prior_spending() {
    let mut limited = setup(6, 5);
    limited.unit.allowance = limited
        .unit
        .allowance
        .spend_barrage(true)
        .unwrap()
        .spend(Action::Assault, 10)
        .unwrap();
    let short = checked(limited, "C3918");
    assert_eq!(
        short.order.unwrap().path,
        ["C4120", "C4020", "C4019", "C3919"]
    );
    assert_eq!(short.after.usable_half_cp(), 3);
    assert_eq!(short.after.unit.onboard, 4);

    let mut road = setup(6, 5);
    road.dice = None;
    road.stock = None;
    let stop = checked(road, "C4020");
    assert_eq!(stop.order.unwrap().path, ["C4120", "C4020"]);
    assert_eq!(stop.after.unit.onboard, 4);
    assert_eq!(stop.after.unit.tank.cumulative_half_bp, 1);
    assert_eq!(stop.after.usable_half_cp(), 29);

    // Neither disputed C3920 exit is priced. The longer reviewed
    // approach via C3919 is possible without asking about clearance.
    let detour = checked(setup(6, 0), "C3920");
    assert_eq!(
        detour.order.unwrap().path,
        ["C4120", "C4020", "C4019", "C3919", "C3920"]
    );
}

#[test]
fn abstention_is_a_recorded_decision_and_never_seals_movement() {
    let mut exhausted = setup(6, 0);
    for _ in 0..3 {
        exhausted.unit.allowance = exhausted.unit.allowance.spend_barrage(true).unwrap();
    }
    for (inputs, goal) in [
        (setup(1, 1), "C3718"),
        (setup(6, 5), "C4120"),
        (setup(6, 5), "C3921"),
        (exhausted, "C4020"),
    ] {
        let saved = checked(inputs.clone(), goal);
        assert_eq!(saved.order, None);
        assert_eq!(saved.outcome, None);
        let mut altered = saved.clone();
        altered.after.unit.onboard += 1;
        assert_eq!(
            replay(opening(), inputs, Commonwealth, &altered),
            Err(Error::ReplayMismatch)
        );
    }
}

#[test]
fn generic_denial_ends_the_attempt_without_probing_an_alternative() {
    let inputs = setup(6, 5);
    let successful = checked(inputs.clone(), "C3718");
    let mut occupied = inputs.clone();
    occupied.window.occupancy.retain(|hex| hex != "C4020");
    let mut traffic = inputs.clone();
    traffic.window.traffic.clear();
    let mut unavailable = inputs.clone();
    unavailable.dice = None;
    let mut denied_view = None;
    for hidden in [occupied, traffic, unavailable] {
        let saved = checked(hidden, "C3718");
        assert_eq!(saved.order, successful.order);
        assert_eq!(saved.outcome, Some(Err(Reject)));
        assert_eq!(denied_view.get_or_insert(saved.after.clone()), &saved.after);
        assert_eq!(
            replay(opening(), inputs.clone(), Commonwealth, &saved),
            Err(Error::ReplayMismatch)
        );
    }
    assert_eq!(
        practice(opening(), inputs, Axis, "C3718"),
        Err(Error::WrongWindow)
    );
}

#[test]
fn concealed_draws_can_change_mobility_but_never_the_decision() {
    let inputs = setup(6, 5);
    let broken = checked(inputs.clone(), "C3718");
    let mut low = inputs.clone();
    low.dice = Some([1, 1]);
    let mobile = checked(low, "C3718");
    assert_eq!(mobile.order, broken.order);
    assert_eq!(
        mobile.position(),
        Some(Status::Mobile { usable_half_cp: 19 })
    );
    assert_eq!(mobile.after.repair, None);
    assert_eq!(mobile.after.unit.onboard, 2);
    assert_eq!(mobile.after.stock, inputs.stock);

    // The seat cannot distinguish two different non-breaking rolls.
    let mut other = inputs;
    other.dice = Some([5, 5]);
    let same = checked(other.clone(), "C3718");
    assert_eq!(same.order, mobile.order);
    assert_eq!(same.outcome, mobile.outcome);
    assert_eq!(same.after, mobile.after);
    assert_eq!(
        replay(opening(), other, Commonwealth, &mobile),
        Err(Error::ReplayMismatch)
    );
}

#[test]
fn replay_binds_the_recorded_order_including_denial_and_abstention() {
    let inputs = setup(6, 5);
    let mut saved = checked(inputs.clone(), "C3718");
    saved.order.as_mut().unwrap().source = Source::External("01".into());
    assert_eq!(
        replay(opening(), inputs.clone(), Commonwealth, &saved),
        Err(Error::ReplayMismatch)
    );

    let mut blocked = inputs;
    blocked.window.traffic.clear();
    let mut denied = checked(blocked.clone(), "C3718");
    let mut abstained = checked(blocked.clone(), "C4120");
    std::mem::swap(&mut denied.order, &mut abstained.order);
    for changed in [denied, abstained] {
        assert_eq!(
            replay(opening(), blocked.clone(), Commonwealth, &changed),
            Err(Error::ReplayMismatch)
        );
    }
}
