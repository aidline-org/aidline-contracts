use soroban_sdk::contracterror;

/// Typed error codes returned by the Aidline Soroban contract (`#1`–`#69`).
///
/// Each variant carries a stable `u32` discriminant embedded in the Soroban
/// contract spec and generated TypeScript bindings. Doc comments capture the
/// exact triggering conditions, HTTP/RPC equivalence for indexers and APIs,
/// and recommended caller resolution.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// Caller lacks required role/ownership authorization or attempted a forbidden address assignment (such as designating the contract address as beneficiary or admin-self actions).
    ///
    /// - **HTTP/RPC equivalence:** `403 Forbidden` (Soroban host auth or contract authorization check failed).
    /// - **Resolution:** Sign the transaction with the authorized admin, role holder, creator, donor, or assigned verifier address, and avoid passing the contract address as a target actor.
    Unauthorized = 1,

    /// No campaign exists in persistent storage for the supplied `campaign_id`.
    ///
    /// - **HTTP/RPC equivalence:** `404 Not Found`.
    /// - **Resolution:** Verify `campaign_id` against `campaign_count()` (`0..campaign_count`) before retrying.
    CampaignNotFound = 2,

    /// Supplied campaign deadline or milestone due date is not strictly in the future (`timestamp <= ledger_timestamp`).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Set `deadline` and all milestone due dates to Unix timestamps strictly greater than the current ledger timestamp.
    DeadlineInPast = 3,

    /// Campaign milestone list or due-date schedule is invalid (empty, exceeds 20 milestones, contains non-positive amounts, overflows `i128`, or has mismatched/non-increasing/out-of-range due dates).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Provide `1..=20` strictly positive milestone amounts whose sum fits in `i128`, and if due dates are provided, match the milestone count with strictly increasing timestamps `<= deadline`.
    InvalidMilestones = 4,

    /// Numeric amount, fee, delay, or minimum-donation parameter is out of bounds (non-positive donation/slash/matching amount, negative bond/min-donation, fee `> 200` bps, delay `> 90` days, or arithmetic overflow).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Ensure amounts satisfy function bounds (`>= 10` stroops for donations, `<= 200` bps for platform fee, `<= 90` days for bond withdrawal delay, positive values for slashing/matching).
    InvalidAmount = 5,

    /// Operation requires a campaign in a specific lifecycle state (typically `Active`, or finalized/closed for dust sweeps) that the campaign is not in.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Inspect `get_campaign_status(campaign_id)` or `effective_status(campaign_id)` and only submit mutations valid for the campaign's current status.
    CampaignNotActive = 6,

    /// Campaign is still stored as `Active`, but the current ledger timestamp has passed `campaign.deadline`.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict` / `410 Gone`.
    /// - **Resolution:** Active mutations (donations, approvals, extensions, reassignments) are closed; donors may claim refunds via `refund` and sponsors may reclaim unused funds via `return_sponsor_pool`.
    CampaignExpired = 7,

    /// Campaign has already reached or exceeded its funding goal (`raised >= goal`), or a rollover refund would exceed the target campaign's remaining goal.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Check `remaining_to_goal(campaign_id)` before donating, opening a sponsor pool, or rolling over a refund.
    GoalExceeded = 8,

    /// Address is not an actively registered verifier or is not assigned to the target campaign.
    ///
    /// - **HTTP/RPC equivalence:** `403 Forbidden`.
    /// - **Resolution:** Register the verifier via `add_verifier` or `register_with_bond` and verify assignment on the campaign via `get_campaign(campaign_id)`.
    NotVerifier = 9,

    /// Unreleased escrow plus pullable pledges are insufficient to cover the milestone amount being approved or finalized.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict` / `412 Precondition Failed`.
    /// - **Resolution:** Wait for additional donations or active pledges to cover the next milestone amount before approving or finalizing.
    MilestoneNotFunded = 10,

    /// All milestones for the campaign have already been released (`milestones_released >= milestones.len()`).
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** No further milestone approvals, proposals, or rejections are possible; the campaign has already completed all milestones.
    NoMilestonesLeft = 11,

    /// Campaign is not eligible for refunds because it is still `Active`, not expired past its deadline, and has no overdue milestone.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict` / `412 Precondition Failed`.
    /// - **Resolution:** Query `is_refundable(campaign_id)` first; refunds only open after cancellation, deadline expiry, or an overdue milestone due date.
    RefundNotAvailable = 12,

    /// Caller or target donor has zero recorded contribution remaining on the campaign (never donated, already refunded, or lacks donor standing to vote/challenge).
    ///
    /// - **HTTP/RPC equivalence:** `404 Not Found` / `409 Conflict`.
    /// - **Resolution:** Check `contribution_of(campaign_id, donor)` and `refundable_amount(campaign_id, donor)` before requesting a refund, rollover, cancel vote, or proposal block.
    NothingToRefund = 13,

    /// A sponsor matching pool already exists for this `(campaign_id, sponsor)` pair.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Only one matching pool per sponsor per campaign is permitted; check `get_sponsor_pool(campaign_id, sponsor)` or use a different sponsor address.
    SponsorPoolExists = 14,

    /// No matching pool exists for the specified `(campaign_id, sponsor)` pair.
    ///
    /// - **HTTP/RPC equivalence:** `404 Not Found`.
    /// - **Resolution:** Deposit a matching pool via `deposit_sponsor_pool` before calling `apply_matching` or `return_sponsor_pool`.
    SponsorPoolNotFound = 15,

    /// Sponsor matching configuration is invalid (`ratio_bps` is `0` or `> 10_000`, or `amount < MIN_SPONSOR_POOL`).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Set `ratio_bps` within `1..=10_000` (0.01%–100%) and deposit at least `MIN_SPONSOR_POOL` (`1_000_000` stroops).
    InvalidMatchingConfig = 16,

    /// Unused sponsor matching pool balance cannot be returned because the campaign is still active/on-schedule or the pool was already returned.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Wait until the campaign is `Completed`, `Cancelled`, or past its deadline/due date, and verify `pool.status == SponsorPoolStatus::Active`.
    PoolNotReturnable = 17,

    /// Bond amount supplied to `register_with_bond` is below the contract's `bond_requirement()`, or `bond_amount <= 0`.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `402 Payment Required`.
    /// - **Resolution:** Query `bond_requirement()` and supply a positive `bond_amount` greater than or equal to the required minimum.
    BondRequired = 18,

    /// No verifier bond record exists for the specified verifier address.
    ///
    /// - **HTTP/RPC equivalence:** `404 Not Found`.
    /// - **Resolution:** Confirm the verifier registered via `register_with_bond` by checking `get_verifier_bond(verifier)`.
    BondNotFound = 19,

    /// Verifier bond is not in a valid state for withdrawal or slashing (not `PendingWithdrawal`, already `Withdrawn` or `Slashed`, or `remaining <= 0`).
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Verifiers must call `deregister_verifier` before `withdraw_bond`, and cannot withdraw or be slashed once the bond balance is exhausted or withdrawn.
    BondNotWithdrawable = 20,

    /// Required bond withdrawal lockup period (`bond_withdraw_delay()`) has not elapsed since `deregistered_at`.
    ///
    /// - **HTTP/RPC equivalence:** `425 Too Early` / `409 Conflict`.
    /// - **Resolution:** Wait until `ledger_timestamp >= bond.deregistered_at + bond_withdraw_delay()` before calling `withdraw_bond`.
    WithdrawDelayNotMet = 21,

    /// Requested `slash_amount` exceeds the verifier's `bond.remaining` balance.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `409 Conflict`.
    /// - **Resolution:** Check `get_verifier_bond(verifier).remaining` and cap `slash_amount` at the remaining bond balance.
    SlashExceedsBond = 22,

    /// Pledge parameters or state are invalid (`pledged_amount <= 0`, exceeds campaign goal, insufficient token allowance granted to the contract, or `pledge_id` not found).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `404 Not Found`.
    /// - **Resolution:** When creating a pledge, use `0 < pledged_amount <= campaign.goal` after calling token `approve` for the contract; when cancelling, verify `get_pledge(pledge_id)`.
    InvalidPledge = 23,

    /// Emergency fast-track advance was requested on a campaign whose `kind` is not `CampaignKind::Emergency`.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `409 Conflict`.
    /// - **Resolution:** Only `CampaignKind::Emergency` campaigns support `emergency_fast_track`; `Climate` campaigns must use standard milestone approvals.
    NotEmergencyCampaign = 24,

    /// Emergency fast-track advance has already been disbursed for this campaign.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Fast-track advances are one-time per campaign; proceed with standard milestone approvals for remaining funds.
    AdvanceAlreadyTaken = 25,

    /// Computed emergency fast-track advance is zero or exceeds currently available unreleased escrow.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict` / `412 Precondition Failed`.
    /// - **Resolution:** Ensure donations have entered escrow (`raised - released > 0`) before invoking `emergency_fast_track`.
    AdvanceExceedsEscrow = 26,

    /// Multisig verifier list is empty or `threshold` is `0` or greater than `verifiers.len()`.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Provide at least one verifier and set `1 <= threshold <= verifiers.len()`.
    InvalidThreshold = 27,

    /// Verifier has already submitted an approval for the current milestone of this campaign.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Have another assigned verifier approve the milestone until `campaign.threshold` is reached.
    DuplicateApproval = 28,

    /// Multisig `verifiers` list contains duplicate addresses.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Deduplicate the `verifiers` vector so every address appears at most once.
    DuplicateVerifier = 29,

    /// Supplied campaign `token` contract address is not on the admin's allowed token list.
    ///
    /// - **HTTP/RPC equivalence:** `403 Forbidden` / `400 Bad Request`.
    /// - **Resolution:** Check `is_token_allowed(token)` and use an allowlisted asset, or ask the admin to call `add_allowed_token(token)`.
    TokenNotAllowed = 30,

    /// Contract is currently paused by the admin, blocking campaign creation, donations, sponsor pools, milestone approvals, fast-track advances, and rollovers.
    ///
    /// - **HTTP/RPC equivalence:** `503 Service Unavailable`.
    /// - **Resolution:** Wait until the admin calls `unpause()`; read-only views and donor `refund` calls remain available while paused.
    Paused = 31,

    /// Campaign metadata cannot be updated because donations have already begun (`campaign.raised > 0`).
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Update `metadata_uri` before any donations are made (`raised == 0`).
    DonationsAlreadyStarted = 32,

    /// Campaign deadline has already been extended once (`campaign.deadline_extended == true`).
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Deadlines may only be extended once per campaign; no further extensions are allowed.
    DeadlineAlreadyExtended = 33,

    /// Requested deadline extension is non-positive, overflows `u64`, or exceeds `MAX_DEADLINE_EXTENSION` (30 days).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Specify a new deadline strictly greater than the current deadline and at most 30 days (`2_592_000` seconds) beyond it.
    InvalidDeadlineExtension = 34,

    /// Supplied URI (`metadata_uri`, `proof_uri`, `profile_uri`, `new_metadata_uri`, `details_uri`, or `reason_uri`) exceeds the 500-byte `MAX_URI_LENGTH` limit.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `413 Payload Too Large`.
    /// - **Resolution:** Shorten the URI (e.g. use a compact IPFS CID or shortened HTTPS path) to at most 500 bytes.
    UriTooLong = 35,

    /// Assigned verifier (or a verifier in a multisig set) is also the campaign `creator` or `beneficiary`.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `409 Conflict`.
    /// - **Resolution:** Designate independent verifier addresses distinct from both `creator` and all `beneficiary` addresses.
    ConflictOfInterest = 36,

    /// Donation or rollover amount is below `campaign.min_donation` while still less than the remaining amount needed to reach `campaign.goal`.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Increase the donation to at least `campaign.min_donation` (smaller amounts are only accepted when closing out `remaining_to_goal`).
    DonationBelowMinimum = 37,

    /// Two-step admin transfer `accept_admin` was called when no pending admin nomination exists.
    ///
    /// - **HTTP/RPC equivalence:** `404 Not Found` / `409 Conflict`.
    /// - **Resolution:** Have the current admin call `propose_admin(new_admin)` or `nominate_admin(new_admin)` before calling `accept_admin`.
    NoPendingAdmin = 38,

    /// Pledge has already been cancelled or fully settled (`pledge.active == false`).
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Inspect `get_pledge(pledge_id).active`; no further cancellation is needed.
    PledgeAlreadyCancelled = 39,

    /// Campaign has reached the maximum allowed verifier reassignments (`MAX_VERIFIER_REASSIGNMENTS = 2`).
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict` / `429 Too Many Requests`.
    /// - **Resolution:** Further verifier reassignments are blocked; the creator or admin may cancel the campaign if verification cannot proceed.
    MaxVerifierReassignmentsExceeded = 40,

    /// Milestone approval was submitted before the campaign's `approval_cooldown` elapsed since `last_approval_time`.
    ///
    /// - **HTTP/RPC equivalence:** `425 Too Early` / `429 Too Many Requests`.
    /// - **Resolution:** Wait until `ledger_timestamp >= campaign.last_approval_time + campaign.approval_cooldown` before approving the next milestone.
    ApprovalCooldownNotMet = 41,

    /// Next unapproved milestone's due date has passed (`ledger_timestamp > due_date`), blocking active campaign operations.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict` / `410 Gone`.
    /// - **Resolution:** Active mutations are disabled once a milestone is overdue; donors can claim refunds via `refund`.
    MilestoneOverdue = 42,

    /// No timelocked admin action exists for the supplied `action_id` (invalid ID, already executed, or already cancelled).
    ///
    /// - **HTTP/RPC equivalence:** `404 Not Found`.
    /// - **Resolution:** Query `queued_action(action_id)` to verify the action is still queued before executing or cancelling.
    ActionNotFound = 43,

    /// Timelocked admin action cannot be executed yet because `ledger_timestamp < queued.eta`.
    ///
    /// - **HTTP/RPC equivalence:** `425 Too Early` / `409 Conflict`.
    /// - **Resolution:** Wait until the 2-day `TIMELOCK_DELAY` has elapsed (`ledger_timestamp >= queued.eta`) before calling `execute_action`.
    TimelockNotReady = 44,

    /// Timelocked admin action has passed its execution grace window (`ledger_timestamp > queued.eta + TIMELOCK_GRACE_PERIOD`).
    ///
    /// - **HTTP/RPC equivalence:** `410 Gone`.
    /// - **Resolution:** Cancel the expired action with `cancel_action(action_id)` and queue a fresh action if still desired.
    ActionExpired = 45,

    /// Refund rollover `rollover_refund` targeted the same campaign (`from_campaign == to_campaign`).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Specify a different, active target campaign ID for `to_campaign`.
    SameCampaign = 46,

    /// Source and target campaigns in `rollover_refund` use different token contracts.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `409 Conflict`.
    /// - **Resolution:** Roll over into a campaign raising in the same token, or withdraw directly using `refund`.
    TokenMismatch = 47,

    /// Split-payout `beneficiaries` list is invalid (empty, exceeds `MAX_BENEFICIARIES = 10`, contains duplicate addresses, non-positive `bps`, or total `bps != 10_000`).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Provide `1..=10` distinct beneficiary addresses with positive basis-point shares summing to exactly `10_000`.
    InvalidBeneficiaries = 48,

    /// Contract code was upgraded to a newer `SCHEMA_VERSION`, and storage migration has not yet been run.
    ///
    /// - **HTTP/RPC equivalence:** `503 Service Unavailable`.
    /// - **Resolution:** Have the admin invoke `migrate()` to upgrade stored state before submitting state-mutating transactions.
    MigrationPending = 49,

    /// Verifier cannot withdraw their bond while still assigned to one or more open campaigns (`active_campaigns > 0`).
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Wait until all assigned campaigns complete or are cancelled (or are reassigned by the admin) so `get_verifier_campaign_count(verifier) == 0`.
    VerifierHasActiveCampaigns = 50,

    /// Donor has already cast a cancel vote on this campaign.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Each donor may hold only one active cancel vote per campaign; withdraw first via `withdraw_cancel_vote` if needed.
    AlreadyVoted = 51,

    /// Donor attempted to withdraw a cancel vote when none is recorded for `(campaign_id, donor)`.
    ///
    /// - **HTTP/RPC equivalence:** `404 Not Found`.
    /// - **Resolution:** Only donors with an active cancel vote on the campaign can call `withdraw_cancel_vote`.
    NoVote = 52,

    /// Campaign has not been stalled for the required `STALL_PERIOD` (14 days since campaign start or last milestone approval).
    ///
    /// - **HTTP/RPC equivalence:** `412 Precondition Failed` / `409 Conflict`.
    /// - **Resolution:** Wait until 14 days have elapsed since the later of `campaign_start` and `last_approval_time` before calling `execute_vote_cancel`.
    NotStalled = 53,

    /// Recorded donor cancel votes have not reached `CANCEL_VOTE_BPS` (50% of `campaign.raised`), or `campaign.raised == 0`.
    ///
    /// - **HTTP/RPC equivalence:** `412 Precondition Failed` / `409 Conflict`.
    /// - **Resolution:** Gather additional donor cancel votes via `vote_cancel` until total voted weight is at least 50% of `campaign.raised`.
    VoteThresholdNotReached = 54,

    /// No newly vested tokens are currently available to claim from any milestone stream on `campaign_id`.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Wait for additional vesting time to elapse on active streams before calling `claim_streamed`.
    NothingToClaim = 55,

    /// `stream_days` vector length does not match `milestones.len()` in `create_campaign_with_streams`.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Pass a `stream_days` vector with exactly one `u32` duration entry per milestone (`0` for lump sum).
    InvalidStream = 56,

    /// Milestone `proof_uri` is empty, whitespace-only, or exceeds the shared `MAX_URI_LENGTH` (500 bytes).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Supply a non-empty `proof_uri` between `1` and `500` bytes.
    InvalidProofUri = 57,

    /// Numeric milestone rejection `reason` code passed to `reject_milestone` is not a valid `RejectionReason` (`1..=4`).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Use a valid code: `1` (`IncompleteWork`), `2` (`FraudDetected`), `3` (`InsufficientProof`), or `4` (`BudgetExceeded`).
    InvalidRejectionReason = 58,

    /// Campaign `metadata_uri` is empty or whitespace-only (on creation or update), or exceeds the shared `MAX_URI_LENGTH` (500 bytes).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Provide a non-empty `metadata_uri` between 1 and 500 bytes on creation or update.
    InvalidMetadataUri = 59,

    /// `propose_milestone_approval` was called on a campaign with `challenge_window == 0`.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `409 Conflict`.
    /// - **Resolution:** Call `approve_milestone` or `approve_milestone_multisig` directly for campaigns without a challenge window.
    NoChallengeWindow = 60,

    /// A proposed milestone approval is already waiting out its challenge window on this campaign.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Wait for the current proposal to be finalized via `finalize_milestone` or blocked via `block_milestone` before approving another milestone.
    ProposalPending = 61,

    /// No pending milestone approval proposal exists for `campaign_id`.
    ///
    /// - **HTTP/RPC equivalence:** `404 Not Found`.
    /// - **Resolution:** Submit a proposal with `propose_milestone_approval` before calling `finalize_milestone` or `block_milestone`.
    NoProposal = 62,

    /// Pending milestone proposal cannot be finalized yet because `ledger_timestamp < pending.ready_at`.
    ///
    /// - **HTTP/RPC equivalence:** `425 Too Early` / `409 Conflict`.
    /// - **Resolution:** Wait until the challenge window expires (`ledger_timestamp >= pending.ready_at`) before calling `finalize_milestone`.
    WindowNotElapsed = 63,

    /// Configured `challenge_window` duration exceeds `MAX_CHALLENGE_WINDOW` (14 days).
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `422 Unprocessable Entity`.
    /// - **Resolution:** Set `challenge_window` between `0` and `1_209_600` seconds (14 days).
    InvalidChallengeWindow = 64,

    /// Challenge window for the pending milestone proposal has already closed (`ledger_timestamp >= pending.ready_at`), so it can no longer be blocked.
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict` / `410 Gone`.
    /// - **Resolution:** Donors and admins may only call `block_milestone` strictly before `pending.ready_at`.
    WindowClosed = 65,

    /// Donor has already voted to block the current pending milestone proposal (`pending.nonce`).
    ///
    /// - **HTTP/RPC equivalence:** `409 Conflict`.
    /// - **Resolution:** Each donor can cast one block vote per proposal nonce; wait for other donors or admin action.
    AlreadyChallenged = 66,

    /// Verifier reassignment attempted to assign the campaign's `beneficiary` as the new verifier.
    ///
    /// - **HTTP/RPC equivalence:** `400 Bad Request` / `409 Conflict`.
    /// - **Resolution:** Choose a registered verifier address that is neither the campaign's `beneficiary` nor `creator`.
    VerifierCannotBeBeneficiary = 67,

    /// Cross-contract SEP-41 token `transfer` or `transfer_from` invocation failed.
    ///
    /// - **HTTP/RPC equivalence:** `502 Bad Gateway` / `424 Failed Dependency`.
    /// - **Resolution:** Verify token balance, authorization/allowance, recipient trustline, and asset contract status/limits before retrying.
    TokenTransferFailed = 68,

    /// Contract instance storage has not been initialized (or instance storage has expired).
    ///
    /// - **HTTP/RPC equivalence:** `503 Service Unavailable` / `500 Internal Server Error`.
    /// - **Resolution:** Deploy and initialize the contract via `__constructor(admin, token)` (or restore expired instance storage) before invoking entry points.
    NotInitialized = 69,
}
