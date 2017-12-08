use settings::Settings;
use slots::*;
use tools::{range, range_usize, next_f32};

pub struct Gene {
    settings: Settings,
    reelstrips: Vec<Vec<i32>>
}

impl Gene {

    /// Creates a new gene structure.
    pub fn new(settings: Settings) -> Gene {
        let reelstrips = get_reelstrip_genotypes(&settings);
        Gene { settings, reelstrips }
    }

    /// Returns the phenotype (machine) as described by this gene.
    pub fn to_phenotype(&self) -> Machine {
        let settings = self.settings.clone();
        let symbols = self.settings.symbols.clone();
        let win_scenarios = self.settings.win_scenarios.clone();
        let lines = self.settings.config.lines.clone();
        let reel_strips = self.get_reelstrip_phenotypes();

        let machine = Machine::new(settings, symbols, win_scenarios, lines, reel_strips);

        return machine;
    }

    /// Returns the reelstrip phenotypes (collection of Symbol structs) as described
    /// by the reelstrip genomes.
    fn get_reelstrip_phenotypes(&self) -> Vec<Vec<Symbol>> {
        let mut output = Vec::new();

        for i in 0..self.reelstrips.len() {
            output.push(self.get_reelstrip_phenotype(i));
        }

        return output;
    }

    /// Returns a reelstrip phenotype (collection of Symbol structs) as described
    /// by the reelstrip genome.
    fn get_reelstrip_phenotype(&self, index: usize) -> Vec<Symbol> {
        let mut output = Vec::new();
        let reelstrip = &self.reelstrips[index];

        for i in 0..reelstrip.len() {
            let symbol_id = reelstrip[i];
            if symbol_id > -1 {
                output.push(self.settings.symbols[symbol_id as usize].clone());
            }
        }
        return output;
    }
}

/// Generates reelstrip phenotypes for this gene.
fn get_reelstrip_genotypes(settings: &Settings) -> Vec<Vec<i32>> {
    let mut output = Vec::new();

    for _ in 0..settings.config.columns {
        output.push(get_reelstrip_genotype(&settings));
    }

    return output;
}

/// Generates a reelstrip phenotype for this gene.
fn get_reelstrip_genotype(settings: &Settings) -> Vec<i32> {
    let mut dna: Vec<i32> = vec![-1; settings.config.max_reelstrip_length];
    let n_insertions = range_usize(settings.config.min_reelstrip_length, settings.config.max_reelstrip_length + 1);

    for _ in 0..n_insertions {
        let index;

        loop {
            let random_index = range_usize(0, settings.config.max_reelstrip_length);
            if dna[random_index] == -1 {
                index = random_index;
                break;
            }
        }

        let symbol_id = range_usize(0, settings.symbols.len());
        dna[index] = symbol_id as i32;
    }

    return dna;
}