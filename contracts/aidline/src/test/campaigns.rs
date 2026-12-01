use super::*;

#[test]
fn creates_campaign_with_goal_from_milestones() {
    let s = Setup::new();
    let id = s.campaign();

    let c = s.client.get_campaign(&id);
    assert_eq!(id, 0);
    assert_eq!(c.goal, 1000);
    assert_eq!(c.status, CampaignStatus::Active);
    assert_eq!(c.kind, CampaignKind::Emergency);
    assert_eq!(s.client.campaign_count(), 1);
}

#[test]
fn rejects_unknown_verifier() {
    let s = Setup::new();
    let stranger = Address::generate(&s.env);
    let res = s.client.try_create_campaign(
        &s.creator,
        &s.beneficiary,
        &stranger,
        &s.token.address,
        &CampaignKind::Climate,
        &String::from_str(&s.env, "ipfs://trees"),
        &(s.env.ledger().timestamp() + DAY),
        &vec![&s.env, 100],
    );
    assert_eq!(res, Err(Ok(Error::NotVerifier)));
}

#[test]
fn rejects_conflict_of_interest() {
    let s = Setup::new();
    let future = s.env.ledger().timestamp() + DAY;
    let uri = String::from_str(&s.env, "ipfs://trees");

    // Verifier is also creator
    let res_creator = s.client.try_create_campaign(
        &s.verifier,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &uri,
        &future,
        &vec![&s.env, 100],
    );
    assert_eq!(res_creator, Err(Ok(Error::ConflictOfInterest)));

    // Verifier is also beneficiary
    let res_beneficiary = s.client.try_create_campaign(
        &s.creator,
        &s.verifier,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &uri,
        &future,
        &vec![&s.env, 100],
    );
    assert_eq!(res_beneficiary, Err(Ok(Error::ConflictOfInterest)));
}

#[test]
fn rejects_bad_milestones_and_deadline() {
    let s = Setup::new();
    let uri = String::from_str(&s.env, "ipfs://x");
    let future = s.env.ledger().timestamp() + DAY;

    let empty = s.client.try_create_campaign(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &uri,
        &future,
        &vec![&s.env],
    );
    assert_eq!(empty, Err(Ok(Error::InvalidMilestones)));

    let negative = s.client.try_create_campaign(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &uri,
        &future,
        &vec![&s.env, 100, -5],
    );
    assert_eq!(negative, Err(Ok(Error::InvalidMilestones)));

    let past = s.client.try_create_campaign(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &uri,
        &s.env.ledger().timestamp(),
        &vec![&s.env, 100],
    );
    assert_eq!(past, Err(Ok(Error::DeadlineInPast)));
}

#[test]
fn rejects_invalid_metadata_uri() {
    let s = Setup::new();
    let future = s.env.ledger().timestamp() + DAY;

    // Empty metadata URI should fail with InvalidMetadataUri
    let empty_uri = String::from_str(&s.env, "");
    let res_empty = s.client.try_create_campaign(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &empty_uri,
        &future,
        &vec![&s.env, 100],
    );
    assert_eq!(res_empty, Err(Ok(Error::InvalidMetadataUri)));

    // 501 bytes should fail with InvalidMetadataUri
    let long_str = "a".repeat(501);
    let long_uri = String::from_str(&s.env, &long_str);
    let res_long = s.client.try_create_campaign(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &long_uri,
        &future,
        &vec![&s.env, 100],
    );
    assert_eq!(res_long, Err(Ok(Error::InvalidMetadataUri)));

    // Exact limit 500 bytes should succeed
    let max_str = "a".repeat(500);
    let max_uri = String::from_str(&s.env, &max_str);
    let ok_res = s.client.try_create_campaign(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &max_uri,
        &future,
        &vec![&s.env, 100],
    );
    assert!(ok_res.is_ok());

    // Valid IPFS URI succeeds
    let ipfs_uri = String::from_str(&s.env, "ipfs://bafybeicg2gg33zrqb33rqd6dffq72u7i7743rqd6d");
    let ok_ipfs = s.client.try_create_campaign(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &ipfs_uri,
        &future,
        &vec![&s.env, 100],
    );
    assert!(ok_ipfs.is_ok());

    // create_campaign_with_due_dates also validates metadata_uri
    let res_due_empty = s.client.try_create_campaign_with_due_dates(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &empty_uri,
        &future,
        &vec![&s.env, 100],
        &vec![&s.env, future - 10],
    );
    assert_eq!(res_due_empty, Err(Ok(Error::InvalidMetadataUri)));

    let res_due_long = s.client.try_create_campaign_with_due_dates(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Climate,
        &long_uri,
        &future,
        &vec![&s.env, 100],
        &vec![&s.env, future - 10],
    );
    assert_eq!(res_due_long, Err(Ok(Error::InvalidMetadataUri)));
}

