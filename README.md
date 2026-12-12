# 🪐 Arisan Orbit — rotating savings circles on Stellar

**Stellar Hacks: Full Orbit** entry.

*Arisan* is Indonesia's rotating savings circle: a group contributes the same
amount every round, and each round one member takes the whole pot, rotating
until everyone has received once. Millions of people run arisan through a
treasurer (*bandar*) who holds everyone's money — and when a treasurer
disappears or a member defaults, the circle collapses.

Arisan Orbit puts the pot in a Soroban contract instead:

- **No treasurer.** Contributions move member → contract → recipient.
- **Automatic payout.** The last contribution of a round releases the pot to
  that round's recipient in the same transaction.
- **Default-proof rotation.** Past the deadline, anyone can
  `settle_expired()`: the recipient receives the partial pot and the circle
  moves on. One defaulter cannot freeze everyone else's savings.
- **Fair by construction.** Duplicate members are rejected (nobody receives
  twice), double contributions are rejected, non-members cannot pay in.
- **Any Stellar asset.** Native XLM or any SAC token (e.g. USDC) — the token
  is chosen at circle creation.

## Contract

`contracts/arisan-orbit` — one instance per circle.

| Function | Who | What |
|---|---|---|
| `initialize(admin, token, contribution, members, round_duration)` | admin | Create circle; `members` = payout order (2–50) |
| `start()` | admin | Begin round 0, set deadline |
| `contribute(member)` | member | Pay this round; last payer triggers payout |
| `settle_expired()` | anyone | After deadline: partial-pot payout, advance |
| `get_state()` / `recipient()` / `has_paid(member)` | anyone | Views |

Events: `arisan/started`, `arisan/contributed`, `arisan/payout`,
`arisan/completed`.

## Test

```bash
cargo test
```

6 tests: full 3-member rotation (everyone ends whole), immediate pot release
to the round recipient, double-contribution rejection, non-member rejection,
expired-round partial settlement, duplicate-member rejection.

## Deploy (testnet, zero cost)

```bash
stellar contract build
./scripts/deploy-testnet.sh   # friendbot identities, deploy, initialize, start
```

Then demo a round with the three `contribute` commands the script prints —
the third one releases the 30 XLM pot automatically.

## Frontend

`app/index.html` — static page that reads any deployed circle live from
Soroban testnet RPC and renders the rotation orbit (🎁 = this round's
recipient). Serve with any static host.

## Demo script (2 minutes)

1. "Arisan is how my community saves together — but the treasurer holds all
   the money. Arisan Orbit removes the treasurer."
2. Show the deployed circle in the frontend: 3 members, round 1, Ana 🎁.
3. Ana and Budi contribute (CLI or wallet) — paid count ticks up live.
4. Citra contributes — pot releases to Ana in the same transaction; orbit
   advances, Budi is next.
5. Show `settle_expired`: "if someone defaults, the circle doesn't die —
   partial pot settles and rotation continues."
6. Close: any SAC asset, 2–50 members, works for families, offices,
   cooperatives — on Stellar's cheap, fast rails.

## Roadmap

- Freighter wallet connect + in-browser contribute
- Circle factory + directory
- Reputation score from on-time contributions (portable across circles)
- Mainnet pilot with a real community arisan group

## Live deployment (testnet)

- Contract: `CBXI5QIBBFPUOHYMODAOFPVUGHLJQCIHJ5V35UL2OYULLDSHPBAMIY67`
- Token: native XLM SAC `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`
- Demo circle: 3 members, 10 XLM/round. Round 1 completed on-chain —
  third contribution `52e7192fa160efabe78a63031985a5beb33999dc3147395253c46b7be1bb3c20`
  released the 30 XLM pot to the first recipient.
- Explorer: https://stellar.expert/explorer/testnet/contract/CBXI5QIBBFPUOHYMODAOFPVUGHLJQCIHJ5V35UL2OYULLDSHPBAMIY67

## Architecture

```
members ──contribute()──▶ Arisan Orbit contract ──pot──▶ round recipient
                              │  ▲
              settle_expired()┘  └── get_state() views ──▶ static frontend (RPC)
```

One contract instance per circle. State: member list (payout order), round
index, paid flags, deadline. No admin custody: after `start()`, funds only
move by the rotation rules. Frontend is read-only and needs no wallet.
