use super::*;
use soroban_sdk::{Symbol, TryFromVal, Val, symbol_short};

// ─── Metadata update tests ───────────────────────────────────────────────────

#[test]
fn creator_can_update_metadata_before_donations() {
    let s = Setup::new();
    let id = s.campaign();

    let initial = s.client.get_campaign(&id);
    assert_eq!(
        initial.metadata_uri,
        String::from_str(&s.env, "ipfs://flood-relief")
    );

    let old_uri = initial.metadata_uri.clone();
    let new_uri = String::from_str(&s.env, "ipfs://flood-relief-corrected-story");
    s.client.update_metadata(&id, &new_uri);
    let events = s.env.events().all().filter_by_contract(&s.client.address);
    assert!(
        events.events().iter().any(|ev| {
            let soroban_sdk::xdr::ContractEventBody::V0(body) = &ev.body;
            if body.topics.len() != 2 {
                return false;
            }
            let topic0 = Symbol::try_from_val(&s.env, &body.topics[0]);
            let topic1 = Val::try_from_val(&s.env, &body.topics[1])
                .ok()
                .and_then(|v| u64::try_from_val(&s.env, &v).ok());
            let data = Val::try_from_val(&s.env, &body.data)
                .ok()
                .and_then(|v| <(String, String)>::try_from_val(&s.env, &v).ok());
            topic0 == Ok(symbol_short!("meta_upd"))
                && topic1 == Some(id)
                && data == Some((old_uri.clone(), new_uri.clone()))
        }),
        "MetadataUpdated event should be emitted with old and new URIs"
    );

    let updated = s.client.get_campaign(&id);
    assert_eq!(updated.metadata_uri, new_uri);
}

#[test]
fn metadata_update_validates_uri_bounds_and_cancelled_status() {
    let s = Setup::new();
    let id = s.campaign();

    // Empty URI rejected
    let empty_uri = String::from_str(&s.env, "");
    assert_eq!(
        s.client.try_update_metadata(&id, &empty_uri),
        Err(Ok(Error::InvalidMetadataUri))
    );

    let blank_uri = String::from_str(&s.env, " \t\n");
    assert_eq!(
        s.client.try_update_metadata(&id, &blank_uri),
        Err(Ok(Error::InvalidMetadataUri))
    );

    // 501-byte URI rejected (> MAX_URI_LENGTH)
    let too_long_uri = String::from_str(&s.env, &"a".repeat(501));
    assert_eq!(
        s.client.try_update_metadata(&id, &too_long_uri),
        Err(Ok(Error::UriTooLong))
    );

    // Cancelled campaign rejected
    s.client.cancel_campaign(&s.creator, &id);
    let valid_uri = String::from_str(&s.env, "ipfs://valid-uri");
    assert_eq!(
        s.client.try_update_metadata(&id, &valid_uri),
        Err(Ok(Error::CampaignNotActive))
    );
}

#[test]
fn metadata_update_accepts_uri_at_shared_limit() {
    let s = Setup::new();
    let id = s.campaign();
    let max_uri = String::from_str(&s.env, &"a".repeat(500));

    s.client.update_metadata(&id, &max_uri);

    assert_eq!(s.client.get_campaign(&id).metadata_uri, max_uri);
}

#[test]
fn metadata_update_fails_after_first_donation() {
    let s = Setup::new();
    let id = s.campaign();
    let donor = s.donor(500);

    // First donation
    s.client.donate(&donor, &id, &100);

    let new_uri = String::from_str(&s.env, "ipfs://too-late-story");
    let res = s.client.try_update_metadata(&id, &new_uri);
    assert_eq!(res, Err(Ok(Error::DonationsAlreadyStarted)));
}

#[test]
fn metadata_update_requires_creator_auth() {
    let s = Setup::new();
    let id = s.campaign();
    let new_uri = String::from_str(&s.env, "ipfs://new-story");

    // Call without creator authorization
    let res = s.client.mock_auths(&[]).try_update_metadata(&id, &new_uri);
    assert!(res.is_err());
}

#[test]
fn metadata_update_fails_for_expired_or_nonexistent_campaign() {
    let s = Setup::new();
    let uri = String::from_str(&s.env, "ipfs://test");

    // Nonexistent
    assert_eq!(
        s.client.try_update_metadata(&999, &uri),
        Err(Ok(Error::CampaignNotFound))
    );

    // Expired
    let id = s.campaign();
    s.pass_deadline();
    assert_eq!(
        s.client.try_update_metadata(&id, &uri),
        Err(Ok(Error::CampaignExpired))
    );
}
