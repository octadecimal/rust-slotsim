#[macro_use]
extern crate serde_derive;

extern crate clap;
extern crate num_cpus;
extern crate rand;
extern crate serde;
extern crate serde_json;
extern crate threadpool;

mod genetics;
mod machines;
mod settings;
mod simulation;
mod slots;
mod utils;

use clap::{Arg, App};
use genetics::{Gene, Breeder, ReelStripGenome};
use machines::Machine;
use settings::Settings;
use simulation::RoundResult;
use simulation::Simulator;
use slots::Symbol;
use utils::range;


pub fn main() {
    let args = App::new("rust-slotsim")
        .version("0.1.0")
        .author("Dylan Heyes")
        .arg(Arg::with_name("config")
            .required(true)
            .short("c")
            .long("config")
            .value_name("FILE")
            .help("Sets the config file")
            .takes_value(true))
        .get_matches();

    let settings = Settings::new(args.value_of("config").unwrap());

    let symbol = Symbol::new();
    let machine = Machine::new();
    let simulator = Simulator::new();
    let round_result = RoundResult::new();

    let gene = Gene::new(&settings);

    let a = ReelStripGenome::new(&settings);
    println!("{:?}", a.dna);
    let b = ReelStripGenome::new(&settings);
    println!("{:?}", b.dna);

    let c = ReelStripGenome::breed(&settings, &a, &b);
}