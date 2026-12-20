//! fixtures/opening-water.md. Use the funded, authenticated stage fixture
//! verbatim. No injected positions, dry flags, clock or balance.
use super::super::{self as stage, *};
use super::{
    Aresca, Carrier::*, Distribution, Effect, Facts, Group, Issue, Local, Order, Recipient, Replay,
};
use Decision::{Retreated, Stayed};
use Parent::{Rha, Rnf};
use Work::*;
// The existing stage fixture is private to its sibling tests. Reuse the
// same source without changing its visibility or copying its setup.
#[allow(clippy::duplicate_mod)]
#[path = "../tests/fixture.rs"]
mod fixture;
use super::super::super::Action::Hold;
use fixture::{Case, Run};
use italy::Access::{AttachedOnly, SameHex};

fn facts() -> Facts {
    Facts {
        complete: true,
        axis_access: SameHex,
        commonwealth_access: SameHex,
        rnf_active: false,
        rha_active: false,
        division: italy::Users {
            tanks: 0,
            artillery: 0,
            hq_guns: 0,
            light: 0,
            medium: 0,
        },
        aresca: Aresca {
            reading: Reading::RetainXxi,
            water: Local::CertifiedEmpty,
            battalion: 0,
            hq: false,
            medium: 0,
            heavy: 0,
        },
    }
}

fn start<'s>(r: &Run<'s>, first: Side, order: [Segment; 7]) -> (Stage<'s>, FullClock) {
    use stage::{Action::*, Certification as C, Clearance as Q};
    let mut host = r.open();
    let mut clock = r.clock;
    loop {
        let v = clock.view();
        let sign = |host: &mut Stage<'_>, clock: &mut FullClock, c| {
            host.certify(clock, v.revision, c, true).unwrap()
        };
        let act = |host: &mut Stage<'_>, clock: &mut FullClock, action| {
            host.seat(clock, v.actor().unwrap())
                .unwrap()
                .submit(stage::Order {
                    revision: v.revision,
                    action,
                })
                .unwrap()
        };
        match v.required {
            Required::Joint(Water) => return (host, clock),
            Required::Joint(w) => {
                for side in [Axis, Commonwealth] {
                    sign(&mut host, &mut clock, C::Work(Input::Seal(side, w)));
                }
            }
            Required::Host(StageEnd) => sign(&mut host, &mut clock, C::Close),
            Required::Host(Weather) => sign(
                &mut host,
                &mut clock,
                C::Weather {
                    reading: weather::Reading::Clarification063,
                    dice: [1, 1],
                },
            ),
            Required::ChooseCycle(_) => act(&mut host, &mut clock, Finish),
            Required::ChooseOrder(_) => act(
                &mut host,
                &mut clock,
                if first == Axis { First } else { Second },
            ),
            Required::ArrangeOrganization => sign(&mut host, &mut clock, C::Arrange(order)),
            Required::Host(w) => {
                let (q, a) = match w {
                    RetreatBeforeAssault => (Q::Retreat, DeclineRetreat),
                    TruckConvoy => (
                        Q::Convoy {
                            forward_replacements_accounted: true,
                        },
                        DeclineConvoy,
                    ),
                    Towing => (Q::Tow, DeclineTow),
                    Maintenance => (Q::Maintenance, DeclineMaintenance),
                    PatrolEligibilityAndPatrol => {
                        (Q::Patrol(Patrol::NoCombatAnywhere), DeclinePatrol)
                    }
                    _ => {
                        sign(&mut host, &mut clock, C::Work(Input::Complete(w)));
                        continue;
                    }
                };
                sign(&mut host, &mut clock, C::Clear(q));
                act(&mut host, &mut clock, a);
            }
            _ => panic!(),
        }
    }
}

fn prior<'a, 's>(r: &'a Run<'s>, stage: &'a Stage<'_>) -> stage::Replay<'a, 's> {
    stage::Replay {
        handover: r.replay(),
        archive: r.archive(),
        commands: stage.commands(),
        terminal: &stage.clock,
    }
}

