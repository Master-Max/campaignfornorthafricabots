//! §4.47 p. 138 and §49.14 p. 67 for one eligible Commonwealth tank point.
//! Same provisional whole-path fuel rounding and sequential dice as movement_stop.
use cna_engine::protocol::{Move, Reject};
use cna_engine::referee::TankProfile::{A10Cruiser, ChurchillII, ValentineMkII};
use cna_engine::referee::{
    ReplayError, Scenario, SetupError, StopReferee, StopScenario, TankProfile,
};
use cna_engine::route::Board;

const OWNER: &str = "01";
const MODELS: [(TankProfile, u32, u32); 3] = [
    // Printed fuel rate and capacity derived from 15 CPA.
    (A10Cruiser, 2, 6),
    (ValentineMkII, 3, 9),
    (ChurchillII, 7, 21),
];

fn setup(profile: TankProfile, half_cp: u32, fuel: u32) -> Result<Scenario, SetupError> {
    Scenario::with_profile(Board::example(), OWNER, "B1219", half_cp, fuel, profile)
}

fn order(entries: usize) -> Move<'static> {
    Move {
        expected_revision: 0,
        path: &Board::example_path()[..=entries],
    }
}

#[test]
fn each_model_enforces_basic_cpa_and_onboard_capacity() {
    for (model, _, capacity) in MODELS {
        assert_eq!(
            setup(model, 31, capacity).err(),
            Some(SetupError::BudgetAboveBasicCpa)
        );
        assert_eq!(
            setup(model, 30, capacity + 1).err(),
            Some(SetupError::TankOverfilled)
        );
        assert!(setup(model, 30, capacity).is_ok());
    }
}

#[test]
fn six_clear_entries_deplete_full_tanks_and_roll_54_distinguishes_bar() {
    // §8.37 p. 70: 12 CP, 24 BP. §21.38 p. 102: 54 is 10% in
    // 21–30 (ignored per §21.35) and 25% in 31–40 after A10's 1R.
    for (model, _, capacity) in MODELS {
        let scenario = StopScenario::new(setup(model, 30, capacity).unwrap(), [5, 4]).unwrap();
        let mut host = StopReferee::new(scenario.clone());
        let result = host.submit(OWNER, order(6)).unwrap();
        let (column, broken) = if model == A10Cruiser { (4, 1) } else { (3, 0) };
        assert_eq!(result.movement.spent_half_cp, 24);
        assert_eq!(result.movement.after.remaining_half_cp, 6);
        assert_eq!(result.movement.spent_fuel, capacity);
        assert_eq!(result.movement.after.onboard_fuel, 0);
        assert_eq!(result.tank.cumulative_half_bp, 48);
        assert_eq!(
            (result.tank.mobile, result.tank.broken),
            (1 - broken, broken)
        );
        let record = &host.history()[0];
        assert_eq!((record.profile, record.column), (model, column));
        let replay = StopReferee::replay(scenario, host.history(), 1).unwrap();
        assert_eq!(replay.view(OWNER), host.view(OWNER));
    }
}

#[test]
fn underfuel_preserves_state_and_dice_for_a_shorter_path() {
    for (model, rate, capacity) in MODELS {
        let scenario = StopScenario::new(setup(model, 30, capacity - 1).unwrap(), [6, 6]).unwrap();
        let mut host = StopReferee::new(scenario);
        let before = host.view(OWNER).unwrap();
        assert_eq!(host.submit(OWNER, order(6)), Err(Reject::InsufficientFuel));
        assert_eq!(host.view(OWNER), Ok(before));
        assert!(host.history().is_empty());
        let result = host.submit(OWNER, order(1)).unwrap();
        assert_eq!(result.movement.spent_fuel, rate);
        assert_eq!(result.movement.after.onboard_fuel, capacity - 1 - rate);
        assert_eq!(host.history()[0].dice, [6, 6]);
    }
}

#[test]
fn replay_checks_identity_even_if_all_recorded_outcomes_are_unchanged() {
    let scenario = StopScenario::new(setup(ValentineMkII, 30, 9).unwrap(), [1, 1]).unwrap();
    let mut host = StopReferee::new(scenario.clone());
    host.submit(OWNER, order(1)).unwrap();
    let mut altered = host.history().to_vec();
    for substitute in [ChurchillII, TankProfile::Synthetic] {
        altered[0].profile = substitute;
        assert_eq!(
            StopReferee::replay(scenario.clone(), &altered, 1).err(),
            Some(ReplayError::OutcomeMismatch)
        );
    }
}

#[test]
fn a10_shifts_each_reachable_band_once_at_the_stop() {
    // §21.38 p. 102: last 10% and first 25% roll in columns 2–4.
    for (entries, column, bill, safe, loss) in [
        (1, 2, 2, [6, 2], [6, 3]),
        (3, 3, 4, [5, 5], [5, 6]),
        (6, 4, 6, [5, 3], [5, 4]),
    ] {
        for (dice, broken) in [(safe, 0), (loss, 1)] {
            let scenario = StopScenario::new(setup(A10Cruiser, 30, bill).unwrap(), dice).unwrap();
            let mut host = StopReferee::new(scenario);
            let result = host.submit(OWNER, order(entries)).unwrap();
            assert_eq!(result.movement.after.onboard_fuel, 0);
            assert_eq!(host.history()[0].column, column);
            assert_eq!(result.tank.broken, broken);
        }
    }
}
