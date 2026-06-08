use anchor_lang::prelude::*;

use crate::state::House;

#[derive(Accounts)]
pub struct FundHouse<'info> {
    #[account(mut, address = house.authority)]
    pub authority: Signer<'info>,
    #[account(seeds = [b"house"], bump = house.bump)]
    pub house: Account<'info, House>,
    #[account(
        mut,
        seeds = [b"vault", house.key().as_ref()],
        bump = house.vault_bump
    )]
    pub vault: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}
