#[derive(Debug, Clone)]
pub struct WinScenario {
    pub symbol_id: usize,
    pub sequence: Vec<i32>,
    pub symbol_count: usize,
    pub pay: i32,
    pub win_type: i32
}

impl WinScenario {
    pub fn new(symbol_id: usize, sequence: Vec<i32>, symbol_count: usize, pay: i32, win_type: i32) -> WinScenario {
        WinScenario { symbol_id, sequence, symbol_count, pay, win_type }
    }
}