//! Shared client setup for the Iroha 2 examples.

use std::path::Path;

use eyre::Result;
use iroha_client::client::Client;
use iroha_config::{base::proxy::LoadFromDisk, client::ConfigurationProxy};

/// Load the example account and validate its configuration before constructing the client.
///
/// # Errors
/// Returns an error if the config cannot be built or the key pair is inconsistent.
pub fn load_client(path: impl AsRef<Path>) -> Result<Client> {
    let config = ConfigurationProxy::from_path(path.as_ref()).build()?;
    Client::new(&config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_config_loads() {
        load_client("config.json").expect("packaged client config");
    }

    #[test]
    fn missing_config_fails() {
        assert!(load_client("nonexistent/config.json").is_err());
    }
}