#[test]
fn rejects_invalid_proof_uri() {
    let s = Setup::new();
    let id = s.campaign();
    let donor = s.donor(1000);
    s.client.donate(&donor, &id, &1000);

    // Empty proof URI should fail with InvalidProofUri
    let empty_proof = String::from_str(&s.env, "");
    let res_empty = s.client.try_approve_milestone(&id, &empty_proof);
    assert_eq!(res_empty, Err(Ok(Error::InvalidProofUri)));

    // 501 bytes should fail with InvalidProofUri
    let long_str = "p".repeat(501);
    let long_proof = String::from_str(&s.env, &long_str);
    let res_long = s.client.try_approve_milestone(&id, &long_proof);
    assert_eq!(res_long, Err(Ok(Error::InvalidProofUri)));

    // Exact limit 500 bytes should succeed (releases milestone 0: 300)
    let max_str = "p".repeat(500);
    let max_proof = String::from_str(&s.env, &max_str);
    let ok_res = s.client.try_approve_milestone(&id, &max_proof);
    assert_eq!(ok_res, Ok(Ok(300)));

    // Valid IPFS URI should succeed (releases milestone 1: 300)
    let ipfs_proof = String::from_str(
        &s.env,
        "ipfs://bafybeicg2gg33zrqb33rqd6dffq72u7i7743rqd6dffq72u7i7743rqd6d",
    );
    let ok_ipfs = s.client.try_approve_milestone(&id, &ipfs_proof);
    assert_eq!(ok_ipfs, Ok(Ok(300)));

    // Valid HTTPS URI should succeed (releases milestone 2: 400)
    let https_proof = String::from_str(&s.env, "https://aidline.org/proofs/milestone-3.pdf");
    let ok_https = s.client.try_approve_milestone(&id, &https_proof);
    assert_eq!(ok_https, Ok(Ok(400)));
}

#[test]
fn donations_are_held_in_escrow() {
    let s = Setup::new();
    let id = s.campaign();
    let donor = s.donor(500);

    s.client.donate(&donor, &id, &200);
    s.client.donate(&donor, &id, &100);

    assert_eq!(s.token.balance(&donor), 200);
    assert_eq!(s.token.balance(&s.client.address), 300);
    assert_eq!(s.client.contribution_of(&id, &donor), 300);
    assert_eq!(s.client.get_campaign(&id).raised, 300);
}

#[test]
fn donation_accepts_partial_amount_when_passing_goal() {
    let s = Setup::new();
    let id = s.campaign(); // goal 1000
    let donor = s.donor(2000);

    // Donating 1500 to a 1000-goal campaign accepts 1000, transfers only 1000, returns 1000
    let accepted = s.client.donate(&donor, &id, &1500);
    assert_eq!(accepted, 1000);
    assert_eq!(s.token.balance(&donor), 1000);
    assert_eq!(s.token.balance(&s.client.address), 1000);
    assert_eq!(s.client.get_campaign(&id).raised, 1000);
    assert_eq!(s.client.contribution_of(&id, &donor), 1000);

    // Fully funded campaign now rejects subsequent donations
    assert_eq!(
        s.client.try_donate(&donor, &id, &10),
        Err(Ok(Error::GoalExceeded))
    );
    assert_eq!(
        s.client.try_donate(&donor, &id, &0),
        Err(Ok(Error::InvalidAmount))
    );
}

