use anchor_lang::prelude::*;

use crate::state::{Bet, House};

#[derive(Accounts)]
pub struct ResolveBet<'info> {
    #[account(mut, seeds = [b"house"], bump = house.bump)]
    pub house: Account<'info, House>,
    #[account(
        mut,
        seeds = [b"vault", house.key().as_ref()],
        bump = house.vault_bump
    )]
    pub vault: SystemAccount<'info>,
    #[account(
        mut,
        has_one = house,
        has_one = bettor,
        close = bettor
    )]
    pub bet: Account<'info, Bet>,
    /// CHECK: Receives the payout and closed bet rent; constrained by bet.has_one.
    #[account(mut)]
    pub bettor: AccountInfo<'info>,
    /// CHECK: Anchor's instruction sysvar, read only for transaction introspection.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub instructions: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}
