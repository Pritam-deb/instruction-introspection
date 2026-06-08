# Codebase Explanation

This document explains how the betting game works from top to bottom. It is written for someone who wants to understand the full codebase, not just run it.

## High-Level Idea

The program is a simple heads-or-tails betting game. A bettor chooses a side and deposits a stake. Later, the house authority resolves the bet by declaring the winning side.

The interesting part is how resolution is validated.

Instead of trusting only the arguments passed directly to `resolve_bet`, the program requires the transaction to contain another instruction immediately before it: `post_resolution`. That previous instruction carries a custom `ResolutionTicket` struct. During `resolve_bet`, the program reads the previous instruction from the instructions sysvar, deserializes the ticket from that instruction data, and verifies that it matches.

This is instruction introspection.

## Why Use Instruction Introspection?

On Solana, a program normally only sees the accounts and arguments passed to the instruction currently being executed. The instructions sysvar is special: it allows a program to inspect the list of instructions in the current transaction.

That means a program can enforce rules such as:

- "This instruction must be preceded by another instruction."
- "That previous instruction must have been signed by a specific authority."
- "The data in that previous instruction must match what I am about to use."

Many examples use this pattern with Solana's Ed25519 signature verification program. This codebase intentionally does something different: it introspects a custom instruction from the same program.

## Folder Layout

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

The code is organized by responsibility:

- `lib.rs` is the program entrypoint.
- `contexts/` contains instruction-specific account validation.
- `instructions/` contains instruction handler logic.
- `state/` contains account types and serializable data structures.
- `errors.rs` contains custom errors.

## Program Entrypoint

The Anchor program is declared in `lib.rs`.

Each function in the `#[program]` module uses a context type from `contexts/` and delegates to a handler in `instructions/`:

```rust
pub fn place_bet(ctx: Context<PlaceBet>, side: BetSide, stake: u64) -> Result<()> {
    instructions::place_bet::place_bet(ctx, side, stake)
}
```

This keeps the public Anchor instruction names stable while letting the implementation live in separate files.

## Contexts

The `contexts/` folder contains the `#[derive(Accounts)]` structs used by Anchor to validate accounts before each handler runs.

For example, `contexts/place_bet.rs` defines the accounts required by `place_bet`:

- `bettor`: signs and pays for the bet account
- `house`: validates the house PDA
- `vault`: validates the vault PDA
- `bet`: initializes a new bet account
- `system_program`: used for SOL transfers and account creation

Keeping contexts separate from handlers makes the code easier to scan:

- account constraints live in `contexts/`
- instruction behavior lives in `instructions/`
- persisted data lives in `state/`

## State Types

### `House`

Defined in `state/house.rs`.

```rust
pub struct House {
    pub authority: Pubkey,
    pub bump: u8,
    pub vault_bump: u8,
}
```

The `House` account is a PDA derived from:

```text
["house"]
```

It stores the authority and bump values needed to validate the house and vault PDAs.

### Vault PDA

The vault is not a custom account with serialized data. It is a system-owned PDA used to hold lamports.

It is derived from:

```text
["vault", house.key()]
```

The program signs for the vault PDA during payouts by using the same seeds and the stored `vault_bump`.

### `Bet`

Defined in `state/bet.rs`.

```rust
pub struct Bet {
    pub house: Pubkey,
    pub bettor: Pubkey,
    pub side: BetSide,
    pub stake: u64,
    pub resolved: bool,
    pub winning_side: Option<BetSide>,
}
```

A `Bet` account records:

- which house it belongs to
- who placed the bet
- which side the bettor chose
- how much they staked
- whether it has been resolved
- the winning side after resolution

The bet account is closed to the bettor during `resolve_bet`.

### `BetSide`

Also defined in `state/bet.rs`.

```rust
pub enum BetSide {
    Heads,
    Tails,
}
```

This is the only game outcome type.

### `ResolutionTicket`

Defined in `state/resolution_ticket.rs`.

```rust
pub struct ResolutionTicket {
    pub bet: Pubkey,
    pub winning_side: BetSide,
    pub nonce: u64,
    pub expires_slot: u64,
}
```

This is the custom struct used for instruction introspection.

Fields:

