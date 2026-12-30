# Rust examples for Iroha 2

These examples target [Iroha 2 pre-RC19 at d111396](https://github.com/hyperledger-iroha/iroha/tree/d11139603b884aeae6fdf967dc49d11e063b5154).
The client and peer use the same Git revision in [Cargo.lock](Cargo.lock).
The bundled configuration contains public test credentials. Use it only on a
fresh, disposable network with the matching example genesis.

## Run the examples

Run the following commands from the repository root. Install Python 3.11 or
later, Rust 1.75.0, a C++ compiler, pkg-config and the OpenSSL development
headers. The historical client's build script checks its own contract test
fixtures by default. Set the upstream build flag below to use the validator
already present in the matching peer checkout.

```sh
export RUSTUP_TOOLCHAIN=1.75.0
export IROHA_SKIP_WASM_CHECKS=1
python3 -B -m unittest discover -s scripts -v
python3 scripts/run_examples.py --group all --list
python3 scripts/run_examples.py
```

The default run covers account ID construction, [JSON client setup](examples/client_json_config.rs)
and [explicit configuration](examples/client_explicit_config.rs). It never
contacts Torii. The explicit example builds a validated client with a fresh key
pair. To submit a transaction, use the pair registered for the sender.

For the remaining examples, use a fresh checkout of the [pinned peer](https://github.com/hyperledger-iroha/iroha/tree/d11139603b884aeae6fdf967dc49d11e063b5154)
in a separate disposable environment. From the root of that checkout, run

```sh
cargo build --locked --bin iroha --bin iroha_client_cli --bin kagami
python3 scripts/test_env.py setup 4
```

The setup command starts four peers. At this revision it waits for a second
block that never comes, so after 20 seconds it reports that the genesis block
wasn't created and exits with status 2. The peers keep running. Check that the
first peer has the genesis block, which it reports as `1`.

```sh
curl http://127.0.0.1:8180/status/blocks
```

The examples use the first peer on loopback ports 8080 and 8180. Run them in
the same environment. From the examples repository root, run the entire network
group or choose a subset.

```sh
python3 scripts/run_examples.py --group network
```

For a single registration on a fresh ledger, run

```sh
python3 scripts/run_examples.py --group network client_account_registration
```

This is equivalent to running `cargo run --locked --example client_account_registration`
from `Rust/`. Each regular example sets up its own prerequisites and checks
the result. Each uses distinct names so you can change their order. Start a
fresh ledger before repeating a registration. Dispose of the test environment
when finished. The historical cleanup script targets every local process
named `iroha`, so keep it away from shared machines.

## Explore the transactions

- [Domain registration](examples/client_domain_registration.rs) compares a
  prepared transaction, `submit` and `submit_with_metadata`. The metadata
  belongs to the transaction. The last two methods return before commitment,
  so the example polls until it finds all three domains or reaches the
  configured timeout.
- [A Store asset](examples/client_store_asset.rs) registers an asset definition
  and an instance, writes a colour, queries the result, then replaces the
  colour and checks the new value.
- [The asset tutorial](examples/tutorial-5-register-mint-burn-asset.rs) creates
  its domain and account, mints 12.34 units, burns two and checks both balances.

## CI and new examples

The [workflow](../.github/workflows/examples.yml) runs on pull requests, pushes
to main and manual dispatches. A single job checks the Python runner, builds
the regular Rust examples, tests offline examples, then starts the matching
network outside the binaries. The runner reports each result, continues after
an individual failure, and exits unsuccessfully if any example failed. GitHub
Actions reports the failing job and its log. Updating the peer requires changing
the Git revision in the manifest and regenerating the lockfile together.

Add a Rust binary under `examples/` and include an assertion of the result.
The runner discovers Cargo example targets automatically. Add a target to
`OFFLINE` in [the runner](../scripts/run_examples.py) only if it never contacts
a peer. CI checks formatting and denies needless borrows. Keep the default
Clippy checks active. The pedantic and restriction groups are opt-in. Rust's
`missing_docs` checks public API documentation, while Clippy's
`missing_docs_in_private_items` also checks private items.

The [million-account stress experiment](examples/million_accounts_genesis.rs)
starts its own network, requires a separate validator checkout and can consume
more than 16 GiB of memory. Its dependencies require the `stress` feature.
It is intentionally outside the regular runner and CI.
