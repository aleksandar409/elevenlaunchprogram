use anchor_lang::prelude::*;

declare_id!("97ctRgSfAgcmnRd5VxcimvuEgasZDFFGDaLpWFebNERV");

#[program]
pub mod launcheleven {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
