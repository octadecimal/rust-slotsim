use evaluators::Evaluator;
use settings::Settings;
use slots::*;
use tools::*;

#[derive(Debug)]
pub struct Machine {
    settings: Settings,
    symbols: Vec<Symbol>,
    win_scenarios: Vec<WinScenario>,
    lines: Vec<Vec<i32>>,
    reelstrips: Vec<Vec<Symbol>>
}

impl Machine {

    /// Creates a new machine structure.
    pub fn new(settings: Settings, symbols: Vec<Symbol>, win_scenarios: Vec<WinScenario>, lines: Vec<Vec<i32>>, reelstrips: Vec<Vec<Symbol>>) -> Machine {
        Machine { settings, symbols, win_scenarios, lines, reelstrips }
    }

    /// Starts a new round (spin, deal, etc).
    pub fn start_round(&self) -> RoundResult {
        let reels = self.get_random_reels();
        return RoundResult::new();
    }

    /// Gets a set of random, visible symbols for each reel.
    fn get_random_reels(&self) -> Vec<Vec<Symbol>> {
        let mut output = Vec::new();

        for i in 0..self.reelstrips.len() {
            output.push(self.get_random_reel(i, self.settings.config.rows));
        }

        return output;
    }

    /// Gets a set of random, visible symbols.
    fn get_random_reel(&self, reel_index: usize, count: usize) -> Vec<Symbol> {
        let mut output = Vec::new();

        let len =self.reelstrips[reel_index].len();
        let start_index = range_usize(0, len);

        for i in 0..count {
            let index = (start_index + i) % len;
            let symbol = self.reelstrips[reel_index][index].clone();
            output.push(symbol);
        }

        return output;
    }
}

