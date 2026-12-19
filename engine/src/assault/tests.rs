use super::*;
use armor::{Allocation, Order, Status, Tanks};
use Side::{Axis, Commonwealth};

const ROLLS: [Rolls; 2] = [
    Rolls {
        morale: [3, 2],
        assault: [4, 1],
    },
    Rolls {
        morale: [3, 2],
        assault: [3, 2],
    },
];

fn setup() -> Setup {
    // Synthetic battalions. §4.49 amended row 3, §4.47 row 2.
    let group = |unit: &str, hex: &str, equipment: &str, anti_armor, protection| Tanks {
        unit: unit.into(),
        hex: hex.into(),
        equipment: equipment.into(),
        anti_armor,
        protection,
        toe: 4,
        status: Status::Ready,
        dump: 20,
    };
    let support = |id: &str, hex: &str, cpa| Support {
        infantry_id: id.into(),
        hex: hex.into(),
        toe: 7,
        maximum: 7,
        offense: 2,
        defense: 2,
        basic_morale: 0,
        infantry_cp: Allowance::new(91, 8, 0).unwrap(),
        tank_cp: Allowance::new(91, cpa, 0).unwrap(),
    };
    Setup {
        serial: 7,
        phasing: Axis,
        actors: ["x".into(), "y".into()],
        date: CampaignDate::from_turn(31).unwrap(),
        edition: Edition::September1979,
        tanks: [
            group("01", "B1219", "Pz III E", 4, 3),
            group("02", "B1220", "A10 Cruiser", 3, 2),
        ],
        support: [support("03", "B1219", 25), support("04", "B1220", 15)],
    }
}

fn fire(s: &Setup, fire: u8, assault: u8) -> Exchange {
    let mut host = s.exchange().unwrap();
    for actor in &s.actors {
        host.seat(actor)
            .unwrap()
            .submit(Order {
                serial: s.serial,
                fire,
                assault,
            })
            .unwrap();
    }
    host.resolve([(fire > 0).then_some([6, 6]); 2]).unwrap();
    host
}

fn split(s: &Setup, lose_assault: [u8; 2]) -> Exchange {
    // p.98 column 0*. Phasing row 17 and non-phasing row 18
    // each destroy one opposing tank. Both owners have a real choice.
    let mut host = fire(s, 1, 1);
    for (actor, assault) in s.actors.iter().zip(lose_assault) {
        let mut seat = host.seat(actor).unwrap();
        assert_eq!(seat.view().allocate, Some(1));
        seat.allocate(Allocation {
            serial: s.serial,
            fire: 1 - assault,
            assault,
        })
        .unwrap();
    }
    host
}

#[test]
fn allocation_alone_changes_pooled_strength_and_both_chart_readings() {
    let s = setup();
    let kept = s.resolve(split(&s, [0, 0]), ROLLS).unwrap();
    let lost = s.resolve(split(&s, [1, 0]), ROLLS).unwrap();
    assert_eq!(kept.armor.outcome.shots, lost.armor.outcome.shots);
    assert_eq!(kept.armor.orders, lost.armor.orders);
    assert_eq!(
        kept.armor
            .outcome
            .reports
            .map(|r| (r.exposed, r.destroyed, r.surviving, r.dump_remaining)),
        [(2, 1, 3, 17); 2]
    );
    // 14+4 rounds to 2, though rounding the components separately gives 1.
    assert_eq!(kept.contributions.map(|c| c.raw), [18, 17]);
    assert_eq!(kept.actual, [2, 2]);
    assert_eq!(lost.contributions.map(|c| c.raw), [14, 17]);
    assert_eq!(lost.actual, [1, 2]);
    assert_eq!((kept.basic, kept.column.chart_column()), (0, 9));
    assert_eq!((lost.basic, lost.column.chart_column()), (-1, 8));
    assert_eq!(
        (kept.attack.loss_percent, kept.defense.loss),
        (5, Loss::Percent(10))
    );
    assert_eq!(
        (lost.attack.loss_percent, lost.defense.loss),
        (10, Loss::Percent(5))
    );
    let other = s.resolve(split(&s, [0, 1]), ROLLS).unwrap();
    assert_eq!((other.basic, other.contributions[1].raw), (1, 14));
    assert_eq!(s.replay(&kept), Ok(kept));
    assert_eq!(s.replay(&lost), Ok(lost));
}

