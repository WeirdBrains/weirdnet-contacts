# Handoff

Running log for [weirdnet-contacts](https://github.com/WeirdBrains/weirdnet-contacts), newest first. Shared rules: the collective `AGENTS.md` and this repo's [AGENTS.md](AGENTS.md).

## 2026-12-14: v0.2.0 released

- What changed: released v0.2.0 with the release tool from [8f687b2](https://github.com/WeirdBrains/weirdnet-contacts/commit/8f687b224b7dcc254b2e254948af3261adac5eff): release commit [1396aa1](https://github.com/WeirdBrains/weirdnet-contacts/commit/1396aa117573f3a79bf28aefb6460fb413ef2e45), tag [v0.2.0](https://github.com/WeirdBrains/weirdnet-contacts/releases/tag/v0.2.0), on [crates.io](https://crates.io/crates/weirdnet-contacts/0.2.0) and [docs.rs](https://docs.rs/weirdnet-contacts/0.2.0).
- Checks run: the release tool checks before the commit; CI on the release commit passed (CI run 49364693114).
- Not tested: live networks and devices.
- What's left and next: nothing for this release; the Weirdnet site lists v0.2.0.

## 2026-12-14: weirdnet-net 0.9 (release 0.2.0)

- What changed: weirdnet-net 0.8.2 → 0.9.0 and weirdnet-service 0.1 → 0.2.0; no code changes were needed. Commit: the one that adds this entry.
- Checks run: `cargo fmt --check`, `cargo clippy --locked --all-targets --all-features -- -D warnings`, `cargo test --locked --all-features` and `cargo test --locked`, against the published weirdnet-net 0.9.0.
- Not tested: live networks and devices.
- What's left and next: release v0.2.0 with the release tool from this commit once CI is green, then update the version on the Weirdnet site.

## 2026-12-02: released 0.1.0

- Tag [v0.1.0](https://github.com/WeirdBrains/weirdnet-contacts/releases/tag/v0.1.0), on [crates.io](https://crates.io/crates/weirdnet-contacts/0.1.0), cut on green CI of f451f32. docs.rs builds [0.1.0](https://docs.rs/weirdnet-contacts/0.1.0).
- Next: the collab app uses it.

## 2026-12-02: the crate

- Added the whole first crate: `Book` (unknown, trusted, blocked, bans), presence with privacy rules (`view_for`), signed text and invite messages with delivery state and mergeable conversations, `Contacts` (outbox, rate limit, request cap, read receipts, pull, snapshot), `ContactLink`, the `/weirdnet/contacts` v1 service with a blocking authorizer, and the client calls.
- Checks run: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (24 unit tests, one two-node loopback test over TCP on 127.0.0.1: request, trust, presence for a trusted contact and a stranger, pull, read receipt, forged sender, block), `cargo doc` with warnings denied.
- Decisions: an identity is the transport peer id (the service authorizes by the peer the connection proved, and a message must come from the peer that signed it); mapping to a user-level identity (card or certificate) is left to the app. The book merges by last change per identity and does not carry removals (that needs tombstones). Presence detail is not separately signed: it travels over the authenticated session to the viewer it was cut for.
- Not tested: more than two nodes at once, an offline period over a real reconnect, dialing through a relay, storing a snapshot in an encrypted database.
- Next: use it from the collab app's Contacts tab (invite cards, trust and block), and a sync of the book between your own devices with weirdnet-sync.
