use anchor_lang::prelude::*;

#[error_code]
pub enum BettingError {
    #[msg("Amount must be greater than zero")]
    InvalidAmount,
    #[msg("The bet has already been resolved")]
    BetAlreadyResolved,
    #[msg("Resolution ticket does not target this bet")]
    TicketBetMismatch,
    #[msg("Resolution ticket has expired")]
    ResolutionTicketExpired,
    #[msg("A post_resolution instruction must immediately precede resolve_bet")]
    MissingResolutionInstruction,
    #[msg("The preceding instruction is not a valid post_resolution instruction")]
    InvalidResolutionInstruction,
    #[msg("Resolution ticket does not match the preceding instruction")]
    ResolutionTicketMismatch,
    #[msg("House authority did not sign the preceding resolution instruction")]
    ResolutionAuthorityMissing,
    #[msg("Vault does not have enough lamports for this payout")]
    InsufficientVaultBalance,
    #[msg("Math overflow")]
    MathOverflow,
}
