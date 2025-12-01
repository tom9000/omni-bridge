#![cfg(feature = "poc-solana-optimistic")]

use anyhow::{Context, Result};
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use clap::{Parser, ValueEnum};
use near_crypto::SecretKey;
use near_primitives::types::AccountId;
use serde::Deserialize;
use solana_optimistic_poc_client::{
    Claim as PocClaim, PocConfig, PocSigner, SolanaOptimisticPocClient, SolanaProof,
};
use std::{env, fs};

#[derive(ValueEnum, Clone, Debug)]
enum Mode {
    Happy,
    Challenge,
}

#[derive(Parser, Debug)]
struct Args {
    /// NEAR verifier contract (POC)
    #[arg(long)]
    verifier_account: AccountId,
    /// NEAR signer account
    #[arg(long)]
    signer_account: AccountId,
    /// NEAR signer secret key (ed25519:...)
    #[arg(long)]
    signer_secret_key: String,
    /// Path to Solana fixture JSON
    #[arg(long)]
    fixture_path: String,
    /// Smoke mode: happy (init+finalize) or challenge (init+challenge)
    #[arg(long, value_enum, default_value = "happy")]
    mode: Mode,
    /// Bond yocto to attach on init
    #[arg(long, default_value_t = 0)]
    bond_yocto: u128,
    /// Challenge window (seconds) to set on init
    #[arg(long, default_value_t = 0)]
    challenge_period_secs: u64,
    /// Expect the run to fail (e.g., negative fixture)
    #[arg(long, default_value_t = false)]
    expect_failure: bool,
    /// Override NEAR RPC (else NEAR_RPC env)
    #[arg(long)]
    near_rpc: Option<String>,
    /// Override Solana RPC (else SOLANA_RPC env)
    #[arg(long)]
    solana_rpc: Option<String>,
}

#[derive(Deserialize)]
struct Fixture {
    tx_sig: String,
    slot: u64,
    log_index: u64,
    base64_payload: String,
    amount: String,
    recipient: String,
    nonce: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    let args = Args::parse();

    let near_rpc = args
        .near_rpc
        .or_else(|| env::var("NEAR_RPC").ok())
        .context("NEAR RPC required (set NEAR_RPC or --near-rpc)")?;
    let solana_rpc = args
        .solana_rpc
        .or_else(|| env::var("SOLANA_RPC").ok())
        .context("Solana RPC required (set SOLANA_RPC or --solana-rpc)")?;

    let signer = PocSigner {
        account_id: args.signer_account,
        secret_key: SecretKey::from_str(&args.signer_secret_key)
            .context("invalid signer_secret_key")?,
    };
    let config = PocConfig {
        verifier_account: args.verifier_account,
        near_rpc,
        solana_rpc,
        bond_yocto: args.bond_yocto,
        challenge_period_secs: args.challenge_period_secs,
    };

    let fixture: Fixture = serde_json::from_str(
        &fs::read_to_string(&args.fixture_path)
            .with_context(|| format!("failed to read fixture {}", args.fixture_path))?,
    )
    .context("invalid fixture json")?;
    let claim = PocClaim {
        amount: fixture.amount.parse().context("invalid amount")?,
        recipient: fixture.recipient.parse().context("invalid recipient")?,
        nonce: fixture.nonce.parse().context("invalid nonce")?,
        proof: SolanaProof {
            tx_sig: fixture.tx_sig,
            slot: fixture.slot,
            log_index: fixture.log_index,
            message_base64: fixture.base64_payload,
        },
    };

    let client = SolanaOptimisticPocClient::new(config);
    let res = match args.mode {
        Mode::Happy => async {
            let transfer_id = client.init_claim(&signer, &claim).await?;
            client.finalize(&signer, &transfer_id).await
        }
        .await,
        Mode::Challenge => {
            let bad_base64 = BASE64_STANDARD.encode([1u8, 2, 3]);
            async {
                let transfer_id = client.init_claim(&signer, &claim).await?;
                client
                    .challenge(&signer, &transfer_id, &bad_base64)
                    .await
            }
            .await
        }
    };

    match (res, args.expect_failure) {
        (Ok(()), true) => anyhow::bail!("expected failure but succeeded"),
        (Ok(()), false) => {
            println!("poc test passed");
            Ok(())
        }
        (Err(e), true) => {
            println!("poc test failed as expected: {e}");
            Ok(())
        }
        (Err(e), false) => Err(e.into()),
    }
}
