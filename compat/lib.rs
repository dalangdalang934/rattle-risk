//! Local rustc preview; the native contracts are not checked.
#[path = "../src/engine.rt"]
mod engine;
pub use engine::{Error, Position, SCALE, expectancy, kelly, size};

mod sizing {
    pub fn notional_risk(equity: u64, quantity: u64, distance: u64) -> u64 {
        let product = u128::from(quantity) * u128::from(distance);
        debug_assert!(product <= u128::from(equity) * u128::from(super::SCALE));
        product.div_ceil(u128::from(super::SCALE)) as u64
    }
}
