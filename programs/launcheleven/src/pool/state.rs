use anchor_lang::prelude::*;

#[account]
pub struct PoolState {
    pub owner: Pubkey,
    pub base_mint: Pubkey,
    pub price_per_slot: u64,
    pub tokens_per_slot: u64,
    pub hardcap: u64,
    pub token_liq: u64,
    pub token_share: u64,
    pub end_time: i64,
    pub liquidity: u64,
    pub complete: bool,
}

impl PoolState {
    pub const MAX_SIZE: usize = std::mem::size_of::<Self>();
    pub const PREFIX_SEED: &'static [u8] = b"pool";
}
