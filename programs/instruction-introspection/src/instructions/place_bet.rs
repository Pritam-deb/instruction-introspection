use anchor_lang::prelude::*;

use crate::{
    contexts::PlaceBet,
    errors::BettingError,
    state::BetSide,
};

pub fn place_bet(ctx: Context<PlaceBet>, side: BetSide, stake: u64) -> Result<()> {
    require!(stake > 0, BettingError::InvalidAmount);

    let cpi_accounts = anchor_lang::system_program::Transfer {
        from: ctx.accounts.bettor.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
    };
    let cpi_context = CpiContext::new(ctx.accounts.system_program.to_account_info(), cpi_accounts);
    anchor_lang::system_program::transfer(cpi_context, stake)?;

    let bet = &mut ctx.accounts.bet;
    bet.house = ctx.accounts.house.key();
    bet.bettor = ctx.accounts.bettor.key();
    bet.side = side;
    bet.stake = stake;
    bet.resolved = false;

    Ok(())
}
