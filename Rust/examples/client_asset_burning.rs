//! Burn units from a freshly minted balance.

use eyre::{Error, WrapErr};
use iroha_config::client::Configuration;
use std::fs::File;

fn main() {
    let config = load_configuration().expect("Configuration should be loading normally");
    asset_burning_test(&config).expect("Asset burning example is expected to work correctly");

    println!("Asset burning example works!");
}

fn load_configuration() -> Result<Configuration, Error> {
    // #region rust_config_load
    let config_loc = "./config.json";
    let file = File::open(config_loc)
        .wrap_err(format!(
            "Unable to load the configuration file at `{}`",
            config_loc
        ))
        .expect("Config file is loading normally.");
    let config: Configuration = serde_json::from_reader(file)
        .wrap_err(format!("Failed to parse `{}`", config_loc))
        .expect("Verified in tests");
    // #endregion rust_config_load

    // Return the configuration normally
    Ok(config)
}

fn asset_burning_test(config: &Configuration) -> Result<(), Error> {
    // #region burn_asset_crates
    use std::str::FromStr;

    use iroha_client::client::Client;
    use iroha_data_model::prelude::{AssetDefinition, AssetValue, RegisterBox};
    use iroha_data_model::{
        prelude::{AccountId, AssetDefinitionId, AssetId, BurnBox, ToValue},
        IdBox,
    };
    // #endregion burn_asset_crates

    // Create an Iroha client
    let iroha_client: Client = Client::new(config)?;

    // #region burn_asset_define_asset_account
    // Define the instances of an Asset and Account
    let roses = AssetDefinitionId::from_str("burn_rose#wonderland")
        .expect("Valid, because the string contains no whitespace, has a single '#' character and is not empty after");
    let alice: AccountId = "alice@wonderland".parse()
        .expect("Valid, because the string contains no whitespace, has a single '@' character and is not empty after");

    // Provision this example's own definition on a fresh network.
    iroha_client.submit_blocking(RegisterBox::new(AssetDefinition::quantity(roses.clone())))?;
    let asset_id = AssetId::new(roses.clone(), alice.clone());
    iroha_client.submit_blocking(iroha_data_model::prelude::MintBox::new(
        30_u32.to_value(),
        IdBox::AssetId(asset_id.clone()),
    ))?;
    // #endregion burn_asset_define_asset_account

    // #region burn_asset_burn
    // Burn the Asset instance
    let burn_roses = BurnBox::new(
        10_u32.to_value(),
        IdBox::AssetId(AssetId::new(roses, alice)),
    );
    // #endregion burn_asset_burn

    // #region burn_asset_submit_tx
    iroha_client
        .submit_blocking(burn_roses)
        .wrap_err("Failed to submit transaction")?;
    // #endregion burn_asset_submit_tx

    // #region burn_asset_burn_alt
    // Burn the Asset instance (alternate syntax).
    // The syntax is `asset_name#asset_domain#account_name@account_domain`,
    // or `roses.to_string() + "#" + alice.to_string()`.
    // The `##` is a short-hand for an asset in the same domain as its owner.
    let burn_roses_alt = BurnBox::new(
        10_u32.to_value(),
        IdBox::AssetId("burn_rose##alice@wonderland".parse()?),
    );
    // #endregion burn_asset_burn_alt

    // #region burn_asset_submit_tx_alt
    iroha_client
        .submit_blocking(burn_roses_alt)
        .wrap_err("Failed to submit transaction")?;
    // #endregion burn_asset_submit_tx_alt

    let asset = iroha_client.request(iroha_client::client::asset::by_id(asset_id))?;
    assert_eq!(asset.value(), &AssetValue::Quantity(10));
    Ok(())
}