fn replay<'a, 's>(r: &'a Run<'s>, host: &'a Distribution<'_>) -> Replay<'a, 's> {
    Replay {
        stage: prior(r, host.original()),
        facts: host.facts(),
        commands: host.commands(),
        terminal: &host.clock,
    }
}

fn order(host: &mut Distribution<'_>, clock: &mut FullClock, side: Side, issues: Vec<Issue>) {
    let revision = clock.view().revision;
    let mut seat = host.seat(clock, side).unwrap();
    let command = Order { revision, issues };
    seat.submit(command.clone()).unwrap();
    assert_eq!(seat.submit(command), Err(Reject));
    assert!(host.seat(clock, side).is_none());
}

fn reject(host: &mut Distribution<'_>, clock: &mut FullClock, side: Side, issues: Vec<Issue>) {
    let revision = clock.view().revision;
    let before = *clock;
    let book = host.view(clock, side).unwrap().book.clone();
    let count = host.commands().len();
    assert_eq!(
        host.seat(clock, side)
            .unwrap()
            .submit(Order { revision, issues }),
        Err(Reject)
    );
    assert_eq!(before, *clock);
    assert_eq!(host.commands().len(), count);
    assert_eq!(*host.view(clock, side).unwrap().book, book);
}

const RNF: Issue = Issue {
    from: LightTwo(Rha),
    to: Recipient::Rnf,
    points: 1,
};
const VI: Issue = Issue {
    from: DivisionLightTwo,
    to: Recipient::Libyan("VI/3L"),
    points: 1,
};
const LOCAL: Issue = Issue {
    from: ArescaMediumOne,
    ..VI
};

fn five() -> Vec<Issue> {
    italy::INFANTRY
        .into_iter()
        .filter(|&name| name != "VI/3L")
        .map(|name| Issue {
            to: Recipient::Libyan(name),
            ..VI
        })
        .collect()
}

#[test]
fn private_idle_or_active_same_actual_two_both_orders_and_partial_replay() {
    let case = Case::new();
    for (first, movers, location) in [
        (Axis, &[][..], "C3821"),
        (Commonwealth, &[Rnf, Rha], "C3720"),
    ] {
        let run = case.run(Stayed, movers, Hold, false);
        let (stage, start_clock) = start(&run, first, Segment::PRINTED);
        for active in [false, true] {
            let mut clock = start_clock;
            let f = Facts {
                rnf_active: active,
                rha_active: active,
                ..facts()
            };
            let mut host = Distribution::open(&stage, &prior(&run, &stage), f).unwrap();
            let b = host.seat(&mut clock, Commonwealth).unwrap();
            let v = b.view();
            assert!(v.opening.axis.is_none());
            assert_eq!(v.clock.first, Some(first));
            assert_eq!(v.book.loads[0].hex, location);
            assert_eq!(v.book.loads[0].aboard, 2);
            assert_eq!(
                v.book.claims.iter().map(|c| c.demand).sum::<u32>(),
                if active { 17 } else { 1 }
            );
            reject(&mut host, &mut clock, Commonwealth, vec![RNF, RNF]);
            reject(&mut host, &mut clock, Commonwealth, vec![VI]);
            let guns = Issue {
                to: Recipient::Vehicles(Group::RhaGuns),
                points: 2,
                ..RNF
            };
            reject(&mut host, &mut clock, Commonwealth, vec![RNF, guns]);
            let mut issues = vec![RNF];
            if active {
                issues.push(Issue { points: 1, ..guns });
            }
            let independent = Distribution::open(&stage, &prior(&run, &stage), facts()).unwrap();
            order(&mut host, &mut clock, Commonwealth, issues);
            assert_eq!(
                host.view(&clock, Axis),
                independent.view(&start_clock, Axis)
            );
            assert_eq!(replay(&run, &host).recover(&host).unwrap(), host);
            order(&mut host, &mut clock, Axis, five());
            let book = host.view(&clock, Commonwealth).unwrap().book;
            assert_eq!(book.loads[0].aboard, 1);
            assert_eq!(book.loads[0].free(), u32::from(!active));
            if active {
                assert_eq!(
                    book.claims.last().unwrap().effect,
                    Effect::Vehicles {
                        reserved: 1,
                        short: 5
                    }
                );
            }
            assert_eq!(
                book.claims[0].effect,
                Effect::Infantry {
                    dry_stages: 0,
                    toe: 3
                }
            );
        }
    }
}

