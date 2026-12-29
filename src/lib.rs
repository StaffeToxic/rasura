//! Recovers illegible digits of Brazilian fiscal and banking codes from their check digits.

pub mod app;
pub mod boleto;
pub mod conta;
pub mod date;
pub mod nfe;
pub mod solver;
pub mod template;
#[cfg(target_arch = "wasm32")]
mod wasm;