#[test]
fn accounting_excludes_withheld_firing_and_destroyed_tanks() {
    let s = setup();
    let audit = s.resolve(split(&s, [1, 0]), ROLLS).unwrap();
    let [x, y] = audit.contributions;
    assert_eq!((x.assault_tanks, x.firing_survivors, x.withheld), (0, 1, 2));
    assert_eq!((y.assault_tanks, y.firing_survivors, y.withheld), (1, 0, 2));
    assert_eq!((x.assault_ammo, x.dump_remaining), (7, 10));
    assert_eq!((y.assault_ammo, y.dump_remaining), (9, 8));
    assert_eq!(
        audit
            .contributions
            .map(|c| (c.infantry_cp.spent_half_cp(), c.tank_cp.spent_half_cp())),
        [(10, 10), (6, 6)]
    );
    let forced = s.resolve(fire(&s, 2, 0), ROLLS).unwrap();
    assert_eq!(
        forced
            .contributions
            .map(|c| (c.raw, c.withheld, c.assault_ammo, c.dump_remaining)),
        [(14, 2, 7, 7); 2]
    );
    let mut prior = s.clone();
    prior.support[1].tank_cp = y.tank_cp;
    assert_eq!(
        prior.resolve(split(&s, [1, 0]), ROLLS),
        Err(Stop::PriorCharge)
    );
    prior = s.clone();
    prior.support[0].infantry_cp = x.infantry_cp;
    assert!(matches!(prior.exchange(), Err(Stop::PriorCharge)));
}

#[test]
fn post_fire_dump_must_cover_survivors_without_a_second_fire_debit() {
    let mut s = setup();
    s.tanks[0].dump = 10;
    assert_eq!(
        s.resolve(split(&s, [0, 0]), ROLLS),
        Err(Stop::InsufficientAmmo)
    );
    let paid = s.resolve(split(&s, [1, 0]), ROLLS).unwrap();
    assert_eq!(paid.contributions[0].dump_remaining, 0);
    assert_eq!(s.tanks[0].dump, 10);
}

#[test]
fn a_live_handoff_requires_both_allocations_and_matching_identity() {
    let s = setup();
    let mut pending = fire(&s, 1, 1);
    pending
        .seat("x")
        .unwrap()
        .allocate(Allocation {
            serial: 7,
            fire: 1,
            assault: 0,
        })
        .unwrap();
    assert_eq!(s.resolve(pending, ROLLS), Err(Stop::Pending));
    let mut stale = s.clone();
    stale.serial += 1;
    assert_eq!(
        s.resolve(split(&stale, [0, 0]), ROLLS),
        Err(Stop::WrongExchange)
    );
    stale = s.clone();
    stale.tanks[1].dump += 1;
    assert_eq!(
        s.resolve(split(&stale, [0, 0]), ROLLS),
        Err(Stop::WrongExchange)
    );
}

#[test]
fn reject_forged_reports_orders_draws_and_second_debits_on_replay() {
    let s = setup();
    let receipt = s.resolve(split(&s, [0, 0]), ROLLS).unwrap();
    let reject = |edit: fn(&mut Audit)| {
        let mut altered = receipt.clone();
        edit(&mut altered);
        assert!(s.replay(&altered).is_err());
    };
    reject(|a| a.armor.outcome.reports[0].surviving_assault = 255);
    reject(|a| a.armor.outcome.reports[1].dump_remaining -= 3);
    reject(|a| a.armor.allocations[0] = None);
    reject(|a| a.armor.orders[0].assault = 255);
    reject(|a| a.armor.dice[1] = Some([0, 1]));
    reject(|a| a.setup.date = CampaignDate::from_turn(30).unwrap());
    reject(|a| a.rolls[1].assault = [7, 1]);
    reject(|a| a.contributions[1].dump_remaining -= 3);
    reject(|a| a.attack.loss_percent += 5);
    assert_eq!(s.replay(&receipt), Ok(receipt));
}

