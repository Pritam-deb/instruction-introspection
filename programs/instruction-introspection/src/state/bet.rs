use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Bet {
    pub house: Pubkey,
    pub bettor: Pubkey,
    pub side: BetSide,
    pub stake: u64,
    pub resolved: bool,
    pub winning_side: Option<BetSide>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, Eq, InitSpace, PartialEq)]
pub enum BetSide {
    Heads,
    Tails,
}
