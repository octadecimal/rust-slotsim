extern crate serde;
extern crate serde_json;

use std::collections::HashMap;
use std::fs::File;
use std::io::prelude::*;

use evaluators::*;
use slots::*;


/// Configuration structure.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub population: usize,
    pub precision: usize,
    pub mutation: f32,
    pub generations: i32,
    pub columns: usize,
    pub rows: usize,
    pub target_rtp: f32,
    pub min_rtp: f32,
    pub max_rtp: f32,
    pub target_winrate: f32,
    pub min_winrate: f32,
    pub max_winrate: f32,
    pub min_hitrate: f32,
    pub min_reelstrip_length: usize,
    pub max_reelstrip_length: usize,
    pub symbols: Vec<SymbolConfig>,
    pub lines: Vec<Vec<i32>>
}


/// Symbol configuration structure.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SymbolConfig {
    pub name: String,
    pub pays: Vec<i32>,
    pub wild: bool,
    pub scatter: bool
}


/// Settings struct. Contains configuration values, as well as additional
/// helper values that are derived from the configuration.
#[derive(Debug, Clone)]
pub struct Settings {
    pub config: Config,
    pub symbols: Vec<Symbol>,
    pub win_scenarios: Vec<WinScenario>,
    //pub evaluators: Vec<Box<Evaluator>>,
    pub payline_evaluator: PaylineEvaluator,
    pub scatter_evaluator: ScatterEvaluator
}

/// Settings implementation.
impl Settings {
    pub fn new(path: &str) -> Settings {

        let mut file = File::open(path)
            .expect("Failed to open config");

        let mut data = String::new();

        file.read_to_string(&mut data)
            .expect("Failed to read string");

        let config:Config = serde_json::from_str(&data)
            .expect("Failed loading json");

        let symbols = generate_symbols(&config);

        let mut win_scenarios = generate_win_scenarios(&config);
        win_scenarios.sort_by(|a, b| b.pay.cmp(&a.pay));

        let evaluators: Vec<Box<Evaluator>> = Vec::new();
        let payline_evaluator = PaylineEvaluator::new(/*config.lines.clone()*/);
        let scatter_evaluator = ScatterEvaluator::new();

        Settings { config, symbols, win_scenarios, /*evaluators,*/ payline_evaluator, scatter_evaluator }
    }
}


/// Generates the symbol types from the configuration.
fn generate_symbols(config: &Config) -> Vec<Symbol> {
    let mut output = Vec::new();
    for i in 0..config.symbols.len() {
        let id = 0;
        let name = &config.symbols[i].name;
        let wild = &config.symbols[i].wild;
        let scatter = &config.symbols[i].scatter;
        let multiplier = 1;
        output.push(Symbol::new(id.clone(), name.clone(), wild.clone(), scatter.clone(), multiplier.clone()));
    }
    return output;
}


/// Generates the win scenarios from the configuration.
fn generate_win_scenarios(config: &Config) -> Vec<WinScenario> {
    let mut output = Vec::new();

    for i in 0..config.symbols.len() {
        for j in 0..config.symbols[i].pays.len() {
            let symbol_id = i;
            let symbol_count = j+1;
            let pay = config.symbols[i].pays[j];

            if pay > 0 {
                output.push(generate_win_scenario(&config, symbol_id, symbol_count, pay));
            }
        }
    }

    return output;
}

/// Generates a win scenario.
fn generate_win_scenario(config: &Config, symbol_id: usize, symbol_count: usize, pay: i32) -> WinScenario {

    let mut sequence = vec![0; config.columns];
    for i in 0..symbol_count {
        sequence[i] = 1;
    }

    let win_type = 1;

    let scenario = WinScenario::new(symbol_id, sequence, symbol_count, pay, win_type);
    println!("{:?}", scenario);

    return scenario;
}