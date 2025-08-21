use anchor_lang::{prelude::*, system_program};
use anchor_spl::{associated_token::AssociatedToken, token::{self,Mint, Token, Transfer}};
use crate::{
    constants::{USER_SEED, VAULT_SEED}, error::LaunchElevenError, main_state, pool, CompleteEvent, MainState, PoolState, TradeEvent, UserInfo
};

#[derive(AnchorDeserialize, AnchorSerialize, Clone, Copy, Debug)]
pub struct BuyInput {
    pub amount: u64,
}

pub fn buy(ctx:Context<ABuy>, input: BuyInput)->Result<()>{
    let main_state = &mut ctx.accounts.main_state;
    require!(main_state.initialized.eq(&true), LaunchElevenError::Uninitialized);
    
    let pool_state = &mut ctx.accounts.pool_state;
    require!(pool_state.complete.eq(&false), LaunchElevenError::BondingCurveComplete);

    let current_time = Clock::get()?.unix_timestamp;
    require!(pool_state.end_time > current_time, LaunchElevenError::BondingCurveExpired);

    let buyer = ctx.accounts.buyer.to_account_info();
    let system_program = ctx.accounts.system_program.to_account_info();

    let user_info = &mut ctx.accounts.user_info;

    let slot_amount = input.amount.checked_div(pool_state.price_per_slot).unwrap();

    user_info.slot = user_info.slot + slot_amount;
    pool_state.liquidity = pool_state.liquidity + input.amount;

    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(), 
            system_program::Transfer {
                from: ctx.accounts.buyer.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            })
        , input.amount
    )?;

    emit!(TradeEvent {
        user: buyer.key(), 
        base_mint: pool_state.base_mint, 
        slot_amount: slot_amount, 
        sol_reserves: pool_state.liquidity, 
        timestamp: Clock::get()?.unix_timestamp,
    });

    if (pool_state.liquidity >= pool_state.hardcap) {
        pool_state.complete = true;
        
        emit!(CompleteEvent {
            user: buyer.key(), 
            base_mint: pool_state.base_mint, 
            timestamp: Clock::get()?.unix_timestamp,
        });
    }

    Ok(())
}

#[derive(Accounts)]
#[instruction(input: BuyInput)]
pub struct ABuy<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    #[account(mut)]
    /// CHECK: this should be set by admin
    pub inf: AccountInfo<'info>,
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

    #[account(
        mut,
        seeds = [VAULT_SEED, pool_state.key().as_ref()],
        bump
    )]
    /// CHECK:
    pub vault: AccountInfo<'info>,

    #[account(address = pool_state.base_mint)]
    pub base_mint: Box<Account<'info, Mint>>,
    
    #[account(
        init_if_needed,
        payer = buyer,
        space = 8 + std::mem::size_of::<UserInfo>(),
        seeds = [USER_SEED, pool_state.key().as_ref(), buyer.key().as_ref()],
        bump
    )]
    pub user_info: Box<Account<'info, UserInfo>>,

    pub system_program: Program<'info, System>,
}
