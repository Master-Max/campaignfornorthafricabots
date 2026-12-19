//! Combined assault fixture through §§15.81, 15.83 and 15.87. Only the
//! host compares private owner receipts, fixed inputs and replay records.
#[path = "../examples/mixed_losses.rs"]
mod demo;

use cna_engine::{
    assault::{
        losses::{Allocation, Error, Window},
        Stop,
    },
    retreat::Marker::{self, Contact, Engaged},
    Side::{Axis, Commonwealth},
};
use demo::{
    policy::{
        Bot,
        Preserve::{Infantry, Tanks},
    },
    settle, Host,
    Priority::{KeepAssault, KeepFire, Split},
};

#[test]
fn nine_live_armor_splits_conserve_wrecks_firers_and_payments() {
    let splits = [(KeepFire, 0), (Split, 1), (KeepAssault, 2)];
    for (axis, a) in splits {
        for (cw, d) in splits {
            let source = Host::new([18; 2], [3, 4]).play([axis, cw], [0; 2]).unwrap();
            let record = settle(&source, [Tanks; 2]).unwrap();
            let receipt = record.audit();
            assert_eq!(source.audit(), Ok(&receipt.assault));
            assert_eq!(record.verify(receipt), Ok(()));
            let due = [[3, 3, 3], [2, 3, 3], [2, 4, 4]][a as usize][d as usize];
            for (i, actor) in ["axis", "commonwealth"].iter().enumerate() {
                let view = record.receipt(actor).unwrap();
                let r = view.result.unwrap();
                let n = [a, d][i];
                assert_eq!(view.side, [Axis, Commonwealth][i]);
                assert_eq!(view.raw_due, [due, 0][i]);
                let lost = if i == 1 {
                    0
                } else if due == 4 {
                    2
                } else {
                    1
                };
                assert_eq!(
                    r.lost,
                    Allocation {
                        serial: 7,
                        infantry: lost,
                        tanks: 0
                    }
                );
                assert_eq!(
                    (r.infantry, r.assault_tanks, r.firing_survivors, r.withheld),
                    (8 - lost, n, 2 - n, 0)
                );
                assert_eq!(r.raw, u32::from(8 - lost) * 3 + u32::from(n) * [4, 3][i]);
                assert_eq!((view.prior_wrecks, r.surviving_tanks()), (2, 2));
                assert_eq!(r.infantry_marker, Contact);
                assert_eq!(r.tank_marker, if n == 0 { Marker::None } else { Contact });
                assert_eq!(r.dp, 0);
                let fire = receipt.assault.armor.outcome.reports[i];
                assert_eq!((fire.destroyed, fire.dump_remaining), (2, 12));
                assert_eq!(view.before.assault_ammo, 8 + 2 * u32::from(n));
                assert_eq!(r.dump_remaining, 12 - view.before.assault_ammo);
                assert_eq!(r.dump_remaining, view.before.dump_remaining);
                for cp in [r.infantry_cp, r.tank_cp] {
                    assert_eq!(cp.spent_half_cp(), [10, 6][i]);
                    assert_eq!(cp.cohesion(), 0);
                }
                assert_eq!(receipt.outcomes[i], r);
            }
        }
    }
}

#[test]
fn changing_each_owners_goal_is_private_even_when_both_owe_four_raw() {
    // At column 0, Axis 34 costs ceil(32 * .10), CW 21 floor(30 * .15).
    let source = Host::with_pairs([18; 2], [[3, 4], [2, 1]])
        .play([KeepAssault; 2], [0; 2])
        .unwrap();
    let foot = settle(&source, [Tanks; 2]).unwrap();
    let axis = settle(&source, [Infantry, Tanks]).unwrap();
    let both = settle(&source, [Infantry; 2]).unwrap();
    assert_eq!(axis.receipt("observer"), None);
    assert_eq!(foot.receipt("commonwealth"), axis.receipt("commonwealth"));
    assert_eq!(axis.receipt("axis"), both.receipt("axis"));
    for record in [&foot, &axis, &both] {
        assert_eq!(record.verify(record.audit()), Ok(()));
        for actor in ["axis", "commonwealth"] {
            let view = record.receipt(actor).unwrap();
            assert_eq!(view.raw_due, 4);
            let r = view.result.unwrap();
            assert_eq!(
                r.surviving_tanks() + u16::from(r.lost.tanks) + u16::from(view.prior_wrecks),
                4
            );
            assert_eq!(r.dump_remaining, 0);
        }
    }
    for r in foot.audit().outcomes {
        assert_eq!((r.infantry, r.surviving_tanks()), (6, 2));
    }
    let [x, y] = both.audit().outcomes;
    assert_eq!((x.infantry, x.surviving_tanks()), (8, 1));
    assert_eq!((y.infantry, y.surviving_tanks()), (7, 1));
    // Each record is internally consistent, but none can substitute for another.
    assert_eq!(foot.verify(axis.audit()), Err(Error::InvalidReplay));
    assert_eq!(axis.verify(both.audit()), Err(Error::InvalidReplay));
}

