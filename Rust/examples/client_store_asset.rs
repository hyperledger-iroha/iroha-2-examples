//! Write and read a Store asset on the disposable Iroha 2 example network.

use eyre::Result;
use iroha_2_examples::load_client;
use iroha_data_model::prelude::*;

fn main() -> Result<()> {
    let client = load_client("config.json")?;

    // #region register_store_asset
    let definition: AssetDefinitionId = "hat#wonderland".parse()?;
    let hat = AssetId::new(definition.clone(), "alice@wonderland".parse()?);
    client.submit_blocking(RegisterBox::new(AssetDefinition::store(definition)))?;
    client.submit_blocking(RegisterBox::new(Asset::new(
        hat.clone(),
        Metadata::default(),
    )))?;
    // #endregion register_store_asset

    // #region store_asset_key_value
    let key: Name = "colour".parse()?;
    for colour in ["red", "blue"] {
        client.submit_blocking(SetKeyValueBox::new(
            hat.clone(),
            key.clone(),
            colour.to_owned(),
        ))?;
        let stored = client.request(FindAssetKeyValueByIdAndKey::new(hat.clone(), key.clone()))?;
        assert_eq!(Value::from(stored), Value::String(colour.to_owned()));
    }
    // #endregion store_asset_key_value
    Ok(())
}
