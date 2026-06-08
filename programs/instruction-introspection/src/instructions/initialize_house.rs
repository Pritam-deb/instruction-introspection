use anchor_lang::prelude::*;

use crate::contexts::InitializeHouse;

pub fn initialize_house(ctx: Context<InitializeHouse>) -> Result<()> {
    let house = &mut ctx.accounts.house;
    house.authority = ctx.accounts.authority.key();
    house.bump = ctx.bumps.house;
    house.vault_bump = ctx.bumps.vault;

    Ok(())
}
