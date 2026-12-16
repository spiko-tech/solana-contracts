mod common;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;

#[test]
fn test_set_approver_should_set_and_update_approver() {
    let (mut svm, _payer, admin, _initiator) = setup_initialized();

    let approver = setup_approver(&mut svm, &admin);
    assert_eq!(read_approver(&svm), Some(approver.pubkey()));

    let new_approver = Keypair::new();
    advance_slot(&mut svm);
    let ix = ix_set_approver(&admin.pubkey(), &admin.pubkey(), new_approver.pubkey());
    send_tx(&mut svm, &[ix], &admin, &[&admin]).unwrap();
    assert_eq!(read_approver(&svm), Some(new_approver.pubkey()));
}

#[test]
fn test_set_approver_should_fail_if_not_admin() {
    let (mut svm, _payer, _admin, initiator) = setup_initialized();

    advance_slot(&mut svm);
    let ix = ix_set_approver(&initiator.pubkey(), &initiator.pubkey(), initiator.pubkey());
    let result = send_tx(&mut svm, &[ix], &initiator, &[&initiator]);
    assert!(result.is_err());
}

#[test]
fn test_approver_cannot_call_admin_instructions() {
    let (mut svm, _payer, admin, _initiator, mint_pub, _destination, _recipient) =
        setup_with_mint(100_000);
    let approver = setup_approver(&mut svm, &admin);
    let a = approver.pubkey();

    for ix in [
        ix_set_mint_initiator(&a, a),
        ix_set_daily_limit(&a, &mint_pub, &a, u64::MAX),
        ix_set_approver(&a, &a, a),
        ix_nominate_admin(&a, a),
        ix_nominate_mint_authority(&a, &mint_pub, &a, a),
    ] {
        advance_slot(&mut svm);
        let result = send_tx(&mut svm, &[ix], &approver, &[&approver]);
        assert!(result.is_err());
    }
}
