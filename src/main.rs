#[macro_use]
extern crate serde_derive;

extern crate clap;
extern crate num_cpus;
extern crate rand;
extern crate serde;
extern crate serde_json;
extern crate threadpool;

mod settings;
mod slots;

use clap::{Arg, App};
use settings::Settings;

/// Application entry point.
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

    println!("{:?}", settings);
    println!("{:?} bytes", std::mem::size_of::<Settings>());
}