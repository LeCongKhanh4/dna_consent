# dna_consent

## Project Title
dna_consent — On-Chain Patient Consent for Genomic Research

## Project Description
Genetic research depends on patients voluntarily sharing their DNA data with research teams, but the consent process today is fragmented across paper forms, PDFs, and email — easy to lose, hard to audit, and almost impossible to revoke reliably. **dna_consent** brings these consent grants on-chain as Soroban smart-contract records. A patient cryptographically signs a study-specific, scope-limited, time-bounded grant that a named researcher can later verify; the patient can revoke it at any moment, and an on-chain counter keeps the patient's live consent posture auditable in real time.

This project is intentionally narrow: it stores **consent grants only** — never the genetic data itself. The contract is the trust layer that decides *who is allowed* to use data held elsewhere (for example in a HIPAA-compliant off-chain data store), not the data layer.

## Project Vision
Our long-term vision is a portable, patient-owned consent ledger for biomedical research. Every DNA sample donated to a study should leave behind a verifiable, time-bounded, revocable, on-chain proof of permission. Patients should be able to see in one dashboard every researcher who currently has access to their data and end that access with a single signed transaction — no phone calls, no emails, no paperwork. **dna_consent** is a first step: a minimal on-chain primitive that any genomic research platform can plug into, regardless of where the genetic data itself is stored.

## Key Features
- **Scoped grants** — Every consent is bound to a `study_id` and a `scope` symbol (e.g. `whole_genome`, `statistics`, `publication`), preventing a researcher from reusing a grant for an unrelated study.
- **Patient-controlled** — Only the patient address can call `grant_consent` or `revoke_consent`; both calls go through `require_auth()`, so the patient's wallet signature is the only way permissions can change.
- **Time-bounded** — Each grant carries an `expires_at` ledger timestamp. Expired grants are automatically treated as inactive by `is_consented` and `consent_count` — no off-chain cleanup needed.
- **Instant revocation** — A patient can revoke an active grant at any time; the on-chain record is flipped and the active-grant counter is decremented atomically in the same transaction.
- **Auditable counter** — `consent_count(patient)` exposes a live count of currently active grants, enabling a simple dashboard or off-chain indexer to render the patient's full consent posture.
- **No PHI on-chain** — The contract stores permissions, not genetic sequences, keeping it compatible with HIPAA / GDPR off-chain data stores and avoiding sensitive data on a public ledger.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** healthcare dApp — see `contracts/dna_consent/src/lib.rs` for the full dna_consent business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** CA73YXO36WYTMIXMH7HFPB4CPCKIYAAIMCPRC6PNHHNQFN4AGHRJQPFM
- **Explorer template:** https://stellar.expert/explorer/testnet/tx/dd1d103b9d3b1a02c6abf6a6be9c85f913c2d96f8af776d04831aed9ea06dbcb
- **Screenshot of deployed contract on Stellar Expert:**
![screenshot](https://ibb.co/PvJYGJb2)


## Future Scope
- **Granular scope flags** — Replace the single `scope: Symbol` with a set or bitmask of scopes (e.g. `{read, analyze, share, publish}`) so a single grant can be tailored without issuing multiple entries.
- **Researcher-acknowledged grants** — Add an `acknowledge_grant` function researchers call to confirm receipt, producing a fully mutual consent receipt signed by both parties.
- **Consent delegation and guardianship** — Allow a parent or legal-guardian address to sign on behalf of a minor or incapacitated patient via an explicit on-chain delegation grant.
- **Off-chain data anchoring** — Pair each `study_id` with a content hash of the data-use agreement and the actual dataset reference, so anyone can verify exactly what was agreed to.
- **Public audit log** — Emit Soroban events on every `grant_consent` and `revoke_consent` call so an off-chain indexer can build a public, queryable consent-history feed.
- **Frontend dashboard** — A Freighter-connected React/Next.js UI showing a patient's active grants, expirations, and a one-click revoke action.
- **Mainnet deployment** — After a formal security review and audit, deploy to Stellar Mainnet and integrate with a real genomic research platform.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `dna_consent` (healthcare)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
