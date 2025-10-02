use crate::{
    constants::NATIVE_MINT_STR,
};
use anchor_spl::token_interface::TokenAccount;

pub fn check_balance_on_pool_creator(ata: &TokenAccount, require_amount: u64) -> bool {
    if (ata.mint.to_string() == NATIVE_MINT_STR) {
        return true;
    }
    if ata.amount < require_amount {
        return false;
    }
    true
}
