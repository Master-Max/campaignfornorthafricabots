//! §§8.51–56, 9, 10, 19.44, 48–49 and 52.42. Host controls and
//! owner projections for engine/fixtures/frontier-reaction.md.
use super::*;
use cna_engine::{
    libyan_supply,
    opening_move::reply::continuation::frontier::arrival::response::{
        Choice::{Declare, Hold, IxTrack},
        Crossing,
        Declaration::*,
        Detachment::{BothPay, IxOnly, OwnerOnly, Unresolved as UnresolvedPayer},
        Event, Foot,
    },
};
use demo::{
    handoff::response_host::{Findings, Response, FUNDED},
    response::Goal::{Announce, Withdraw},
};

const BOTH_PAY: Findings = Findings {
    assault: Crossing::BorderOnly,
    detachment: BothPay,
    foot: Foot::Barred,
    no_others: true,
    clear: true,
};

fn prepared<'a>(
    opening: &'a Opening,
    f: &'a Facts,
    manifest: libyan_supply::Facts,
    issue: Issue,
    load: Load,
) -> Combat<'a> {
    settle(
        opening
            .open_funded(f, manifest, issue, load, Commonwealth)
            .unwrap(),
    )
}

fn paid<'h, 'a>(combat: &'h Combat<'a>) -> Approach<'h, 'a> {
    let mut host = open(combat, BORDER);
    let order = act(host.seat(Commonwealth).unwrap(), ARMED)
        .unwrap()
        .unwrap();
    assert_eq!(host.settle(&host.save(), clear(order)), Ok(ReactionPending));
    host
}

fn replay(host: &mut Response<'_, '_>) {
    let saved = host.save();
    host.restore(&saved).unwrap();
    assert_eq!(host.save().events, saved.events);
}

