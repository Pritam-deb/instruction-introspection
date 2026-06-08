import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  SYSVAR_INSTRUCTIONS_PUBKEY,
  SystemProgram,
  Transaction,
} from "@solana/web3.js";
import { InstructionIntrospection } from "../target/types/instruction_introspection";

describe("instruction-introspection betting game", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const provider = anchor.getProvider() as anchor.AnchorProvider;
  const program = anchor.workspace
    .instructionIntrospection as Program<InstructionIntrospection>;
  const authority = provider.wallet.publicKey;
  const [house] = PublicKey.findProgramAddressSync(
    [Buffer.from("house")],
    program.programId,
  );
  const [vault] = PublicKey.findProgramAddressSync(
    [Buffer.from("vault"), house.toBuffer()],
    program.programId,
  );

  async function sendAndConfirm(
    transaction: Transaction,
    signers: Keypair[] = [],
  ): Promise<string> {
    const tx = await provider.sendAndConfirm(transaction, signers);
    return tx;
  }

  async function createFundedBettor(): Promise<Keypair> {
    const bettor = Keypair.generate();
    const signature = await provider.connection.requestAirdrop(
      bettor.publicKey,
      2 * LAMPORTS_PER_SOL,
    );
    await provider.connection.confirmTransaction(signature, "confirmed");
    return bettor;
  }

  async function placeBet(
    bettor: Keypair,
    side: { heads: {} } | { tails: {} },
    stake: anchor.BN,
  ): Promise<Keypair> {
    const bet = Keypair.generate();
    await program.methods
      .placeBet(side, stake)
      .accounts({
        bettor: bettor.publicKey,
        house,
        vault,
        bet: bet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([bettor, bet])
      .rpc();
    return bet;
  }

  async function resolveWithTicket(
    bet: PublicKey,
    bettor: PublicKey,
    ticket: {
      bet: PublicKey;
      winningSide: { heads: {} } | { tails: {} };
      nonce: anchor.BN;
      expiresSlot: anchor.BN;
    },
  ): Promise<string> {
    const postResolutionIx = await program.methods
      .postResolution(ticket)
      .accounts({
        authority,
        house,
      })
      .instruction();
    const resolveBetIx = await program.methods
      .resolveBet(ticket)
      .accounts({
        house,
        vault,
        bet,
        bettor,
        instructions: SYSVAR_INSTRUCTIONS_PUBKEY,
        systemProgram: SystemProgram.programId,
      })
      .instruction();

    return sendAndConfirm(new Transaction().add(postResolutionIx, resolveBetIx));
  }

  before(async () => {
    await program.methods
      .initializeHouse()
      .accounts({
        authority,
        house,
        vault,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
  });

  it("initializes the house", async () => {
    const houseAccount = await program.account.house.fetch(house);

    expect(houseAccount.authority.equals(authority)).to.equal(true);
    expect(houseAccount.bump).to.be.a("number");
    expect(houseAccount.vaultBump).to.be.a("number");
  });

  it("funds the house vault", async () => {
    const before = await provider.connection.getBalance(vault);

    await program.methods
      .fundHouse(new anchor.BN(3 * LAMPORTS_PER_SOL))
      .accounts({
        authority,
        house,
        vault,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const after = await provider.connection.getBalance(vault);
    expect(after - before).to.equal(3 * LAMPORTS_PER_SOL);
  });

  it("places a bet", async () => {
    const bettor = await createFundedBettor();
    const stake = new anchor.BN(0.25 * LAMPORTS_PER_SOL);
    const bet = await placeBet(bettor, { heads: {} }, stake);
    const betAccount = await program.account.bet.fetch(bet.publicKey);

    expect(betAccount.house.equals(house)).to.equal(true);
    expect(betAccount.bettor.equals(bettor.publicKey)).to.equal(true);
    expect(betAccount.side).to.deep.equal({ heads: {} });
    expect(betAccount.stake.eq(stake)).to.equal(true);
    expect(betAccount.resolved).to.equal(false);
  });

  it("posts a custom resolution ticket", async () => {
    const bettor = await createFundedBettor();
    const bet = await placeBet(
      bettor,
      { tails: {} },
      new anchor.BN(0.1 * LAMPORTS_PER_SOL),
    );
    const slot = await provider.connection.getSlot();

    await program.methods
      .postResolution({
        bet: bet.publicKey,
        winningSide: { tails: {} },
        nonce: new anchor.BN(10),
        expiresSlot: new anchor.BN(slot + 100),
      })
      .accounts({
        authority,
        house,
      })
      .rpc();
  });

  it("resolves a winning bet using instruction introspection", async () => {
    const bettor = await createFundedBettor();
    const stake = new anchor.BN(0.2 * LAMPORTS_PER_SOL);
    const bet = await placeBet(bettor, { heads: {} }, stake);
    const bettorBefore = await provider.connection.getBalance(bettor.publicKey);
    const slot = await provider.connection.getSlot();

    await resolveWithTicket(bet.publicKey, bettor.publicKey, {
      bet: bet.publicKey,
      winningSide: { heads: {} },
      nonce: new anchor.BN(42),
      expiresSlot: new anchor.BN(slot + 100),
    });

    const bettorAfter = await provider.connection.getBalance(bettor.publicKey);
    expect(bettorAfter).to.be.greaterThan(
      bettorBefore + stake.toNumber(),
    );

    const closedBet = await provider.connection.getAccountInfo(bet.publicKey);
    expect(closedBet).to.equal(null);
  });

  it("resolves a losing bet and keeps the stake in the vault", async () => {
    const bettor = await createFundedBettor();
    const stake = new anchor.BN(0.15 * LAMPORTS_PER_SOL);
    const bet = await placeBet(bettor, { heads: {} }, stake);
    const vaultBefore = await provider.connection.getBalance(vault);
    const slot = await provider.connection.getSlot();

    await resolveWithTicket(bet.publicKey, bettor.publicKey, {
      bet: bet.publicKey,
      winningSide: { tails: {} },
      nonce: new anchor.BN(43),
      expiresSlot: new anchor.BN(slot + 100),
    });

    const vaultAfter = await provider.connection.getBalance(vault);
    expect(vaultAfter).to.equal(vaultBefore);
  });

  it("rejects resolve_bet without the preceding post_resolution instruction", async () => {
    const bettor = await createFundedBettor();
    const bet = await placeBet(
      bettor,
      { heads: {} },
      new anchor.BN(0.1 * LAMPORTS_PER_SOL),
    );
    const slot = await provider.connection.getSlot();

    try {
      await program.methods
        .resolveBet({
          bet: bet.publicKey,
          winningSide: { heads: {} },
          nonce: new anchor.BN(99),
          expiresSlot: new anchor.BN(slot + 100),
        })
        .accounts({
          house,
          vault,
          bet: bet.publicKey,
          bettor: bettor.publicKey,
          instructions: SYSVAR_INSTRUCTIONS_PUBKEY,
          systemProgram: SystemProgram.programId,
        })
        .rpc();
      expect.fail("resolve_bet should require an introspected ticket");
    } catch (error) {
      expect(`${error}`).to.contain("MissingResolutionInstruction");
    }
  });

  it("rejects resolve_bet when the ticket differs from the posted ticket", async () => {
    const bettor = await createFundedBettor();
    const bet = await placeBet(
      bettor,
      { heads: {} },
      new anchor.BN(0.1 * LAMPORTS_PER_SOL),
    );
    const slot = await provider.connection.getSlot();

    const postedTicket = {
      bet: bet.publicKey,
      winningSide: { heads: {} },
      nonce: new anchor.BN(1),
      expiresSlot: new anchor.BN(slot + 100),
    };
    const mismatchedTicket = {
      ...postedTicket,
      nonce: new anchor.BN(2),
    };
    const postResolutionIx = await program.methods
      .postResolution(postedTicket)
      .accounts({ authority, house })
      .instruction();
    const resolveBetIx = await program.methods
      .resolveBet(mismatchedTicket)
      .accounts({
        house,
        vault,
        bet: bet.publicKey,
        bettor: bettor.publicKey,
        instructions: SYSVAR_INSTRUCTIONS_PUBKEY,
        systemProgram: SystemProgram.programId,
      })
      .instruction();

    try {
      await sendAndConfirm(new Transaction().add(postResolutionIx, resolveBetIx));
      expect.fail("resolve_bet should reject a mismatched ticket");
    } catch (error) {
      expect(`${error}`).to.contain("ResolutionTicketMismatch");
    }
  });
});
