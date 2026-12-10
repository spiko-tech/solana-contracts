use anchor_lang::prelude::*;

#[event]
pub struct ApproverSet {
    pub old_approver: Pubkey,
    pub new_approver: Pubkey,
}

#[event]
pub struct MintInitiatorSet {
    pub old_initiator: Pubkey,
    pub new_initiator: Pubkey,
}

#[event]
pub struct DailyLimitSet {
    pub mint: Pubkey,
    pub old_limit: u64,
    pub new_limit: u64,
}

#[event]
pub struct AdminNominated {
    pub admin: Pubkey,
    pub nominee: Pubkey,
}

#[event]
pub struct AdminNominationCanceled {
    pub admin: Pubkey,
    pub nominee: Pubkey,
}

#[event]
pub struct AdminAccepted {
    pub old_admin: Pubkey,
    pub new_admin: Pubkey,
}

#[event]
pub struct MintAuthorityNominated {
    pub mint: Pubkey,
    pub nominee: Pubkey,
}

#[event]
pub struct MintAuthorityNominationCanceled {
    pub mint: Pubkey,
    pub nominee: Pubkey,
}

#[event]
pub struct MintAuthorityAccepted {
    pub mint: Pubkey,
    pub new_authority: Pubkey,
}
