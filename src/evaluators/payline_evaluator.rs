use super::Evaluator;
use slots::*;

#[derive(Debug, Clone)]
pub struct PaylineEvaluator {

}

impl PaylineEvaluator {
    pub fn new() -> PaylineEvaluator {
        PaylineEvaluator {}
    }
}

impl Evaluator for PaylineEvaluator {
    fn evaluate(&self) -> Vec<WinScenario> {
        let output = Vec::new();
        println!("PaylineEvaluator::evaluate()");
        return output;
    }
}