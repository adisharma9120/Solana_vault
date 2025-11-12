use anchor_lang::prelude::*;

declare_id!("Hq1bWBKBaqo3hpzYViAJt5h73cj4HD8PoYUq6RPApsPJ");

#[program]
pub mod solana_vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
