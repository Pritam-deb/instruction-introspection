use anchor_lang::prelude::*;

use crate::state::{Bet, House};

#[derive(Accounts)]
pub struct PlaceBet<'info> {
    #[account(mut)]
    pub bettor: Signer<'info>,
    #[account(seeds = [b"house"], bump = house.bump)]
    pub house: Account<'info, House>,
    #[account(
        mut,
        seeds = [b"vault", house.key().as_ref()],
        bump = house.vault_bump
    )]
    pub vault: SystemAccount<'info>,
    #[account(init, payer = bettor, space = 8 + Bet::INIT_SPACE)]
    pub bet: Account<'info, Bet>,
    pub system_program: Program<'info, System>,
}
