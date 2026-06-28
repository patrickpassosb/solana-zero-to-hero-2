use anchor_lang::prelude::*;

use crate::{error::ErrorCode, state::Counter};

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(mut)]
    pub counter: Account<'info, Counter>,
    pub authority: Signer<'info>,
}

pub fn handle_increment(ctx: Context<Increment>) -> Result<()> {
    let counter = &mut ctx.accounts.counter;

    require_keys_eq!(
        counter.authority,
        ctx.accounts.authority.key(),
        ErrorCode::Unauthorized
    );

    counter.count = counter
        .count
        .checked_add(1)
        .ok_or(ErrorCode::CounterOverflow)?;

    Ok(())
}
