//! Read the first committed block with the packaged client config.
//! Use `cargo run --example block_stream -- [--follow] [CONFIG]` to keep listening.
use eyre::{ensure, eyre, Result};
use iroha_2_examples::load_client;
use std::{num::NonZeroU64, path::PathBuf};

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1).peekable();
    let follow = args.next_if(|arg| arg == "--follow").is_some();
    let config = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config.json"));
    ensure!(
        args.next().is_none(),
        "usage: block_stream [--follow] [CONFIG]"
    );

    let client = load_client(config)?;
    let mut blocks = client.listen_for_blocks(NonZeroU64::MIN)?;
    let first = blocks
        .next()
        .ok_or_else(|| eyre!("Stream closed before the first block"))??;
    println!("Received block: {first:?}");
    if follow {
        for block in blocks {
            println!("Received block: {:?}", block?);
        }
    }
    Ok(())
}