#[test]
fn paid_ix_departure_changes_only_the_authorized_ledgers_and_public_front() {
    let opening = deploy(SPLIT);
    let f = loads(35);
    for (payer, issue, load, leader, declaration, parent_cp) in [
        (BothPay, Issue::Screen, Retain, Rnf, AgainstVi, 1),
        (IxOnly, Issue::ThirdRegiment, AntiArmor, Rha, Omit, 0),
    ] {
        let combat = prepared(&opening, &f, FUNDED, issue, load);
        let approach = paid(&combat);
        let cw = approach.view(Commonwealth);
        let stock = cw.ammunition.unwrap().clone();
        let units = cw.board.commonwealth.unwrap().clone();
        let answers = cw.answers.to_vec();
        let mut counters = cw.board.counters;
        let trigger = approach.reaction().unwrap();
        let stayed = trigger.adjacent_vi.is_some();
        let mut ix = trigger.attached_ix.clone();
        assert_eq!(ix.attached_to, Some(trigger.division.name));
        assert_eq!(ix.formation, Some("Trvli/LTC"));
        let mut italian = approach.view(Axis).italian.unwrap();
        assert_eq!(italian.tank_fuel, [1; 9]);
        assert_eq!(italian.cargo.water, [0, 9]);
        assert!(italian.water_distributed);
        let mut host = approach
            .into_response(Findings {
                detachment: payer,
                ..BOTH_PAY
            })
            .unwrap();
        replay(&mut host);
        let announcement = host.act(Commonwealth, Announce(AgainstVi)).unwrap();
        assert_eq!(announcement.key.leader, leader);
        assert_eq!(announcement.choice, Declare(declaration));
        assert_eq!(
            host.view(Axis).announcement,
            (declaration != Omit).then_some(declaration)
        );
        replay(&mut host);
        host.review().unwrap();
        replay(&mut host);
        assert_eq!(host.settle(), Err(Error::WrongWindow));
        let order = host.act(Axis, Withdraw { reserve_cp: 23 }).unwrap();
        assert_eq!(order.choice, IxTrack);
        assert_eq!(order.key.declaration, Some(declaration));
        assert!(host.handoff().is_none());
        assert_eq!(host.view(Axis).live.italian, Some(italian));
        assert_eq!(host.view(Commonwealth).live.board.counters, counters);
        replay(&mut host);
        host.settle().unwrap();
        assert_eq!(host.settle(), Err(Error::WrongWindow));
        replay(&mut host);

        let cw = host.view(Commonwealth);
        let axis = host.view(Axis);
        assert!(cw.resumed && axis.resumed);
        assert!(cw.live.board.axis.is_none() && cw.live.italian.is_none() && cw.accounts.is_none());
        assert!(axis.live.board.commonwealth.is_none() && axis.live.ammunition.is_none());
        assert!(axis.live.answers.is_empty() && axis.live.own_dump.is_none());
        assert_eq!(cw.live.board.commonwealth, Some(&units));
        assert_eq!(cw.live.ammunition, Some(&stock));
        assert_eq!(cw.live.answers, answers);
        assert!(answers.iter().any(|a| a.projects));
        assert_eq!(units.hex(leader), Some("C3820"));
        assert_eq!(
            units.hex(if leader == Rnf { Rha } else { Rnf }),
            Some("C3821")
        );
        assert_eq!(units.unit(leader).allowance.spent_half_cp(), 6);
        counters.push(cna_engine::opening_move::reply::Counter {
            front: ix.front().unwrap().into(),
            hex: "C3919".into(),
        });
        assert_eq!(axis.live.board.counters, counters);
        assert_eq!(cw.live.board.counters, counters);

        let accounts = axis.accounts.unwrap();
        assert!(accounts.parent_stopped);
        assert_eq!(accounts.ix.spent_half_cp(), 4);
        assert_eq!(accounts.division.spent_half_cp(), parent_cp * 2);
        assert_eq!(accounts.stage.half_bp(), 4);
        assert_eq!(accounts.stage.mobile(), 9);
        assert_eq!(accounts.fuel_spent, 9);
        italian.tank_fuel = [0; 9];
        assert_eq!(axis.live.italian, Some(italian));
        ix.placement = Placement::Hex("C3919");
        ix.attached_to = None;
        let own = axis.live.board.axis.unwrap();
        assert!(own.state.roster.contains(&ix));
        let hand = host.handoff().unwrap();
        assert_eq!(hand.accounts, accounts);
        assert_eq!(hand.italian, italian);
        assert_eq!(hand.axis, own.state);
        assert_eq!(Some(hand.vi), own.foot);
        assert_eq!(
            hand.vi.allowance.spent_half_cp(),
            if stayed { 0 } else { 2 }
        );
        assert_eq!(hand.declaration, declaration);
        assert_eq!(hand.vi_pinned, declaration == AgainstVi);
        assert!(hand.mandatory_stop && hand.control.division_projects);
        assert!(!hand.control.ix_attached && !hand.control.reverse_control);
        assert_eq!(hand.control.stacking, if stayed { 6 } else { 5 });
        assert_eq!(hand.clock.view(), cw.live.board.clock);
        assert_eq!(hand.clock.view().cycle, Some(2));
        assert_eq!(
            hand.clock.view().required,
            Required::Host(Work::Movement { reacting: Axis })
        );
    }
}

#[test]
fn strict_timing_and_a_voluntary_hold_publish_the_same_result() {
    let opening = deploy(SPLIT);
    let f = loads(35);
    let combat = prepared(&opening, &f, FUNDED, Issue::Screen, Retain);
    let mut hold = paid(&combat).into_response(BOTH_PAY).unwrap();
    let mut strict = paid(&combat)
        .into_response(Findings {
            detachment: OwnerOnly,
            ..BOTH_PAY
        })
        .unwrap();
    for host in [&mut hold, &mut strict] {
        assert_eq!(
            host.act(Commonwealth, Announce(AgainstDivision))
                .unwrap()
                .choice,
            Declare(AgainstDivision)
        );
        host.review().unwrap();
        replay(host);
    }
    assert_eq!(hold.view(Commonwealth), strict.view(Commonwealth));
    assert_eq!(strict.act(Axis, Withdraw { reserve_cp: 0 }), Err(Reject));
    assert_eq!(
        hold.act(Axis, Withdraw { reserve_cp: 24 }).unwrap().choice,
        Hold
    );
    assert_eq!(hold.view(Commonwealth), strict.view(Commonwealth));
    for host in [&mut hold, &mut strict] {
        host.settle().unwrap();
        replay(host);
        let hand = host.handoff().unwrap();
        assert!(hand.control.ix_attached && !hand.vi_pinned);
        assert_eq!(hand.italian, combat.division_supply(Axis).unwrap());
        assert!(!hand.accounts.parent_stopped);
        assert_eq!(hand.accounts.stage.half_bp(), 0);
        assert_eq!(hand.accounts.ix.spent_half_cp(), 0);
        assert_eq!(hand.accounts.division.spent_half_cp(), 0);
    }
    assert_ne!(hold.save().events, strict.save().events);
    assert_eq!(hold.view(Commonwealth), strict.view(Commonwealth));
}

