use std::collections::BTreeMap;
use std::path::Path;
use crate::error::Result;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: "my-project".to_string(),
            description: None,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StorageConfig {
    pub backend: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            backend: "local".to_string(),
            path: None,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DefaultsConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
}

impl Default for DefaultsConfig {
    fn default() -> Self {
        Self {
            branch: Some("main".to_string()),
            preset: None,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PresetConfig {
    pub provider: String,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PrivacyConfig {
    #[serde(default)]
    pub redact_inputs: bool,
    #[serde(default)]
    pub redact_responses: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub redaction_rules: Vec<RedactionRuleConfig>,
}

impl Default for PrivacyConfig {
    fn default() -> Self {
        Self {
            redact_inputs: false,
            redact_responses: false,
            redaction_rules: vec![],
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RedactionRuleConfig {
    pub pattern: String,
    pub replacement: String,
    #[serde(default)]
    pub targets: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CapabilitiesConfig {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub denied: Vec<String>,
}

impl Default for CapabilitiesConfig {
    fn default() -> Self {
        Self {
            allowed: vec![],
            denied: vec![],
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PearityConfig {
    pub project: ProjectConfig,
    #[serde(default)]
    pub storage: StorageConfig,
    #[serde(default)]
    pub defaults: DefaultsConfig,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub presets: BTreeMap<String, PresetConfig>,
    #[serde(default)]
    pub privacy: PrivacyConfig,
    #[serde(default)]
    pub capabilities: CapabilitiesConfig,
}

impl PearityConfig {
    pub fn load(pearity_dir: &Path) -> Result<Self> {
        let config_path = pearity_dir.join("config.toml");
        let content = std::fs::read_to_string(&config_path).map_err(|e| {
            crate::error::PearityError::Config(format!(
                "Failed to read config at {}: {}",
                config_path.display(),
                e
            ))
        })?;
        let config: PearityConfig = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn init_default(pearity_dir: &Path, project_name: &str) -> Result<()> {
        std::fs::create_dir_all(pearity_dir).map_err(|e| {
            crate::error::PearityError::Config(format!(
                "Failed to create pearity dir: {}",
                e
            ))
        })?;

        let default_config = format!(
            r#"[project]
name = "{}"

[storage]
backend = "local"

[defaults]
branch = "main"

[privacy]
redact_inputs = false
redact_responses = false

[capabilities]
allowed = []
denied = []
"#,
            project_name
        );

        let config_path = pearity_dir.join("config.toml");
        std::fs::write(&config_path, default_config).map_err(|e| {
            crate::error::PearityError::Config(format!(
                "Failed to write config: {}",
                e
            ))
        })?;

        Ok(())
    }
}