#[test]
fn donation_partial_acceptance_with_existing_raised() {
    let s = Setup::new();
    let id = s.campaign(); // goal 1000
    let donor_a = s.donor(1000);
    let donor_b = s.donor(1000);

    // Donor A donates 700 (exact)
    let accepted_a = s.client.donate(&donor_a, &id, &700);
    assert_eq!(accepted_a, 700);
    assert_eq!(s.token.balance(&donor_a), 300);

    // Donor B offers 500 when only 300 is needed
    let accepted_b = s.client.donate(&donor_b, &id, &500);
    assert_eq!(accepted_b, 300);
    assert_eq!(s.token.balance(&donor_b), 700); // only 300 deducted
    assert_eq!(s.client.get_campaign(&id).raised, 1000);
    assert_eq!(s.client.contribution_of(&id, &donor_b), 300);

    // Now campaign is fully funded, rejects any further donations
    let donor_c = s.donor(100);
    assert_eq!(
        s.client.try_donate(&donor_c, &id, &50),
        Err(Ok(Error::GoalExceeded))
    );
}

#[test]
fn milestones_release_in_order_and_complete() {
    let s = Setup::new();
    let id = s.campaign();
    let donor = s.donor(1000);
    s.client.donate(&donor, &id, &1000);

    assert_eq!(s.client.approve_milestone(&id, &s.proof()), 300);
    assert_eq!(s.token.balance(&s.beneficiary), 300);
    assert_eq!(s.client.approve_milestone(&id, &s.proof()), 300);
    assert_eq!(s.client.approve_milestone(&id, &s.proof()), 400);

    let c = s.client.get_campaign(&id);
    assert_eq!(s.token.balance(&s.beneficiary), 1000);
    assert_eq!(c.released, 1000);
    assert_eq!(c.status, CampaignStatus::Completed);
    assert_eq!(
        s.client.try_approve_milestone(&id, &s.proof()),
        Err(Ok(Error::CampaignNotActive))
    );
}

#[test]
fn milestone_needs_enough_funds() {
    let s = Setup::new();
    let id = s.campaign();
    let donor = s.donor(1000);
    s.client.donate(&donor, &id, &299);

    assert_eq!(
        s.client.try_approve_milestone(&id, &s.proof()),
        Err(Ok(Error::MilestoneNotFunded))
    );
}

#[test]
fn removed_verifier_cannot_approve() {
    let s = Setup::new();
    let id = s.campaign();
    let donor = s.donor(1000);
    s.client.donate(&donor, &id, &1000);
    s.client.remove_verifier(&s.admin, &s.verifier);

    assert_eq!(
        s.client.try_approve_milestone(&id, &s.proof()),
        Err(Ok(Error::NotVerifier))
    );
}

#[test]
fn cancelled_campaign_refunds_unreleased_pro_rata() {
    let s = Setup::new();
    let id = s.campaign();
    let alice = s.donor(1000);
    let bob = s.donor(1000);
    s.client.donate(&alice, &id, &600);
    s.client.donate(&bob, &id, &400);
    s.client.approve_milestone(&id, &s.proof()); // 300 released, 700 left

    s.client.cancel_campaign(&s.creator, &id);

    assert_eq!(s.client.refund(&alice, &id), 420);
    assert_eq!(s.client.refund(&bob, &id), 280);
    assert_eq!(s.token.balance(&s.client.address), 0);
    assert_eq!(
        s.client.try_refund(&alice, &id),
        Err(Ok(Error::NothingToRefund))
    );
}

#[test]
fn expired_campaign_allows_refund_and_blocks_activity() {
    let s = Setup::new();
    let id = s.campaign();
    let donor = s.donor(1000);
    s.client.donate(&donor, &id, &500);

    assert_eq!(
        s.client.try_refund(&donor, &id),
        Err(Ok(Error::RefundNotAvailable))
    );

    s.pass_deadline();
    assert_eq!(
        s.client.try_donate(&donor, &id, &10),
        Err(Ok(Error::CampaignExpired))
    );
    assert_eq!(
        s.client.try_approve_milestone(&id, &s.proof()),
        Err(Ok(Error::CampaignExpired))
    );
    assert_eq!(s.client.refund(&donor, &id), 500);
    assert_eq!(s.token.balance(&donor), 1000);
}

