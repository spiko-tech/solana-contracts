mod common;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;

#[test]
fn test_set_approver_should_create_then_update_config() {
    let (mut svm, _payer, admin, _initiator) = setup_initialized();
    assert_eq!(read_approver(&svm), None);

    let approver = setup_approver(&mut svm, &admin);
    assert_eq!(read_approver(&svm), Some(approver.pubkey()));

    // Second call reuses the account (init_if_needed)
    let next = Keypair::new();
    advance_slot(&mut svm);
    let ix = ix_set_approver(&admin.pubkey(), &admin.pubkey(), next.pubkey());
    send_tx(&mut svm, &[ix], &admin, &[&admin]).unwrap();
    assert_eq!(read_approver(&svm), Some(next.pubkey()));
}

#[test]
fn test_set_approver_should_accept_separate_payer() {
    let (mut svm, payer, admin, _initiator) = setup_initialized();
    let approver = Keypair::new();

    advance_slot(&mut svm);
    let ix = ix_set_approver(&admin.pubkey(), &payer.pubkey(), approver.pubkey());
    send_tx(&mut svm, &[ix], &payer, &[&payer, &admin]).unwrap();
    assert_eq!(read_approver(&svm), Some(approver.pubkey()));
}

#[test]
fn test_set_approver_should_fail_if_not_admin() {
    let (mut svm, _payer, admin, initiator) = setup_initialized();

    // Before ApproverConfig exists
    advance_slot(&mut svm);
    let ix = ix_set_approver(&initiator.pubkey(), &initiator.pubkey(), initiator.pubkey());
    assert_custom_err(
        send_tx(&mut svm, &[ix], &initiator, &[&initiator]),
        ERR_NOT_ADMIN,
    );

    // The approver cannot rotate itself or anyone else
    let approver = setup_approver(&mut svm, &admin);
    advance_slot(&mut svm);
    let ix = ix_set_approver(
        &approver.pubkey(),
        &approver.pubkey(),
        Keypair::new().pubkey(),
    );
    assert_custom_err(
        send_tx(&mut svm, &[ix], &approver, &[&approver]),
        ERR_NOT_ADMIN,
    );
    assert_eq!(read_approver(&svm), Some(approver.pubkey()));
}

#[test]
fn test_approver_cannot_call_admin_instructions() {
    let (mut svm, _payer, admin, _initiator, mint_pub, _destination, _recipient) =
        setup_with_mint(100_000);
    let approver = setup_approver(&mut svm, &admin);
    let a = approver.pubkey();

    let ixs = [
        ix_set_mint_initiator(&a, a),
        ix_set_daily_limit(&a, &mint_pub, &a, u64::MAX),
        ix_set_approver(&a, &a, a),
        ix_nominate_admin(&a, a),
        ix_nominate_mint_authority(&a, &mint_pub, &a, a),
    ];
    for ix in ixs {
        advance_slot(&mut svm);
        assert_custom_err(
            send_tx(&mut svm, &[ix], &approver, &[&approver]),
            ERR_NOT_ADMIN,
        );
    }

    // Cancel instructions need something pending to reach the admin check meaningfully.
    advance_slot(&mut svm);
    let ix = ix_nominate_admin(&admin.pubkey(), Keypair::new().pubkey());
    send_tx(&mut svm, &[ix], &admin, &[&admin]).unwrap();
    advance_slot(&mut svm);
    let ix = ix_nominate_mint_authority(
        &admin.pubkey(),
        &mint_pub,
        &admin.pubkey(),
        Keypair::new().pubkey(),
    );
    send_tx(&mut svm, &[ix], &admin, &[&admin]).unwrap();

    for ix in [
        ix_cancel_admin_nomination(&a),
        ix_cancel_mint_authority_nomination(&a, &mint_pub),
    ] {
        advance_slot(&mut svm);
        assert_custom_err(
            send_tx(&mut svm, &[ix], &approver, &[&approver]),
            ERR_NOT_ADMIN,
        );
    }
}

#[test]
fn test_initiate_mint_should_fail_with_not_initiator() {
    let (mut svm, _payer, admin, _initiator, mint_pub, destination, recipient) =
        setup_with_mint(100_000);
    let approver = setup_approver(&mut svm, &admin);

    advance_slot(&mut svm);
    let ix = ix_initiate_mint(
        &approver.pubkey(),
        &mint_pub,
        &destination,
        &approver.pubkey(),
        99,
        recipient,
        1,
    );
    assert_custom_err(
        send_tx(&mut svm, &[ix], &approver, &[&approver]),
        ERR_NOT_INITIATOR,
    );
}
