use anchor_lang::prelude::*;

#[account]
pub struct Counter {
    pub authority: Pubkey,
    pub count: u64,
}

impl Counter {
    pub const INIT_SPACE: usize = 32 + 8;
}
