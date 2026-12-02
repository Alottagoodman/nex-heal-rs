//! Algebraic Category-Theoretic Functors & SMT Schema Definitions.
//! Implements Bijective Identity, Projection Extractions, and Linear Affine Conversions.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MorphismError {
    #[error("Key '{0}' not found in payload")]
    KeyNotFound(String),
    #[error("Failed to traverse segment '{segment}' along path '{path}'")]
    TraversalFailure { segment: String, path: String },
    #[error("Value at '{0}' cannot be parsed as a 64-bit float for affine conversion")]
    InvalidNumericValue(String),
    #[error("SMT Resolution Refuted: Key '{target_key}' rejected by witness: {reason}")]
    Refutation { target_key: String, reason: String },
    #[error("Unsupported or malformed morphism: {0}")]
    ExecutionFault(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum AlgebraicSort {
    INTEGER,
    REAL,
    BOOLEAN,
    STRING_ASCII,
    TIMESTAMP_EPOCH,
    UUID_IDENTIFIER,
    COMPOUND_OBJECT,
    HOMOGENEOUS_ARRAY,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "branch_tag")]
pub enum Morphism {
    #[serde(rename = "BIJECTIVE_IDENTITY")]
    Identity {
        source_key: String,
        target_key: String,
        #[serde(default)]
        algebraic_sort: Option<AlgebraicSort>,
        #[serde(default)]
        semantic_justification: Option<String>,
    },
    #[serde(rename = "PROJECTION_EXTRACTION")]
    Projection {
        source_key: String,
        compound_parent_key: String,
        nested_path: String,
        #[serde(default)]
        extracted_sort: Option<AlgebraicSort>,
    },
    #[serde(rename = "AFFINE_CONVERSION")]
    Affine {
        source_key: String,
        target_key: String,
        scale_multiplier: f64,
        offset_constant: f64,
        #[serde(default)]
        conversion_formula: Option<String>,
    },
    #[serde(rename = "IRRECONCILABLE_REFUTATION")]
    Refutation {
        rejected_candidate_key: String,
        target_requested_key: String,
        incompatibility_reason: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgnosticResolutionPayload {
    pub reasoning_trace: String,
    pub inferred_domain: String,
    pub requested_contract_key: String,
    pub morphism_evaluation: Morphism,
    pub resolved_canonical_key: Option<String>,
    pub verification_verdict: String,
    pub is_cacheable: bool,
}

impl Morphism {
    pub fn execute(&self, root: &Value) -> Result<Value, MorphismError> {
        match self {
            Morphism::Identity { target_key, .. } => {
                root.get(target_key)
                    .cloned()
                    .ok_or_else(|| MorphismError::KeyNotFound(target_key.clone()))
            }
            Morphism::Projection { nested_path, .. } => {
                let segments: Vec<&str> = nested_path.split('.').collect();
                let mut curr = root;
                for seg in segments {
                    match curr.get(seg) {
                        Some(val) => curr = val,
                        None => {
                            return Err(MorphismError::TraversalFailure {
                                segment: seg.to_string(),
                                path: nested_path.clone(),
                            })
                        }
                    }
                }
                Ok(curr.clone())
            }
            Morphism::Affine {
                target_key,
                scale_multiplier,
                offset_constant,
                ..
            } => {
                let raw_val = root
                    .get(target_key)
                    .ok_or_else(|| MorphismError::KeyNotFound(target_key.clone()))?;

                let numeric_f64 = match raw_val {
                    Value::Number(n) => n.as_f64().ok_or_else(|| {
                        MorphismError::InvalidNumericValue(target_key.clone())
                    })?,
                    Value::String(s) => s.parse::<f64>().map_err(|_| {
                        MorphismError::InvalidNumericValue(target_key.clone())
                    })?,
                    _ => return Err(MorphismError::InvalidNumericValue(target_key.clone())),
                };

                let transformed = (numeric_f64 * scale_multiplier) + offset_constant;
                serde_json::Number::from_f64(transformed)
                    .map(Value::Number)
                    .ok_or_else(|| MorphismError::InvalidNumericValue("Float overflow".to_string()))
            }
            Morphism::Refutation {
                target_requested_key,
                incompatibility_reason,
                ..
            } => Err(MorphismError::Refutation {
                target_key: target_requested_key.clone(),
                reason: incompatibility_reason.clone(),
            }),
        }
    }
}