#[test]
fn owner_projection_omits_enemy_numbers_and_draws() {
    let s = setup();
    let audit = s.resolve(split(&s, [0, 0]), ROLLS).unwrap();
    for (enemy, owner) in [(1, Axis), (0, Commonwealth)] {
        let mut other = s.clone();
        other.tanks[enemy].dump += 97;
        other.tanks[enemy].toe += 1;
        other.support[enemy].infantry_id = "unrevealed".into();
        let mut rolls = ROLLS;
        rolls[enemy].morale = [4, 2];
        let changed = other.resolve(split(&other, [0, 0]), rolls).unwrap();
        assert_ne!(audit.contributions[enemy], changed.contributions[enemy]);
        assert_eq!(audit.view(owner), changed.view(owner));
    }
}

#[test]
fn reversed_phasing_uses_offense_defense_and_correct_dice() {
    let mut s = setup();
    s.phasing = Commonwealth;
    s.support[0].offense = 7;
    s.support[1].defense = 5;
    let result = s.resolve(split(&s, [1, 0]), ROLLS).unwrap();
    assert_eq!((result.basic, result.column.chart_column()), (1, 10));
    assert_eq!(result.view(Axis).loss, Loss::Percent(5));
    assert_eq!(result.view(Commonwealth).loss, Loss::Percent(10));
    assert_eq!(
        result.contributions.map(|c| c.tank_cp.spent_half_cp()),
        [6, 10]
    );
}

#[test]
fn reject_mismatched_profiles_unsupported_status_and_malformed_support() {
    let reject = |edit: fn(&mut Setup), expected| {
        let mut s = setup();
        edit(&mut s);
        assert_eq!(s.exchange().err(), Some(expected));
    };
    reject(|s| s.tanks[0].protection = 4, Stop::WrongEquipment);
    reject(|s| s.tanks[1].anti_armor = 4, Stop::WrongEquipment);
    reject(
        |s| s.tanks[1].equipment = "Pz III E".into(),
        Stop::WrongEquipment,
    );
    reject(
        |s| s.support[0].tank_cp = Allowance::new(91, 15, 0).unwrap(),
        Stop::WrongEquipment,
    );
    reject(
        |s| s.tanks[1].status = Status::Pinned,
        Stop::UnsupportedForce,
    );
    reject(
        |s| s.tanks[1].status = Status::Retreated,
        Stop::UnsupportedForce,
    );
    reject(
        |s| s.support[0].infantry_id = "02".into(),
        Stop::UnsupportedForce,
    );
    reject(
        |s| s.support[1].hex = "B1221".into(),
        Stop::UnsupportedForce,
    );
    reject(|s| s.support[1].maximum = 15, Stop::UnsupportedForce);
    reject(
        |s| s.support[1].infantry_cp = Allowance::new(92, 8, 0).unwrap(),
        Stop::UnsupportedForce,
    );
}

#[test]
fn probe_at_assignment_and_unsupported_surviving_armor_stop() {
    let mut s = setup();
    s.support[0].toe = 2;
    s.support[0].maximum = 4;
    assert_eq!(s.resolve(fire(&s, 0, 0), ROLLS), Err(Stop::Probe));
    assert_eq!(
        s.resolve(fire(&s, 0, 3), ROLLS),
        Err(Stop::UnsupportedTanks)
    );
    // Exactly half committed before fire, below half after assault loss.
    let result = s.resolve(split(&s, [1, 0]), ROLLS).unwrap();
    assert_eq!(result.contributions[0].raw, 4);
}

