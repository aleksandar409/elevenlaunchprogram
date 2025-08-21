#![allow(unused)]

use anchor_lang::prelude::*;

pub mod main_state;
pub mod pool;

pub mod constants;
pub mod error;
pub mod utils;

use main_state::*;
use pool::*;

declare_id!("7GiE7Hr2BenLR5JcSoNNZQzStk9VmnHydTzdr1gDCnQv");

#[program]
pub mod launcheleven {
    use super::*;

    pub fn init_main_state(ctx: Context<AInitMainState>) -> Result<()> {
        main_state::init_main_state(ctx)
    }

    pub fn update_main_state(ctx: Context<AUpdateMainState>, input: UpdateMainStateInput) -> Result<()> {
        main_state::update_main_state(ctx, input)
    }

    pub fn create_single_launch(ctx: Context<ACreateSingleLaunchPool>, input: CreateSingleLaunchPoolInput) -> Result<()> {
        pool::create_single_launch(ctx, input)
    }

    pub fn create_shared_launch(ctx: Context<ACreateSharedLaunchPool>, input: CreateSharedLaunchPoolInput) -> Result<()> {
        pool::create_shared_launch(ctx, input)
    }

    pub fn buy(ctx: Context<ABuy>, input: BuyInput) -> Result<()> {
        pool::buy(ctx, input)
    }

    pub fn claim(ctx: Context<ClaimState>) -> Result<()> {
        pool::claim(ctx)
    }

    pub fn withdraw(ctx: Context<AWithdrawState>) -> Result<()> {
        pool::withdraw(ctx)
    }
}
