mod payline_evaluator;
mod scatter_evaluator;

use slots::*;

pub use self::payline_evaluator::PaylineEvaluator;
pub use self::scatter_evaluator::ScatterEvaluator;


pub trait Evaluator {
    fn evaluate(&self) -> Vec<WinScenario>;
}