- `bet`: the bet account this ticket resolves
- `winning_side`: the declared result
- `nonce`: an arbitrary value that makes tickets unique
- `expires_slot`: the last slot where the ticket is valid

The ticket is passed to both `post_resolution` and `resolve_bet`. The program requires both copies to match exactly.

## Instruction Walkthrough

### `initialize_house`

Context file: `contexts/initialize_house.rs`

Handler file: `instructions/initialize_house.rs`

This instruction creates the `House` account and validates the vault PDA.

Accounts:

- `authority`: signer and payer
- `house`: initialized PDA using seed `["house"]`
- `vault`: PDA using seeds `["vault", house.key()]`
- `system_program`

Handler logic:

1. Stores the authority public key.
2. Stores the house bump.
3. Stores the vault bump.

No lamports are moved here except rent for the `House` account.

### `fund_house`

Context file: `contexts/fund_house.rs`

Handler file: `instructions/fund_house.rs`

This instruction moves lamports from the house authority to the vault.

Accounts:

- `authority`: must match `house.authority`
- `house`: validated PDA
- `vault`: validated PDA
- `system_program`

Handler logic:

1. Rejects zero-value deposits.
2. Performs a system transfer from `authority` to `vault`.

The vault must be funded before it can pay winners.

### `place_bet`

Context file: `contexts/place_bet.rs`

Handler file: `instructions/place_bet.rs`

This instruction lets a bettor create a bet and deposit their stake.

Accounts:

- `bettor`: signer and payer for the bet account
- `house`: validated PDA
- `vault`: validated PDA
- `bet`: newly initialized account
- `system_program`

Handler logic:

1. Rejects a zero stake.
2. Transfers the stake from the bettor to the vault.
3. Stores the bet details in the `Bet` account.

The bettor chooses `Heads` or `Tails` through the `side` argument.

### `post_resolution`

Context file: `contexts/post_resolution.rs`

Handler file: `instructions/post_resolution.rs`

This instruction accepts a `ResolutionTicket`.

Accounts:

- `authority`: must sign and must match `house.authority`
- `house`: validated PDA

Handler logic:

1. Does nothing on-chain.
2. Returns `Ok(())`.

That might look strange at first. The purpose of this instruction is not to mutate state. Its purpose is to place serialized ticket data into the transaction in a way the next instruction can inspect.

Because the instruction requires the house authority as a signer, `resolve_bet` can later verify that the ticket came from an instruction signed by the authority.

### `resolve_bet`

Context file: `contexts/resolve_bet.rs`

Handler file: `instructions/resolve_bet.rs`

This is the core instruction.

Accounts:

- `house`: validated PDA
- `vault`: validated PDA
- `bet`: mutable bet account; must belong to the house and bettor
- `bettor`: receives payout and closed account rent
- `instructions`: the instructions sysvar
- `system_program`

Handler logic:

1. Rejects an already resolved bet.
2. Checks that `ticket.bet` equals the bet account being resolved.
3. Checks that the current slot is not past `ticket.expires_slot`.
4. Calls `verify_previous_resolution_instruction`.
5. Marks the bet as resolved and stores the winning side.
6. If the bettor won, transfers `stake * 2` from the vault to the bettor.
7. Closes the bet account to the bettor.

## The Introspection Flow

The transaction must look like this:

```text
Instruction 0: post_resolution(ticket)
Instruction 1: resolve_bet(ticket)
```

Inside `resolve_bet`, this helper runs:

```rust
verify_previous_resolution_instruction(
    &ctx.accounts.instructions.to_account_info(),
    &ctx.accounts.house,
    &ticket,
)?;
```

The helper does several checks.

### 1. Read the Current Instruction Index

```rust
let current_index = load_current_index_checked(instructions)?;
```

This tells the program which instruction in the transaction is currently executing.

If the current index is `0`, there cannot be a previous instruction, so the program rejects the transaction.

### 2. Load the Previous Instruction

```rust
let previous_instruction = load_instruction_at_checked(current_index as usize - 1, instructions)?;
```

This fetches the instruction immediately before `resolve_bet`.

The code intentionally checks only the immediately previous instruction. That makes ordering strict and easy to reason about.

### 3. Check the Program ID