#[test]
fn split_or_parent_only_blocks_direct_issue() {
    let case = Case::new();
    for (movers, access) in [
        (&[Rha][..], SameHex),
        (&[Rnf], SameHex),
        (&[], AttachedOnly),
    ] {
        let run = case.run(Stayed, movers, Hold, false);
        let (stage, mut clock) = start(&run, Axis, Segment::PRINTED);
        let mut host = Distribution::open(
            &stage,
            &prior(&run, &stage),
            Facts {
                commonwealth_access: access,
                ..facts()
            },
        )
        .unwrap();
        reject(&mut host, &mut clock, Commonwealth, vec![RNF]);
        order(&mut host, &mut clock, Axis, vec![]);
        order(&mut host, &mut clock, Commonwealth, vec![]);
        let book = host.view(&clock, Commonwealth).unwrap().book;
        assert_eq!(book.loads[0].free(), 2);
        assert_eq!(
            book.claims[0].effect,
            Effect::Infantry {
                dry_stages: 1,
                toe: 3
            }
        );
    }
}

fn quiet(host: &mut Distribution<'_>, clock: &mut FullClock, side: Side, work: Work) {
    let revision = clock.view().revision;
    host.certify(clock, revision, side, work, true).unwrap();
}

#[test]
fn consecutive_loss_only_on_second_attrition_seal_and_never_resets_pasta() {
    let case = Case::new();
    for dry in [true, false] {
        let run = case.run(Stayed, &[], Hold, dry);
        for supply in [false, true] {
            let mut segments = Segment::PRINTED;
            if supply {
                segments.swap(1, 2);
            }
            let (stage, mut clock) = start(&run, Axis, segments);
            let mut host = Distribution::open(
                &stage,
                &prior(&run, &stage),
                Facts {
                    axis_access: if supply { SameHex } else { AttachedOnly },
                    ..facts()
                },
            )
            .unwrap();
            let mut issues = five();
            if supply {
                issues.push(VI);
            } else {
                reject(&mut host, &mut clock, Axis, vec![VI]);
            }
            order(&mut host, &mut clock, Axis, issues);
            assert!(host.view(&clock, Axis).unwrap().book.vi.is_none());
            order(&mut host, &mut clock, Commonwealth, vec![]);
            let rev = clock.view().revision;
            assert!(host
                .certify(&mut clock, rev, Axis, Attrition, false)
                .is_err());
            if !supply {
                assert!(host
                    .certify(&mut clock, rev, Axis, Attrition, true)
                    .is_err());
                for side in [Commonwealth, Axis] {
                    quiet(&mut host, &mut clock, side, Reorganization);
                }
            }
            quiet(&mut host, &mut clock, Axis, Attrition);
            let book = host.view(&clock, Axis).unwrap().book;
            let vi = book.vi.unwrap();
            assert_eq!(vi.toe, 5);
            assert_eq!(vi.dry_stages, if supply { 0 } else { 1 + u8::from(dry) });
            assert_eq!(vi.capped_at_cpa, dry || !supply);
            assert_eq!(vi.offensive_assault, supply);
            assert_eq!(
                vi.defense,
                if supply {
                    foot_supply::Defense::Full
                } else {
                    foot_supply::Defense::Half
                }
            );
            assert_eq!(
                book.loads[1].free(),
                if dry { 11 } else { 9 } - 5 - u32::from(supply)
            );
            assert_eq!(replay(&run, &host).recover(&host).unwrap(), host);
            quiet(&mut host, &mut clock, Commonwealth, Attrition);
            let view = host.view(&clock, Axis).unwrap();
            assert!(view.complete);
            assert_eq!(
                view.book.vi.unwrap().toe,
                if dry && !supply { 4 } else { 5 }
            );
            let rev = clock.view().revision;
            assert!(host
                .certify(&mut clock, rev, Axis, Attrition, true)
                .is_err());
            assert_eq!(replay(&run, &host).recover(&host).unwrap(), host);
        }
    }
}

