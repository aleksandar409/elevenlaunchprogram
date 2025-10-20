use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::{self, SyncNative, Token2022, TransferChecked},
    token_interface::{Mint, TokenAccount},
    associated_token::AssociatedToken
};
use crate::{
    constants::{USER_SEED, VAULT_SEED}, error::LaunchElevenError, main_state, MainState, PoolState, UserInfo
};

pub fn claim(ctx:Context<ClaimState>)->Result<()>{
    let main_state = &mut ctx.accounts.main_state;
    require!(main_state.initialized.eq(&true), LaunchElevenError::Uninitialized);
    
    let pool_state = &mut ctx.accounts.pool_state;
    // require!(pool_state.complete.eq(&true), LaunchElevenError::BondingCurveIncomplete);

    // let current_time = Clock::get()?.unix_timestamp;
    // require!(pool_state.end_time < current_time, LaunchElevenError::BondingCurveIncomplete);

    let user_info = &mut ctx.accounts.user_info;
    require!(user_info.slot > 0, LaunchElevenError::InsufficientFund);
    let token_amount = user_info.slot.checked_mul(10_u64.checked_pow(ctx.accounts.base_mint.decimals.into()).unwrap()).unwrap();

    let buyer = ctx.accounts.buyer.to_account_info();
    //transfer
    // let base_transfer_cpi_accounts = Transfer {
    //     from: ctx.accounts.reserver_base_ata.to_account_info(),
    //     to: ctx.accounts.buyer_base_ata.to_account_info(),
    //     authority: buyer.clone(),
    // };

    // token::transfer(
    //     CpiContext::new(ctx.accounts.token_program.to_account_info(), base_transfer_cpi_accounts),
    //     token_amount,
    // )?;    
    let base_transfer_cpi_accounts = TransferChecked {
        from: ctx.accounts.reserver_base_ata.to_account_info(),
        mint: ctx.accounts.base_mint.to_account_info(),
        to: ctx.accounts.buyer_base_ata.to_account_info(),
        authority: pool_state.to_account_info()
    };

    token_2022::transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            base_transfer_cpi_accounts, 
            &[&[
                PoolState::PREFIX_SEED,
                pool_state.base_mint.as_ref(),
                &[ctx.bumps.pool_state]
            ]]),
        token_amount,
        ctx.accounts.base_mint.decimals
    )?;

    user_info.slot = 0;

    Ok(())
}

#[derive(Accounts)]
pub struct ClaimState<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    #[account(
        mut,
        seeds = [MainState::PREFIX_SEED],
        bump,
    )]
    pub main_state: Box<Account<'info, MainState>>,
    
    #[account(
        mut,
        seeds = [
            PoolState::PREFIX_SEED,
            base_mint.key().as_ref(), 
        ],
        bump,
    )]
    pub pool_state: Box<Account<'info, PoolState>>,

    #[account(address = pool_state.base_mint)]
    pub base_mint: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        init_if_needed,
        payer = buyer,
        associated_token::mint = base_mint,
        associated_token::authority = pool_state,
    )]
    pub reserver_base_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer = buyer,
        associated_token::mint = base_mint,
        associated_token::authority = buyer,
    )]
    pub buyer_base_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer = buyer,
        space = 8 + std::mem::size_of::<UserInfo>(),
        seeds = [USER_SEED, pool_state.key().as_ref(), buyer.key().as_ref()],
        bump
    )]
    pub user_info: Box<Account<'info, UserInfo>>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}
