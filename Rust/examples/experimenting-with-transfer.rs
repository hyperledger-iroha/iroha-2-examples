//! Sign the transfer as the source account and check both balances.
use eyre::Result;
use iroha_client::client::{asset, Client};
use iroha_config::{base::proxy::LoadFromDisk, client::ConfigurationProxy};
use iroha_data_model::prelude::*;
use std::str::FromStr;

fn register_account(
    client: &Client,
    name: &str,
    domain: &str,
    key: PublicKey,
) -> Result<AccountId> {
    let id: AccountId = format!("{name}@{domain}").parse()?;
    client.submit_blocking(RegisterBox::new(Account::new(id.clone(), [key])))?;
    Ok(id)
}

fn mint_to_account(
    client: &Client,
    asset_definition_id: &AssetDefinitionId,
    account_id: &AccountId,
    value: f64,
) -> Result<()> {
    let asset_id = AssetId::new(asset_definition_id.clone(), account_id.clone());
    let mint: InstructionBox = MintBox::new(value.try_to_value()?, IdBox::AssetId(asset_id)).into();
    client.submit_blocking(mint)?;
    Ok(())
}

fn check_balance(client: &Client, asset_id: &AssetId, expected: f64) -> Result<()> {
    let asset: Asset = client.request(asset::by_id(asset_id.clone()))?;
    assert_eq!(asset.value(), &AssetValue::Fixed(expected.try_into()?));
    println!("Asset data: {asset:?}");
    Ok(())
}

fn main() -> Result<()> {
    let config_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("config.json");
    let config = ConfigurationProxy::from_path(config_path).build()?;
    let client = Client::new(&config)?;

    // Create and register a Domain
    let domain_name = "unreasonable";
    let domain_id: DomainId = domain_name.parse()?;
    let register: InstructionBox = RegisterBox::new(Domain::new(domain_id)).into();
    client.submit_blocking(register)?;

    // Register accounts
    let (public_key, private_key): (PublicKey, iroha_crypto::PrivateKey) =
        iroha_crypto::KeyPair::generate()?.into();
    let user_account_id = register_account(&client, "user", domain_name, public_key.clone())?;
    let (recipient_key, _): (PublicKey, iroha_crypto::PrivateKey) =
        iroha_crypto::KeyPair::generate()?.into();
    let user2_account_id = register_account(&client, "user2", domain_name, recipient_key)?;

    // Sign the transfer with the source account's own key.
    let sender = Client::new(&iroha_config::client::Configuration {
        public_key,
        private_key,
        account_id: user_account_id.clone(),
        ..config
    })?;

    // Register the time asset
    let time_definition_id = AssetDefinitionId::from_str("time#unreasonable")?;
    let register_time: InstructionBox =
        RegisterBox::new(AssetDefinition::fixed(time_definition_id.clone())).into();
    client.submit_blocking(register_time)?;

    // Mint to accounts and print asset
    mint_to_account(&client, &time_definition_id, &user_account_id, 12.34)?;
    check_balance(
        &client,
        &AssetId::new(time_definition_id.clone(), user_account_id.clone()),
        12.34,
    )?;

    mint_to_account(&client, &time_definition_id, &user2_account_id, 12.34)?;
    check_balance(
        &client,
        &AssetId::new(time_definition_id.clone(), user2_account_id.clone()),
        12.34,
    )?;

    // Transfer asset between accounts
    let asset_id_from = AssetId::new(time_definition_id.clone(), user_account_id);
    let asset_id_to = AssetId::new(time_definition_id, user2_account_id.clone());
    let transfer = TransferBox::new(
        IdBox::AssetId(asset_id_from.clone()),
        1_f64.try_to_value()?,
        IdBox::AccountId(user2_account_id),
    );
    println!("Preparing to transfer 1 time from user to user2...");
    sender.submit_blocking(transfer)?;
    check_balance(&client, &asset_id_from, 11.34)?;
    check_balance(&client, &asset_id_to, 13.34)?;

    Ok(())
}
