/**
 * Creates a Squads V4 vault transaction, approves it, and executes it using the SDK.
 * Intended for devnet usage where the keypair is a multisig member with sufficient threshold.
 */
import { Connection } from '@solana/web3.js';
import * as multisig from '@sqds/multisig';
import type { KitInstruction } from './kitIxToWeb3Ix.js';
import { loadWeb3Keypair, proposeSquadsTransaction } from './proposeSquadsTransaction.js';

export const executeSquadsProposal = async (opts: {
  rpcUrl: string;
  keypairPath: string;
  multisigPubkey: string;
  vaultIndex: number;
  instructions: KitInstruction[];
  label?: string;
}) => {
  const { rpcUrl, keypairPath, multisigPubkey, vaultIndex, instructions, label } = opts;
  const connection = new Connection(rpcUrl, 'confirmed');
  const feePayer = loadWeb3Keypair(keypairPath);

  const { multisigPda, transactionIndex } = await proposeSquadsTransaction({
    connection,
    feePayer,
    multisigPubkey,
    vaultIndex,
    instructions,
    label,
  });

  console.log(`  Approving proposal...`);
  const sig3 = await multisig.rpc.proposalApprove({
    connection,
    feePayer,
    multisigPda,
    transactionIndex,
    member: feePayer,
  });
  await connection.confirmTransaction(sig3, 'confirmed');

  console.log(`  Executing vault transaction...`);
  await multisig.rpc.vaultTransactionExecute({
    connection,
    feePayer,
    multisigPda,
    transactionIndex,
    member: feePayer.publicKey,
  });

  console.log(`  Done.`);
};
