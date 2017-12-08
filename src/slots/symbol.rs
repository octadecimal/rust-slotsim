#[derive(Debug, Clone)]
pub struct Symbol {
    id: usize,
    name: String,
    wild: bool,
    scatter: bool,
    multiplier: i32
}

impl Symbol {
    pub fn new(id: usize, name: String, wild: bool, scatter: bool, multiplier: i32) -> Symbol {
        Symbol { id, name, wild, scatter, multiplier }
    }
}