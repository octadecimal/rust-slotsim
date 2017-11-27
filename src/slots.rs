// POSITION
// ============================================================================
#[allow(dead_code)]
#[derive(Debug)]
pub struct Position {
    x: u8,
    y: u8
}

#[allow(dead_code)]
impl Position {
    pub fn new(x: u8, y: u8) -> Position {
        Position {x,y}
    }
}


// LINE
// ============================================================================
#[allow(dead_code)]
#[derive(Debug)]
pub struct Line {
    id: u8,
    indices: Vec<u8>,
    direction: LineDirection
}

#[allow(dead_code)]
#[derive(Debug)]
pub enum LineDirection {
    Left,
    Right
}


// SYMBOL
// ============================================================================
#[allow(dead_code)]
#[derive(Debug)]
pub struct Symbol {
    id: u8,
    wild: bool,
    scatter: bool,
    multiplier: u8
}

#[allow(dead_code)]
impl Symbol {
    pub fn new(id: u8, wild: bool, scatter: bool, multiplier: u8) -> Symbol {
        Symbol{id, wild, scatter, multiplier}
    }
}


// REELSTRIP
// ============================================================================
#[allow(dead_code)]
#[derive(Debug)]
pub struct ReelStrip {
    symbols: Vec<Symbol>,
    length: u8
}


// WINRESULT
// ============================================================================
#[allow(dead_code)]
#[derive(Debug)]
pub struct WinResult {
    symbol: u8,
    pay: u16,
    symbol_count: u8,
    win_type: WinType,
    line: u8,
    multiplier: u8
}

#[allow(dead_code)]
#[derive(Debug)]
pub enum WinType {
    Line,
    AllPays,
    Scatter
}


// ROUNDRESULT
// ============================================================================
#[allow(dead_code)]
#[derive(Debug)]
pub struct RoundResult {
    coin_size: u8,
    line_count: u8,
    symbols: Vec<Symbol>,
    total_win: u32,
    wins: Vec<WinResult>
}