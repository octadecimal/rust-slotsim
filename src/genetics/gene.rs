use settings::Settings;
use slots::*;

pub struct Gene {
    settings: Settings,
    reelstrips: Vec<Vec<i32>>
}

impl Gene {

    /// Creates a new gene structure.
    pub fn new(settings: Settings) -> Gene {
        let reelstrips = Vec::new();
        Gene { settings, reelstrips }
    }

    /// Returns the phenotype (machine) as described by this gene.
    pub fn to_phenotype(&self) -> Machine {
        let symbols = self.settings.symbols.clone();
        let win_scenarios = self.settings.win_scenarios.clone();
        let lines = self.settings.config.lines.clone();
        let reel_strips = self.get_reelstrip_phenotypes();

        let machine = Machine::new(symbols, win_scenarios, lines, reel_strips);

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
            let symbol_id: usize = reelstrip[i] as usize;
            output.push(self.settings.symbols[symbol_id].clone());
        }

        return output;
    }
}