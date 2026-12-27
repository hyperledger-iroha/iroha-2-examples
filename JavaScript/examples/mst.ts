import { strict as assert } from 'node:assert'
import { readFileSync } from 'node:fs'
import { crypto } from '@iroha2/crypto-target-node'
import { freeScope } from '@iroha2/crypto-core'
import { datamodel, sugar } from '@iroha2/data-model'
import {
  Client,
  computeTransactionHash,
  executableIntoSignedTransaction,
  setCrypto,
  Signer,
  signTransaction,
  Torii
} from '@iroha2/client'
import { adapter as ws } from '@iroha2/client/web-socket/node'

// The locked @iroha2/client 7.0.0 targets an Iroha 2 pre-RC20 peer (51d6876).
// Use a fresh peer with the shared demo credentials. The Rust client targets pre-RC19.
setCrypto(crypto)
const config = JSON.parse(
  readFileSync(new URL('../../Rust/config.json', import.meta.url), 'utf8')
)
const [adminName, adminDomain] = config.ACCOUNT_ID.split('@')
const adminKeys = crypto.KeyPair.fromJSON({
  public_key: config.PUBLIC_KEY,
  private_key: config.PRIVATE_KEY
})
const adminClient = new Client({
  signer: new Signer(sugar.accountId(adminName, adminDomain), adminKeys)
})
const timeout = config.TRANSACTION_STATUS_TIMEOUT_MS
const torii = {
  apiURL: config.TORII_API_URL.replace(/\/+$/, ''),
  ws,
  fetch: ((input, init) => {
    const headers = new Headers(init?.headers)
    if (config.BASIC_AUTH) {
      const { web_login, password } = config.BASIC_AUTH
      const credentials = Buffer.from(`${web_login}:${password}`).toString('base64')
      headers.set('Authorization', `Basic ${credentials}`)
    }
    return fetch(input, { ...init, headers, signal: AbortSignal.timeout(timeout) })
  }) satisfies typeof fetch
}

// Subscribe before submission so even a fast commit is observed. Restrict the
// subscription to this payload so unrelated commits cannot advance the example.
async function submitAndWait(transaction: datamodel.SignedTransaction) {
  const payload = transaction.enum.as('V1').payload
  const filter = sugar.filter.pipeline({
    entityKind: 'Transaction',
    hash: datamodel.Hash.fromBuffer(computeTransactionHash(payload))
  })
  const { ee, stop } = await Torii.listenForEvents(torii, { filter })
  let timer: ReturnType<typeof setTimeout> | undefined
  try {
    const committed = new Promise<void>((resolve, reject) => {
      timer = setTimeout(() => reject(new Error('Commit timed out')), timeout)
      ee.on('event', (event) => {
        if (event.enum.tag !== 'Pipeline') return
        const status = event.enum.as('Pipeline').status.enum.tag
        if (status === 'Committed') resolve()
        if (status === 'Rejected') reject(new Error('Transaction rejected'))
      })
      ee.on('error', () => reject(new Error('Event subscription failed')))
      ee.on('close', () => reject(new Error('Event subscription closed')))
    })
    await Promise.all([committed, Torii.submit(torii, transaction)])
  } finally {
    clearTimeout(timer)
    await stop()
  }
}

function signed(client: Client, instructions: datamodel.InstructionExpr[]) {
  return executableIntoSignedTransaction({
    signer: client.signer,
    executable: sugar.executable.instructions(instructions)
  })
}

const keyPair1 = crypto.KeyPair.generate()
const keyPair2 = crypto.KeyPair.generate()
const accountId = sugar.accountId('mad_hatter', 'wonderland')
const assetDefinitionId = sugar.assetDefinitionId('camomile', 'wonderland')
const madHatterClient = new Client({ signer: new Signer(accountId, keyPair1) })

try {
  // Register the account before using its first key.
  const registerAccount = sugar.instruction.register(
    sugar.identifiable.newAccount(accountId, [
      freeScope(() => keyPair1.publicKey().toDataModel())
    ])
  )
  await submitAndWait(signed(adminClient, [registerAccount]))

  // The minting account owns the definition and sets its own signing rule.
  const registerAssetDefinition = sugar.instruction.register(
    sugar.identifiable.newAssetDefinition(
      assetDefinitionId,
      datamodel.AssetValueType('Quantity'),
      { mintable: datamodel.Mintable('Infinitely') }
    )
  )
  const setSignatureCondition = sugar.instruction.mint(
    datamodel.Value(
      'SignatureCheckCondition',
      datamodel.SignatureCheckCondition(
        'AllAccountSignaturesAnd',
        datamodel.VecPublicKey([
          freeScope(() => keyPair2.publicKey().toDataModel())
        ])
      )
    ),
    datamodel.IdBox('AccountId', accountId)
  )
  await submitAndWait(
    signed(madHatterClient, [registerAssetDefinition, setSignatureCondition])
  )

  const quantity = 42
  const assetId = sugar.assetId(accountId, assetDefinitionId)
  const mintAsset = sugar.instruction.mint(
    sugar.value.numericU32(quantity),
    datamodel.IdBox('AssetId', assetId)
  )
  const transaction = signed(madHatterClient, [mintAsset])
  // Torii acknowledges queue admission. A single signature cannot commit.
  await Torii.submit(torii, transaction)
  const findAsset = () =>
    madHatterClient.requestWithQueryBox(torii, sugar.find.assetById(assetId))
  const before = await findAsset()
  before.as('Err').enum.as('QueryFailed').enum.as('Find').enum.as('Asset')

  // Co-sign the same payload, then wait for its own commit before querying.
  const { payload, signatures } = transaction.enum.as('V1')
  signatures.push(signTransaction(payload, new Signer(accountId, keyPair2)))
  await submitAndWait(transaction)
  const after = await findAsset()
  const asset = after.as('Ok').batch.enum.as('Identifiable').enum.as('Asset')
  assert.equal(asset.value.enum.as('Quantity'), quantity)
} finally {
  keyPair1.free()
  keyPair2.free()
  adminKeys.free()
}
