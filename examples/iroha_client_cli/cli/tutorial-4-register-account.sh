#!/usr/bin/env bash
set -euo pipefail

config="$(dirname "${BASH_SOURCE[0]}")/../../../Rust/config.json"

iroha_client_cli --config "$config" account register \
    --id 'white_rabbit@looking_glass' \
    --key 'ed0120E7BF9FD343AF8C112AE4AF12FEE1D21EDD3403D97562758C9AA12074A793E95B'

iroha_client_cli --config "$config" account list filter '{ "Identifiable": { "Is": "white_rabbit@looking_glass" } }'