#[test]
fn refund_pro_rata_overflow_returns_invalid_amount() {
    let s = Setup::new();
    let donor1_amount: i128 = 2_000_000_000_000_000_000_000_000_000_000;
    let milestones = vec![&s.env, donor1_amount, donor1_amount];
    let id = s.client.create_campaign(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Emergency,
        &String::from_str(&s.env, "ipfs://overflow-refund"),
        &(s.env.ledger().timestamp() + 30 * DAY),
        &milestones,
    );

    let donor1 = s.donor(donor1_amount);
    let donor2 = s.donor(MIN_DONATION_AMOUNT);

    s.client.donate(&donor1, &id, &donor1_amount);
    s.client.donate(&donor2, &id, &MIN_DONATION_AMOUNT);

    s.client.cancel_campaign(&s.creator, &id);

    // donor1: contributed = donor1_amount, unreleased = donor1_amount + MIN_DONATION_AMOUNT.
    // contributed * unreleased overflows i128::MAX -> returns Err(Ok(Error::InvalidAmount))
    assert_eq!(
        s.client.try_refund(&donor1, &id),
        Err(Ok(Error::InvalidAmount))
    );
    assert_eq!(
        s.client.try_refund_for(&donor1, &id),
        Err(Ok(Error::InvalidAmount))
    );
    assert_eq!(s.client.refundable_amount(&id, &donor1), 0);

    // donor2: contributed = MIN_DONATION_AMOUNT, unreleased = donor1_amount + MIN_DONATION_AMOUNT.
    // MIN_DONATION_AMOUNT * (donor1_amount + MIN_DONATION_AMOUNT) does not overflow -> succeeds
    let refunded2 = s.client.refund(&donor2, &id);
    assert_eq!(refunded2, MIN_DONATION_AMOUNT);
}

// ─── Issue #169: Unfunded campaign cancellation & storage cleanup ────────────

#[test]
fn creator_can_cancel_unfunded_campaign_and_clean_up_storage() {
    use crate::types::DataKey;

    let s = Setup::new();
    let v = s.bonded_verifier(1_000, 200);
    let now = s.env.ledger().timestamp();
    let due_dates = vec![&s.env, now + 10 * DAY, now + 20 * DAY];
    let milestones = vec![&s.env, 300, 700];

    let id = s.client.create_campaign_with_due_dates(
        &s.creator,
        &s.beneficiary,
        &v,
        &s.token.address,
        &CampaignKind::Climate,
        &String::from_str(&s.env, "ipfs://mistake"),
        &(now + 30 * DAY),
        &milestones,
        &due_dates,
    );
    assert_eq!(s.client.milestone_due_dates(&id), due_dates);

    // Creator cancels immediately with raised == 0
    s.client.cancel_campaign(&s.creator, &id);
    assert!(!s.env.events().all().events().is_empty());

    let c = s.client.get_campaign(&id);
    assert_eq!(c.status, CampaignStatus::Cancelled);
    assert_eq!(c.raised, 0);

    // Orphaned milestone due date and auxiliary records are removed
    assert!(s.client.milestone_due_dates(&id).is_empty());
    let (has_due_dates, has_start) = s.env.as_contract(&s.client.address, || {
        (
            s.env
                .storage()
                .persistent()
                .has(&DataKey::MilestoneDueDates(id)),
            s.env
                .storage()
                .persistent()
                .has(&DataKey::CampaignStart(id)),
        )
    });
    assert!(!has_due_dates);
    assert!(!has_start);

    // No refunds can be claimed
    let stranger = Address::generate(&s.env);
    assert_eq!(s.client.refundable_amount(&id, &stranger), 0);
    assert_eq!(
        s.client.try_refund(&stranger, &id),
        Err(Ok(Error::NothingToRefund))
    );

    // Verifier assignment was closed so they can deregister and withdraw bond
    s.client.deregister_verifier(&v, &v);
    assert_eq!(s.client.withdraw_bond(&v), 200);
}

#[test]
fn cancelling_funded_campaign_uses_standard_refund_flow() {
    let s = Setup::new();
    let id = s.campaign();
    let donor = s.donor(500);
    s.client.donate(&donor, &id, &500);

    s.client.cancel_campaign(&s.creator, &id);
    assert_eq!(s.client.get_campaign(&id).status, CampaignStatus::Cancelled);
    assert_eq!(s.client.refundable_amount(&id, &donor), 500);
    assert_eq!(s.client.refund(&donor, &id), 500);
}

