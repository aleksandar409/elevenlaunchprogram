use crate::{
    constants::NATIVE_MINT_STR,
    MainState, PoolState,
    CreateEvent,
    error::LaunchElevenError,
    utils::{check_balance_on_pool_creator},
    constants::VAULT_SEED,
};
use anchor_lang::{prelude::*, system_program};
use anchor_spl::{
    token_2022::{self, SyncNative, Token2022, TransferChecked},
    token_interface::{Mint, TokenAccount},
    associated_token::AssociatedToken
};

#[derive(AnchorDeserialize, AnchorSerialize, Clone, Copy, Debug)]
pub struct CreateSingleLaunchPoolInput {
    pub sol_liquidity: u64,
    pub token_liquidity: u64,
}

pub fn create_single_launch(ctx: Context<ACreateSingleLaunchPool>, input: CreateSingleLaunchPoolInput) -> Result<()> {
    let main_state = &mut ctx.accounts.main_state;
    require!(main_state.initialized.eq(&true), LaunchElevenError::Uninitialized);

    let creator = ctx.accounts.creator.to_account_info();

    let system_program = ctx.accounts.system_program.to_account_info();
    let token_program = ctx.accounts.token_program.to_account_info();
    let creator_base_ata = &ctx.accounts.creator_base_ata;

    //transfer
    // let base_transfer_cpi_accounts = Transfer {
    //     from: ctx.accounts.creator_base_ata.to_account_info(),
    //     to: ctx.accounts.reserver_base_ata.to_account_info(),
    //     authority: creator.clone(),
    // };

    // token::transfer(
    //     CpiContext::new(token_program.to_account_info(), base_transfer_cpi_accounts),
    //     input.token_liquidity,
    // )?;

    let base_transfer_cpi_accounts = TransferChecked {
        from: ctx.accounts.creator_base_ata.to_account_info(),
        mint: ctx.accounts.base_mint.to_account_info(),
        to: ctx.accounts.reserver_base_ata.to_account_info(),
        authority: creator.clone(),
    };

    token_2022::transfer_checked(
        CpiContext::new(token_program.to_account_info(), base_transfer_cpi_accounts),
        input.token_liquidity,
        ctx.accounts.base_mint.decimals
    )?;

    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(), 
            system_program::Transfer {
                from: ctx.accounts.creator.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            })
        , input.sol_liquidity
    )?;

    emit!(CreateEvent {
        creator: ctx.accounts.creator.key(), 
        base_mint: ctx.accounts.base_mint.key(),
        is_shared: false,
        token_reserves: input.token_liquidity, 
        sol_reserves: input.sol_liquidity, 
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(input: CreateSingleLaunchPoolInput)]
pub struct ACreateSingleLaunchPool<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        mut,
        seeds = [MainState::PREFIX_SEED],
        bump,
    )]
    pub main_state: Box<Account<'info, MainState>>,

    #[account(mut, address = main_state.vault)]
    /// CHECK: this should be set by admin
    pub vault: AccountInfo<'info>,

    pub base_mint: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        init_if_needed,
        payer=creator,
        associated_token::mint = base_mint,
        associated_token::authority = creator,
        constraint = check_balance_on_pool_creator(creator_base_ata.as_ref(), input.token_liquidity) @ LaunchElevenError::InsufficientFund
    )]
    pub creator_base_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer=creator,
        associated_token::mint = base_mint,
        associated_token::authority = vault,
    )]
    pub reserver_base_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}
