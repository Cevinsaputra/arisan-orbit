# Stellar Hacks: Full Orbit — submission draft

- Event: Stellar Hacks: Full Orbit (DoraHacks, Stellar Development Foundation)
- Official page: https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail
- Prize pool: $10,000, 10 winners (per parent scan; verify split on page at submit)
- Submissions: open 14 Dec 2026 16:00 UTC, close 29 Dec 2026 20:00 UTC
  (= 30 Dec 2026 03:00 WIB). Open theme, testnet or mainnet build.
- Status: NOT submitted. Needs Kevin's DoraHacks identity + public GitHub repo.

## Project: Arisan Orbit

Rotating savings circles (arisan) on Stellar. Members contribute equally
each round; the Soroban contract holds the pot and releases it to one member
per round in rotation — no treasurer holding everyone's money. If a member
defaults past the deadline, anyone settles the partial pot and the rotation
continues.

- Live testnet contract: CBXI5QIBBFPUOHYMODAOFPVUGHLJQCIHJ5V35UL2OYULLDSHPBAMIY67
- Round 1 demo completed on-chain (30 XLM pot released automatically).
- 6/6 contract tests pass. Static frontend reads the circle live via RPC.

## Remaining before submit

1. Push to public GitHub repo under Kevin (Ratih can do via saved login).
2. Host frontend (static) + record 2-min demo video (script in README).
3. Kevin registers/submits on DoraHacks with his identity/wallet for payout.
4. Optional polish: Freighter connect + in-browser contribute.

## Copy-paste fields for DoraHacks BUIDL form

**Project name:** Arisan Orbit

**Tagline:** Rotating savings circles on Stellar — the pot lives in a Soroban
contract, not with a treasurer.

**Description:**
Arisan is Indonesia's rotating savings circle: members contribute equally
each round and one member takes the whole pot in rotation. Traditionally a
treasurer (bandar) holds everyone's money — a single point of failure.
Arisan Orbit puts the pot in a Soroban smart contract: contributions move
member → contract → recipient, the last contribution of a round releases the
pot automatically, and if a member defaults past the deadline anyone can
settle the partial pot so the rotation continues. Duplicate members, double
contributions, and non-members are rejected. Works with native XLM or any
SAC asset, 2–50 members.

**Tech stack:** Soroban (Rust, soroban-sdk 25), Stellar testnet, static
HTML/JS frontend via Soroban RPC.

**Live contract (testnet):**
CBXI5QIBBFPUOHYMODAOFPVUGHLJQCIHJ5V35UL2OYULLDSHPBAMIY67
Round 1 demo completed on-chain; 30 XLM pot released automatically
(tx 52e7192fa160efabe78a63031985a5beb33999dc3147395253c46b7be1bb3c20).

**Tests:** 6/6 contract tests pass (`cargo test`).
