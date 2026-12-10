use anchor_lang::prelude::*;

// Append only: Anchor error codes are positional (6000 + index).
#[error_code]
pub enum MinterError {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,
    #[msg("Signer is not the admin")]
    NotAdmin,
    #[msg("Signer is not the approver")]
    NotApprover,
    #[msg("Signer is not the mint initiator")]
    NotInitiator,
}
