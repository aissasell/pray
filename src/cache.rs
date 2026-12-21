use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::NaiveDate;
use directories::ProjectDirs;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::domain::location::Coordinates;
use crate::domain::options::{CalculationMethod, JuristicSchool};
use crate::error::PrayError;

/// On-disk cache envelope schema version.
pub const CACHE_SCHEMA_VERSION: u32 = 1;

/// Time-to-live for cached daily prayer schedules (24 hours).
pub const PRAYER_TTL_SECS: u64 = 86_400;

/// Time-to-live for cached geocoding lookups (30 days).
pub const GEO_TTL_SECS: u64 = 2_592_000;

/// Time-to-live for cached IP geolocation lookups (30 minutes).
pub const IP_TTL_SECS: u64 = 1_800;

/// Age threshold for opportunistic eviction of stale prayer cache files (7 days).
pub const PRAYER_EVICT_AGE_SECS: u64 = 604_800;

/// Fixed relative cache key for current IP geolocation.
pub const IP_CACHE_KEY: &str = "ip/current.json";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Outcome of reading a versioned cache entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheLookup<T> {
    /// Entry exists, schema matches, and `age < ttl_secs`.
    Fresh(T),
    /// Entry exists and schema matches, but `age >= ttl_secs` (retained for offline fallback).
    Stale(T),
    /// Entry is missing, corrupted, or has an incompatible `schema_version`.
    Miss,
}

/// Summary of cache usage returned by `pray cache status`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CacheStatus {
    /// Root cache directory path.
    pub path: PathBuf,
    /// Total bytes occupied by cached JSON files.
    pub total_bytes: u64,
    /// Count of cached entries grouped by top-level namespace (`prayer`, `geo`, `ip`).
    pub entries_by_namespace: BTreeMap<String, usize>,
}

/// Namespaced local cache storage with TTL awareness and stale fallback support.
pub trait CacheStore {
    /// Reads a cached value for `key` relative to `now_secs`.
    fn get<T: DeserializeOwned>(&self, key: &str, now_secs: u64) -> CacheLookup<T>;

    /// Persists `value` under `key` with the given TTL in seconds.
    fn put<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        ttl_secs: u64,
        now_secs: u64,
    ) -> Result<(), PrayError>;

    /// Computes disk usage and entry counts grouped by namespace.
    fn status(&self) -> Result<CacheStatus, PrayError>;

    /// Removes all cached entries and returns the number of files deleted.
    fn clear(&self) -> Result<u64, PrayError>;
}

#[derive(Debug, Serialize, Deserialize)]
struct CacheEnvelope<T> {
    schema_version: u32,
    fetched_at: u64,
    ttl_secs: u64,
    data: T,
}

/// Returns the default XDG cache directory for `pray`.
pub fn default_cache_dir() -> Result<PathBuf, PrayError> {
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(xdg).join("pray"));
    }
    let dirs = ProjectDirs::from("", "", "pray")
        .ok_or_else(|| PrayError::Config("could not determine user cache directory".to_string()))?;
    Ok(dirs.cache_dir().to_path_buf())
}

/// Builds the cache key for a daily prayer schedule, rounding coordinates to 4 decimals.
pub fn prayer_cache_key(
    coords: Coordinates,
    date: NaiveDate,
    method: CalculationMethod,
    school: JuristicSchool,
) -> String {
    format!(
        "prayer/{:.4}_{:.4}_{}_{}_{}.json",
        coords.lat(),
        coords.lon(),
        date.format("%Y-%m-%d"),
        method.slug(),
        school.slug()
    )
}

/// Builds the sanitized cache key for a `(city, country)` geocoding lookup.
pub fn geo_cache_key(country: &str, city: &str) -> String {
    format!(
        "geo/{}_{}.json",
        sanitize_slug(country),
        sanitize_slug(city)
    )
}

fn sanitize_slug(input: &str) -> String {
    let mut slug = String::with_capacity(input.len());
    let mut prev_dash = true;
    for ch in input.trim().chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            prev_dash = false;
        } else if !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "unknown".to_string()
    } else {
        slug
    }
}

/// Filesystem-backed JSON cache storing versioned envelopes under a root directory.
#[derive(Debug, Clone)]
pub struct FsCacheStore {
    root: PathBuf,
}

