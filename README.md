# Iroha 2 examples

The [Rust examples](Rust/README.md) use the Iroha 2 revision pinned in
[Rust/Cargo.lock](Rust/Cargo.lock). They include client setup, transactions,
queries and checks of the resulting ledger state.

From this directory, list the regular examples with
`python3 scripts/run_examples.py --group all --list`. The [CI workflow](.github/workflows/examples.yml)
checks them on pull requests and pushes to main.
