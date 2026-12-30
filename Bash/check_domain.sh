#!/usr/bin/env bash
# Read-only check for the Iroha 2 CLI revision pinned in Rust/Cargo.lock.
set -euo pipefail

if [[ $# != 2 || -z $1 || -z $2 ]]; then
    echo "Usage: $0 CONFIG DOMAIN" >&2
    exit 2
fi

# Slurp to reject empty output or multiple JSON documents. The domain
# array may be in any order. Compare the full ID, including its case.
if ! iroha_client_cli --config "$1" domain list all |
    jq -es --arg expected "$2" '
        length == 1 and
        (.[0] | type == "array" and
            all(.[]; type == "object" and (.id | type == "string")) and
            any(.[]; .id == $expected))
    ' >/dev/null; then
    printf 'Could not verify domain %s in the CLI response.\n' "$2" >&2
    exit 1
fi
printf 'Found domain %s\n' "$2"
