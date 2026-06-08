# Instruction Introspection Betting Game

This repository contains a small Solana betting game built with Anchor. The main purpose of the project is to demonstrate Solana instruction introspection: the program reads another instruction from the same transaction and uses its data as part of the authorization and validation flow.

Unlike common examples that introspect an Ed25519 signature verification instruction, this program uses its own custom `ResolutionTicket` struct. A bet can only be resolved when the transaction contains a `post_resolution` instruction immediately before `resolve_bet`, and both instructions must carry the same ticket data.

## What the Program Does

The game is intentionally simple:

1. A house authority initializes a `House` account.
2. The authority funds a house vault PDA.
3. A bettor places a bet on `Heads` or `Tails`.
4. The authority posts a custom resolution ticket in the transaction.
5. The bet is resolved by introspecting that posted ticket.

If the bettor chose the winning side, they receive a 2x payout from the vault. If they lose, the stake stays in the vault.

## Project Structure

```text
programs/instruction-introspection/src
├── lib.rs
├── errors.rs
├── contexts
│   ├── mod.rs
│   ├── initialize_house.rs
│   ├── fund_house.rs
│   ├── place_bet.rs
│   ├── post_resolution.rs
│   └── resolve_bet.rs
├── instructions
│   ├── mod.rs
│   ├── initialize_house.rs
│   ├── fund_house.rs
│   ├── place_bet.rs
│   ├── post_resolution.rs
│   └── resolve_bet.rs
└── state
    ├── mod.rs
    ├── house.rs
    ├── bet.rs
    └── resolution_ticket.rs
```

Key files:

- `lib.rs` declares the Anchor program and delegates each instruction to its module.
- `contexts/` contains Anchor account validation structs.
- `instructions/` contains instruction handler logic.
- `state/` contains account structs and serializable data types.
- `errors.rs` contains custom program errors.
- `tests/instruction-introspection.ts` covers every instruction and the main introspection failure cases.

## Instructions

Each instruction is split across two files:

- `contexts/<instruction>.rs` defines the Anchor accounts and constraints.
- `instructions/<instruction>.rs` defines the handler logic that runs after account validation.

### `initialize_house`

Creates the singleton `House` PDA and records:

- the house authority
- the house PDA bump
- the vault PDA bump

### `fund_house`

Transfers SOL from the house authority into the vault PDA.

### `place_bet`

Creates a `Bet` account for a bettor and transfers the stake into the vault.

### `post_resolution`

Accepts a custom `ResolutionTicket` from the house authority. The instruction does not write state; its purpose is to place structured, signed instruction data into the current transaction so that `resolve_bet` can inspect it.

### `resolve_bet`

Reads the previous instruction in the same transaction using the instructions sysvar. It checks that:

- the previous instruction belongs to this program
- the previous instruction is `post_resolution`
- the posted ticket matches the ticket passed to `resolve_bet`
- the house authority signed the posted instruction
- the ticket targets the bet being resolved
- the ticket has not expired

The bet is then closed to the bettor. Winning bets receive a 2x payout.

## Custom Resolution Ticket

The custom ticket is defined in `state/resolution_ticket.rs`:

```rust
pub struct ResolutionTicket {
    pub bet: Pubkey,
    pub winning_side: BetSide,
    pub nonce: u64,
    pub expires_slot: u64,
}
```

This ticket is serialized into the `post_resolution` instruction data. During `resolve_bet`, the program deserializes the previous instruction data and compares it to the expected ticket.

## Requirements

- Rust
- Solana CLI
- Anchor CLI
- Node.js
- Yarn

The project uses Anchor `0.32.1`.

## Build

```bash
NO_DNA=1 anchor build
```

## Test

Normally, run:

```bash
NO_DNA=1 anchor test
```

If port `8899` is already in use, start a validator on another port, deploy, and run the TypeScript tests directly:

```bash
NO_DNA=1 solana-test-validator --reset --quiet --rpc-port 8898
NO_DNA=1 solana program deploy --url http://127.0.0.1:8898 target/deploy/instruction_introspection.so --program-id target/deploy/instruction_introspection-keypair.json
ANCHOR_PROVIDER_URL=http://127.0.0.1:8898 ANCHOR_WALLET=~/.config/solana/id.json yarn run ts-mocha -p ./tsconfig.json -t 1000000 "tests/**/*.ts"
```

## Test Coverage

The test suite covers:

- house initialization
- vault funding
- bet placement
- posting a custom resolution ticket
- resolving a winning bet
- resolving a losing bet
- rejecting resolution without a preceding `post_resolution`
- rejecting resolution when the posted ticket and resolve ticket differ

## Security Notes

This is an educational program, not production betting infrastructure.

Important properties demonstrated here:

- instruction data can be inspected from within the same transaction
- instruction ordering matters
- signed accounts from the introspected instruction can be checked
- custom serialized structs can be used instead of Ed25519 instruction data

Important limitations:

- the house authority decides the winning side
- odds are fixed at 2x
- the vault must be funded enough to pay winners
- there is no randomness source
- there is no fee, treasury accounting, or multi-market support

Use this project as a focused example of instruction introspection, not as a complete wagering protocol.
