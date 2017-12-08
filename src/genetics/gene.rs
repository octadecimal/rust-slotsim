use rand;
use rand::distributions::{IndependentSample, Range};

use settings::Settings;


/// A gene contains all genetic information (genomes) that describes
/// a machine.
pub struct Gene {
    //genome_reelstrips: Vec<Vec<i32>>
}

impl Gene {

    /// Creates a new gene.
    pub fn new(settings: &Settings) -> Gene {
        //let genome_reelstrips = new_genome_reelstrips(settings.min_reelstrip_length, settings.max_reelstrip_length);
        Gene {  }
    }
}


/// Generates and returns a new set of genetic reelstrips.
fn new_genome_reelstrips(min: usize, max: usize) -> Vec<Vec<i32>> {

    // Create output
    let mut output = Vec::new();

    // Add to output
    for _ in 0..5 {
        let result = new_genome_reelstrip(min, max);
        output.push(result);
    }

    // Return output
    return output;
}


/// Generates and returns a new genetic reelstrip.
fn new_genome_reelstrip(min: usize, max: usize) -> Vec<i32> {

    let output = vec![-1; max];
    let range = Range::new(min, max);
    let mut rng = rand::thread_rng();
    let mut num_insertions_remaining = range.ind_sample(&mut rng);

    while num_insertions_remaining < 10 {
        num_insertions_remaining -= 1;
        println!("{}", num_insertions_remaining);
    }

    return output;
}