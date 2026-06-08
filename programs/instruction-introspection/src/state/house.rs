use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct House {
    pub authority: Pubkey,
    pub bump: u8,
    pub vault_bump: u8,
}
