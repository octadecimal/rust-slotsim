extern crate serde;
extern crate serde_json;

use std::fs::File;
use std::io::prelude::*;

#[derive(Debug, Serialize, Deserialize)]
pub struct Settings {
    pub population: u8,
    pub precision: u32,
    pub mutation: f32,
    pub generations: u8,
    pub columns: u8,
    pub rows: u8,
    pub target_rtp: f32,
    pub min_rtp: f32,
    pub max_rtp: f32,
    pub target_winrate: f32,
    pub min_winrate: f32,
    pub max_winrate: f32,
    pub min_hitrate: f32,
    pub min_reelstrip_length: u8,
    pub max_reelstrip_length: u8,
    pub symbols: Vec<SymbolSettings>,
    pub lines: Vec<Vec<u8>>
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SymbolSettings {
    pub name: String,
    pub pays: Vec<u32>,
    pub wild: bool,
    pub scatter: bool
}

pub fn load(path: &str) -> Settings {
    // Open file
    let mut file = File::open(path)
        .expect("Failed to open config");

    // Read file
    let mut data = String::new();
    file.read_to_string(&mut data)
        .expect("Failed to read string");

    let s:Settings = serde_json::from_str(&data)
        .expect("Failed loading json");

    return s;
}
