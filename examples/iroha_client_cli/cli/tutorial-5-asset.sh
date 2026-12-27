#!/usr/bin/env bash
set -euo pipefail

config="$(dirname "${BASH_SOURCE[0]}")/../../../Rust/config.json"

iroha_client_cli --config "$config" asset register \
  --id 'time#looking_glass' \
  --value-type Quantity \
  --unmintable # mintable once

iroha_client_cli --config "$config" asset mint \
  --account 'white_rabbit@looking_glass' \
  --asset 'time#looking_glass' \
  --quantity 42

iroha_client_cli --config "$config" asset list filter '{ "Identifiable": { "StartsWith": "time" } }'

iroha_client_cli --config "$config" asset burn \
  --account 'white_rabbit@looking_glass' \
  --asset 'time#looking_glass' \
  --quantity 7

iroha_client_cli --config "$config" asset list filter '{ "Identifiable": { "StartsWith": "time" } }'
