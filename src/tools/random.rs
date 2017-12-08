use rand;
use rand::distributions::{IndependentSample, Range};
use rand::Rng;

/// Returns a random i32 between the min and max bounds.
pub fn range(min: i32, max: i32) -> i32 {
    let between = Range::new(min, max);
    let mut rng = rand::thread_rng();
    between.ind_sample(&mut rng)
}

/// Returns a random usize between the min and max bounds.
pub fn range_usize(min: usize, max: usize) -> usize {
    let between = Range::new(min, max);
    let mut rng = rand::thread_rng();
    between.ind_sample(&mut rng)
}

/// Returns a random float32.
pub fn next_f32() -> f32 {
    rand::thread_rng().next_f32()
}