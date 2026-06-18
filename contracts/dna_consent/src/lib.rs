#![no_std]

//! # dna_consent
//!
//! A Soroban smart contract that records patient consent grants for
//! genomic (DNA) research. Patients authorize a named researcher to
//! use their genetic data for a specific study, under a named scope,
//! for a bounded period of time. Patients can revoke the grant at any
//! time. The contract stores *consent records only* — never the
//! underlying genetic data — so it acts as a trust / permission
//! layer that downstream data stores can consult.

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

/// A single on-chain consent grant.
#[derive(Clone)]
#[contracttype]
pub struct ConsentRecord {
    /// Ledger timestamp at which the grant was created.
    pub granted_at: u64,
    /// Ledger timestamp at which the grant automatically expires.
    pub expires_at: u64,
    /// Scoped purpose of the grant, e.g. `whole_genome`, `statistics`,
    /// `publication`. Researchers must not exceed this scope.
    pub scope: Symbol,
    /// `true` once the patient has revoked this grant.
    pub revoked: bool,
}

/// Storage keys for the contract. Variants isolate consent records
/// from the per-patient active-grant counter.
#[derive(Clone)]
#[contracttype]
enum DataKey {
    /// A specific consent grant: (patient, researcher, study_id).
    Consent(Address, Address, Symbol),
    /// Number of currently-active grants issued by a patient.
    Count(Address),
}

/// The contract type. All state lives in instance storage.
#[contract]
pub struct DnaConsent;

#[contractimpl]
impl DnaConsent {
    /// Patient grants `researcher` consent to use their genetic data
    /// for the study identified by `study_id`, under the named
    /// `scope`, valid until the ledger timestamp `expires_at`.
    ///
    /// The patient must authorize this transaction. Re-granting an
    /// existing grant refreshes its `expires_at` and `scope` without
    /// changing the active-grant counter.
    pub fn grant_consent(
        env: Env,
        patient: Address,
        researcher: Address,
        study_id: Symbol,
        scope: Symbol,
        expires_at: u64,
    ) {
        // Only the patient can grant consent on their own behalf.
        patient.require_auth();

        let now = env.ledger().timestamp();
        if expires_at <= now {
            panic!("expires_at must be in the future");
        }

        let key = DataKey::Consent(patient.clone(), researcher.clone(), study_id);

        // Determine whether this grant is fresh (i.e. should bump
        // the patient's active-grant counter) or a refresh of a
        // grant that was already active.
        let prior: Option<ConsentRecord> = env.storage().instance().get(&key);
        let was_active = match prior {
            None => false,
            Some(r) => !r.revoked && r.expires_at > now,
        };

        let record = ConsentRecord {
            granted_at: now,
            expires_at,
            scope,
            revoked: false,
        };
        env.storage().instance().set(&key, &record);

        if !was_active {
            let ck = DataKey::Count(patient.clone());
            let count: u32 = env.storage().instance().get(&ck).unwrap_or(0u32);
            env.storage().instance().set(&ck, &count.saturating_add(1));
        }
    }

    /// Patient revokes a previously granted consent for the given
    /// (researcher, study_id) pair. The patient must authorize the
    /// transaction. Revoking an already-revoked or non-existent
    /// grant is a no-op (after the existence check).
    pub fn revoke_consent(
        env: Env,
        patient: Address,
        researcher: Address,
        study_id: Symbol,
    ) {
        // Only the patient can revoke their own consent.
        patient.require_auth();

        let key = DataKey::Consent(patient.clone(), researcher.clone(), study_id);
        let mut record: ConsentRecord = match env.storage().instance().get(&key) {
            Some(r) => r,
            None => panic!("no consent to revoke"),
        };

        if record.revoked {
            // Idempotent: revoking an already-revoked grant is fine.
            return;
        }

        let now = env.ledger().timestamp();
        let was_active = record.expires_at > now;

        record.revoked = true;
        env.storage().instance().set(&key, &record);

        if was_active {
            let ck = DataKey::Count(patient);
            let count: u32 = env.storage().instance().get(&ck).unwrap_or(0u32);
            env.storage().instance().set(&ck, &count.saturating_sub(1));
        }
    }

    /// Returns `true` if `researcher` currently has a valid
    /// (non-revoked, non-expired) consent grant from `patient` for
    /// `study_id`. Pure view function; no authorization required.
    pub fn is_consented(
        env: Env,
        patient: Address,
        researcher: Address,
        study_id: Symbol,
    ) -> bool {
        let key = DataKey::Consent(patient, researcher, study_id);
        match env.storage().instance().get::<DataKey, ConsentRecord>(&key) {
            None => false,
            Some(r) => !r.revoked && r.expires_at > env.ledger().timestamp(),
        }
    }

    /// Returns the number of currently-active (non-revoked,
    /// non-expired) consent grants the patient has issued. A patient
    /// or auditor can read this to see the patient's live consent
    /// posture. Pure view function; no authorization required.
    pub fn consent_count(env: Env, patient: Address) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::Count(patient))
            .unwrap_or(0u32)
    }
}
