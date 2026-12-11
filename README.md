# Jito JSON-RPC sender

A Rust client for sending pre-signed Solana transactions to Jito Block Engine over HTTP JSON-RPC.

Set `JITO_AUTH_UUID` in the process environment. [`JitoClient::from_env`](src/lib.rs#L24-L38) reads the UUID and configures the `x-jito-auth` header. [`JitoClient::send_transaction`](src/lib.rs#L42-L66) submits one signed transaction using `sendTransaction` and returns its signature.

```rust,no_run
use jito_jsonrpc_sender::JitoClient;

fn submit(signed_transaction_base64: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let client = JitoClient::from_env()?;
    client.send_transaction(signed_transaction_base64)
}
```

Check on-chain confirmation by signature with a Solana RPC endpoint.
