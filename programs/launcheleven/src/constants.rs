use std::str::FromStr;

use anchor_lang::solana_program::pubkey::Pubkey;

pub const NATIVE_MINT_STR: &'static str = "So11111111111111111111111111111111111111112"; //TODO:

pub const FEE_PER_DIV: u128 = 1000;

pub const USER_SEED: &[u8] = b"LAUNCHELEVEN_BONDING_USER_INFO_SEED";
pub const VAULT_SEED: &[u8] = b"LAUNCHELEVEN_BONDING_VAULT_SEED";
