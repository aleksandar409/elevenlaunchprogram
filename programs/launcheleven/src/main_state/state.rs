use anchor_lang::prelude::*;

#[account]
pub struct MainState {
    pub initialized: bool,
    pub owner: Pubkey,
    pub fee_recipient: Pubkey,
    pub vault: Pubkey,
    pub trading_fee: u64,
}

impl MainState {
    pub const MAX_SIZE: usize = std::mem::size_of::<Self>();
    pub const PREFIX_SEED: &'static [u8] = b"main";
}
