use slots::*;

pub struct Machine {
    symbols: Vec<Symbol>,
    win_scenarios: Vec<WinScenario>,
    lines: Vec<Vec<i32>>,
    reelstrips: Vec<Vec<Symbol>>
}

impl Machine {
    pub fn new(symbols: Vec<Symbol>, win_scenarios: Vec<WinScenario>, lines: Vec<Vec<i32>>, reelstrips: Vec<Vec<Symbol>>) -> Machine {
        Machine { symbols, win_scenarios, lines, reelstrips }
    }
}