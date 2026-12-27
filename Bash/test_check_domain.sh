#!/usr/bin/env bash
# Exercise the example without a peer, client binary or signing keys.
set -euo pipefail
cd "$(dirname "$0")"
fixture=$(mktemp -d)
trap 'rm -rf "$fixture"' EXIT
cat > "$fixture/iroha_client_cli" <<'CLI'
#!/usr/bin/env bash
set -eu
[[ $# == 5 && $1 == --config && $2 == 'client config.json' &&
   $3 == domain && $4 == list && $5 == all ]] || exit 2
echo 'Diagnostic output' >&2
printf '%s\n' "$RESPONSE"
exit "$CLI_STATUS"
CLI
chmod +x "$fixture/iroha_client_cli"
export PATH="$fixture:$PATH"

check() {
    local actual=fail
    if RESPONSE="$2" CLI_STATUS="${3:-0}" bash check_domain.sh 'client config.json' wonderland \
        >"$fixture/out" 2>"$fixture/err"; then
        actual=pass
    fi
    if [[ $actual != "$1" ]]; then
        printf 'Expected %s for %s (CLI status %s)\n' "$1" "$2" "${3:-0}" >&2
        cat "$fixture/err" >&2
        exit 1
    fi
}

check pass '[{"id":"wonderland"}]'
check pass '  [
    { "id": "other" },
    { "metadata": {}, "id" : "wonderland" }
]  '
check fail '[{"id":"wonderland "}]'
check fail '[{"id":"other","metadata":{"id":"wonderland"}}]'
check fail '[{"id":5},{"id":"wonderland"}]'
check fail '{"id":"wonderland"}'
check fail '[]'
check fail ''
check fail 'not JSON'
check fail '[] [{"id":"wonderland"}]'
check fail '[{"id":"wonderland"}]' 1
echo 'Bash domain checks passed'
