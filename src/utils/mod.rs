mod random;

pub use self::random::{range,range_usize,next_f32};

use rand::Rng;
use rand::distributions::{IndependentSample, Range};