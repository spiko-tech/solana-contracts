use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::MinterError;
use crate::events::MintInitiatorSet;
use crate::state::MinterConfig;

#[derive(Accounts)]
pub struct SetMintInitiator<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [MINTER_CONFIG_SEED],
        bump = minter_config.bump,
        constraint = minter_config.admin == admin.key() @ MinterError::NotAdmin,
    )]
    pub minter_config: Account<'info, MinterConfig>,
}

pub(crate) fn handler(ctx: Context<SetMintInitiator>, new_initiator: Pubkey) -> Result<()> {
    let old_initiator = ctx.accounts.minter_config.mint_initiator;
    ctx.accounts.minter_config.mint_initiator = new_initiator;
    emit!(MintInitiatorSet {
        old_initiator,
        new_initiator,
    });
    Ok(())
}
