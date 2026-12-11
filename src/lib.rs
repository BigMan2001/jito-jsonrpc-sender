#![doc = include_str!("../README.md")]

use std::{env, error::Error, time::Duration};

use reqwest::{
    blocking::Client,
    header::{HeaderMap, HeaderValue},
    redirect::Policy,
};
use serde_json::{json, Value};
use uuid::Uuid;

const TRANSACTIONS_URL: &str =
    "https://mainnet.block-engine.jito.wtf/api/v1/transactions?bundleOnly=false";

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

pub struct JitoClient {
    http: Client,
}

impl JitoClient {
    /// Reads the Jito-issued UUID at runtime and configures the auth header.
    pub fn from_env() -> Result<Self> {
        let value = env::var("JITO_AUTH_UUID").map_err(|_| "JITO_AUTH_UUID must be set")?;
        let uuid = Uuid::parse_str(value.trim()).map_err(|_| "JITO_AUTH_UUID must be a UUID")?;
        let mut credential = HeaderValue::from_str(&uuid.to_string())?;
        credential.set_sensitive(true);

        let mut headers = HeaderMap::new();
        headers.insert("x-jito-auth", credential);
        let http = Client::builder()
            .default_headers(headers)
            .redirect(Policy::none())
            .timeout(Duration::from_secs(5))
            .build()?;
        Ok(Self { http })
    }

    /// Submits one pre-signed, base64-encoded Solana transaction.
    /// The returned signature is a submission receipt.
    pub fn send_transaction(&self, signed_transaction_base64: &str) -> Result<String> {
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "sendTransaction",
            "params": [signed_transaction_base64, { "encoding": "base64" }]
        });
        let response: Value = self
            .http
            .post(TRANSACTIONS_URL)
            .json(&request)
            .send()?
            .error_for_status()?
            .json()?;

        if let Some(code) = response["error"]["code"].as_i64() {
            return Err(format!("Jito returned JSON-RPC error {code}").into());
        }
        response["result"]
            .as_str()
            .filter(|signature| !signature.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| "Jito response did not contain a transaction signature".into())
    }
}