#[test]
fn player_wide_dp_follows_chosen_toe_instead_of_the_chart_percent() {
    // 20% of 32 costs seven. Three infantry reach the provisional 30%
    // threshold for both participants. One infantry plus one tank do not.
    let source = Host::new([18; 2], [1, 2])
        .play([KeepAssault; 2], [0; 2])
        .unwrap();
    for (goal, loss, dp) in [(Tanks, (3, 0), 3), (Infantry, (1, 1), 0)] {
        let record = settle(&source, [goal, Infantry]).unwrap();
        let view = record.receipt("axis").unwrap();
        assert_eq!((view.percent, view.raw_due), (20, 7));
        let x = view.result.unwrap();
        assert_eq!((x.lost.infantry, x.lost.tanks), loss);
        assert_eq!(x.dp, dp);
        for cp in [x.infantry_cp, x.tank_cp] {
            assert_eq!((cp.cohesion(), cp.spent_half_cp()), (-i64::from(dp), 10));
        }
        assert_eq!(record.verify(record.audit()), Ok(()));
    }
}

#[test]
fn live_choices_protect_firers_and_automatic_zeros_still_receive_markers() {
    for (priority, expected, tanks_lost) in [(KeepAssault, Engaged, 1), (KeepFire, Contact, 0)] {
        let source = Host::new([18; 2], [4, 5])
            .play([priority, KeepAssault], [0; 2])
            .unwrap();
        let record = settle(&source, [Infantry; 2]).unwrap();
        let [x, y] = record.audit().outcomes;
        assert_eq!(record.receipt("axis").unwrap().raw_due, 2);
        assert_eq!((x.infantry_marker, y.infantry_marker), (expected, expected));
        assert_eq!(
            (x.lost.tanks, x.lost.infantry),
            (tanks_lost, 1 - tanks_lost)
        );
        assert_eq!(
            y.lost,
            Allocation {
                serial: 7,
                infantry: 0,
                tanks: 0
            }
        );
        assert_eq!(record.verify(record.audit()), Ok(()));
    }
    let source = Host::new([18; 2], [6, 6])
        .play([KeepAssault; 2], [0; 2])
        .unwrap();
    let zero = settle(&source, [Infantry; 2]).unwrap();
    for actor in ["axis", "commonwealth"] {
        let view = zero.receipt(actor).unwrap();
        assert_eq!(view.raw_due, 0);
        assert!(view.choices.is_empty());
        assert_eq!(view.result.unwrap().infantry_marker, Engaged);
        assert_eq!(
            Bot {
                owner: view.side,
                preserve: Infantry
            }
            .choose(view),
            None
        );
    }
    assert_eq!(zero.verify(zero.audit()), Ok(()));
}

#[test]
fn owner_view_and_decision_ignore_hidden_stocks_splits_and_equivalent_rolls() {
    let original = Host::new([18; 2], [3, 4])
        .play([KeepAssault; 2], [0; 2])
        .unwrap();
    let changed = Host::new([18, 32], [3, 5])
        .play([KeepAssault, Split], [0; 2])
        .unwrap();
    let bot = Bot {
        owner: Axis,
        preserve: Infantry,
    };
    let observe = |source: &demo::AssaultRecord| {
        let a = source.audit().unwrap();
        let mut w = Window::new(&a.setup, a).unwrap();
        let view = w.seat("axis").unwrap().view().clone();
        assert_eq!(
            Bot {
                owner: Commonwealth,
                preserve: Tanks
            }
            .choose(&view),
            None
        );
        let decision = bot.choose(&view).unwrap();
        (view, decision)
    };
    assert_eq!(observe(&original), observe(&changed));
    let a = settle(&original, [Infantry; 2]).unwrap();
    let b = settle(&changed, [Infantry; 2]).unwrap();
    assert_eq!(a.receipt("axis"), b.receipt("axis"));
    assert_ne!(a.receipt("commonwealth"), b.receipt("commonwealth"));
    assert_eq!(a.verify(b.audit()), Err(Error::InvalidReplay));
    let mut edited = a.audit().clone();
    edited.assault.rolls[0].assault = [3, 5];
    assert!(edited.assault.setup.replay(&edited.assault).is_ok());
    assert_eq!(a.verify(&edited), Err(Error::InvalidReplay));
    let mut edited = a.audit().clone();
    edited.outcomes[1].dump_remaining += 1;
    assert_eq!(a.verify(&edited), Err(Error::InvalidReplay));
    assert_eq!(a.verify(a.audit()), Ok(()));
}

#[test]
fn rejected_handoffs_keep_the_original_inputs_replayable() {
    for (pair, error) in [
        ([2, 1], Error::DefenderExposure),
        ([3, 2], Error::Retreat),
        ([1, 1], Error::Assault(Stop::Capture)),
    ] {
        let source = Host::with_pairs([18; 2], [[3, 4], pair])
            .play([KeepAssault, Split], [0; 2])
            .unwrap();
        assert_eq!(settle(&source, [Tanks; 2]).err(), Some(error));
        assert!(source.replay_matches());
    }
}
