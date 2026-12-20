//! Private GT1 practice. Keep the §48 I–IV opening and scheduled V.D
//! reading of September 106. Host certifies the §41.5 percentage, IV
//! expenditure and unrelated clock work, including all aircraft activity.
//! Only lane 2, Stage 1 lands here. Reserve one empty §60.33 third-line
//! group at Tripoli. No other traffic, truck movement or onward delivery.
#[allow(dead_code)] // Share the planner without its standalone confirmation and runner.
#[path = "convoy_plan.rs"]
pub mod shipping;

use cna_engine::{
    convoy_plan::{
        receipt::{BoxFuel, Error, Group, Handoff, Host, Outcome, Tripoli, View},
        Interval, OpeningConvoys, Principal, Record, Rulings, Tobruk,
    },
    full_clock::{Decision, FullClock, Input, Landing, Required, Segment, Work},
    ports::Supplies,
    setup::Setup,
    trucks::Supply,
    Side::{Axis, Commonwealth},
};
use shipping::policy::Goal;

pub type Request = (Supply, u32);

/// Take the first complete consignment that fits this group and the
/// current dump. The requester has no use for a partial load.
pub fn choose(view: View, requests: &[Request]) -> Option<Request> {
    if !view.can_load {
        return None;
    }
    requests.iter().copied().find(|&(supply, n)| {
        let stock = match supply {
            Supply::Ammunition => view.stock.ammo,
            Supply::Fuel => view.stock.fuel,
            Supply::Stores => view.stock.stores,
            Supply::Water => return false,
        };
        n > 0
            && n <= stock
            && view
                .group
                .truck
                .capacity(supply, view.group.points)
                .is_ok_and(|max| n <= max)
    })
}

// Trusted host below. Only pass the current owner observation to choose.
pub const RULES: Rulings = Rulings {
    interval: Interval::GameTurn,
    tobruk: Tobruk::Unresolved,
};

pub struct Practice {
    pub plans: Vec<Record>,
    pub prefix: shipping::History,
    pub end: Handoff,
}

impl Practice {
    /// Reconstruct both weeks, the prefix, and all receipt events including
    /// the accepted load (or completion of V.J without a load).
    pub fn replay(&self, setup: &Setup) -> Result<(OpeningConvoys, Handoff), Error> {
        let book = OpeningConvoys::replay(RULES, &self.plans, 4).map_err(Error::Plan)?;
        let clock = FullClock::replay(shipping::CLOCK, &self.prefix).map_err(Error::Clock)?;
        let restored = Tripoli::replay(
            setup,
            &book,
            clock,
            self.end.group,
            &self.end.journal,
            self.end.journal.len(),
        )?;
        Ok((book, restored.finish().map_err(|_| Error::ReplayMismatch)?))
    }
}

fn send(game: &mut Tripoli, action: Host) -> Result<(), Error> {
    game.apply(game.journal().len(), action)
}

// Axis elects to go second. Both sides decline repeats.
pub fn until(game: &mut Tripoli, target: Required) -> Result<(), Error> {
    while game.clock().required != target {
        let action = match game.clock().required {
            Required::Host(work) => Input::Complete(work),
            Required::Joint(work) => {
                send(game, Host::Clock(Input::Seal(Commonwealth, work)))?;
                Input::Seal(Axis, work)
            }
            Required::ChooseOrder(side) => Input::Decide(side, Decision::Second),
            Required::ArrangeOrganization => Input::Arrange(Segment::PRINTED),
            Required::ChooseCycle(side) => Input::Decide(side, Decision::Finish),
            _ => return Err(Error::WrongWindow),
        };
        send(game, Host::Clock(action))?;
    }
    Ok(())
}

pub const ARRIVAL: Work = Work::ConvoyArrival(Landing::ScheduledStage);

