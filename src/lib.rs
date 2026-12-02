//! SigmaOS settings-manager — system-wide settings management.
//!
//! Manages configuration keys with schema validation, default values,
//! groups, and JSON persistence.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Key not found: {0}")]
    KeyNotFound(String),
    #[error("Invalid value: {0}")]
    InvalidValue(String),
    #[error("Validation failed: {0}")]
    ValidationFailed(String),
}

/// Setting value type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SettingValue {
    String(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<String>),
}

/// Setting schema for validation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingSchema {
    /// Value type.
    pub value_type: String,
    /// Whether the setting is required.
    pub required: bool,
    /// Default value.
    pub default: Option<SettingValue>,
    /// Allowed values (for enums).
    pub allowed_values: Option<Vec<String>>,
    /// Minimum value (for numbers).
    pub min: Option<f64>,
    /// Maximum value (for numbers).
    pub max: Option<f64>,
    /// Description.
    pub description: String,
}

/// A setting entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setting {
    /// Setting key (e.g. "network.auto-connect").
    pub key: String,
    /// Group (e.g. "network").
    pub group: String,
    /// Current value.
    pub value: SettingValue,
    /// Schema.
    pub schema: SettingSchema,
    /// Whether it's read-only.
    pub read_only: bool,
    /// Last modified time.
    pub modified_at: DateTime<Utc>,
}

impl Setting {
    /// Creates a new setting with schema.
    pub fn new(
        key: String,
        group: String,
        value: SettingValue,
        schema: SettingSchema,
    ) -> Result<Self, SettingsError> {
        if key.is_empty() || group.is_empty() {
            return Err(SettingsError::InvalidValue("key and group required".into()));
        }
        Ok(Self {
            key,
            group,
            value,
            schema,
            read_only: false,
            modified_at: Utc::now(),
        })
    }

    /// Validates the current value against schema.
    pub fn validate(&self) -> Result<(), SettingsError> {
        let typ = match &self.value {
            SettingValue::String(_) => "string",
            SettingValue::Int(_) => "int",
            SettingValue::Float(_) => "float",
            SettingValue::Bool(_) => "bool",
            SettingValue::Array(_) => "array",
        };
        if typ != self.schema.value_type {
            return Err(SettingsError::ValidationFailed(format!(
                "type mismatch: expected {}, got {}",
                self.schema.value_type, typ
            )));
        }
        if let Some(allowed) = &self.schema.allowed_values {
            if let SettingValue::String(s) = &self.value {
                if !allowed.contains(s) {
                    return Err(SettingsError::ValidationFailed(format!(
                        "value '{}' not in allowed values",
                        s
                    )));
                }
            }
        }
        if let Some(min) = self.schema.min {
            if let SettingValue::Int(n) = self.value {
                if (n as f64) < min {
                    return Err(SettingsError::ValidationFailed(format!(
                        "value {} below minimum {}",
                        n, min
                    )));
                }
            }
            if let SettingValue::Float(n) = self.value {
                if n < min {
                    return Err(SettingsError::ValidationFailed(format!(
                        "value {} below minimum {}",
                        n, min
                    )));
                }
            }
        }
        if let Some(max) = self.schema.max {
            if let SettingValue::Int(n) = self.value {
                if (n as f64) > max {
                    return Err(SettingsError::ValidationFailed(format!(
                        "value {} above maximum {}",
                        n, max
                    )));
                }
            }
            if let SettingValue::Float(n) = self.value {
                if n > max {
                    return Err(SettingsError::ValidationFailed(format!(
                        "value {} above maximum {}",
                        n, max
                    )));
                }
            }
        }
        Ok(())
    }

    /// Sets a new value with validation.
    pub fn set_value(&mut self, value: SettingValue) -> Result<(), SettingsError> {
        let _old = self.value.clone();
        self.value = value;
        self.validate()?;
        self.modified_at = Utc::now();
        Ok(())
    }

