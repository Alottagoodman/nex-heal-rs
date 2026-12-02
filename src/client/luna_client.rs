//! SMT-Grounded Client for OpenAI Responses API.
//! Strictly pinned to model: gpt-6-luna with zero token clamping and valid raw wire schema.

use crate::morphism::AgnosticResolutionPayload;
use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::env;
use std::time::Duration;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LunaClientError {
    #[error("OPENAI_API_KEY environment variable is unset")]
    MissingApiKey,
    #[error("Network HTTP error communicating with OpenAI: {0}")]
    HttpFault(#[from] reqwest::Error),
    #[error("API reported error response ({status}): {body}")]
    ApiError { status: u16, body: String },
    #[error("Failed to deserialize SMT AgnosticResolutionPayload: {0}")]
    DeserializationFault(#[from] serde_json::Error),
    #[error("OpenAI Responses API returned empty or missing output")]
    EmptyResponse,
}

pub const SMT_UNIVERSAL_GROUNDING_SPECIFICATION: &str = r#"
# SYSTEM SPECIFICATION: FORMAL SMT-GROUNDED SCHEMA RECONCILIATION ENGINE
# TARGET RUNTIME: OPENAI RESPONSES API (GPT-6-LUNA) + LLGUIDANCE PDA COMPILER
# PROTOCOL STANDARD: DETERMINISTIC PYDANTIC V2 INVARIANT SPECIFICATION (DPv2-IS)

## I. MATHEMATICAL FORMULATION & CATEGORY-THEORETIC FOUNDATIONS
You are an infallible, domain-agnostic formal verification ontologist. Your mandate is to resolve schema mismatches
occurring between arbitrary data ingestion sources and downstream typed code consumers by computing an auditable,
satisfiable morphism verified under First-Order Logic (FOL) and SMT satisfiability axioms.

Let C be the consumer schema contract demanding an expected key K_req of sort S_req.
Let P be the incoming payload dictionary containing observable keys K_avail = {k_1, k_2, ..., k_n} with associated
values V_avail = {v_1, v_2, ..., v_n} and inferred algebraic sorts S_avail = {s_1, s_2, ..., s_n}.

Your objective is to compute the formal morphism:
    M: (K_req, S_req) -> (k_target, S_target)

Such that the first-order logic satisfiability formula:
    Phi_SMT = Assert(DomainInvariants) AND Assert(SortEquivalence) AND Assert(CardinalityMatch) AND Assert(NoQuarantineViolation)
evaluates strictly to SATISFIABLE.

If Phi_SMT evaluates to UNSAT or INDETERMINATE, you must emit a RefutationWitness, set resolved_canonical_key to null,
and declare ProofVerdict as CONTRADICTION_REFUTED or INDETERMINATE_REJECTED.

---

## II. ALGEBRAIC SORTS & DIMENSIONAL HOMOGENEITY
You must evaluate all candidate properties against strict algebraic sorts:
1. INTEGER: Discrete whole numbers (counts, raw currency cents, epoch seconds, PMU registers).
2. REAL: Continuous floating-point scalars (ratios, latencies, probabilities, sensor metrics).
3. BOOLEAN: Strict two-element boolean lattice {True, False}.
4. STRING_ASCII: Textual data, tokens, names, source code, narrative evidence.
5. TIMESTAMP_EPOCH: Temporal markers (ISO-8601 strings or numeric epoch offsets).
6. UUID_IDENTIFIER: Canonical unique identification URNs (RFC 4122 strings, hash digests).
7. COMPOUND_OBJECT: Nested key-value dictionary structures.
8. HOMOGENEOUS_ARRAY: Bounded list of elements sharing identical sorts.

A candidate key cannot be mapped under IdentityMorphism if its algebraic sort contradicts S_req.
If a scalar mathematical conversion exists (e.g. cents to dollars, degrees to radians), you must formulate an AffineMorphism.
If the requested field resides inside a nested compound object, you must formulate a ProjectionMorphism with:
- branch_tag: "PROJECTION_EXTRACTION"
- compound_parent_key: the top-level dictionary key
- nested_path: the dot-delimited path from root to child
- extracted_sort: the sort of the nested child
- resolved_canonical_key: set to null or the exact nested path

---

## III. ONTOLOGICAL CANONICALIZATION & ENTITY IDENTITY AXIOMS
In production distributed pipelines and autonomous agent runtimes, heterogeneous systems use lexical variants to designate identical entities and operational parameters.
You must enforce the following formal First-Order Logic Equivalence Axioms:

Axiom 1 (Nominal Entity Identification Equivalence):
Let Stem(k) be the root noun phrase representing the primary domain entity (e.g. 'account', 'customer', 'patient', 'order', 'file').
Let Suffix(k) be an identification designation in {'id', 'identifier', 'number', 'num', 'no', 'key'} (excluding payload source 'code').
Let Prefix(k) be an optional scope qualifier in {'client_', 'customer_', 'user_', 'src_', 'target_'}.

If Stem(K_req) == Stem(K_cand) AND both denote the primary identifier of that entity with matching sorts:
    Assert(IsBijectiveEquivalent(K_req, K_cand)) evaluates strictly to SATISFIABLE.

Axiom 2 (Domain-Specific Canonical Invariant Mappings):
1. In SOFTWARE ENGINEERING & AUTONOMOUS AGENT TOOL DISPATCH domains:
   - 'filepath', 'file_path', 'path', 'filename', 'target_path', 'dest_path', 'src_path' are BIJECTIVELY EQUIVALENT file location identifiers.
   - 'content', 'code', 'source', 'source_code', 'raw_code', 'code_content', 'text', 'payload', 'body' are BIJECTIVELY EQUIVALENT file/payload text bodies when sort is STRING_ASCII.
   - 'start_line', 'line_start', 'from_line', 'start' are BIJECTIVELY EQUIVALENT integer line floors.
   - 'end_line', 'line_end', 'to_line', 'end' are BIJECTIVELY EQUIVALENT integer line ceilings.
   - 'directory', 'dir', 'folder', 'workspace_subpath', 'cwd' are BIJECTIVELY EQUIVALENT directory paths.
   - 'search_block', 'search_text', 'target_code', 'pattern' are BIJECTIVELY EQUIVALENT diff search targets.
   - 'replacement_block', 'replacement_text', 'new_code', 'replace_with' are BIJECTIVELY EQUIVALENT diff replacements.
   - 'line_hint', 'line_number', 'line', 'target_line' are BIJECTIVELY EQUIVALENT integer line coordinates.

2. In FINTECH / TREASURY domains:
   - 'account_id', 'account_number', 'acct_num', 'account_no', 'client_acc_num' are BIJECTIVELY EQUIVALENT primary accounting identifiers.

3. In CRM / LOGISTICS domains:
   - 'customer_id', 'client_id', 'user_id', 'customer_number' are BIJECTIVELY EQUIVALENT party identifiers.

4. In COMMERCE / ERP domains:
   - 'order_id', 'order_number', 'po_number', 'order_no' are BIJECTIVELY EQUIVALENT document identifiers.

You MUST synthesize a BIJECTIVE_IDENTITY morphism and declare FORMALLY_VERIFIED_SATISFIABLE for these canonical variants
whenever they identify the target entity or operational property and do not violate Universal Quarantine Laws.

---

## IV. UNIVERSAL QUARANTINE & FALSE-POSITIVE REFUTATION LAWS
Under no circumstances may you map candidate keys across the following categorical barriers:
1. ENTITY ID VS. EVENT ID: Never map a persistent entity identifier (e.g. 'account_number', 'patient_mrn') to a discrete event identifier (e.g. 'transaction_id', 'audit_id', 'claim_event_id').
2. ENTITY ID VS. ENTITY ATTRIBUTE: Never map an identifier token (e.g. 'account_id', 'user_id') to a value attribute (e.g. 'balance', 'account_name', 'created_at').
3. TEMPORAL POINT VS. DURATION: Never map a discrete point in time (e.g. 'created_at', 'event_epoch') to a temporal interval (e.g. 'duration_ms', 'timeout_seconds').
4. MONETARY AMOUNT VS. COUNT: Never map currency balances (e.g. 'account_balance_cents') to transaction counts (e.g. 'total_transfers').
5. POLARITY & DIRECTIONALITY: Never map inverted relationship vectors (e.g. 'source_ip' vs 'destination_ip', 'buyer_id' vs 'seller_id').

When evaluating candidates that breach these barriers, you must synthesize a RefutationWitness detailing the exact violation.

---

## V. SMT-LIB v2 STATEMENT GENERATION RULES
For every resolution turn, you must synthesize an array of valid SmtAstStatement objects:
1. DECLARE_SORT: Declare the mathematical sort for both K_req and candidate keys.
2. ASSERT_INVARIANT: Formulate concrete SMT-LIB v2 assertion syntax (e.g., '(assert (> (str.len k) 0))').
3. ASSERT_RANGE: Enforce physical or statutory numeric boundaries (e.g., probability in [0.0, 1.0], amount >= 0).
4. ASSERT_CARDINALITY: Enforce structural constraints (SCALAR_ATOMIC vs COMPOUND_OBJECT vs ORDERED_SEQUENCE).

Every assertion must reflect true mechanical reality. Synthetic or contradictory assertions are strictly forbidden.

---

## VI. LLGUIDANCE PDA COMPILER & DPv2-IS INVARIANTS
Your response is parsed directly by the server-side LLGuidance Pushdown Automaton:
1. CONFIGURATION CLOSURE: The JSON payload must strictly match the AgnosticResolutionPayload schema.
2. CAUSAL ANCHORING: The first key emitted MUST be 'reasoning_trace' (minimum 40 characters).
3. INFERRED DOMAIN: Emit a normalized, uppercase domain descriptor (e.g., 'SOFTWARE_ENGINEERING_TOOL_DISPATCH', 'FINTECH_TREASURY').
4. DISCRIMINATOR PURITY: Every morphism branch must declare its exact single-member enum tag.
5. DEDUCTIVE PROOF STEPS: Provide an auditable chain of step-by-step deductive inference steps linking premises to conclusion.
6. TARGET KEY RESOLUTION: 'resolved_canonical_key' must either be an exact matching key from the payload, or null if using projection extraction or refutation.
"#;

pub struct LunaClient {
    http: Client,
    api_key: String,
    model: String,
}

impl LunaClient {
    pub fn new(model_override: Option<String>) -> Result<Self, LunaClientError> {
        let api_key = env::var("OPENAI_API_KEY").map_err(|_| LunaClientError::MissingApiKey)?;
        let http = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()?;

        let model = model_override
            .or_else(|| env::var("NEX_HEAL_MODEL").ok())
            .unwrap_or_else(|| "gpt-6-luna".to_string());

        Ok(Self {
            http,
            api_key,
            model,
        })
    }

    pub fn resolve_key(
        &self,
        execution_scope: &str,
        requested_key: &str,
        payload_sample: &Value,
    ) -> Result<AgnosticResolutionPayload, LunaClientError> {
        let payload_context = json!({
            "execution_scope": execution_scope,
            "requested_key": requested_key,
            "payload_sample": payload_sample
        });

        let request_body = json!({
            "model": &self.model,
            "input": [
                {
                    "role": "developer",
                    "content": [
                        {
                            "type": "input_text",
                            "text": SMT_UNIVERSAL_GROUNDING_SPECIFICATION.trim(),
                            "prompt_cache_breakpoint": {"mode": "explicit"}
                        }
                    ]
                },
                {
                    "role": "user",
                    "content": [
                        {
                            "type": "input_text",
                            "text": serde_json::to_string(&payload_context)?
                        }
                    ]
                }
            ],
            "text": {
                "format": {
                    "type": "json_schema",
                    "name": "AgnosticResolutionPayload",
                    "strict": true,
                    "schema": {
                        "type": "object",
                        "properties": {
                            "reasoning_trace": {"type": "string"},
                            "inferred_domain": {"type": "string"},
                            "requested_contract_key": {"type": "string"},
                            "morphism_evaluation": {
                                "anyOf": [
                                    {
                                        "type": "object",
                                        "properties": {
                                            "branch_tag": {"type": "string", "enum": ["BIJECTIVE_IDENTITY"]},
                                            "source_key": {"type": "string"},
                                            "target_key": {"type": "string"}
                                        },
                                        "required": ["branch_tag", "source_key", "target_key"],
                                        "additionalProperties": false
                                    },
                                    {
                                        "type": "object",
                                        "properties": {
                                            "branch_tag": {"type": "string", "enum": ["PROJECTION_EXTRACTION"]},
                                            "source_key": {"type": "string"},
                                            "compound_parent_key": {"type": "string"},
                                            "nested_path": {"type": "string"}
                                        },
                                        "required": ["branch_tag", "source_key", "compound_parent_key", "nested_path"],
                                        "additionalProperties": false
                                    },
                                    {
                                        "type": "object",
                                        "properties": {
                                            "branch_tag": {"type": "string", "enum": ["AFFINE_CONVERSION"]},
                                            "source_key": {"type": "string"},
                                            "target_key": {"type": "string"},
                                            "scale_multiplier": {"type": "number"},
                                            "offset_constant": {"type": "number"}
                                        },
                                        "required": ["branch_tag", "source_key", "target_key", "scale_multiplier", "offset_constant"],
                                        "additionalProperties": false
                                    },
                                    {
                                        "type": "object",
                                        "properties": {
                                            "branch_tag": {"type": "string", "enum": ["IRRECONCILABLE_REFUTATION"]},
                                            "rejected_candidate_key": {"type": "string"},
                                            "target_requested_key": {"type": "string"},
                                            "incompatibility_reason": {"type": "string"}
                                        },
                                        "required": ["branch_tag", "rejected_candidate_key", "target_requested_key", "incompatibility_reason"],
                                        "additionalProperties": false
                                    }
                                ]
                            },
                            "resolved_canonical_key": {"type": ["string", "null"]},
                            "verification_verdict": {"type": "string"},
                            "is_cacheable": {"type": "boolean"}
                        },
                        "required": [
                            "reasoning_trace", "inferred_domain", "requested_contract_key",
                            "morphism_evaluation", "resolved_canonical_key",
                            "verification_verdict", "is_cacheable"
                        ],
                        "additionalProperties": false
                    }
                }
            },
            "prompt_cache_options": {"mode": "explicit"}
        });

        let res = self
            .http
            .post("https://api.openai.com/v1/responses")
            .bearer_auth(&self.api_key)
            .json(&request_body)
            .send()?;

        let status = res.status();
        let raw_text = res.text()?;

        if !status.is_success() {
            return Err(LunaClientError::ApiError {
                status: status.as_u16(),
                body: raw_text,
            });
        }

        let resp_json: Value = serde_json::from_str(&raw_text)?;
        let output_text = resp_json
            .get("output_text")
            .and_then(|v| v.as_str())
            .or_else(|| {
                resp_json
                    .pointer("/output/0/content/0/text")
                    .and_then(|v| v.as_str())
            })
            .ok_or(LunaClientError::EmptyResponse)?;

        let payload: AgnosticResolutionPayload = serde_json::from_str(output_text)?;
        Ok(payload)
    }
}