// ─── Issue #203: Lightweight get_campaign_status view ────────────────────────

#[test]
fn get_campaign_status_matches_lifecycle_states_and_rejects_unknown() {
    let s = Setup::new();

    assert_eq!(
        s.client.try_get_campaign_status(&999),
        Err(Ok(Error::CampaignNotFound))
    );

    // Active
    let active_id = s.campaign();
    assert_eq!(
        s.client.get_campaign_status(&active_id),
        CampaignStatus::Active
    );
    assert_eq!(
        s.client.get_campaign_status(&active_id),
        s.client.get_campaign(&active_id).status
    );

    // Completed
    let completed_id = s.campaign();
    let donor = s.donor(1_000);
    s.client.donate(&donor, &completed_id, &1_000);
    s.client.approve_milestone(&completed_id, &s.proof());
    s.client.approve_milestone(&completed_id, &s.proof());
    s.client.approve_milestone(&completed_id, &s.proof());
    assert_eq!(
        s.client.get_campaign_status(&completed_id),
        CampaignStatus::Completed
    );
    assert_eq!(
        s.client.get_campaign_status(&completed_id),
        s.client.get_campaign(&completed_id).status
    );

    // Cancelled
    let cancelled_id = s.campaign();
    s.client.cancel_campaign(&s.creator, &cancelled_id);
    assert_eq!(
        s.client.get_campaign_status(&cancelled_id),
        CampaignStatus::Cancelled
    );
    assert_eq!(
        s.client.get_campaign_status(&cancelled_id),
        s.client.get_campaign(&cancelled_id).status
    );

    // Expired active campaign still reports stored Active status (matching get_campaign().status)
    s.pass_deadline();
    assert_eq!(
        s.client.get_campaign_status(&active_id),
        s.client.get_campaign(&active_id).status
    );
    assert_eq!(
        s.client.effective_status(&active_id),
        CampaignStatus::Expired
    );

    // Verify lightweight status lookup consumes fewer CPU instructions and memory bytes
    // than loading and deserializing the full Campaign struct.
    s.env.cost_estimate().budget().reset_default();
    let _ = s.client.get_campaign_status(&completed_id);
    let status_cpu = s.env.cost_estimate().budget().cpu_instruction_cost();
    let status_mem = s.env.cost_estimate().budget().memory_bytes_cost();

    s.env.cost_estimate().budget().reset_default();
    let _ = s.client.get_campaign(&completed_id);
    let full_cpu = s.env.cost_estimate().budget().cpu_instruction_cost();
    let full_mem = s.env.cost_estimate().budget().memory_bytes_cost();

    assert!(status_cpu < full_cpu);
    assert!(status_mem < full_mem);
}

// ─── Issue #188: Campaign archiving and dead-state pruning ───────────────────

#[test]
fn archive_campaign_cleans_completed_campaign_storage() {
    use crate::types::DataKey;

    let s = Setup::new();
    let now = s.env.ledger().timestamp();
    let id = s.client.create_campaign_with_due_dates(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Emergency,
        &String::from_str(&s.env, "ipfs://archive-completed"),
        &(now + 30 * DAY),
        &vec![&s.env, 300, 700],
        &vec![&s.env, now + 10 * DAY, now + 20 * DAY],
    );
    let donor = s.donor(1_000);
    s.client.donate(&donor, &id, &1_000);
    s.client.approve_milestone(&id, &s.proof());
    s.client.approve_milestone(&id, &s.proof());
    assert_eq!(s.client.get_campaign_status(&id), CampaignStatus::Completed);

    // Permissionless archival succeeds and emits CampaignArchived.
    s.client.mock_auths(&[]).archive_campaign(&id);
    assert!(!s.env.events().all().events().is_empty());

    assert_eq!(
        s.client.try_get_campaign(&id),
        Err(Ok(Error::CampaignNotFound))
    );
    assert_eq!(
        s.client.try_get_campaign_status(&id),
        Err(Ok(Error::CampaignNotFound))
    );
    assert_eq!(
        s.client.try_archive_campaign(&id),
        Err(Ok(Error::CampaignNotFound))
    );

    s.env.as_contract(&s.client.address, || {
        let p = s.env.storage().persistent();
        assert!(!p.has(&DataKey::Campaign(id)));
        assert!(!p.has(&DataKey::CampaignStatus(id)));
        assert!(!p.has(&DataKey::CampaignDonors(id)));
        assert!(!p.has(&DataKey::CampaignStart(id)));
        assert!(!p.has(&DataKey::MilestoneDueDates(id)));
        assert!(!p.has(&DataKey::MilestoneApprovals(id, 0)));
        assert!(!p.has(&DataKey::MilestoneApprovalProofs(id, 0)));
        assert!(!p.has(&DataKey::Contribution(id, donor.clone())));
        assert!(!p.has(&DataKey::UnmatchedDonation(id, donor.clone())));
    });
}

