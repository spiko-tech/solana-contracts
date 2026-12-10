mod common;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;

/// Initiates a mint above the daily limit so it ends up PENDING.
fn pending_mint(
    svm: &mut litesvm::LiteSVM,
    initiator: &Keypair,
    mint: &solana_pubkey::Pubkey,
    destination: &solana_pubkey::Pubkey,
    recipient: solana_pubkey::Pubkey,
    salt: u64,
    amount: u64,
) {
    advance_slot(svm);
    let ix = ix_initiate_mint(
        &initiator.pubkey(),
        mint,
        destination,
        &initiator.pubkey(),
        salt,
        recipient,
        amount,
    );
    send_tx(svm, &[ix], initiator, &[initiator]).unwrap();
    assert_eq!(read_operation_status(svm, salt), Some(STATUS_PENDING));
}

#[test]
fn test_approve_mint_should_mint_tokens_for_pending_operation() {
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(100_000);
    let approver = setup_approver(&mut svm, &admin);

    let salt = 10u64;
    let amount = 500_000u64;
    pending_mint(
        &mut svm,
        &initiator,
        &mint_pub,
        &destination,
        recipient,
        salt,
        amount,
    );

    advance_slot(&mut svm);
    let ix = ix_approve_mint(&approver.pubkey(), &mint_pub, &destination, salt);
    send_tx(&mut svm, &[ix], &approver, &[&approver]).unwrap();

    assert_eq!(read_operation_status(&svm, salt), Some(STATUS_DONE));
    assert_eq!(read_token_balance(&svm, &destination), Some(amount));
}

#[test]
fn test_approve_mint_should_fail_if_admin() {
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(100_000);
    setup_approver(&mut svm, &admin);

    let salt = 13u64;
    pending_mint(
        &mut svm,
        &initiator,
        &mint_pub,
        &destination,
        recipient,
        salt,
        500_000,
    );

    advance_slot(&mut svm);
    let ix = ix_approve_mint(&admin.pubkey(), &mint_pub, &destination, salt);
    assert_custom_err(
        send_tx(&mut svm, &[ix], &admin, &[&admin]),
        ERR_NOT_APPROVER,
    );
    assert_eq!(read_operation_status(&svm, salt), Some(STATUS_PENDING));
}

#[test]
fn test_approve_mint_should_fail_if_not_approver() {
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(100_000);
    setup_approver(&mut svm, &admin);

    let salt = 11u64;
    pending_mint(
        &mut svm,
        &initiator,
        &mint_pub,
        &destination,
        recipient,
        salt,
        500_000,
    );

    advance_slot(&mut svm);
    let ix = ix_approve_mint(&initiator.pubkey(), &mint_pub, &destination, salt);
    assert_custom_err(
        send_tx(&mut svm, &[ix], &initiator, &[&initiator]),
        ERR_NOT_APPROVER,
    );
}

#[test]
fn test_approve_mint_should_fail_without_approver_config() {
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(100_000);

    let salt = 14u64;
    pending_mint(
        &mut svm,
        &initiator,
        &mint_pub,
        &destination,
        recipient,
        salt,
        500_000,
    );

    advance_slot(&mut svm);
    let ix = ix_approve_mint(&admin.pubkey(), &mint_pub, &destination, salt);
    assert_custom_err(
        send_tx(&mut svm, &[ix], &admin, &[&admin]),
        ERR_ACCOUNT_NOT_INITIALIZED,
    );
}

#[test]
fn test_approve_mint_should_fail_if_not_pending() {
    // Within limit -> STATUS_DONE immediately
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(1_000_000);
    let approver = setup_approver(&mut svm, &admin);

    advance_slot(&mut svm);
    let salt = 12u64;
    let ix = ix_initiate_mint(
        &initiator.pubkey(),
        &mint_pub,
        &destination,
        &initiator.pubkey(),
        salt,
        recipient,
        100,
    );
    send_tx(&mut svm, &[ix], &initiator, &[&initiator]).unwrap();
    assert_eq!(read_operation_status(&svm, salt), Some(STATUS_DONE));

    advance_slot(&mut svm);
    let ix = ix_approve_mint(&approver.pubkey(), &mint_pub, &destination, salt);
    assert!(send_tx(&mut svm, &[ix], &approver, &[&approver]).is_err());
}
