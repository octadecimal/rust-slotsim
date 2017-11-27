extern crate clap;
extern crate serde;
extern crate serde_json;
#[macro_use]
extern crate serde_derive;

mod config;
mod simulator;
mod slots;
mod state;

use clap::{Arg, App};
use config::Settings;
use simulator::Simulator;
use state::State;


/// Entry point.
fn main() {
    let state = initialize_state();
    let simulator = initialize_simulator();
}

/// Initializes the application state.
fn initialize_state() -> State {
    // Parse command line arguments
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

    // Create state
    let settings = config::load(args.value_of("config").unwrap());
    State::new(settings)
}

/// Initializes the simulator.
fn initialize_simulator() -> Simulator {
    Simulator::new()
}