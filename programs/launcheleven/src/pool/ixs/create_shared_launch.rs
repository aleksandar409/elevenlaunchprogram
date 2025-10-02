use crate::{
    MainState, PoolState,
    CreateEvent,
    error::LaunchElevenError,
    utils::{check_balance_on_pool_creator},
};
use anchor_lang::{prelude::*, system_program};
use anchor_spl::{
    token_2022::{self, SyncNative, Token2022, TransferChecked},
    token_interface::{Mint, TokenAccount},
    associated_token::AssociatedToken
};

#[derive(AnchorDeserialize, AnchorSerialize, Clone, Copy, Debug)]
pub struct CreateSharedLaunchPoolInput {
    pub price_per_slot: u64,
    pub tokens_per_slot: u64,
    pub hardcap: u64,
    pub token_liq: u64,
    pub token_share: u64,
    pub end_time: i64,
}

pub fn create_shared_launch(ctx: Context<ACreateSharedLaunchPool>, input: CreateSharedLaunchPoolInput) -> Result<()> {
    let main_state = &mut ctx.accounts.main_state;
    require!(main_state.initialized.eq(&true), LaunchElevenError::Uninitialized);

    let creator = ctx.accounts.creator.to_account_info();

    let pool_state = &mut ctx.accounts.pool_state;
    let system_program = ctx.accounts.system_program.to_account_info();
    let token_program = ctx.accounts.token_program.to_account_info();
    let creator_base_ata = &ctx.accounts.creator_base_ata;

    pool_state.owner = creator.key();
    pool_state.base_mint = creator_base_ata.mint;
    pool_state.price_per_slot = input.price_per_slot;
    pool_state.tokens_per_slot = input.tokens_per_slot;
    pool_state.hardcap = input.hardcap;
    pool_state.token_liq = input.token_liq;
    pool_state.token_share = input.token_share;
    pool_state.end_time = input.end_time;

    // let base_transfer_cpi_accounts = Transfer {
    //     from: ctx.accounts.creator_base_ata.to_account_info(),
    //     to: ctx.accounts.reserver_base_ata.to_account_info(),
    //     authority: creator.clone(),
    // };

    // token::transfer(
    //     CpiContext::new(token_program.to_account_info(), base_transfer_cpi_accounts),
    //     input.token_liq + input.token_share,
    // )?;

    let base_transfer_cpi_accounts = TransferChecked {
        from: ctx.accounts.creator_base_ata.to_account_info(),
        mint: ctx.accounts.base_mint.to_account_info(),
        to: ctx.accounts.reserver_base_ata.to_account_info(),
        authority: creator.clone(),
    };

    token_2022::transfer_checked(
        CpiContext::new(token_program.to_account_info(), base_transfer_cpi_accounts),
        input.token_liq + input.token_share,
        ctx.accounts.base_mint.decimals
    )?;

    emit!(CreateEvent {
        creator: ctx.accounts.creator.key(), 
        base_mint: ctx.accounts.base_mint.key(),
        is_shared: true,
        token_reserves: input.token_liq, 
        sol_reserves: input.hardcap, 
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(input: CreateSharedLaunchPoolInput)]
pub struct ACreateSharedLaunchPool<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        mut,
        seeds = [MainState::PREFIX_SEED],
        bump,
    )]
    pub main_state: Box<Account<'info, MainState>>,

    #[account(
        init,
        payer = creator,
        seeds =[
            PoolState::PREFIX_SEED,
            base_mint.key().as_ref(),
        ],
        bump,
        space = 8 + PoolState::MAX_SIZE
    )]
    pub pool_state: Box<Account<'info, PoolState>>,

    pub base_mint: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        init_if_needed,
        payer=creator,
        associated_token::mint = base_mint,
        associated_token::authority = creator,
        constraint = check_balance_on_pool_creator(creator_base_ata.as_ref(), input.token_liq + input.token_share) @ LaunchElevenError::InsufficientFund
    )]
    pub creator_base_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer=creator,
        associated_token::mint = base_mint,
        associated_token::authority = pool_state,
    )]
    pub reserver_base_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}
