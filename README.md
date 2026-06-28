# reputation_decay

## Project Title
reputation_decay

## Project Description
In online communities, reputation systems tend to reward long-time members even if they have stopped contributing, and they tend to penalize newcomers who have not yet built a track record. `reputation_decay` solves this by making reputation a *living* score: a user earns points when admins credit them for positive actions, but those points slowly fade over time when the user goes inactive. The contract exposes the current effective reputation, so a community always sees an honest, up-to-date trust signal.

## Project Vision
We envision `reputation_decay` as a small, composable building block for any community that wants a self-correcting trust score. By being deployed as an open Soroban contract, it can be plugged into DAO voting, content moderation, marketplace ratings, contributor rewards, and creator-economy products across the Stellar ecosystem. The long-term goal is to make "show up and contribute" the most reliable way to earn trust in any on-chain community.

## Key Features
- **Earn reputation**: an authorized admin can add reputation points to any user with a short reason tag (e.g. `helpful`, `moderation`, `bugfix`).
- **Time-based decay**: reputation decreases by a configurable rate expressed in basis points per period (e.g. 100 bps = 1% per day), tunable by the admin.
- **Permissionless `poke`**: anyone can call `poke` to settle pending decay on a user. No special privileges are required to keep the system fair and the score fresh.
- **Lazy evaluation**: `get_reputation` always returns the current effective score, computed on the fly from the last activity timestamp, so reads are correct even if no one has called `poke` recently.
- **Admin reset with audit trail**: admins can wipe a user's reputation with a recorded reason, useful for bans, abuse, or score-correction events.
- **No asset transfers**: the contract is intentionally pure-state. It never moves XLM or any token, so it is safe and cheap to integrate alongside other Stellar dApps.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** community dApp — see `contracts/reputation_decay/src/lib.rs` for the full reputation_decay business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CAHJYCKUQEVBVO6DP4ELZQ6ZDULDB3OTX7XI3XF2XI6T36HXDAVDBF4A`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/b8ecdfcadba29304504a8723db0f39ebf44158f72c3672c3f926d4fa9e81be80`

## Future Scope
- **Per-category reputation**: split the score into categories (e.g. `moderation`, `content`, `support`) with category-specific decay rates and category-aware reasons.
- **Leaderboard read endpoint**: a public function that returns the top-N users by current effective reputation, with off-chain indexer support.
- **Event emission**: publish `rep_added`, `rep_decayed`, and `rep_reset` events so off-chain services (notifications, analytics, audits) can react in real time.
- **Streak bonus**: introduce a multiplier that *reduces* the decay rate for users who have been active in consecutive periods, encouraging long-term participation.
- **DAO-governed parameters**: hand control of the decay rate and reset authority to a multisig or DAO contract instead of a single admin.
- **Cross-chain reputation bridge**: allow users to carry their reputation score between Stellar and other chains via a verifiable attestation scheme.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `reputation_decay` (community)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
