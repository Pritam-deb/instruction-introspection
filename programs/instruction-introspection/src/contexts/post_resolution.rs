use anchor_lang::prelude::*;

use crate::state::House;

#[derive(Accounts)]
pub struct PostResolution<'info> {
    #[account(address = house.authority)]
    pub authority: Signer<'info>,
    #[account(seeds = [b"house"], bump = house.bump)]
    pub house: Account<'info, House>,
}
