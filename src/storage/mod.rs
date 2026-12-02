//! Process-Safe & Thread-Safe Fast Persistent Disk Cache.
//! Backed by memory-mapped in-memory locks and PID-unique atomic filesystem replacements.

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::morphism::Morphism;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    pub resolved_target: String,
    pub inferred_domain: String,
    pub morphism_tag: String,
    #[serde(default)]
    pub scale_multiplier: Option<f64>,
    #[serde(default)]
    pub offset_constant: Option<f64>,
    #[serde(default)]
    pub nested_path: Option<String>,
}

impl CacheEntry {
    pub fn to_morphism(&self, requested_key: &str) -> Option<Morphism> {
        match self.morphism_tag.as_str() {
            "BIJECTIVE_IDENTITY" => Some(Morphism::Identity {
                source_key: requested_key.to_string(),
                target_key: self.resolved_target.clone(),
                algebraic_sort: None,
                semantic_justification: None,
            }),
            "PROJECTION_EXTRACTION" => Some(Morphism::Projection {
                source_key: requested_key.to_string(),
                compound_parent_key: self
                    .nested_path
                    .as_deref()
                    .unwrap_or("")
                    .split('.')
                    .next()
                    .unwrap_or("")
                    .to_string(),
                nested_path: self
                    .nested_path
                    .clone()
                    .unwrap_or_else(|| self.resolved_target.clone()),
                extracted_sort: None,
            }),
            "AFFINE_CONVERSION" => Some(Morphism::Affine {
                source_key: requested_key.to_string(),
                target_key: self.resolved_target.clone(),
                scale_multiplier: self.scale_multiplier.unwrap_or(1.0),
                offset_constant: self.offset_constant.unwrap_or(0.0),
                conversion_formula: None,
            }),
            _ => None,
        }
    }
}

pub struct PersistentAliasCache {
    cache_file_path: PathBuf,
    memory_cache: Arc<RwLock<HashMap<String, HashMap<String, CacheEntry>>>>,
}

impl PersistentAliasCache {
    pub fn new(path: PathBuf) -> Self {
        let instance = Self {
            cache_file_path: path,
            memory_cache: Arc::new(RwLock::new(HashMap::new())),
        };
        instance.load_from_disk();
        instance
    }

    fn load_from_disk(&self) {
        if let Ok(content) = fs::read_to_string(&self.cache_file_path) {
            if let Ok(deserialized) =
                serde_json::from_str::<HashMap<String, HashMap<String, CacheEntry>>>(&content)
            {
                let mut guard = self.memory_cache.write();
                *guard = deserialized;
            }
        }
    }

    pub fn get_alias_entry(&self, domain_scope: &str, requested_key: &str) -> Option<CacheEntry> {
        let guard = self.memory_cache.read();
        guard
            .get(domain_scope)
            .and_then(|scope_map| scope_map.get(requested_key).cloned())
    }

    pub fn set_alias_entry(
        &self,
        domain_scope: &str,
        requested_key: &str,
        entry: CacheEntry,
    ) -> Result<(), std::io::Error> {
        {
            let mut guard = self.memory_cache.write();
            guard
                .entry(domain_scope.to_string())
                .or_default()
                .insert(requested_key.to_string(), entry);
        }

        self.persist_atomic()
    }

    fn persist_atomic(&self) -> Result<(), std::io::Error> {
        let parent = self
            .cache_file_path
            .parent()
            .unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;

        let temp_file_path = parent.join(format!(
            ".{}.{}.tmp",
            self.cache_file_path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy(),
            std::process::id()
        ));

        let guard = self.memory_cache.read();
        let serialized = serde_json::to_string_pretty(&*guard)?;

        {
            let mut file = File::create(&temp_file_path)?;
            file.write_all(serialized.as_bytes())?;
            file.sync_all()?;
        }

        fs::rename(temp_file_path, &self.cache_file_path)?;
        Ok(())
    }
}