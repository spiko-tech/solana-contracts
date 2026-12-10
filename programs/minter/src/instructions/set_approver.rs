use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::MinterError;
use crate::events::ApproverSet;
use crate::state::{ApproverConfig, MinterConfig};

#[derive(Accounts)]
pub struct SetApprover<'info> {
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
        space = 8 + ApproverConfig::INIT_SPACE,
        seeds = [APPROVER_CONFIG_SEED],
        bump,
    )]
    pub approver_config: Account<'info, ApproverConfig>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub(crate) fn handler(ctx: Context<SetApprover>, new_approver: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.approver_config;
    // Freshly created account reads as Pubkey::default().
    let old_approver = config.approver;
    config.approver = new_approver;
    config.bump = ctx.bumps.approver_config;

    emit!(ApproverSet {
        old_approver,
        new_approver,
    });
    Ok(())
}