    /// Resets to default.
    pub fn reset_to_default(&mut self) -> Result<(), SettingsError> {
        if let Some(default) = self.schema.default.clone() {
            self.value = default;
            self.modified_at = Utc::now();
        }
        Ok(())
    }
}

/// Settings manager state.
pub struct SettingsManager {
    /// Settings keyed by key.
    pub settings: HashMap<String, Setting>,
    /// Groups (list of unique group names).
    pub groups: Vec<String>,
    /// State file path.
    pub state_path: PathBuf,
}

impl SettingsManager {
    /// Creates a new manager, loading state if present.
    pub fn new(state_path: PathBuf) -> Result<Self, SettingsError> {
        let mut settings = HashMap::new();
        let mut groups = Vec::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                settings: Vec<Setting>,
                groups: Vec<String>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for s in p.settings {
                    if !groups.contains(&s.group) {
                        groups.push(s.group.clone());
                    }
                    settings.insert(s.key.clone(), s);
                }
                groups = p.groups;
            }
        }

        Ok(Self {
            settings,
            groups,
            state_path,
        })
    }

    /// Persists state to disk.
    pub fn save(&self) -> Result<(), SettingsError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            settings: Vec<&'a Setting>,
            groups: &'a [String],
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            settings: self.settings.values().collect(),
            groups: &self.groups,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    /// Registers a setting.
    pub fn register(&mut self, setting: Setting) -> Result<(), SettingsError> {
        let key = setting.key.clone();
        let group = setting.group.clone();
        if !self.groups.contains(&group) {
            self.groups.push(group);
        }
        self.settings.insert(key, setting);
        Ok(())
    }

    /// Removes a setting.
    pub fn remove(&mut self, key: &str) -> Result<(), SettingsError> {
        if self.settings.remove(key).is_none() {
            return Err(SettingsError::KeyNotFound(key.to_string()));
        }
        Ok(())
    }

    /// Gets a setting by key.
    pub fn get(&self, key: &str) -> Option<&Setting> {
        self.settings.get(key)
    }

    /// Sets a value for a key.
    pub fn set(&mut self, key: &str, value: SettingValue) -> Result<(), SettingsError> {
        let setting = self
            .settings
            .get_mut(key)
            .ok_or_else(|| SettingsError::KeyNotFound(key.to_string()))?;
        if setting.read_only {
            return Err(SettingsError::ValidationFailed(
                "setting is read-only".into(),
            ));
        }
        setting.set_value(value)?;
        Ok(())
    }

    /// Resets a setting to default.
    pub fn reset(&mut self, key: &str) -> Result<(), SettingsError> {
        let setting = self
            .settings
            .get_mut(key)
            .ok_or_else(|| SettingsError::KeyNotFound(key.to_string()))?;
        if setting.read_only {
            return Err(SettingsError::ValidationFailed(
                "setting is read-only".into(),
            ));
        }
        setting.reset_to_default()?;
        Ok(())
    }

    /// Lists all settings.
    pub fn list(&self) -> Vec<&Setting> {
        self.settings.values().collect()
    }

    /// Lists settings by group.
    pub fn by_group(&self, group: &str) -> Vec<&Setting> {
        self.settings
            .values()
            .filter(|s| s.group == group)
            .collect()
    }

    /// Lists groups.
    pub fn groups(&self) -> &[String] {
        &self.groups
    }

    /// Sets read-only flag.
    pub fn set_read_only(&mut self, key: &str, read_only: bool) -> Result<(), SettingsError> {
        let setting = self
            .settings
            .get_mut(key)
            .ok_or_else(|| SettingsError::KeyNotFound(key.to_string()))?;
        setting.read_only = read_only;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn schema_int(min: f64, max: f64) -> SettingSchema {
        SettingSchema {
            value_type: "int".to_string(),
            required: true,
            default: Some(SettingValue::Int(0)),
            allowed_values: None,
            min: Some(min),
            max: Some(max),
            description: "test".to_string(),
        }
    }

    fn setting(key: &str, group: &str, value: SettingValue) -> Setting {
        Setting::new(
            key.to_string(),
            group.to_string(),
            value,
            schema_int(0.0, 100.0),
        )
        .unwrap()
    }

    #[test]
    fn test_setting_creation() {
        let s = setting("test.key", "test", SettingValue::Int(50));
        assert_eq!(s.key, "test.key");
        assert_eq!(s.group, "test");
        assert!(!s.read_only);
    }

    #[test]
    fn test_validation_range() {
        let s = setting("test", "test", SettingValue::Int(50));
        assert!(s.validate().is_ok());

        let s2 = setting("test", "test", SettingValue::Int(150));
        assert!(s2.validate().is_err());
    }

    #[test]
    fn test_allowed_values() {
        let mut schema = schema_int(0.0, 100.0);
        schema.value_type = "string".to_string();
        schema.allowed_values = Some(vec!["a".to_string(), "b".to_string()]);
        schema.default = Some(SettingValue::String("a".to_string()));

        let s = Setting::new(
            "test".to_string(),
            "test".to_string(),
            SettingValue::String("a".to_string()),
            schema.clone(),
        )
        .unwrap();
        assert!(s.validate().is_ok());

        let s2 = Setting::new(
            "test".to_string(),
            "test".to_string(),
            SettingValue::String("c".to_string()),
            schema,
        )
        .unwrap();
        assert!(s2.validate().is_err());
    }

    #[test]
    fn test_register_and_get() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("settings.json");
        let mut mgr = SettingsManager::new(path).unwrap();
        mgr.register(setting("test.key", "test", SettingValue::Int(10)))
            .unwrap();

        assert!(mgr.get("test.key").is_some());
        assert_eq!(mgr.list().len(), 1);
    }

    #[test]
    fn test_set_value() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("settings.json");
        let mut mgr = SettingsManager::new(path).unwrap();
        mgr.register(setting("test.key", "test", SettingValue::Int(10)))
            .unwrap();

        mgr.set("test.key", SettingValue::Int(20)).unwrap();
        assert_eq!(mgr.get("test.key").unwrap().value, SettingValue::Int(20));
    }

    #[test]
    fn test_read_only_rejects_set() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("settings.json");
        let mut mgr = SettingsManager::new(path).unwrap();
        mgr.register(setting("test.key", "test", SettingValue::Int(10)))
            .unwrap();
        mgr.set_read_only("test.key", true).unwrap();

        assert!(mgr.set("test.key", SettingValue::Int(20)).is_err());
    }

    #[test]
    fn test_group_filtering() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("settings.json");
        let mut mgr = SettingsManager::new(path).unwrap();
        mgr.register(setting("test.key1", "network", SettingValue::Int(10)))
            .unwrap();
        mgr.register(setting("test.key2", "desktop", SettingValue::Int(20)))
            .unwrap();

        assert_eq!(mgr.by_group("network").len(), 1);
        assert_eq!(mgr.by_group("desktop").len(), 1);
    }

    #[test]
    fn test_reset_to_default() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("settings.json");
        let mut mgr = SettingsManager::new(path).unwrap();
        mgr.register(setting("test.key", "test", SettingValue::Int(50)))
            .unwrap();

        mgr.set("test.key", SettingValue::Int(80)).unwrap();
        mgr.reset("test.key").unwrap();
        assert_eq!(mgr.get("test.key").unwrap().value, SettingValue::Int(0)); // default
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("settings.json");
        let mut mgr = SettingsManager::new(path.clone()).unwrap();
        mgr.register(setting("test.key", "test", SettingValue::Int(10)))
            .unwrap();
        mgr.save().unwrap();

        let loaded = SettingsManager::new(path).unwrap();
        assert_eq!(loaded.settings.len(), 1);
    }
}
