use anchor_lang::prelude::*;

use super::BetSide;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Eq, PartialEq)]
pub struct ResolutionTicket {
    pub bet: Pubkey,
    pub winning_side: BetSide,
    pub nonce: u64,
    pub expires_slot: u64,
}
