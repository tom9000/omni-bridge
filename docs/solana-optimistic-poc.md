# Solana Optimistic POC (External)

**Status:** Experimental, testnet-only. Client wiring lives in `bridge-sdk-rs` (feature-gated). On-chain pieces are maintained in a separate repo.

## On-chain code (external)
- Repo: https://github.com/tom9000/near-bridge-optimistic-sol
- Contents: NEAR POC contract (`contracts/optimistic-verifier-poc`), Solana log emitter + fixtures (`solana-log-anchor`), agents/scripts, and docs (`docs/architecture.md`, `docs/testing-notes.md`).
- Program id (devnet): `736wDEshwzrD18KrN7iqBAW9uPbNNVCKpQoJf8de3PF7`; PDA seeds `[b"escrow","wsol"]`; upgrade authority set to none.

## Notes / constraints
- CI: omni-relayer currently depends on a private `bridge-indexer-rs`; full omni-bridge CI not runnable in this fork without maintainer assistance.
- Scope: optimistic/demo-only; no Solana state proof; single-transfer NEAR contract; balance-only escrow check; feature-gated in the SDK.

## Ask for maintainers
- Guidance on where to host/review the on-chain POC (Solana emitter + NEAR contract) under the omni-bridge org.
- Assistance to run/adjust omni-relayer CI if integration here is desired (private deps).
