# Changelog

## [Unreleased]

## [0.2.0] - 2026-12-14

### Changed

- Moves to weirdnet-net 0.9 and weirdnet-service 0.2 (from weirdnet-net 0.8 and weirdnet-service 0.1). Their types in this crate's API are the new ones, so code that also depends on them needs those versions as well.

## [0.1.0] - 2026-12-02

### Added

- `Book`: contacts that are unknown, trusted or blocked, a ban list keyed by identity that outlives trust, per-contact detail audience, and a merge for your own devices.
- Presence with privacy rules: `PresencePolicy`, `PresenceInfo` and `view_for`. Base state for everyone who is not blocked; the status line, in-session hint and last seen only for the audience the policy names.
- Signed text and invite-card messages (`Message`) over a fixed binary layout, with a delivery state, conversations that order, dedupe and merge, and message requests from unknown senders.
- `Contacts`: the live state with an offline outbox, per-sender rate limit, request cap, read receipts, pull of missed messages, and a serde `Snapshot`.
- `ContactLink`: `weirdnet-contact://` links for sharing and QR codes.
- `service::serve` and `client`: a `weirdnet-service` service at `/weirdnet/contacts` version 1 that refuses blocked callers, and client calls to open a session, flush the queue, pull, read presence and send read receipts.
