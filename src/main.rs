#[macro_use]
extern crate serde_derive;

extern crate clap;
extern crate threadpool;
extern crate num_cpus;

mod settings;
mod factory;
mod types;
mod machine;
mod simulator;

use clap::{Arg, App};
use machine::Machine;
use settings::Settings;
use simulator::Simulator;
use factory::create_machines;

fn main() {

    // Handle command line arguments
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

    // Get settings
    let settings = Settings::new(args.value_of("config").unwrap());

    // Create simulate
    let simulator = Simulator::new(num_cpus::get());

    // Generation counter
    let mut generation = 0;

    // Application loop
    loop {
        generation = generation + 1;

        let mut machines;

        if generation == 1 {
            machines = create_machines(&settings);
        } else {
            machines = create_machines(&settings);
        }

        // Simulate generation
        let gen = simulator.simulate(&settings, &machines);
        println!("===============================================================================");
        println!("{}", generation);
        println!("===============================================================================");
    }

}