impl FsCacheStore {
    /// Creates a new [`FsCacheStore`] rooted at `root`.
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Returns the root directory path.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn entry_path(&self, key: &str) -> PathBuf {
        self.root.join(key)
    }

    fn evict_stale_prayer_entries(&self, now_secs: u64) {
        let prayer_dir = self.root.join("prayer");
        let Ok(entries) = fs::read_dir(&prayer_dir) else {
            return;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let fetched_at = fs::read_to_string(&path)
                .ok()
                .and_then(|raw| serde_json::from_str::<CacheEnvelope<serde_json::Value>>(&raw).ok())
                .map(|env| env.fetched_at)
                .or_else(|| {
                    fs::metadata(&path)
                        .ok()
                        .and_then(|meta| meta.modified().ok())
                        .and_then(|mtime| mtime.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_secs())
                });

            if let Some(ts) = fetched_at {
                if now_secs.saturating_sub(ts) > PRAYER_EVICT_AGE_SECS {
                    let _ = fs::remove_file(&path);
                }
            }
        }
    }
}

impl CacheStore for FsCacheStore {
    fn get<T: DeserializeOwned>(&self, key: &str, now_secs: u64) -> CacheLookup<T> {
        let path = self.entry_path(key);
        let Ok(raw) = fs::read_to_string(&path) else {
            return CacheLookup::Miss;
        };
        let Ok(envelope) = serde_json::from_str::<CacheEnvelope<T>>(&raw) else {
            return CacheLookup::Miss;
        };
        if envelope.schema_version != CACHE_SCHEMA_VERSION {
            return CacheLookup::Miss;
        }
        let age = now_secs.saturating_sub(envelope.fetched_at);
        if age < envelope.ttl_secs {
            CacheLookup::Fresh(envelope.data)
        } else {
            CacheLookup::Stale(envelope.data)
        }
    }

