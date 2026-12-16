pub const MINTER_CONFIG_SEED: &[u8] = b"minter_config";
pub const MINT_DAILY_LIMIT_SEED: &[u8] = b"mint_daily_limit";
pub const MINT_OPERATION_SEED: &[u8] = b"mint_op";
pub const PENDING_MINT_AUTHORITY_SEED: &[u8] = b"pending_mint_authority";
pub const SECONDS_PER_DAY: i64 = 86400;

pub const STATUS_PENDING: u8 = 1;
pub const STATUS_DONE: u8 = 2;
pub const STATUS_CANCELED: u8 = 3;
pub const MINT_APPROVAL_EXPIRY: i64 = 7 * SECONDS_PER_DAY;
pub const APPROVER_CONFIG_SEED: &[u8] = b"minter_approver";
