mod common;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;

/// Setup at a realistic clock, with one pending mint. Returns (svm, approver, mint, destination).
fn setup_pending(
    salt: u64,
) -> (
    litesvm::LiteSVM,
    Keypair,
    solana_pubkey::Pubkey,
    solana_pubkey::Pubkey,
) {
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(100_000);
    let approver = setup_approver(&mut svm, &admin);

    // litesvm starts at unix time 0, which would hide a missing created_at
    warp_time(&mut svm, 1_800_000_000);
    let ix = ix_initiate_mint(
        &initiator.pubkey(),
        &mint_pub,
        &destination,
        &initiator.pubkey(),
        salt,
        recipient,
        500_000,
    );
    send_tx(&mut svm, &[ix], &initiator, &[&initiator]).unwrap();
    assert_eq!(read_operation_status(&svm, salt), Some(STATUS_PENDING));

    (svm, approver, mint_pub, destination)
}

#[test]
fn test_approve_mint_should_succeed_just_before_expiry() {
    let (mut svm, approver, mint_pub, destination) = setup_pending(30);

    warp_time(&mut svm, MINT_APPROVAL_EXPIRY - 1);
    let ix = ix_approve_mint(&approver.pubkey(), &mint_pub, &destination, 30);
    send_tx(&mut svm, &[ix], &approver, &[&approver]).unwrap();
    assert_eq!(read_operation_status(&svm, 30), Some(STATUS_DONE));
}

#[test]
fn test_approve_mint_should_fail_once_expired() {
    let (mut svm, approver, mint_pub, destination) = setup_pending(31);

    warp_time(&mut svm, MINT_APPROVAL_EXPIRY);
    let ix = ix_approve_mint(&approver.pubkey(), &mint_pub, &destination, 31);
    let result = send_tx(&mut svm, &[ix], &approver, &[&approver]);
    assert!(result.is_err());
    assert_eq!(read_token_balance(&svm, &destination), Some(0));

    // An expired mint can still be canceled
    advance_slot(&mut svm);
    let ix = ix_cancel_mint(&approver.pubkey(), 31);
    send_tx(&mut svm, &[ix], &approver, &[&approver]).unwrap();
    assert_eq!(read_operation_status(&svm, 31), Some(STATUS_CANCELED));
}
