//! Run the two-signature mint on a fresh Iroha 2 pre-RC19 peer.
use eyre::{ensure, eyre, Result};
use iroha_client::client::{self, Client, ClientQueryError};
use iroha_config::{base::proxy::LoadFromDisk, client::ConfigurationProxy};
use iroha_crypto::KeyPair;
use iroha_data_model::prelude::*;
use iroha_data_model::query::error::{FindError, QueryExecutionFail};
use std::str::FromStr;
use std::time::Duration;

fn main() -> Result<()> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("config.json");
    let mut config = ConfigurationProxy::from_path(path).build()?;
    let admin_client = Client::new(&config)?;
    let key_pair_1 = KeyPair::generate()?;
    let key_pair_2 = KeyPair::generate()?;
    let account_id = AccountId::from_str("mad_hatter@wonderland")?;
    let asset_definition_id = AssetDefinitionId::from_str("camomile#wonderland")?;

    // Register the account before using its first key.
    admin_client.submit_blocking(RegisterBox::new(Account::new(
        account_id.clone(),
        [key_pair_1.public_key().clone()],
    )))?;

    // The minting account must own the definition and set its own signing rule.
    (config.public_key, config.private_key) = key_pair_1.into();
    config.account_id = account_id.clone();
    let mad_hatter_client = Client::new(&config)?;
    let register_asset_definition =
        RegisterBox::new(AssetDefinition::quantity(asset_definition_id.clone()));
    let set_signature_condition = MintBox::new(
        SignatureCheckCondition::AllAccountSignaturesAnd(
            vec![key_pair_2.public_key().clone()].into(),
        ),
        IdBox::AccountId(account_id.clone()),
    );
    let setup: [InstructionBox; 2] = [
        register_asset_definition.into(),
        set_signature_condition.into(),
    ];
    mad_hatter_client.submit_all_blocking(setup)?;

    // build_transaction already signs with the first key.
    let quantity: u32 = 42;
    let asset_id = AssetId::new(asset_definition_id, account_id);
    let mint_asset = MintBox::new(quantity.to_value(), IdBox::AssetId(asset_id.clone()));
    let transaction =
        mad_hatter_client.build_transaction([mint_asset], UnlimitedMetadata::new())?;
    let hash = mad_hatter_client.submit_transaction(&transaction)?;

    // A partially signed transaction must be pending, with no asset minted.
    let pending = mad_hatter_client
        .get_original_transaction(&transaction, 30, Duration::from_millis(100))?
        .ok_or_else(|| eyre!("The first signature did not reach the pending queue"))?;
    // The SDK's pending lookup ignores creation time. Verify the exact payload.
    ensure!(
        pending.payload().hash() == hash,
        "Unexpected pending transaction"
    );
    let error = mad_hatter_client
        .request(client::asset::by_id(asset_id.clone()))
        .expect_err("Minting requires both signatures");
    assert!(matches!(
        error,
        ClientQueryError::Validation(ValidationFail::QueryFailed(QueryExecutionFail::Find(
            FindError::Asset(_)
        )))
    ));

    // Keep the first key for queries. The second key only co-signs the payload.
    let signed = pending.sign(key_pair_2)?;
    mad_hatter_client.submit_transaction_blocking(&signed)?;

    let asset = mad_hatter_client.request(client::asset::by_id(asset_id))?;
    assert_eq!(asset.value(), &AssetValue::Quantity(quantity));
    Ok(())
}
