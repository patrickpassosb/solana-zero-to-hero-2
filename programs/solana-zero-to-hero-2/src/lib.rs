pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use instructions::*;
pub use state::*;

declare_id!("AWhSJEmrnS7wSQWh4CbxC9RivSLGjpYt9dr2CRUQ4sn9");

#[program]
pub mod solana_zero_to_hero_2 {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        initialize::handle_initialize(ctx)
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        increment::handle_increment(ctx)
    }
}
