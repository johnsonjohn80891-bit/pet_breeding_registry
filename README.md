# pet_breeding_registry

## Project Title
pet_breeding_registry

## Project Description
pet_breeding_registry is a Soroban smart contract that records the lineage of digital pets for blockchain-native games. Each pet is a Soroban-managed record with an owner, species, stat traits, and two parent ids. Players register founder pets or offspring, open breeding requests that pair two existing pets, and the co-owner of the second parent must confirm the union before a new pet is minted. The whole flow runs on-chain so provenance and trait derivation are tamper-evident.

## Project Vision
The long-term goal is to provide a transparent breeding layer that any Stellar-based game can plug into without re-implementing lineage logic. By keeping ownership, parentage, and trait history on Soroban, future titles can compose cross-game pet economies, run community breeding tournaments, and eventually support a secondary market where rarity and ancestry drive value.

## Key Features
- Pet registration with parent ids and a `traits` stat. Generation is derived from parents, so founders are `gen 0` and offspring are `max(parent_a.gen, parent_b.gen) + 1`.
- `request_breeding` opens a pending breeding request between two existing pets owned by different addresses.
- `confirm_breeding` is gated by `require_auth` from the co-owner of `parent_b`; on success a new pet is minted with deterministically blended traits.
- `owner_of` and `ancestors` are read-only views that expose pet ownership and generation on-chain.
- All state lives in contract storage; no XLM is moved, keeping the contract free of asset transfer risk while remaining easy to compose with later token integrations.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** gaming dApp — see `contracts/pet_breeding_registry/src/lib.rs` for the full pet_breeding_registry business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CBBX2HSS6ZW7HARJ43XKDDHGB5VEXLMFZTIEV6UB3KKAL3JY6OOJ2VJY`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/3b8d7aebd17d214e14b66fcb88e777f3748214f72d5fc41a29470dd4a65df51e`

## Future Scope
- Persist pet records in `env.storage().persistent()` with explicit TTL extension and bump-on-read so older generations remain accessible across long sessions.
- Support multi-trait storage (strength, speed, magic, ...) as a `Map<Symbol, u32>` instead of a single packed `traits` field, enabling richer breeding rules.
- Add an explicit `cancel_breeding` path plus a Soroban event log so off-chain clients and game frontends can subscribe to confirmations and cancellations in real time.
- Optional opt-in XLM or custom-token fee paid to the requester on successful breeding, integrating Stellar asset transfer while keeping the lineage logic itself asset-agnostic.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `pet_breeding_registry` (gaming)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
