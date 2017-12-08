use settings::Settings;
use utils::{range, range_usize, next_f32};

#[derive(Debug)]
pub struct ReelStripGenome {
    pub dna: Vec<i32>
}

impl ReelStripGenome {

    /// Creates a new, initialized reelstrip genome.
    pub fn new(settings: &Settings) -> ReelStripGenome {

        // Initialize genome to -1
        let mut dna = vec![-1; settings.max_reelstrip_length as usize];

        // Generate random number of insertions
        let mut num_insertions = range(settings.min_reelstrip_length, settings.max_reelstrip_length + 1);

        // Debug
        println!("Insertion count: {}", num_insertions);

        // Insert
        while num_insertions > 0 {

            let mut index = 0;

            // Find unused position
            loop {
                let random_position:usize = range_usize(0, settings.max_reelstrip_length as usize);
                if dna[random_position] == -1 {
                    index = random_position;
                    break;
                }
            }

            // Generate random symbol id
            let symbol_id = range(0, settings.symbols.len() as i32);

            // Insert at position
            dna[index as usize] = symbol_id;

            // Post-process
            num_insertions -= 1;
        }

        // Return struct
        ReelStripGenome { dna }
    }

    /// Breeds two genomes together, producing a child offspring genome
    pub fn breed(settings: &Settings, a: &ReelStripGenome, b: &ReelStripGenome) -> ReelStripGenome {

        // Initialize output genome
        let mut dna = vec![-1; a.dna.len()];

        // Cross
        for i in 0..a.dna.len() {
            if next_f32() <= settings.mutation {
                dna[i] = range(-1, settings.symbols.len() as i32);
            } else if range(0, 2) == 0 {
                dna[i] = a.dna[i];
            } else {
                dna[i] = b.dna[i];
            }
        }

        // Return struct
        ReelStripGenome { dna }
    }
}