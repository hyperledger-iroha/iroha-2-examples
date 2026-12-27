//! Initialize a client in memory, without loading a JSON file or submitting a transaction.

use eyre::Result;
use iroha_client::client::Client;
use iroha_config::client::ConfigurationProxy;
use iroha_crypto::KeyPair;

fn main() -> Result<()> {
    // #region rust_config_explicit
    // Use a fresh pair only for this offline construction example. To submit
    // transactions, supply the pair registered for your account.
    let pair = KeyPair::generate()?;
    let (public_key, private_key) = pair.into();
    let config = ConfigurationProxy {
        public_key: Some(public_key),
        private_key: Some(private_key),
        account_id: Some("alice@wonderland".parse()?),
        torii_api_url: Some("http://127.0.0.1:8080/".parse()?),
        torii_telemetry_url: Some("http://127.0.0.1:8180/".parse()?),
        ..ConfigurationProxy::default()
    }
    .build()?;
    let _client = Client::new(&config)?;
    // #endregion rust_config_explicit

    assert_eq!(config.account_id.to_string(), "alice@wonderland");
    assert_eq!(config.torii_api_url.port(), Some(8080));
    Ok(())
}
