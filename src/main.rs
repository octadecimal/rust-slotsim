extern crate clap;

use clap::{Arg, App};

fn main() {
    handle_arguments();
}

fn handle_arguments() {
    App::new("rust-slotsim")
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
}