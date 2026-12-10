use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::MinterError;
use crate::events::AdminNominationCanceled;
use crate::state::MinterConfig;

#[derive(Accounts)]
pub struct CancelAdminNomination<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [MINTER_CONFIG_SEED],
        bump = minter_config.bump,
        constraint = minter_config.admin == admin.key() @ MinterError::NotAdmin,
        constraint = minter_config.pending_admin.is_some() @ MinterError::Unauthorized,
    )]
    pub minter_config: Account<'info, MinterConfig>,
}

pub(crate) fn handler(ctx: Context<CancelAdminNomination>) -> Result<()> {
    let nominee = ctx.accounts.minter_config.pending_admin.take();
    emit!(AdminNominationCanceled {
        admin: ctx.accounts.admin.key(),
        nominee: nominee.unwrap_or_default(),
    });
    Ok(())
}
