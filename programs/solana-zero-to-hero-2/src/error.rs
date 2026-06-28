use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Only the counter authority can increment this counter.")]
    Unauthorized,
    #[msg("Counter overflowed.")]
    CounterOverflow,
}
