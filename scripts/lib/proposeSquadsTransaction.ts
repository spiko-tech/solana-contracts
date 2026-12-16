/**
 * Creates a Squads V4 vault transaction and its proposal, without approving or executing it.
 * The keypair must be a multisig member with the Initiate permission.
 */
import fs from 'fs';
import { Connection, Keypair, PublicKey, TransactionMessage } from '@solana/web3.js';
import * as multisig from '@sqds/multisig';
import { kitIxToWeb3Ix } from './kitIxToWeb3Ix.js';
import type { KitInstruction } from './kitIxToWeb3Ix.js';

export const loadWeb3Keypair = (filePath: string): Keypair =>
  Keypair.fromSecretKey(new Uint8Array(JSON.parse(fs.readFileSync(filePath, 'utf-8'))));

export const proposeSquadsTransaction = async (opts: {
  connection: Connection;
  feePayer: Keypair;
  multisigPubkey: string;
  vaultIndex: number;
  instructions: KitInstruction[];
  label?: string;
}) => {
  const { connection, feePayer, multisigPubkey, vaultIndex, instructions, label } = opts;
  const multisigPda = new PublicKey(multisigPubkey);
  const [vaultPda] = multisig.getVaultPda({ multisigPda, index: vaultIndex });

  const message = new TransactionMessage({
    payerKey: vaultPda,
    recentBlockhash: (await connection.getLatestBlockhash()).blockhash,
    instructions: instructions.map(kitIxToWeb3Ix),
  });

  const multisigAccount = await multisig.accounts.Multisig.fromAccountAddress(connection, multisigPda);
  const transactionIndex = BigInt(Number(multisigAccount.transactionIndex)) + BigInt(1);

  console.log(`\n── Squads SDK: ${label ?? 'Vault Transaction'} ──`);
  console.log(`  Multisig: ${multisigPubkey}`);
  console.log(`  Vault:    ${vaultPda.toBase58()}`);
  console.log(`  Vault index: ${vaultIndex}`);
  console.log(`  Transaction index: ${transactionIndex}`);

  console.log(`  Creating vault transaction...`);
  const sig1 = await multisig.rpc.vaultTransactionCreate({
    connection,
    feePayer,
    multisigPda,
    transactionIndex,
    creator: feePayer.publicKey,
    vaultIndex,
    ephemeralSigners: 0,
    transactionMessage: message,
  });
  await connection.confirmTransaction(sig1, 'confirmed');

  console.log(`  Creating proposal...`);
  const sig2 = await multisig.rpc.proposalCreate({
    connection,
    feePayer,
    creator: feePayer,
    multisigPda,
    transactionIndex,
    isDraft: false,
  });
  await connection.confirmTransaction(sig2, 'confirmed');

  return { multisigPda, transactionIndex };
};