#[test]
fn ratio_and_morale_shift_columns_and_refund_both_defenders() {
    let mut s = setup();
    s.support[1].defense = 4;
    s.support[1].basic_morale = 1;
    assert_eq!(s.resolve(fire(&s, 0, 0), ROLLS), Err(Stop::Capture));
    let mut rolls = ROLLS;
    rolls[0].assault = [5, 5];
    let result = s.resolve(fire(&s, 0, 0), rolls).unwrap();
    assert_eq!(
        (result.basic, result.ratio_shift, result.morale_shift),
        (-2, -2, -1)
    );
    assert_eq!(result.column.chart_column(), 4);
    assert_eq!(result.contributions[1].infantry_cp.spent_half_cp(), 2);
    assert_eq!(result.contributions[1].tank_cp.spent_half_cp(), 2);
}

#[test]
fn stop_before_ambiguous_or_unsupported_outcomes() {
    let mut s = setup();
    let mut rolls = ROLLS;
    rolls[1].assault = [1, 1];
    assert_eq!(s.resolve(fire(&s, 0, 0), rolls), Err(Stop::Capture));
    rolls[1].assault = [3, 4];
    s.support[0].basic_morale = 2;
    assert_eq!(
        s.resolve(fire(&s, 0, 0), rolls),
        Err(Stop::DefenderLoss(Loss::Missing))
    );
    s.support[0].basic_morale = 3;
    s.support[1].basic_morale = -1;
    s.edition = Edition::Printed;
    assert_eq!(
        s.resolve(fire(&s, 0, 0), ROLLS),
        Err(Stop::DefenderLoss(Loss::Overlap(15, 10)))
    );
    s.edition = Edition::September1979;
    assert_eq!(
        s.resolve(fire(&s, 0, 0), ROLLS).unwrap().defense.loss,
        Loss::Percent(15)
    );
    s.support[0].offense = 18;
    assert_eq!(
        s.resolve(fire(&s, 0, 0), ROLLS),
        Err(Stop::Chart(chart::Error::ShiftOutsideChart))
    );
    s.support[0].basic_morale = 0;
    s.support[1].basic_morale = 0;
    assert_eq!(s.resolve(fire(&s, 0, 0), ROLLS), Err(Stop::Overrun));
}

#[test]
fn morale_missing_cell_and_cancellation_do_not_fall_through_to_crt() {
    let mut s = setup();
    for f in &mut s.support {
        f.infantry_cp = Allowance::new(91, 8, -4).unwrap();
        f.tank_cp = Allowance::new(91, f.tank_cp.basic_cp(), -4).unwrap();
    }
    let mut rolls = ROLLS;
    rolls[0].morale = [5, 6];
    assert_eq!(
        s.resolve(fire(&s, 0, 0), rolls),
        Err(Stop::Morale(morale::Error::MissingRoll56AtMinusFour))
    );
    for f in &mut s.support {
        f.infantry_cp = Allowance::new(91, 8, -16).unwrap();
        f.tank_cp = Allowance::new(91, f.tank_cp.basic_cp(), -16).unwrap();
    }
    assert_eq!(
        s.resolve(fire(&s, 0, 0), ROLLS),
        Err(Stop::BothEngagedWithoutAssault)
    );
}

#[test]
fn small_raw_conversion_does_not_reveal_an_enemy_threshold() {
    let mut s = setup();
    s.support[0].offense = 1;
    s.support[1].defense = 1;
    let small = s.resolve(fire(&s, 0, 0), ROLLS).unwrap();
    assert_eq!(small.actual, [7, 7]);
    s.support[1].toe = 5;
    s.support[1].defense = 2;
    let normal = s.resolve(fire(&s, 0, 0), ROLLS).unwrap();
    assert_eq!(normal.actual, [1, 1]);
    assert_eq!(small.view(Axis), normal.view(Axis));
    s.support[1].toe = 4;
    s.support[1].defense = 1;
    assert_eq!(
        s.resolve(fire(&s, 0, 0), ROLLS),
        Err(Stop::SmallStrengthConflict)
    );
}
