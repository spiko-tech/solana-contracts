use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::MinterError;
use crate::state::{ApproverConfig, MintOperation, MinterConfig};

#[derive(Accounts)]
#[instruction(salt: u64)]
pub struct CancelMint<'info> {
    pub approver: Signer<'info>,

    #[account(
        seeds = [MINTER_CONFIG_SEED],
        bump = minter_config.bump,
    )]
    pub minter_config: Account<'info, MinterConfig>,

    #[account(
        mut,
        seeds = [MINT_OPERATION_SEED, salt.to_le_bytes().as_ref()],
        bump = mint_operation.bump,
        constraint = mint_operation.status == STATUS_PENDING @ MinterError::Unauthorized,
    )]
    pub mint_operation: Account<'info, MintOperation>,

    #[account(
        seeds = [APPROVER_CONFIG_SEED],
        bump = approver_config.bump,
        constraint = approver_config.approver == approver.key() @ MinterError::Unauthorized,
    )]
    pub approver_config: Account<'info, ApproverConfig>,
}

pub(crate) fn handler(ctx: Context<CancelMint>, _salt: u64) -> Result<()> {
    ctx.accounts.mint_operation.status = STATUS_CANCELED;
    Ok(())
}