#[test]
fn unresolved_entry_or_response_never_grants_an_axis_choice_or_charges_a_move() {
    let opening = deploy(SPLIT);
    let f = loads(35);
    let combat = prepared(&opening, &f, FUNDED, Issue::Screen, Retain);
    let mut uncertain = open(
        &combat,
        Terrain {
            projection: Projection::Unknown,
            ..BORDER
        },
    );
    let order = act(uncertain.seat(Commonwealth).unwrap(), ARMED)
        .unwrap()
        .unwrap();
    assert_eq!(
        uncertain.settle(&uncertain.save(), clear(order)),
        Ok(Unresolved)
    );
    assert!(matches!(
        uncertain.into_response(BOTH_PAY),
        Err(Error::WrongWindow)
    ));

    let mut tanks_only = STATIONARY;
    tanks_only.users.tanks = 9;
    for (manifest, findings) in [
        (
            STATIONARY,
            Findings {
                detachment: IxOnly,
                ..BOTH_PAY
            },
        ),
        (tanks_only, BOTH_PAY),
        (
            FUNDED,
            Findings {
                clear: false,
                ..BOTH_PAY
            },
        ),
        (
            FUNDED,
            Findings {
                no_others: false,
                ..BOTH_PAY
            },
        ),
        (
            FUNDED,
            Findings {
                foot: Foot::StackedMayReact,
                ..BOTH_PAY
            },
        ),
        (
            FUNDED,
            Findings {
                foot: Foot::Unresolved,
                ..BOTH_PAY
            },
        ),
        (
            FUNDED,
            Findings {
                detachment: UnresolvedPayer,
                ..BOTH_PAY
            },
        ),
    ] {
        let other = prepared(&opening, &f, manifest, Issue::Screen, Retain);
        let mut host = paid(&other).into_response(findings).unwrap();
        let mut control = paid(&combat).into_response(BOTH_PAY).unwrap();
        for h in [&mut host, &mut control] {
            assert_eq!(
                h.act(Commonwealth, Announce(Omit)).unwrap().choice,
                Declare(Omit)
            );
        }
        control.review().unwrap();
        assert_eq!(host.review(), Err(Error::Unconfirmed));
        assert_eq!(host.act(Axis, Withdraw { reserve_cp: 0 }), Err(Reject));
        assert_eq!(host.settle(), Err(Error::WrongWindow));
        replay(&mut host);
        assert!(host.handoff().is_none());
        assert_eq!(host.view(Commonwealth), control.view(Commonwealth));
        assert_eq!(host.view(Axis).live.italian, other.division_supply(Axis));
        assert_eq!(host.view(Axis).accounts.unwrap().fuel_spent, 0);
    }
}

