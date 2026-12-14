/**
 * enable-permissionless-freeze.ts
 *
 * For each mint, builds one Token ACL authority vault transaction that:
 *   1. ABL Gate setupFreezeExtraMetas (allow + block lists), so Token ACL can ask the gate before freezing
 *   2. Token ACL togglePermissionlessInstructions (thaw: true, freeze: true)
 *
 * Without --keypair: prints the instructions only.
 * With --keypair: also creates the Squads vault transaction + proposal (no approval, no execution).
 * Members approve and execute in the Squads UI.
 *
 * Usage:
 *   pnpm tsx scripts/enable-permissionless-freeze.ts \
 *     --cluster devnet \
 *     --token-acl-multisig <token-acl-authority-multisig> \
 *     --gate-authority <gate-authority-squads-vault> \
 *     --mint <mint> --mint <mint> \
 *     --keypair ./deployer.json
 */

import { parseArgs } from 'node:util';
import { address, createNoopSigner, type Address } from '@solana/kit';
import { Connection, PublicKey } from '@solana/web3.js';
import * as multisig from '@sqds/multisig';
import { findListConfigPda, getSetupFreezeExtraMetasInstruction, TOKEN_ACL_GATE_PROGRAM_PROGRAM_ADDRESS } from '@solana/token-acl-gate-sdk';
import {
  findFreezeExtraMetasAccountPda,
  findMintConfigPda,
  getTogglePermissionlessInstructionsInstruction,
  usesPermissionlessFreeze,
} from '@solana/token-acl-sdk';
import { printInstruction } from './lib/printInstruction.js';
import { loadWeb3Keypair, proposeSquadsTransaction } from './lib/proposeSquadsTransaction.js';
import { getRpc } from './lib/getRpc.js';

const CLUSTER_URLS: Record<string, string> = {
  devnet: 'https://api.devnet.solana.com',
  'mainnet-beta': 'https://api.mainnet-beta.solana.com',
};

const MIN_VAULT_LAMPORTS = 10_000_000;

const buildInstructions = async ({
  mint,
  vault,
  allowListPda,
  blockListPda,
}: {
  mint: Address;
  vault: Address;
  allowListPda: Address;
  blockListPda: Address;
}) => {
  const vaultSigner = createNoopSigner(vault);
  const [mintConfig] = await findMintConfigPda({ mint });
  const [freezeExtraMetas] = await findFreezeExtraMetasAccountPda({ mint }, { programAddress: TOKEN_ACL_GATE_PROGRAM_PROGRAM_ADDRESS });
  return [
    getSetupFreezeExtraMetasInstruction({
      authority: vaultSigner,
      payer: vaultSigner,
      tokenAclMintConfig: mintConfig,
      mint,
      extraMetas: freezeExtraMetas,
      addresses: [allowListPda, blockListPda],
    }),
    getTogglePermissionlessInstructionsInstruction({
      authority: vaultSigner,
      mintConfig,
      thawEnabled: true,
      freezeEnabled: true,
    }),
  ];
};

const assertCanInitiate = (multisigAccount: multisig.accounts.Multisig, member: PublicKey) => {
  const entry = multisigAccount.members.find((m) => m.key.equals(member));
  if (!entry || !multisig.types.Permissions.has(entry.permissions, multisig.types.Permission.Initiate))
    throw new Error(`${member.toBase58()} is not a member with the Initiate permission on this multisig.`);
};

