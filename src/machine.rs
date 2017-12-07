use types::roundresult::RoundResult;

#[derive(Copy, Clone)]
pub struct Machine {
    pub id: usize
}

impl Machine {
    pub fn new(id: usize) -> Machine {
        Machine { id }
    }
    pub fn simulate(&self, precision: usize) {
        for _ in 0..precision {
            self.start_round();
        }
        println!("Done: {}", self.id);
    }
    fn start_round(&self) -> RoundResult {
        return RoundResult::new();
    }
}