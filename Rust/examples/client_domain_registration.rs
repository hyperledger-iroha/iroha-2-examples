//! Register domains with three submission APIs and confirm their presence.

use eyre::{Error, WrapErr};
use iroha_config::client::Configuration;
use std::fs::File;

fn main() {
    let config = load_configuration().expect("Configuration should be loading normally");
    domain_registration_test(&config)
        .expect("Domain registration example is expected to work correctly");

    println!("Domain registration example works!");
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

fn domain_registration_test(config: &Configuration) -> Result<(), Error> {
    // #region domain_register_example_crates
    use iroha_client::client::Client;
    use iroha_data_model::{
        metadata::UnlimitedMetadata,
        prelude::{Domain, DomainId, InstructionBox, RegisterBox},
    };
    // #endregion domain_register_example_crates

    // #region domain_register_example_create_domain
    // Create a domain Id
    let looking_glass: DomainId = "prepared_domain".parse()?;
    // #endregion domain_register_example_create_domain

    // #region domain_register_example_create_isi
    // Create an ISI
    let create_looking_glass = RegisterBox::new(Domain::new(looking_glass.clone()));
    // #endregion domain_register_example_create_isi

    // #region rust_client_create
    // Create an Iroha client
    let iroha_client: Client = Client::new(config)?;
    // #endregion rust_client_create

    // #region domain_register_example_prepare_tx
    // Prepare a transaction
    let metadata = UnlimitedMetadata::default();
    let instructions: Vec<InstructionBox> = vec![create_looking_glass.into()];
    let tx = iroha_client
        .build_transaction(instructions, metadata)
        .wrap_err("Error building a domain registration transaction")?;
    // #endregion domain_register_example_prepare_tx

    // #region domain_register_example_submit_tx
    // Submit a prepared domain registration transaction
    iroha_client
        .submit_transaction_blocking(&tx)
        .wrap_err("Failed to submit transaction")?;
    // #endregion domain_register_example_submit_tx

    // #region domain_register_example_submit
    let simple: DomainId = "simple_domain".parse()?;
    iroha_client.submit(RegisterBox::new(Domain::new(simple.clone())))?;
    // #endregion domain_register_example_submit

    // #region domain_register_example_submit_with_metadata
    // This metadata belongs to the transaction, not the domain.
    let annotated: DomainId = "annotated_domain".parse()?;
    let mut metadata = UnlimitedMetadata::default();
    metadata.insert(
        "purpose".parse()?,
        iroha_data_model::Value::String("tutorial".into()),
    );
    iroha_client
        .submit_with_metadata(RegisterBox::new(Domain::new(annotated.clone())), metadata)?;
    // #endregion domain_register_example_submit_with_metadata

    // Plain submit calls return before commitment. Poll a bounded number of
    // times, checking all three registrations instead of sleeping blindly.
    let expected = [looking_glass, simple, annotated];
    let deadline = std::time::Instant::now()
        + std::time::Duration::from_millis(config.transaction_status_timeout_ms);
    loop {
        use iroha_data_model::Identifiable;
        let domains = iroha_client
            .request(iroha_client::client::domain::all())?
            .collect::<Result<Vec<_>, _>>()?;
        if expected
            .iter()
            .all(|id| domains.iter().any(|domain| domain.id() == id))
        {
            break;
        }
        eyre::ensure!(
            std::time::Instant::now() < deadline,
            "Missing a domain from {expected:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    // Finish the test successfully
    Ok(())
}
