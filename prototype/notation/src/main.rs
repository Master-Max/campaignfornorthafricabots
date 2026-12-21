use cna_engine::land_cycle::Setup;
use cna_notation::{expand, play, policy::Bots, replay};

const USAGE: &str = "usage: cna-notation record quiet|hold|withdraw
       cna-notation check FILE      replay and compare every result
       cna-notation expand FILE     play out the two plans
       cna-notation seat A|C FILE   what one side is allowed to see";

fn run(args: &[&str]) -> Result<String, String> {
    let load = |path: &str| std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"));
    match args {
        ["record", name] => {
            let bots = match *name {
                "quiet" => Bots::quiet(),
                "hold" => Bots::opposed("B1221"),
                "withdraw" => Bots::opposed("B1220"),
                _ => return Err(USAGE.into()),
            };
            Ok(play(&Setup::practice(), bots)?.host)
        }
        ["check", file] => replay(&load(file)?).map(|_| "Replay matched.\n".into()),
        ["expand", file] => Ok(expand(&load(file)?)?.host),
        ["seat", seat @ ("A" | "C"), file] => {
            let [axis, commonwealth] = replay(&load(file)?)?.seats;
            Ok(if *seat == "A" { axis } else { commonwealth })
        }
        _ => Err(USAGE.into()),
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(text) => print!("{text}"),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