#[test]
fn only_the_certified_local_medium_can_fund_vi_at_aresca_and_never_further_west() {
    let case = Case::new();
    for last in [Hold, super::super::super::Action::MoveTo(WEST)] {
        let run = case.run(Retreated, &[], last, false);
        let (stage, initial) = start(&run, Commonwealth, Segment::PRINTED);
        for points in [0, 1, 9, 10] {
            let mut clock = initial;
            let mut f = facts();
            f.aresca.water = if points == 0 {
                Local::CertifiedEmpty
            } else {
                Local::ArescaMediumOne {
                    setup: points + 1,
                    pasta_paid: true,
                }
            };
            f.aresca.battalion = 9;
            let mut host = Distribution::open(&stage, &prior(&run, &stage), f).unwrap();
            reject(&mut host, &mut clock, Axis, vec![VI]);
            let tanks = Issue {
                from: ArescaMediumOne,
                to: Recipient::Vehicles(Group::Xxi),
                points: 9,
            };
            reject(
                &mut host,
                &mut clock,
                Axis,
                vec![Issue {
                    to: Recipient::Vehicles(Group::Xx),
                    points: 1,
                    ..tanks
                }],
            );
            let mut issues = five();
            let wet = points > 0 && last == Hold;
            if wet {
                issues.push(LOCAL);
                if points < 10 {
                    reject(&mut host, &mut clock, Axis, vec![LOCAL, tanks]);
                }
            } else {
                reject(&mut host, &mut clock, Axis, vec![LOCAL]);
            }
            let reserved = (points - u32::from(wet)).min(9);
            if reserved > 0 {
                issues.push(Issue {
                    points: reserved,
                    ..tanks
                });
            }
            order(&mut host, &mut clock, Axis, issues);
            order(&mut host, &mut clock, Commonwealth, vec![]);
            let book = host.view(&clock, Axis).unwrap().book;
            assert_eq!(book.loads[1].free(), 4);
            assert_eq!(book.loads[2].free(), points - reserved - u32::from(wet));
            assert_eq!(book.vi.unwrap().dry_stages, u8::from(!wet));
            assert_eq!(
                book.claims.last().unwrap().effect,
                Effect::Vehicles {
                    reserved,
                    short: 9 - reserved
                }
            );
            assert_eq!(replay(&run, &host).recover(&host).unwrap(), host);
        }
    }
}

