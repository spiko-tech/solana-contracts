/**
 * approve-blocked-mints.ts
 *
 * Builds one minter admin vault transaction that runs approve_mint for each mint operation
 * left pending by the daily limit. Salts whose operation is not pending are skipped.
 *
 * Without --keypair: prints the instructions and a base58 transaction to import in the Squads TX builder.
 * With --keypair: also creates the Squads vault transaction + proposal (no approval, no execution).
 *
 * Usage:
 *   pnpm tsx scripts/approve-blocked-mints.ts \
 *     --cluster mainnet-beta \
 *     --salt <salt> --salt <salt> \
 *     [--keypair ./member.json]
 */

import fs from 'fs';
import { parseArgs } from 'node:util';
import { address, createNoopSigner, fetchEncodedAccount } from '@solana/kit';
import { Connection, PublicKey, Transaction } from '@solana/web3.js';
import { findAssociatedTokenPda } from '@solana-program/token-2022';
import * as multisig from '@sqds/multisig';
import bs58 from 'bs58';
import { fetchMaybeMintOperation, fetchMinterConfig } from '../clients/ts/minter/src/generated/accounts/index.js';
import { getApproveMintInstructionAsync } from '../clients/ts/minter/src/generated/instructions/index.js';
import { findMintOperationPda, findMinterConfigPda } from '../clients/ts/minter/src/generated/pdas/index.js';
import { getRpc } from './lib/getRpc.js';
import { kitIxToWeb3Ix } from './lib/kitIxToWeb3Ix.js';
import { printInstruction } from './lib/printInstruction.js';
import { loadWeb3Keypair, proposeSquadsTransaction } from './lib/proposeSquadsTransaction.js';

const CLUSTER_URLS: Record<string, string> = {
  devnet: 'https://api.devnet.solana.com',
  'mainnet-beta': 'https://api.mainnet-beta.solana.com',
};

const STATUS_PENDING = 1;

const main = async ({ cluster, salts, keypair }: { cluster: string; salts: bigint[]; keypair?: string }) => {
  const { rpc } = getRpc(cluster);
  const connection = new Connection(CLUSTER_URLS[cluster], 'confirmed');
  const deployment = JSON.parse(fs.readFileSync(`deployments/minter-${cluster}.json`, 'utf-8'));

  const multisigPda = new PublicKey(deployment.minterAdminSquadAccount);
  const [vaultPda] = multisig.getVaultPda({ multisigPda, index: 0 });
  const vault = address(vaultPda.toBase58());

  const [minterConfigAddress] = await findMinterConfigPda();
  const minterConfig = await fetchMinterConfig(rpc, minterConfigAddress);
  if (minterConfig.data.admin !== vault) throw new Error(`Minter admin is ${minterConfig.data.admin}, the Squads vault is ${vault}.`);

  console.log(`\nMinter admin multisig: ${multisigPda.toBase58()}`);
  console.log(`Minter admin vault:    ${vault}`);

  const instructions = [];
  for (const salt of salts) {
    const [mintOperationAddress] = await findMintOperationPda({ salt });
    const mintOperation = await fetchMaybeMintOperation(rpc, mintOperationAddress);
    if (!mintOperation.exists) {
      console.log(`\nSalt ${salt}: no mint operation at ${mintOperationAddress}, skipped.`);
      continue;
    }
    const { status, recipient, mint, amount } = mintOperation.data;
    if (status !== STATUS_PENDING) {
      console.log(`\nSalt ${salt}: operation ${mintOperationAddress} has status ${status}, skipped.`);
      continue;
    }

    const mintAccount = await fetchEncodedAccount(rpc, mint);
    if (!mintAccount.exists) throw new Error(`Mint ${mint} not found.`);
    const tokenProgram = mintAccount.programAddress;
    const [destination] = await findAssociatedTokenPda({ owner: recipient, mint, tokenProgram });
    if (!(await fetchEncodedAccount(rpc, destination)).exists)
      throw new Error(`Salt ${salt}: destination ${destination} of ${recipient} does not exist.`);

    const instruction = await getApproveMintInstructionAsync({
      admin: createNoopSigner(vault),
      mint,
      destination,
      tokenProgram,
      salt,
    });
    printInstruction(`approve_mint salt ${salt}: ${amount} base units of ${mint} to ${recipient}`, instruction);
    instructions.push(instruction);
  }

  if (instructions.length === 0) {
    console.log(`\nNothing to approve.`);
    return;
  }

  const transaction = new Transaction({
    feePayer: vaultPda,
    ...(await connection.getLatestBlockhash()),
  }).add(...instructions.map(kitIxToWeb3Ix));
  const serialized = transaction.serialize({ requireAllSignatures: false, verifySignatures: false });
  console.log(`\nBase58 transaction for the Squads TX builder (${serialized.length} bytes):\n${bs58.encode(serialized)}`);

  if (!keypair) return;
  const { transactionIndex } = await proposeSquadsTransaction({
    connection,
    feePayer: loadWeb3Keypair(keypair),
    multisigPubkey: multisigPda.toBase58(),
    vaultIndex: 0,
    instructions,
    label: `Approve ${instructions.length} blocked mints`,
  });
  console.log(`\nProposal #${transactionIndex} created, awaiting approvals in Squads.`);
};

const {
  values: { cluster, salt, keypair },
} = parseArgs({
  options: {
    cluster: { type: 'string', default: 'mainnet-beta' },
    salt: { type: 'string', multiple: true },
    keypair: { type: 'string' },
  },
  strict: true,
});

if (!salt?.length || !CLUSTER_URLS[cluster]) {
  console.error(
    'Usage: pnpm tsx scripts/approve-blocked-mints.ts --cluster devnet|mainnet-beta --salt <salt> [--salt <salt> ...] [--keypair ./member.json]',
  );
  process.exit(1);
}

main({ cluster, salts: salt.map(BigInt), keypair }).catch((e) => {
  console.error(e);
  process.exit(1);
});