#[test]
fn bind_the_payer_before_decisions_and_replay_only_this_branch_and_prefix() {
    let opening = deploy(SPLIT);
    let f = loads(35);
    let combat = prepared(&opening, &f, FUNDED, Issue::Screen, Retain);
    let mut host = paid(&combat).into_response(BOTH_PAY).unwrap();
    let mut sibling = paid(&combat).into_response(BOTH_PAY).unwrap();
    let mut alternative = paid(&combat)
        .into_response(Findings {
            detachment: IxOnly,
            ..BOTH_PAY
        })
        .unwrap();
    let start = host.save();
    assert_eq!(host.restore(&sibling.save()), Err(Error::ReplayMismatch));
    let mut swapped = start.clone();
    swapped.evidence.detachment = IxOnly;
    assert_eq!(host.restore(&swapped), Err(Error::ReplayMismatch));
    assert_eq!(host.review(), Err(Error::WrongWindow));
    assert_eq!(host.act(Axis, Announce(AgainstVi)), Err(Reject));
    assert_eq!(
        host.act(Commonwealth, Withdraw { reserve_cp: 0 }),
        Err(Reject)
    );
    host.restore(&start).unwrap();

    let mut orders = vec![];
    for (h, reserve_cp) in [(&mut host, 23), (&mut sibling, 24), (&mut alternative, 23)] {
        let declare = h.act(Commonwealth, Announce(Omit)).unwrap();
        assert_eq!(declare.choice, Declare(Omit));
        assert_eq!(h.act(Commonwealth, Announce(AgainstVi)), Err(Reject));
        assert_eq!(h.act(Axis, Withdraw { reserve_cp: 0 }), Err(Reject));
        replay(h);
        h.review().unwrap();
        assert_eq!(h.review(), Err(Error::WrongWindow));
        assert_eq!(h.act(Axis, Announce(Omit)), Err(Reject));
        orders.push(h.act(Axis, Withdraw { reserve_cp }).unwrap());
        assert_eq!(h.act(Axis, Withdraw { reserve_cp: 24 }), Err(Reject));
        replay(h);
        h.settle().unwrap();
        replay(h);
    }
    assert_eq!(orders[0], orders[2]); // keys alone cannot bind the CP ruling
    assert_eq!(orders[0].key, orders[1].key);
    assert_eq!(orders[1].choice, Hold);
    assert_eq!(host.view(Commonwealth), alternative.view(Commonwealth));
    assert_ne!(host.view(Axis), alternative.view(Axis));
    assert_eq!(host.restore(&start), Err(Error::ReplayMismatch));
    let end = host.save();
    for edit in 0..11 {
        let mut changed = end.clone();
        match edit {
            0 => changed.paid.prefix.commands.clear(),
            1 => changed.paid.prefix.combat.position.prefix.physical = None,
            2 => changed.paid.clearance.as_mut().unwrap().traffic = false,
            3 => changed.rulings.assault = Crossing::Unknown,
            4 => changed.evidence.axis_revision += 1,
            5 => changed.events[2] = Event::Ordered(Commonwealth, orders[0]),
            6 => changed.events = sibling.save().events,
            7 => changed.events = alternative.save().events,
            8 => {
                changed.evidence.detachment = IxOnly;
                changed.events = alternative.save().events;
            }
            9 => {
                let mut stale = orders[0];
                stale.key.occupancy_revision += 1;
                changed.events[2] = Event::Ordered(Axis, stale);
            }
            _ => {
                changed.events.pop();
            }
        }
        assert_eq!(host.restore(&changed), Err(Error::ReplayMismatch));
        host.restore(&end).unwrap();
    }
    assert!(!host.handoff().unwrap().control.ix_attached);
    assert_eq!(
        host.view(Axis).accounts.unwrap().division.spent_half_cp(),
        2
    );
}

#[test]
fn private_fuel_changes_feasibility_but_only_an_announcement_crosses_sides() {
    let opening = deploy(SPLIT);
    let high = loads(35);
    let low = loads(28);
    let mut tanks_only = STATIONARY;
    tanks_only.users.tanks = 9;
    let rich = prepared(&opening, &high, tanks_only, Issue::Screen, Retain);
    let poor = prepared(&opening, &low, tanks_only, Issue::Screen, Retain);
    let facts = Findings {
        detachment: IxOnly,
        ..BOTH_PAY
    };
    let mut omit = paid(&rich).into_response(facts).unwrap();
    let mut dry = paid(&poor).into_response(facts).unwrap();
    let mut commit = paid(&rich).into_response(facts).unwrap();
    assert_ne!(omit.view(Commonwealth), dry.view(Commonwealth));
    assert_eq!(omit.view(Axis), dry.view(Axis));
    assert_eq!(
        omit.act(Commonwealth, Announce(Omit)).unwrap().choice,
        Declare(Omit)
    );
    assert_eq!(
        dry.act(Commonwealth, Announce(AgainstVi)).unwrap().choice,
        Declare(Omit)
    );
    assert_eq!(
        commit
            .act(Commonwealth, Announce(AgainstVi))
            .unwrap()
            .choice,
        Declare(AgainstVi)
    );
    replay(&mut omit);
    assert_eq!(omit.view(Axis), dry.view(Axis));
    assert_eq!(omit.view(Axis).announcement, None);
    assert_eq!(commit.view(Axis).announcement, Some(AgainstVi));
    for h in [&mut omit, &mut dry, &mut commit] {
        h.review().unwrap();
        assert_eq!(
            h.act(Axis, Withdraw { reserve_cp: 0 }).unwrap().choice,
            IxTrack
        );
        h.settle().unwrap();
        replay(h);
        assert_eq!(h.view(Axis).accounts.unwrap().division.spent_half_cp(), 0);
    }
    assert_eq!(omit.view(Axis), dry.view(Axis));
    assert!(!omit.handoff().unwrap().vi_pinned);
    assert!(commit.handoff().unwrap().vi_pinned);
}
