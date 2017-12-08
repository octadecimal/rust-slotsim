#[macro_use]
extern crate serde_derive;

extern crate clap;
extern crate num_cpus;
extern crate rand;
extern crate serde;
extern crate serde_json;
extern crate threadpool;

mod evaluators;
mod genetics;
mod settings;
mod slots;
mod tools;

use clap::{Arg, App};
use genetics::*;
use evaluators::*;
use settings::Settings;


/// Application entry point.
pub fn main() {
    let args = App::new("rust-slotsim")
        .version("0.1.0")
        .author("Dylan Heyes")
        .about("Generates and simulates slot machine math models.")
        .arg(Arg::with_name("config")
            .required(true)
            .short("c")
            .long("config")
            .value_name("FILE")
            .help("Sets the config file")
            .takes_value(true))
        .get_matches();

    let settings = Settings::new(args.value_of("config").unwrap());

    //println!("{:?}", settings);
    //println!("{:?} bytes", std::mem::size_of_val(&settings));

    // Test evaluators and polymorphism
    let mut evals: Vec<Box<Evaluator>> = Vec::new();
    let e1 = PaylineEvaluator::new(/*settings.config.lines.clone()*/);
    let e2 = ScatterEvaluator::new();
    evals.push(Box::new(e1));
    evals.push(Box::new(e2));
    for eval in &evals {
        eval.evaluate();
    }
    for eval in &evals {
        eval.evaluate();
    }

    // Test gene to phenotype (machine)
    let gene = Gene::new(settings.clone());
    let machine = gene.to_phenotype();

    // Test spins
    for _ in 0..1 {
        let round_result = machine.start_round();
    }

    //println!("{:?}", machine);
}