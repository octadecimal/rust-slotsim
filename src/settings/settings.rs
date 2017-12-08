extern crate serde;
extern crate serde_json;

use std::fs::File;
use std::io::prelude::*;


#[derive(Debug, Serialize, Deserialize)]
pub struct Settings {
    pub population: usize,
    pub precision: usize,
    pub mutation: f32,
    pub generations: i32,
    pub columns: i32,
    pub rows: i32,
    pub target_rtp: f32,
    pub min_rtp: f32,
    pub max_rtp: f32,
    pub target_winrate: f32,
    pub min_winrate: f32,
    pub max_winrate: f32,
    pub min_hitrate: f32,
    pub min_reelstrip_length: i32,
    pub max_reelstrip_length: i32,
    pub symbols: Vec<SymbolSettings>,
    pub lines: Vec<Vec<i32>>
}

impl Settings {
    pub fn new(path: &str) -> Settings {
        // Open file
        let mut file = File::open(path)
            .expect("Failed to open config");

        // Read file
        let mut data = String::new();
        file.read_to_string(&mut data)
            .expect("Failed to read string");

        let settings:Settings = serde_json::from_str(&data)
            .expect("Failed loading json");

        return settings;
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SymbolSettings {
    pub name: String,
    pub pays: Vec<i32>,
    pub wild: bool,
    pub scatter: bool
}