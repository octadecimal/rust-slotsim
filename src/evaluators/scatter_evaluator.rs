use super::Evaluator;
use slots::*;

#[derive(Debug, Clone)]
pub struct ScatterEvaluator {

}

impl ScatterEvaluator {
    pub fn new() -> ScatterEvaluator {
        ScatterEvaluator {}
    }
}

impl Evaluator for ScatterEvaluator {
    fn evaluate(&self) -> Vec<WinScenario> {
        let output = Vec::new();
        println!("ScatterEvaluator::evaluate()");
        return output;
    }
}