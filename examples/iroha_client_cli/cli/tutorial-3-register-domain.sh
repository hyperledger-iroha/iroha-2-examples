#!/usr/bin/env bash
set -euo pipefail

config="$(dirname "${BASH_SOURCE[0]}")/../../../Rust/config.json"

iroha_client_cli --config "$config" domain register --id "looking_glass"

iroha_client_cli --config "$config" domain list filter '{ "Identifiable": { "Is": "looking_glass" } }'