#[test]
fn local_certificate_and_funded_archives_bound_even_at_equal_balances() {
    let case = Case::new();
    let run = case.run(Stayed, &[], Hold, false);
    let (stage, mut clock) = start(&run, Axis, Segment::PRINTED);
    for i in 0..6 {
        let mut f = facts();
        match i {
            0 => f.complete = false,
            1 => f.aresca.water = Local::Unknown,
            2 => {
                f.aresca.water = Local::ArescaMediumOne {
                    setup: 101,
                    pasta_paid: false,
                }
            }
            3 => f.aresca.reading = Reading::AttachXx,
            4 => f.aresca.heavy = 6,
            _ => f.division.hq_guns = 3,
        }
        assert!(Distribution::open(&stage, &prior(&run, &stage), f).is_err());
    }
    let mut f = facts();
    f.aresca.water = Local::ArescaMediumOne {
        setup: 17,
        pasta_paid: true,
    };
    f.aresca.medium = 5;
    f.aresca.heavy = 5;
    f.aresca.hq = true;
    f.division.tanks = 4;
    let mut host = Distribution::open(&stage, &prior(&run, &stage), f).unwrap();
    let mut other = Distribution::open(&stage, &prior(&run, &stage), facts()).unwrap();
    let mut other_clock = clock;
    assert_eq!(
        host.view(&clock, Commonwealth),
        other.view(&other_clock, Commonwealth)
    );
    let book = host.view(&clock, Axis).unwrap().book;
    assert_eq!(book.loads[2].free(), 15);
    assert_eq!(
        book.claims.iter().map(|c| c.demand).sum::<u32>(),
        6 + 4 + 11
    );
    let mut claims = five();
    claims.push(VI);
    claims.push(Issue {
        to: Recipient::Vehicles(Group::Ix),
        points: 4,
        ..VI
    });
    reject(&mut host, &mut clock, Axis, claims.clone());
    claims.last_mut().unwrap().points = 3;
    order(&mut host, &mut clock, Axis, claims);
    order(&mut other, &mut other_clock, Axis, vec![]);
    assert_eq!(
        host.view(&clock, Commonwealth),
        other.view(&other_clock, Commonwealth)
    );
    let mut alt = replay(&run, &host);
    alt.facts.aresca.water = Local::ArescaMediumOne {
        setup: 16,
        pasta_paid: true,
    };
    assert_eq!(alt.recover(&host), Err(Error::ReplayMismatch));
    let changed = case.run_with(Stayed, &[], Hold, false, fixture::History::OtherRecipients);
    let mut alt = replay(&run, &host);
    alt.stage.archive = changed.archive();
    assert_eq!(alt.recover(&host), Err(Error::ReplayMismatch));
    let mut alt = replay(&run, &host);
    alt.commands = other.commands();
    assert_eq!(alt.recover(&host), Err(Error::ReplayMismatch));
    assert_eq!(replay(&run, &host).recover(&host).unwrap(), host);
}

#[test]
fn unseen_prior_deprivation_and_provisional_issues_stay_private() {
    let case = Case::new();
    let wet = case.run(Stayed, &[], Hold, false);
    let dry = case.run(Stayed, &[], Hold, true);
    let (a, mut ca) = start(&wet, Axis, Segment::PRINTED);
    let (b, mut cb) = start(&dry, Axis, Segment::PRINTED);
    let mut left = Distribution::open(&a, &prior(&wet, &a), facts()).unwrap();
    let mut right = Distribution::open(&b, &prior(&dry, &b), facts()).unwrap();
    assert_eq!(left.view(&ca, Commonwealth), right.view(&cb, Commonwealth));
    order(&mut left, &mut ca, Axis, vec![VI]);
    order(&mut right, &mut cb, Axis, vec![]);
    let load = left.view(&ca, Axis).unwrap().book.loads[1];
    assert_eq!((load.aboard, load.free(), load.pending), (9, 8, 1));
    assert_eq!(left.view(&ca, Commonwealth), right.view(&cb, Commonwealth));
    for (host, clock) in [(&mut left, &mut ca), (&mut right, &mut cb)] {
        order(host, clock, Commonwealth, vec![RNF]);
        for work in [Reorganization, Attrition] {
            for side in [Axis, Commonwealth] {
                quiet(host, clock, side, work);
            }
        }
    }
    assert_eq!(left.view(&ca, Commonwealth), right.view(&cb, Commonwealth));
    assert_eq!(left.view(&ca, Axis).unwrap().book.vi.unwrap().toe, 5);
    assert_eq!(right.view(&cb, Axis).unwrap().book.vi.unwrap().toe, 4);
}
