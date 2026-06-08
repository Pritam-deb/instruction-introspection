use anchor_lang::prelude::*;

pub mod errors;
pub mod contexts;
pub mod instructions;
pub mod state;

use contexts::*;
use state::*;

declare_id!("GMGV1G7HmEs8GCTEVn6mCNRHjitSthUgpSXRRrmvz3XA");

#[program]
pub mod instruction_introspection {
    use super::*;

    pub fn initialize_house(ctx: Context<InitializeHouse>) -> Result<()> {
        instructions::initialize_house::initialize_house(ctx)
    }

    pub fn fund_house(ctx: Context<FundHouse>, amount: u64) -> Result<()> {
        instructions::fund_house::fund_house(ctx, amount)
    }

    pub fn place_bet(ctx: Context<PlaceBet>, side: BetSide, stake: u64) -> Result<()> {
        instructions::place_bet::place_bet(ctx, side, stake)
    }

    pub fn post_resolution(ctx: Context<PostResolution>, ticket: ResolutionTicket) -> Result<()> {
        instructions::post_resolution::post_resolution(ctx, ticket)
    }

    pub fn resolve_bet(ctx: Context<ResolveBet>, ticket: ResolutionTicket) -> Result<()> {
        instructions::resolve_bet::resolve_bet(ctx, ticket)
    }
}
