# Jito JSON-RPC sender

A Rust client for sending pre-signed Solana transactions to Jito Block Engine over HTTP JSON-RPC.

Set `JITO_AUTH_UUID` in the process environment. [`JitoClient::from_env`](src/lib.rs#L31-L45) reads the UUID and configures the `x-jito-auth` header. [`JitoClient::send_transaction`](src/lib.rs#L49-L73) submits one signed transaction using `sendTransaction` and returns its signature.

```rust,no_run
use jito_jsonrpc_sender::{JitoClient, SubmissionReceipt};

fn submit(signed_transaction_base64: &str) -> Result<SubmissionReceipt, Box<dyn std::error::Error + Send + Sync>> {
    let client = JitoClient::from_env()?;
    let receipt = client.send_with_receipt(signed_transaction_base64)?;
    if let Err(error) = receipt.append_jsonl("submissions.jsonl") {
        eprintln!("Could not record submission receipt: {error}");
    }
    Ok(receipt)
}
```

The local JSONL file records the signature, submission time, and response time for each receipt. Check on-chain confirmation by signature with a Solana RPC endpoint.
