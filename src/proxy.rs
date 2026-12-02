//! Tolerant Entity Proxy Core.
//! High-throughput in-memory functor lens backed by lock-hardened persistent caching
//! and client-side Universal Quarantine Law enforcement.

use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

use crate::client::luna_client::LunaClient;
use crate::morphism::{Morphism, MorphismError};
use crate::storage::{CacheEntry, PersistentAliasCache};
use crate::topology::compute_topology_fingerprint;

fn is_quarantine_violation(requested_key: &str, candidate_key: &str) -> Option<String> {
    let req = requested_key.to_lowercase();
    let cand = candidate_key.to_lowercase();

    let entity_stems = [
        "account", "customer", "user", "client", "patient", "order", "entity", "party", "member",
    ];
    let event_stems = [
        "transaction", "tx", "event", "audit", "trace", "log", "claim_event", "session", "invocation",
    ];
    let id_suffixes = ["_id", "_number", "_num", "_no", "_key"];

    let req_entity = entity_stems.iter().any(|s| req.contains(s))
        && id_suffixes.iter().any(|s| req.ends_with(s));
    let cand_event = event_stems.iter().any(|s| cand.contains(s))
        && id_suffixes.iter().any(|s| cand.ends_with(s));

    let req_event = event_stems.iter().any(|s| req.contains(s))
        && id_suffixes.iter().any(|s| req.ends_with(s));
    let cand_entity = entity_stems.iter().any(|s| cand.contains(s))
        && id_suffixes.iter().any(|s| cand.ends_with(s));

    if (req_entity && cand_event) || (req_event && cand_entity) {
        return Some(format!(
            "Category Quarantine Law 1 Breach: '{}' cannot map to '{}'",
            requested_key, candidate_key
        ));
    }

    let attr_tokens = [
        "balance", "amount", "status", "type", "event_type", "created_at", "timestamp", "name", "email",
    ];
    if (req_entity || req_event) && attr_tokens.contains(&cand.as_str()) {
        return Some(format!(
            "Category Quarantine Law 2 Breach: '{}' cannot map to attribute '{}'",
            requested_key, candidate_key
        ));
    }

    None
}

pub struct TolerantEntityProxy {
    raw_data: Value,
    execution_scope: String,
    composite_scope: String,
    cache: Arc<PersistentAliasCache>,
    client: Option<Arc<LunaClient>>,
}

impl TolerantEntityProxy {
    pub fn new(
        raw_data: Value,
        execution_scope: String,
        cache_path: Option<PathBuf>,
        model_override: Option<String>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let fingerprint = compute_topology_fingerprint(&raw_data);
        let composite_scope = format!("{}::{}", execution_scope, fingerprint);

        let active_cache_path =
            cache_path.unwrap_or_else(|| PathBuf::from("/tmp/nex_heal_cache/aliases_rs.json"));
        let cache = Arc::new(PersistentAliasCache::new(active_cache_path));
        let client = LunaClient::new(model_override).ok().map(Arc::new);

        Ok(Self {
            raw_data,
            execution_scope,
            composite_scope,
            cache,
            client,
        })
    }

    pub fn get(&self, key: &str) -> Result<Value, MorphismError> {
        if let Some(val) = self.raw_data.get(key) {
            return Ok(val.clone());
        }

        if let Some(entry) = self.cache.get_alias_entry(&self.composite_scope, key) {
            if is_quarantine_violation(key, &entry.resolved_target).is_none() {
                if let Some(morphism) = entry.to_morphism(key) {
                    return morphism.execute(&self.raw_data);
                }
            }
        }

        let client = self
            .client
            .as_ref()
            .ok_or_else(|| MorphismError::ExecutionFault("OpenAI client uninitialized".into()))?;

        let resolution = client
            .resolve_key(&self.execution_scope, key, &self.raw_data)
            .map_err(|e| MorphismError::ExecutionFault(e.to_string()))?;

        if resolution.verification_verdict == "FORMALLY_VERIFIED_SATISFIABLE" {
            let morphism = resolution.morphism_evaluation;
            if let Morphism::Refutation {
                target_requested_key,
                incompatibility_reason,
                ..
            } = &morphism
            {
                return Err(MorphismError::Refutation {
                    target_key: target_requested_key.clone(),
                    reason: incompatibility_reason.clone(),
                });
            }

            let cand_target = match &morphism {
                Morphism::Identity { target_key, .. } => target_key.as_str(),
                Morphism::Projection { nested_path, .. } => nested_path.as_str(),
                Morphism::Affine { target_key, .. } => target_key.as_str(),
                Morphism::Refutation { .. } => unreachable!(),
            };
            if let Some(reason) = is_quarantine_violation(key, cand_target) {
                return Err(MorphismError::Refutation {
                    target_key: key.to_string(),
                    reason,
                });
            }

            let cache_entry = match &morphism {
                Morphism::Identity { target_key, .. } => CacheEntry {
                    resolved_target: target_key.clone(),
                    inferred_domain: resolution.inferred_domain,
                    morphism_tag: "BIJECTIVE_IDENTITY".to_string(),
                    scale_multiplier: None,
                    offset_constant: None,
                    nested_path: None,
                },
                Morphism::Projection { nested_path, .. } => CacheEntry {
                    resolved_target: nested_path.clone(),
                    inferred_domain: resolution.inferred_domain,
                    morphism_tag: "PROJECTION_EXTRACTION".to_string(),
                    scale_multiplier: None,
                    offset_constant: None,
                    nested_path: Some(nested_path.clone()),
                },
                Morphism::Affine {
                    target_key,
                    scale_multiplier,
                    offset_constant,
                    ..
                } => CacheEntry {
                    resolved_target: target_key.clone(),
                    inferred_domain: resolution.inferred_domain,
                    morphism_tag: "AFFINE_CONVERSION".to_string(),
                    scale_multiplier: Some(*scale_multiplier),
                    offset_constant: Some(*offset_constant),
                    nested_path: None,
                },
                Morphism::Refutation { .. } => unreachable!(),
            };

            let _ = self
                .cache
                .set_alias_entry(&self.composite_scope, key, cache_entry);
            morphism.execute(&self.raw_data)
        } else {
            Err(MorphismError::Refutation {
                target_key: key.to_string(),
                reason: format!("SMT Proof Unsatisfiable: {}", resolution.reasoning_trace),
            })
        }
    }
}