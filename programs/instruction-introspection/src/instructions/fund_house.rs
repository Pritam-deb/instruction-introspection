use anchor_lang::prelude::*;

use crate::{contexts::FundHouse, errors::BettingError};

pub fn fund_house(ctx: Context<FundHouse>, amount: u64) -> Result<()> {
    require!(amount > 0, BettingError::InvalidAmount);

    let cpi_accounts = anchor_lang::system_program::Transfer {
        from: ctx.accounts.authority.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
    };
    let cpi_context = CpiContext::new(ctx.accounts.system_program.to_account_info(), cpi_accounts);
    anchor_lang::system_program::transfer(cpi_context, amount)
}
