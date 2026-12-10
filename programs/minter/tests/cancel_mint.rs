mod common;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;

fn initiate(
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
}

#[test]
fn test_cancel_mint_should_set_status_to_canceled() {
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(100_000);
    let approver = setup_approver(&mut svm, &admin);

    let salt = 20u64;
    initiate(
        &mut svm,
        &initiator,
        &mint_pub,
        &destination,
        recipient,
        salt,
        500_000,
    );
    assert_eq!(read_operation_status(&svm, salt), Some(STATUS_PENDING));

    advance_slot(&mut svm);
    let ix = ix_cancel_mint(&approver.pubkey(), salt);
    send_tx(&mut svm, &[ix], &approver, &[&approver]).unwrap();

    assert_eq!(read_operation_status(&svm, salt), Some(STATUS_CANCELED));
}

#[test]
fn test_cancel_mint_should_fail_if_admin() {
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(100_000);
    setup_approver(&mut svm, &admin);

    let salt = 23u64;
    initiate(
        &mut svm,
        &initiator,
        &mint_pub,
        &destination,
        recipient,
        salt,
        500_000,
    );

    advance_slot(&mut svm);
    let ix = ix_cancel_mint(&admin.pubkey(), salt);
    assert_custom_err(
        send_tx(&mut svm, &[ix], &admin, &[&admin]),
        ERR_NOT_APPROVER,
    );
    assert_eq!(read_operation_status(&svm, salt), Some(STATUS_PENDING));
}

#[test]
fn test_cancel_mint_should_fail_if_not_approver() {
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(100_000);
    setup_approver(&mut svm, &admin);

    let salt = 21u64;
    initiate(
        &mut svm,
        &initiator,
        &mint_pub,
        &destination,
        recipient,
        salt,
        500_000,
    );

    advance_slot(&mut svm);
    let ix = ix_cancel_mint(&initiator.pubkey(), salt);
    assert_custom_err(
        send_tx(&mut svm, &[ix], &initiator, &[&initiator]),
        ERR_NOT_APPROVER,
    );
}

#[test]
fn test_cancel_mint_should_fail_without_approver_config() {
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(100_000);

    let salt = 24u64;
    initiate(
        &mut svm,
        &initiator,
        &mint_pub,
        &destination,
        recipient,
        salt,
        500_000,
    );

    advance_slot(&mut svm);
    let ix = ix_cancel_mint(&admin.pubkey(), salt);
    assert_custom_err(
        send_tx(&mut svm, &[ix], &admin, &[&admin]),
        ERR_ACCOUNT_NOT_INITIALIZED,
    );
}

#[test]
fn test_cancel_mint_should_fail_if_not_pending() {
    let (mut svm, _payer, admin, initiator, mint_pub, destination, recipient) =
        setup_with_mint(1_000_000);
    let approver = setup_approver(&mut svm, &admin);

    let salt = 22u64;
    initiate(
        &mut svm,
        &initiator,
        &mint_pub,
        &destination,
        recipient,
        salt,
        100,
    );
    assert_eq!(read_operation_status(&svm, salt), Some(STATUS_DONE));

    advance_slot(&mut svm);
    let ix = ix_cancel_mint(&approver.pubkey(), salt);
    assert!(send_tx(&mut svm, &[ix], &approver, &[&approver]).is_err());
}