pub fn arrive(
    game: &mut Tripoli,
    book: &OpeningConvoys,
    percent: u8,
    stores: u32,
) -> Result<(), Error> {
    until(
        game,
        Required::Host(Work::ConvoyBombing(Landing::ScheduledStage)),
    )?;
    // The planner's weekly port limit and earliest-first policy put all
    // lane 2 cargo in Stage 1. §41.67 / September 085 round per type.
    // The host supplies the losses from the committed manifest.
    let cargo = book.plans().map_err(Error::Plan)?[0]
        .convoys
        .iter()
        .find(|c| c.lane == "2")
        .ok_or(Error::MissingTripoli)?
        .stages[0];
    let lost = |n: u32| (n * u32::from(percent)).div_ceil(100);
    let mut losses = [Supplies::default(); 3];
    losses[0] = Supplies {
        ammo: lost(cargo.ammo),
        fuel: lost(cargo.fuel),
        stores: lost(cargo.stores),
        water: 0,
    };
    send(game, Host::Resolve(Outcome::Bombed { percent, losses }))?;
    send(
        game,
        Host::Expend {
            stores,
            fuel: BoxFuel::ApplySixPercent,
        },
    )?;
    send(game, Host::Clock(Input::Seal(Commonwealth, Work::Stores)))?;
    until(game, Required::Host(ARRIVAL))
}

pub fn discharge(game: &mut Tripoli, efficiency: u8) -> Result<(), Error> {
    send(game, Host::OpenBerth { efficiency })?;
    let cargo = game.remaining().ok_or(Error::WrongWindow)?[0];
    // Exercise full discharge or a closed port. No partial priority ruling.
    if efficiency != 0 && cargo != Supplies::default() {
        send(game, Host::Discharge(cargo))?;
    }
    send(game, Host::Clock(Input::Complete(ARRIVAL)))
}

pub fn run(
    setup: &Setup,
    dice: [u8; 2],
    goals: &[Goal],
    group: Group,
    percent: u8,
    stores: u32,
    requests: &[Request],
) -> Result<Practice, Error> {
    let book = shipping::book(RULES, dice, goals).map_err(Error::Plan)?;
    let (clock, prefix) = shipping::before_schedule().map_err(Error::Plan)?;
    let mut game = Tripoli::start(setup, &book, clock, group)?;
    arrive(&mut game, &book, percent, stores)?;
    discharge(&mut game, 10)?;
    for _ in 0..2 {
        until(&mut game, Required::Host(Work::TruckConvoy))?;
        let mut seat = game.seat(Principal::Logistics(Axis)).unwrap();
        let view = seat.view();
        if let Some((supply, n)) = choose(view, requests) {
            seat.load(view.revision, supply, n)?;
        }
        send(&mut game, Host::Clock(Input::Complete(Work::TruckConvoy)))?;
    }
    until(&mut game, Required::Host(Work::StageEnd))?;
    Ok(Practice {
        plans: book.journal().to_vec(),
        prefix,
        end: game.finish().map_err(|_| Error::WrongWindow)?,
    })
}

#[cfg(not(test))]
fn main() -> Result<(), Error> {
    use cna_engine::{ports::Port::Tripoli, trucks::Truck};
    use shipping::policy::Item;
    let setup = Setup::opening().expect("§60 opening");
    let group = Group {
        truck: Truck::Medium,
        points: 50,
    };
    let goals = [(Tripoli, Item::Stores, 101), (Tripoli, Item::Fuel, 80_000)];
    let requests = [(Supply::Stores, 290), (Supply::Fuel, 6_000)];
    // §41.5 p.107, 201–260 Bomb Points, 11 and 64 respectively.
    for percent in [5, 25] {
        let practice = run(&setup, [1, 2], &goals, group, percent, 50, &requests)?;
        let (_, replay) = practice.replay(&setup)?;
        assert_eq!(replay.journal, practice.end.journal);
        assert_eq!(replay.clock, practice.end.clock);
        println!("Private Tripoli rehearsal, certified {percent}% loss. V.J {:?}, dump {:?}. Replay matched.", replay.load, replay.stock);
    }
    Ok(())
}