```rust
require_keys_eq!(
    previous_instruction.program_id,
    crate::ID,
    BettingError::InvalidResolutionInstruction
);
```

The previous instruction must be from this same betting program.

### 4. Check the Instruction Discriminator

```rust
let expected_discriminator = crate::instruction::PostResolution::DISCRIMINATOR;
```

Anchor instruction data starts with an 8-byte discriminator. The code compares the first 8 bytes of the previous instruction data to the discriminator for `post_resolution`.

This proves the previous instruction is not just any instruction from the program. It must be specifically `post_resolution`.

### 5. Deserialize the Posted Ticket

```rust
let ticket = ResolutionTicket::try_from_slice(&previous_instruction.data[8..])
    .map_err(|_| BettingError::InvalidResolutionInstruction)?;
```

After the 8-byte discriminator, Anchor stores serialized instruction arguments. Here, the only argument to `post_resolution` is `ResolutionTicket`, so the program deserializes the remaining bytes into that struct.

### 6. Compare Tickets

```rust
require!(
    ticket == *expected_ticket,
    BettingError::ResolutionTicketMismatch
);
```

The ticket posted in the previous instruction must exactly match the ticket passed into `resolve_bet`.

This prevents someone from posting one result and resolving with another.

### 7. Verify the Authority Signed the Posted Instruction

```rust
previous_instruction
    .accounts
    .iter()
    .any(|account| account.pubkey == house.authority && account.is_signer)
```

This checks the account metadata of the previous instruction. The program requires the house authority to be present and marked as a signer in `post_resolution`.

This is what gives the posted ticket authority.

## Why `post_resolution` Does Not Store Anything

`post_resolution` is intentionally stateless.

If the program stored the ticket in an account, then `resolve_bet` could simply read that account. That would not demonstrate instruction introspection.

Here, the ticket lives only inside the transaction instruction data. `resolve_bet` must inspect the current transaction to find and validate it.

## Payout Logic

If the ticket's winning side equals the bettor's chosen side:

```rust
let payout = stake * 2;
```

The program transfers the payout from the vault PDA to the bettor.

Because the vault is a PDA, the program signs using:

```text
["vault", house.key(), vault_bump]
```

If the bettor loses, no transfer is made. The stake remains in the vault.

In both cases, the bet account is closed to the bettor.

## Tests

The test file is `tests/instruction-introspection.ts`.

It covers the happy paths:

- initializing the house
- funding the vault
- placing a bet
- posting a ticket
- resolving a winning bet
- resolving a losing bet

It also covers important failure paths:

- `resolve_bet` fails if there is no immediately preceding `post_resolution`
- `resolve_bet` fails if the posted ticket differs from the resolve ticket

The winning resolution test builds one transaction containing both instructions:

```text
post_resolution(ticket)
resolve_bet(ticket)
```

That is necessary because instruction introspection only works within the current transaction.

## Important Design Choices

### Single House PDA

The program uses one house PDA with seed `["house"]`. This keeps the example focused. A production system might support many markets or houses by adding an ID seed.

### System Vault PDA

The vault stores lamports directly and has no custom account data. This is enough for a SOL-only example.

### Custom Ticket Instead of Ed25519

The assignment asks for a different structure in `ResolveBet`, not Ed25519. The custom `ResolutionTicket` demonstrates that instruction introspection can validate arbitrary serialized instruction data.

### Immediate Previous Instruction

The program requires `post_resolution` to be directly before `resolve_bet`. This avoids ambiguity if a transaction contains multiple tickets or other unrelated instructions.

## Limitations

This project is designed for learning.

It does not include:

- random outcome generation
- decentralized oracle input
- multiple betting markets
- token betting
- admin withdrawal logic
- protocol fees
- dispute resolution
- production-grade risk controls

The house authority controls the result. That is acceptable for demonstrating instruction introspection, but not sufficient for a trustless betting protocol.

## Mental Model

Think of `post_resolution` as placing a signed note inside the transaction:

```text
"For bet X, the winning side is Heads, and this ticket expires at slot Y."
```

Then `resolve_bet` says:

```text
"Before I resolve this bet, I will inspect the previous instruction and make sure that exact signed note is there."
```

That is the whole concept of this codebase.
