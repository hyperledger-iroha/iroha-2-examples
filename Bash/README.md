# Check the genesis domain with Bash

This read-only example uses Bash, jq 1.6 or later, and the
[Iroha 2 CLI at d111396](https://github.com/hyperledger-iroha/iroha/blob/d11139603b884aeae6fdf967dc49d11e063b5154/client_cli/src/main.rs#L410-L434).
Run the following commands from the examples repository root.

To try the assertions offline with a temporary CLI stub, run
`bash Bash/test_check_domain.sh`.

For a live check, follow the [disposable network setup](../Rust/README.md#run-the-examples).
Use only the matching test network with the public test credentials in
`Rust/config.json`. If your peer checkout is in `peer/`, run

```bash
PATH="$PWD/peer/target/debug:$PATH" bash Bash/check_domain.sh Rust/config.json wonderland
```

The example prints `Found domain wonderland` on success. A failed query,
malformed response or missing domain yields a nonzero exit status.

## What the assertion checks

At this revision, `iroha_client_cli --config Rust/config.json domain list all`
writes one [pretty-printed JSON](https://github.com/hyperledger-iroha/iroha/blob/d11139603b884aeae6fdf967dc49d11e063b5154/client_cli/src/main.rs#L141-L149)
array to standard output. The separate [`json` command](https://github.com/hyperledger-iroha/iroha/blob/d11139603b884aeae6fdf967dc49d11e063b5154/client_cli/src/main.rs#L979-L998)
reads instructions for submission. Listing domains needs no output flag.

[The script](check_domain.sh) uses `jq` to compare each top-level
[domain ID](https://github.com/hyperledger-iroha/iroha/blob/d11139603b884aeae6fdf967dc49d11e063b5154/data_model/src/domain.rs#L30-L77)
with the expected string. You can pad or indent JSON outside strings.
Spaces inside an ID affect equality. Object key order, extra fields and
domain order do not affect this check. Diagnostics on standard error stay
outside the JSON stream. Bash `pipefail` preserves a CLI failure even
when the CLI wrote valid JSON.

The example assumes this response shape only for the pinned CLI. Before
upgrading, check the command and field types against the new revision and
run both tests again. Avoid assertions on a fixed number of spaces or lines.