#[test]
fn archive_campaign_rejects_active_and_unsettled_campaigns() {
    use crate::types::DataKey;

    let s = Setup::new();

    // Unknown campaign fails with CampaignNotFound.
    assert_eq!(
        s.client.try_archive_campaign(&999),
        Err(Ok(Error::CampaignNotFound))
    );

    // Active unfunded campaign fails with CampaignNotActive.
    let active_id = s.campaign();
    assert_eq!(
        s.client.try_archive_campaign(&active_id),
        Err(Ok(Error::CampaignNotActive))
    );

    // Active funded campaign fails with CampaignNotActive.
    let d1 = s.donor(500);
    let d2 = s.donor(500);
    s.client.donate(&d1, &active_id, &500);
    s.client.donate(&d2, &active_id, &500);
    assert_eq!(
        s.client.try_archive_campaign(&active_id),
        Err(Ok(Error::CampaignNotActive))
    );

    // Cancelled funded campaign cannot be archived while any donor still has unrefunded escrow.
    s.client.cancel_campaign(&s.creator, &active_id);
    assert_eq!(
        s.client.try_archive_campaign(&active_id),
        Err(Ok(Error::CampaignNotActive))
    );

    s.client.refund(&d1, &active_id);
    assert_eq!(
        s.client.try_archive_campaign(&active_id),
        Err(Ok(Error::CampaignNotActive))
    );

    // Once 100% of donors have refunded, archival succeeds and prunes all state.
    s.client.refund(&d2, &active_id);
    s.client.archive_campaign(&active_id);
    s.env.as_contract(&s.client.address, || {
        let p = s.env.storage().persistent();
        assert!(!p.has(&DataKey::Campaign(active_id)));
        assert!(!p.has(&DataKey::CampaignStatus(active_id)));
        assert!(!p.has(&DataKey::CampaignDonors(active_id)));
    });

    // Cancelled unfunded campaign (raised == 0) can be archived immediately.
    let unfunded_id = s.campaign();
    s.client.cancel_campaign(&s.creator, &unfunded_id);
    s.client.archive_campaign(&unfunded_id);
    assert_eq!(
        s.client.try_get_campaign(&unfunded_id),
        Err(Ok(Error::CampaignNotFound))
    );

    // Completed campaign with unclaimed streamed payout cannot be archived until claimed.
    let stream_id = s.client.create_campaign_with_streams(
        &s.creator,
        &s.beneficiary,
        &s.verifier,
        &s.token.address,
        &CampaignKind::Emergency,
        &String::from_str(&s.env, "ipfs://archive-stream"),
        &(s.env.ledger().timestamp() + 30 * DAY),
        &vec![&s.env, 1_000],
        &vec![&s.env, 10],
    );
    let sd = s.donor(1_000);
    s.client.donate(&sd, &stream_id, &1_000);
    s.client.approve_milestone(&stream_id, &s.proof());
    assert_eq!(
        s.client.get_campaign_status(&stream_id),
        CampaignStatus::Completed
    );
    assert_eq!(
        s.client.try_archive_campaign(&stream_id),
        Err(Ok(Error::CampaignNotActive))
    );

    s.env
        .ledger()
        .set_timestamp(s.env.ledger().timestamp() + 10 * DAY);
    assert_eq!(s.client.claim_streamed(&stream_id), 1_000);
    s.client.archive_campaign(&stream_id);
    assert_eq!(
        s.client.try_get_campaign(&stream_id),
        Err(Ok(Error::CampaignNotFound))
    );
}
