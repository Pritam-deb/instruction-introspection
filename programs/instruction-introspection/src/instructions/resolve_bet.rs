use anchor_lang::prelude::*;
use anchor_lang::solana_program::sysvar::instructions::{
    load_current_index_checked, load_instruction_at_checked,
};
use anchor_lang::Discriminator;

use crate::{
    contexts::ResolveBet,
    errors::BettingError,
    state::{House, ResolutionTicket},
};

pub fn resolve_bet(ctx: Context<ResolveBet>, ticket: ResolutionTicket) -> Result<()> {
    require!(!ctx.accounts.bet.resolved, BettingError::BetAlreadyResolved);
    require_keys_eq!(ticket.bet, ctx.accounts.bet.key(), BettingError::TicketBetMismatch);

    let clock = Clock::get()?;
    require!(
        clock.slot <= ticket.expires_slot,
        BettingError::ResolutionTicketExpired
    );

    verify_previous_resolution_instruction(
        &ctx.accounts.instructions.to_account_info(),
        &ctx.accounts.house,
        &ticket,
    )?;

    ctx.accounts.bet.resolved = true;
    ctx.accounts.bet.winning_side = Some(ticket.winning_side);

    if ticket.winning_side == ctx.accounts.bet.side {
        let payout = ctx
            .accounts
            .bet
            .stake
            .checked_mul(2)
            .ok_or(BettingError::MathOverflow)?;

        require!(
            ctx.accounts.vault.lamports() >= payout,
            BettingError::InsufficientVaultBalance
        );

        let house_key = ctx.accounts.house.key();
        let signer_seeds: &[&[&[u8]]] = &[&[
            b"vault",
            house_key.as_ref(),
            &[ctx.accounts.house.vault_bump],
        ]];

        let cpi_accounts = anchor_lang::system_program::Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.bettor.to_account_info(),
        };
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            cpi_accounts,
            signer_seeds,
        );
        anchor_lang::system_program::transfer(cpi_context, payout)?;
    }

    Ok(())
}

fn verify_previous_resolution_instruction(
    instructions: &AccountInfo,
    house: &Account<House>,
    expected_ticket: &ResolutionTicket,
) -> Result<()> {
    let current_index = load_current_index_checked(instructions)?;
    require!(current_index > 0, BettingError::MissingResolutionInstruction);

    let previous_instruction = load_instruction_at_checked(current_index as usize - 1, instructions)?;
    require_keys_eq!(
        previous_instruction.program_id,
        crate::ID,
        BettingError::InvalidResolutionInstruction
    );

    require!(
        previous_instruction.data.len() >= 8,
        BettingError::InvalidResolutionInstruction
    );

    let expected_discriminator = crate::instruction::PostResolution::DISCRIMINATOR;
    require!(
        &previous_instruction.data[..8] == expected_discriminator,
        BettingError::InvalidResolutionInstruction
    );

    let ticket = ResolutionTicket::try_from_slice(&previous_instruction.data[8..])
        .map_err(|_| BettingError::InvalidResolutionInstruction)?;
    require!(
        ticket == *expected_ticket,
        BettingError::ResolutionTicketMismatch
    );
    require!(
        previous_instruction
            .accounts
            .iter()
            .any(|account| account.pubkey == house.authority && account.is_signer),
        BettingError::ResolutionAuthorityMissing
    );

    Ok(())
}
