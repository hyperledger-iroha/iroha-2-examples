# Examples for `iroha_client_cli`

Use the [Iroha 2 client at d111396](https://github.com/hyperledger-iroha/iroha/tree/d11139603b884aeae6fdf967dc49d11e063b5154)
and a fresh local peer. Both examples use the public test credentials in
[`Rust/config.json`](../../Rust/config.json). Run one of the following sequences
from the repository root. Each registers the same domain and account.

## CLI commands

```bash
bash examples/iroha_client_cli/cli/tutorial-3-register-domain.sh
bash examples/iroha_client_cli/cli/tutorial-4-register-account.sh
bash examples/iroha_client_cli/cli/tutorial-5-asset.sh
```

The scripts print transaction hashes and filtered query results. The asset
balance should be 42 after minting and 35 after burning.

## JSON5 instructions

```bash
for file in examples/iroha_client_cli/json/*.isi.json5; do
    iroha_client_cli --config Rust/config.json json < "$file" || break
done
```

The CLI expects an array of instructions, including for a single operation.
