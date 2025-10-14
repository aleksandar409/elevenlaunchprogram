use anchor_lang::prelude::*;

#[event]
pub struct CreateEvent {
    pub creator: Pubkey,
    pub base_mint: Pubkey,
    pub is_shared: bool,
    pub token_reserves: u64,
    pub sol_reserves: u64,
    pub timestamp: i64,
}

#[event]
pub struct TradeEvent {
    pub user: Pubkey,
    pub base_mint: Pubkey,
    pub input_amount: u64,
    pub slot_amount: u64,
    pub sol_reserves: u64,
    pub timestamp: i64,
}

#[event]
pub struct CompleteEvent {
    pub user: Pubkey,
    pub base_mint: Pubkey,
    pub timestamp: i64,
}
