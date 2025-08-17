use crate::{
    constants::{VIRT_SOL_RESERVE},
    MainState,
    error::PumpFunError
};
use anchor_lang::prelude::*;
use std::str::FromStr;

pub fn init_main_state(ctx: Context<AInitMainState>) -> Result<()> {
    let state = &mut ctx.accounts.main_state;
    require!(state.initialized.eq(&false), PumpFunError::AlreadyInitialized);

    state.initialized = true;
    state.owner = ctx.accounts.owner.key();
    state.fee_recipient = ctx.accounts.fee_recipient.key();
    state.vault = ctx.accounts.vault.key();
    Ok(())
}

#[derive(Accounts)]
pub struct AInitMainState<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut
    )]
    /// CHECK:
    pub fee_recipient: AccountInfo<'info>,

    #[account(
        mut
    )]
    /// CHECK:
    pub vault: AccountInfo<'info>,

    #[account(
        init,
        payer = owner,
        seeds = [MainState::PREFIX_SEED],
        bump,
        space = 8 + MainState::MAX_SIZE
    )]
    pub main_state: Account<'info, MainState>,

    pub system_program: Program<'info, System>,
}
