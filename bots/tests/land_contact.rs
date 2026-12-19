//! engine/fixtures/land-costs.md, §§6.21–22, 8.61–66, 10.22–24, 10.31.
#[path = "../examples/land_contact.rs"]
mod demo;

use cna_engine::Side;
use demo::{
    policy::{choose, Goal::*, Proposal, FLANK, FRONT, REAR},
    replay, run, Denied, Host, Setup,
    Start::*,
    OWNER,
};

#[test]
fn last_basic_point_enters_and_stops_with_an_outstanding_attack() {
    let setup = Setup::fixture(Rear);
    let (mut host, tape) = run(setup, &[Approach, Withdraw]);
    let entry = tape[0];
    assert_eq!(entry.proposal.unwrap().destination, FRONT);
    let view = entry.after;
    assert_eq!(
        (view.hex, view.spent_cp, view.remaining_cp, view.cohesion),
        (FRONT, 15, 0, 0)
    );
    assert!(view.stopped && view.attack_due && !view.engaged);
    assert_eq!(tape[1].proposal, None);
    assert_eq!(tape[1].after, view);
    let before = host;
    let leave = Proposal {
        revision: view.revision,
        destination: REAR,
    };
    assert_eq!(host.submit(OWNER, leave), Err(Denied::Stopped));
    assert_eq!(host, before);
    assert_eq!(replay(setup, &tape), Ok(host));

    let exhausted = Setup {
        prior_cp: 15,
        ..setup
    };
    let (host, tape) = run(exhausted, &[Approach]);
    assert_eq!(tape[0].proposal, None);
    assert_eq!(host, Host::new(exhausted));
}

#[test]
fn withdrawal_accepts_excess_that_approach_avoids() {
    // Fresh eligible segment starts. No bypass of intervening combat.
    for (start, spent, cohesion) in [(Contact, 17, -2), (Engaged, 19, -4)] {
        let setup = Setup::fixture(start);
        let (host, tape) = run(setup, &[Approach, Withdraw, Approach]);
        assert_eq!(tape[0].proposal, None);
        assert!(tape[0].after.attack_due);
        assert_eq!(tape[0].after.engaged, start == Engaged);
        assert_eq!(tape[1].proposal.unwrap().destination, REAR);
        let view = tape[1].after;
        assert_eq!(
            (view.hex, view.spent_cp, view.remaining_cp, view.cohesion),
            (REAR, spent, 0, cohesion)
        );
        assert!(!view.stopped && !view.attack_due && !view.engaged);
        assert_eq!(tape[2].proposal, None);
        assert_eq!(replay(setup, &tape), Ok(host));
    }
}

#[test]
fn current_seat_only_and_no_partial_payment_or_progress_on_denial() {
    let mut host = Host::new(Setup::fixture(Contact));
    let before = host;
    let order = choose(host.view(OWNER).unwrap(), Withdraw).unwrap();
    assert_eq!(host.view(Side::Axis), Err(Denied::WrongSeat));
    assert_eq!(host.submit(Side::Axis, order), Err(Denied::WrongSeat));
    // §10.24 direct transfer between controlled sites.
    assert_eq!(
        host.submit(
            OWNER,
            Proposal {
                destination: FLANK,
                ..order
            }
        ),
        Err(Denied::Invalid)
    );
    assert_eq!(host, before);
    host.submit(OWNER, order).unwrap();
    let committed = host;
    assert_eq!(host.submit(OWNER, order), Err(Denied::Stale));
    assert_eq!(host, committed);

    // §8.65 payment alone would take cohesion to −26. §6.26 then
    // prevents entry. This one-edge transaction retains neither change.
    let setup = Setup {
        cohesion: -25,
        ..Setup::fixture(Contact)
    };
    let (tired, tape) = run(setup, &[Withdraw]);
    assert_eq!(tape[0].result, Some(Err(Denied::CannotSpend)));
    assert_eq!(tired, Host::new(setup));
    assert_eq!(replay(setup, &tape), Ok(tired));
}

#[test]
fn private_strength_changes_neither_approach_nor_any_pre_entry_fact() {
    let mut outcomes = Vec::new();
    for enemy_defense in [9, 10, 20] {
        let setup = Setup {
            enemy_defense,
            ..Setup::fixture(Rear)
        };
        let before = Host::new(setup).view(OWNER).unwrap();
        let (_, tape) = run(setup, &[Approach]);
        outcomes.push((before, tape[0]));
    }
    assert_eq!(outcomes[0].0, outcomes[1].0);
    assert_eq!(outcomes[0].1.proposal, outcomes[1].1.proposal);
    assert!(!outcomes[0].1.after.stopped && !outcomes[0].1.after.attack_due);
    assert!(outcomes[1].1.after.stopped && outcomes[1].1.after.attack_due);
    assert_eq!(outcomes[1], outcomes[2]);
}

#[test]
fn replay_follows_recorded_orders_and_checks_each_outcome() {
    let setup = Setup {
        prior_cp: 10,
        ..Setup::fixture(Contact)
    };
    let (host, mut tape) = run(setup, &[Withdraw, Approach]);
    assert_eq!(tape[0].after.spent_cp, 13);
    assert_eq!(tape[1].after.spent_cp, 14);
    assert!(tape[1].after.stopped && tape[1].after.attack_due);
    // Neither replacing the goal nor choosing a different legal destination
    // requires rerunning the policy. The host accepts either adjacent site.
    tape[0].goal = Approach;
    assert_eq!(replay(setup, &tape), Ok(host));
    tape[1].proposal.as_mut().unwrap().destination = FLANK;
    assert_eq!(replay(setup, &tape), Err(Denied::Invalid));
    tape[1].after.hex = FLANK;
    assert_eq!(
        replay(setup, &tape).unwrap().view(OWNER).unwrap().hex,
        FLANK
    );
    tape[0].after.cohesion -= 1;
    assert_eq!(replay(setup, &tape), Err(Denied::Invalid));
}
