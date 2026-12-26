//! Stream committed blocks using the example config or a path supplied on the command line.
use eyre::Result;
use iroha_2_examples::load_client;
use std::{num::NonZeroU64, path::PathBuf};

fn main() -> Result<()> {
    let config = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config.json"));
    let client = load_client(config)?;
    let block_iter = client.listen_for_blocks(NonZeroU64::MIN)?;
    for block in block_iter {
        println!("Received block: {:?}", block?);
    }
    Ok(())
}