    fn put<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        ttl_secs: u64,
        now_secs: u64,
    ) -> Result<(), PrayError> {
        let path = self.entry_path(key);
        let parent = path
            .parent()
            .ok_or_else(|| PrayError::Io(std::io::Error::other("invalid cache path")))?;
        fs::create_dir_all(parent)?;

        let envelope = CacheEnvelope {
            schema_version: CACHE_SCHEMA_VERSION,
            fetched_at: now_secs,
            ttl_secs,
            data: value,
        };
        let payload = serde_json::to_vec(&envelope)
            .map_err(|err| PrayError::Parse(format!("failed to serialize cache entry: {err}")))?;

        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("entry.json");
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_path = parent.join(format!(".tmp.{}.{seq}.{file_name}", std::process::id()));

        fs::write(&temp_path, payload)?;
        if let Err(err) = fs::rename(&temp_path, &path) {
            let _ = fs::remove_file(&temp_path);
            return Err(PrayError::Io(err));
        }

        if key.starts_with("prayer/") {
            let evict_now = if now_secs > 0 {
                now_secs
            } else {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            };
            self.evict_stale_prayer_entries(evict_now);
        }

        Ok(())
    }

    fn status(&self) -> Result<CacheStatus, PrayError> {
        let mut status = CacheStatus {
            path: self.root.clone(),
            total_bytes: 0,
            entries_by_namespace: BTreeMap::new(),
        };

        if !self.root.exists() {
            return Ok(status);
        }

        for ns_entry in fs::read_dir(&self.root)? {
            let ns_entry = ns_entry?;
            let ns_path = ns_entry.path();
            if !ns_path.is_dir() {
                continue;
            }
            let ns_name = ns_entry.file_name().to_string_lossy().into_owned();
            let mut count = 0usize;
            for file_entry in fs::read_dir(&ns_path)? {
                let file_entry = file_entry?;
                let file_path = file_entry.path();
                if file_path.is_file()
                    && file_path.extension().and_then(|e| e.to_str()) == Some("json")
                {
                    if let Ok(meta) = fs::metadata(&file_path) {
                        status.total_bytes = status.total_bytes.saturating_add(meta.len());
                    }
                    count += 1;
                }
            }
            if count > 0 {
                status.entries_by_namespace.insert(ns_name, count);
            }
        }

        Ok(status)
    }

    fn clear(&self) -> Result<u64, PrayError> {
        if !self.root.exists() {
            return Ok(0);
        }
        let mut removed = 0u64;
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                for file_entry in fs::read_dir(&path)? {
                    let file_entry = file_entry?;
                    let file_path = file_entry.path();
                    if file_path.is_file() {
                        fs::remove_file(&file_path)?;
                        removed += 1;
                    }
                }
                let _ = fs::remove_dir(&path);
            } else if path.is_file() {
                fs::remove_file(&path)?;
                removed += 1;
            }
        }
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn fresh_stale_and_miss_transitions() {
        let dir = TempDir::new().expect("tempdir");
        let store = FsCacheStore::new(dir.path().to_path_buf());
        let key = "ip/current.json";

        assert_eq!(store.get::<String>(key, 1_000), CacheLookup::Miss);

        store
            .put(key, &"London".to_string(), 100, 1_000)
            .expect("put");
        assert_eq!(
            store.get::<String>(key, 1_099),
            CacheLookup::Fresh("London".to_string())
        );
        // Expired entry is retained on disk and returned as Stale.
        assert_eq!(
            store.get::<String>(key, 1_100),
            CacheLookup::Stale("London".to_string())
        );
        assert!(dir.path().join(key).exists());
    }

    #[test]
    fn corrupt_and_version_mismatch_return_miss() {
        let dir = TempDir::new().expect("tempdir");
        let store = FsCacheStore::new(dir.path().to_path_buf());
        let corrupt_path = dir.path().join("geo/gb_london.json");
        fs::create_dir_all(corrupt_path.parent().expect("parent")).expect("mkdir");
        fs::write(&corrupt_path, "{not valid json").expect("write");
        assert_eq!(
            store.get::<String>("geo/gb_london.json", 1_000),
            CacheLookup::Miss
        );

        let mismatch_path = dir.path().join("ip/current.json");
        fs::create_dir_all(mismatch_path.parent().expect("parent")).expect("mkdir");
        fs::write(
            &mismatch_path,
            r#"{"schema_version":999,"fetched_at":1000,"ttl_secs":100,"data":"old"}"#,
        )
        .expect("write");
        assert_eq!(
            store.get::<String>("ip/current.json", 1_010),
            CacheLookup::Miss
        );
    }

    #[test]
    fn evicts_prayer_entries_older_than_seven_days() {
        let dir = TempDir::new().expect("tempdir");
        let store = FsCacheStore::new(dir.path().to_path_buf());
        let now = 2_000_000u64;

        store
            .put(
                "prayer/old.json",
                &"old",
                PRAYER_TTL_SECS,
                now - PRAYER_EVICT_AGE_SECS - 10,
            )
            .expect("put old");
        store
            .put("prayer/new.json", &"new", PRAYER_TTL_SECS, now)
            .expect("put new");

        assert!(!dir.path().join("prayer/old.json").exists());
        assert!(dir.path().join("prayer/new.json").exists());
    }

    #[test]
    fn status_and_clear_work_across_namespaces() {
        let dir = TempDir::new().expect("tempdir");
        let store = FsCacheStore::new(dir.path().to_path_buf());

        store.put("prayer/a.json", &"a", 100, 100).expect("put");
        store
            .put("geo/uk_london.json", &"b", 100, 100)
            .expect("put");
        store.put("ip/current.json", &"c", 100, 100).expect("put");

        let status = store.status().expect("status");
        assert_eq!(status.entries_by_namespace.get("prayer"), Some(&1));
        assert_eq!(status.entries_by_namespace.get("geo"), Some(&1));
        assert_eq!(status.entries_by_namespace.get("ip"), Some(&1));
        assert!(status.total_bytes > 0);

        let cleared = store.clear().expect("clear");
        assert_eq!(cleared, 3);
        let empty = store.status().expect("status after clear");
        assert!(empty.entries_by_namespace.is_empty());
        assert_eq!(empty.total_bytes, 0);
    }

    #[test]
    fn geo_cache_key_sanitizes_inputs() {
        assert_eq!(
            geo_cache_key("United Kingdom!", "../London  City"),
            "geo/united-kingdom_london-city.json"
        );
    }
}
