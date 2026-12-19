//! Land schedule exercise only (§5.2, pp. 11–12). Host acknowledgements
//! stand in for work such as shipping, weather and combat. This fixture
//! neither adjudicates that work nor certifies a completed campaign turn.

use cna_engine::clock::{ClockError, Decision, LandClock, Required, Stage, Work};
use cna_engine::initiative::{
    Choice, Decision::*, Error, GermanCombat, Initiative, MapFacts, Order, Rommel, Scenario,
};
use cna_engine::Side::{self, Axis, Commonwealth};

fn begin(turn: u8) -> Initiative {
    let facts = MapFacts {
        rommel: Rommel::Absent,
        on_map: GermanCombat::None,
        tripoli_tunisia_boxes: GermanCombat::None,
    };
    Initiative::begin(Scenario::FullCampaign, turn, facts).unwrap()
}

// Simulate host slots only as far as the next decision or schedule boundary.
fn simulate_host_slots(clock: &mut LandClock) {
    while let Required::Host(work) = clock.required() {
        clock.complete(clock.revision(), work).unwrap();
    }
}

fn exercise_stages(
    mut initiative: Initiative,
    mut valid_only: Initiative,
    expected_holder: Side,
    expected_first: [Side; 3],
) {
    assert_eq!(initiative, valid_only);
    let Holder(holder) = initiative.decision() else {
        panic!("expected a holder before opening the schedule");
    };
    assert_eq!(holder, expected_holder);
    let mut clock = LandClock::default();
    clock.resolve_initiative(0, holder).unwrap();
    simulate_host_slots(&mut clock);

    // §7.12 (p. 13) illustrates first, last, first with one holder throughout.
    for (number, stage, choice, decision) in [
        (1, Stage::First, Choice::First, Decision::First),
        (2, Stage::Second, Choice::Second, Decision::Second),
        (3, Stage::Third, Choice::First, Decision::First),
    ] {
        assert_eq!(clock.stage(), Some(stage));
        assert_eq!(clock.required(), Required::ChooseOrder(holder));
        assert_eq!(clock.first(), None);
        let before = clock;
        let revision = clock.revision();
        assert_eq!(
            clock.decide(revision - 1, holder, decision),
            Err(ClockError::StaleRevision)
        );
        assert_eq!(clock, before);
        assert_eq!(
            clock.decide(revision, holder.other(), decision),
            Err(ClockError::WrongSide)
        );
        assert_eq!(clock, before);
        assert_eq!(
            initiative.declare(number, holder.other(), choice),
            Err(Error::NotHolder)
        );
        assert_eq!(initiative, valid_only);
        assert_eq!(
            initiative.declare(number + 1, holder, choice),
            Err(Error::WrongStage)
        );
        assert_eq!(initiative, valid_only);

        // A rejected declaration must leave this stage available to the holder.
        let order = initiative.declare(number, holder, choice).unwrap();
        valid_only.declare(number, holder, choice).unwrap();
        let first = expected_first[usize::from(number - 1)];
        assert_eq!(
            order,
            Order {
                player_a: first,
                player_b: first.other()
            }
        );
        clock.decide(revision, holder, decision).unwrap();
        assert_eq!(clock.first(), Some(order.player_a));
        assert_eq!(clock.required(), Required::Host(Work::Weather));
        assert_eq!(clock.initiative(), Some(holder));

        for player in [order.player_a, order.player_b] {
            simulate_host_slots(&mut clock);
            assert_eq!(clock.required(), Required::ChooseCycle(player));
            assert_eq!(clock.phasing(), Some(player));
            clock
                .decide(clock.revision(), player, Decision::Finish)
                .unwrap();
        }
        simulate_host_slots(&mut clock);
    }
    assert_eq!(clock.required(), Required::TurnEnd);
    assert_eq!(
        initiative.declare(4, holder, Choice::First),
        Err(Error::TurnComplete)
    );
    assert_eq!(initiative, valid_only);
}

#[test]
fn full_campaign_opening_assigns_axis_without_a_roll() {
    // §§64.4 and 60.6 (pp. 88, 79) give Italy initiative for the entire first turn.
    let mut initiative = begin(1);
    assert_eq!(initiative.roll(1, 6), Err(Error::NoRollDue));
    assert_eq!(initiative, begin(1));
    exercise_stages(initiative, begin(1), Axis, [Axis, Commonwealth, Axis]);
}

#[test]
fn second_turn_tie_requires_a_fresh_pair_before_any_declaration() {
    // Derived from §7.14 and chart 7.2 (pp. 13, 97): 4+1 = 2+3, then 2+1 < 4+3.
    let mut initiative = begin(2);
    assert_eq!(initiative.roll(4, 2), Ok(NeedPair));
    assert_eq!(
        initiative.declare(1, Axis, Choice::First),
        Err(Error::RollRequired)
    );
    assert_eq!(initiative, begin(2));
    assert_eq!(initiative.roll(3, 0), Err(Error::InvalidDie));
    assert_eq!(initiative, begin(2));
    assert_eq!(initiative.roll(2, 4), Ok(Holder(Commonwealth)));
    let mut valid_only = begin(2);
    valid_only.roll(2, 4).unwrap();
    exercise_stages(
        initiative,
        valid_only,
        Commonwealth,
        [Commonwealth, Axis, Commonwealth],
    );
}