const main = async (opts: {
  cluster: string;
  tokenAclMultisig: string;
  gateAuthority: string;
  mints: string[];
  keypair?: string;
  vaultIndex: number;
}) => {
  const { cluster, tokenAclMultisig, gateAuthority, mints, keypair, vaultIndex } = opts;
  const { rpc } = getRpc(cluster);
  const connection = new Connection(CLUSTER_URLS[cluster], 'confirmed');

  const multisigPda = new PublicKey(tokenAclMultisig);
  const [vaultPda] = multisig.getVaultPda({ multisigPda, index: vaultIndex });
  const vault = address(vaultPda.toBase58());
  const multisigAccount = await multisig.accounts.Multisig.fromAccountAddress(connection, multisigPda);

  const gateAuth = address(gateAuthority);
  const [allowListPda] = await findListConfigPda({ authority: gateAuth, seed: gateAuth });
  const [blockListPda] = await findListConfigPda({ authority: gateAuth, seed: TOKEN_ACL_GATE_PROGRAM_PROGRAM_ADDRESS });

  const vaultLamports = await connection.getBalance(vaultPda);

  console.log(`\n═══════════════════════════════════════════════════════`);
  console.log(`  Enable permissionless freeze — cluster: ${cluster}`);
  console.log(`═══════════════════════════════════════════════════════\n`);
  console.log(`Token ACL multisig: ${tokenAclMultisig} (threshold ${multisigAccount.threshold}/${multisigAccount.members.length})`);
  console.log(`Token ACL vault:    ${vault} (${vaultLamports / 1e9} SOL)`);
  console.log(`Gate authority:     ${gateAuth}`);
  console.log(`Allow list PDA:     ${allowListPda}`);
  console.log(`Block list PDA:     ${blockListPda}`);
  if (vaultLamports < MIN_VAULT_LAMPORTS)
    console.log(`\n  ⚠ The vault pays the rent of each freeze extra metas account: fund it before executing.`);

  const feePayer = keypair ? loadWeb3Keypair(keypair) : undefined;
  if (feePayer) assertCanInitiate(multisigAccount, feePayer.publicKey);

  for (const mintStr of mints) {
    const mint = address(mintStr);
    console.log(`\n\n━━━━━━━━ Mint ${mint} ━━━━━━━━`);

    if (await usesPermissionlessFreeze(rpc, mint)) {
      console.log(`  Permissionless freeze already enabled, skipped.`);
      continue;
    }

    const instructions = await buildInstructions({ mint, vault, allowListPda, blockListPda });
    printInstruction('ABL Gate: Setup Freeze Extra Metas', instructions[0]);
    printInstruction('Token ACL: Toggle Permissionless (thaw: true, freeze: true)', instructions[1]);

    if (!feePayer) continue;
    const { transactionIndex } = await proposeSquadsTransaction({
      connection,
      feePayer,
      multisigPubkey: tokenAclMultisig,
      vaultIndex,
      instructions,
      label: `Enable permissionless freeze ${mint}`,
    });
    console.log(`  Proposal #${transactionIndex} created, awaiting ${multisigAccount.threshold} approvals in Squads.`);
  }

  console.log(`\n═══════════════════════════════════════════════════════\n`);
};

const {
  values: {
    cluster,
    'token-acl-multisig': tokenAclMultisig,
    'gate-authority': gateAuthority,
    mint: mints,
    keypair,
    'vault-index': vaultIndexStr,
  },
} = parseArgs({
  options: {
    cluster: { type: 'string', default: 'devnet' },
    'token-acl-multisig': { type: 'string' },
    'gate-authority': { type: 'string' },
    mint: { type: 'string', multiple: true },
    keypair: { type: 'string' },
    'vault-index': { type: 'string', default: '0' },
  },
  strict: true,
});

if (!tokenAclMultisig || !gateAuthority || !mints?.length || !CLUSTER_URLS[cluster]) {
  console.error('Usage: pnpm tsx scripts/enable-permissionless-freeze.ts \\');
  console.error('  --cluster devnet|mainnet-beta \\');
  console.error('  --token-acl-multisig <token-acl-authority-multisig> \\');
  console.error('  --gate-authority <gate-authority-squads-vault> \\');
  console.error('  --mint <mint> [--mint <mint> ...] \\');
  console.error('  [--keypair ./deployer.json] [--vault-index 0]');
  process.exit(1);
}

main({
  cluster,
  tokenAclMultisig,
  gateAuthority,
  mints,
  keypair,
  vaultIndex: Number(vaultIndexStr),
}).catch((e) => {
  console.error(e);
  process.exit(1);
});
