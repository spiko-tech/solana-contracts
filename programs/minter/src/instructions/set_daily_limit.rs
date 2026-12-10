use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;

use crate::constants::*;
use crate::errors::MinterError;
use crate::events::DailyLimitSet;
use crate::state::{MintDailyLimit, MinterConfig};

#[derive(Accounts)]
pub struct SetDailyLimit<'info> {
    pub admin: Signer<'info>,

    #[account(
        seeds = [MINTER_CONFIG_SEED],
        bump = minter_config.bump,
        constraint = minter_config.admin == admin.key() @ MinterError::NotAdmin,
    )]
    pub minter_config: Account<'info, MinterConfig>,

    #[account(
        init_if_needed,
        payer = payer,
        space = 8 + MintDailyLimit::INIT_SPACE,
        seeds = [MINT_DAILY_LIMIT_SEED, mint.key().as_ref()],
        bump,
    )]
    pub mint_daily_limit: Account<'info, MintDailyLimit>,

    pub mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub(crate) fn handler(ctx: Context<SetDailyLimit>, limit: u64) -> Result<()> {
    let clock = Clock::get()?;
    let current_day = clock
        .unix_timestamp
        .checked_div(SECONDS_PER_DAY)
        .ok_or(MinterError::ArithmeticOverflow)?;

    let daily_limit = &mut ctx.accounts.mint_daily_limit;
    daily_limit.reset_if_new_day(current_day);
    let old_limit = daily_limit.limit;
    daily_limit.limit = limit;
    daily_limit.bump = ctx.bumps.mint_daily_limit;

    emit!(DailyLimitSet {
        mint: ctx.accounts.mint.key(),
        old_limit,
        new_limit: limit,
    });

    Ok(())
}
