iroha_client_cli domain register --id "looking_glass"
# returns "..." tx hash

iroha_client_cli domain list filter '{ "Identifiable": { "Is": "looking_glass" } }'

# should return: ./tutorial-3-register-domain.result.json
