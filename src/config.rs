use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::error::ChangelogError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub default_author: Option<String>,
    #[serde(default)]
    pub current_version: Option<String>,
    #[serde(default)]
    pub version_files: Vec<String>,
    #[serde(default = "Config::default_unreleased_dir")]
    pub unreleased_dir: String,
    #[serde(default = "Config::default_released_dir")]
    pub released_dir: String,
    #[serde(default = "Config::default_types")]
    pub types: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_author: None,
            current_version: None,
            version_files: vec![],
            unreleased_dir: Self::default_unreleased_dir(),
            released_dir: Self::default_released_dir(),
            types: Self::default_types(),
        }
    }
}

impl Config {
    pub fn default_unreleased_dir() -> String {
        "changelogs/unreleased".into()
    }

    pub fn default_released_dir() -> String {
        "changelogs/released".into()
    }

    pub fn default_types() -> Vec<String> {
        vec![
            "feat".into(),
            "fix".into(),
            "chore".into(),
            "docs".into(),
            "breaking".into(),
        ]
    }
}

pub fn load_config() -> Result<Config, ChangelogError> {
    load_config_from(Path::new(".changelog.yml"))
}

pub fn load_config_from(path: &Path) -> Result<Config, ChangelogError> {
    if !path.exists() {
        return Ok(Config::default());
    }
    let content = std::fs::read_to_string(path)?;
    let config: Config = serde_yaml::from_str(&content)?;
    Ok(config)
}

pub fn save_config(config: &Config) -> Result<(), ChangelogError> {
    let content = serde_yaml::to_string(config)?;
    std::fs::write(".changelog.yml", content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_load_valid_config() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join(".changelog.yml");
        let yaml = r#"
default_author: alex
current_version: "1.0.0"
version_files:
  - Cargo.toml
  - package.json
unreleased_dir: changelogs/unreleased
released_dir: changelogs/released
types:
  - feat
  - fix
  - chore
"#;
        std::fs::write(&config_path, yaml).unwrap();
        let config = load_config_from(&config_path).unwrap();
        assert_eq!(config.default_author, Some("alex".into()));
        assert_eq!(config.current_version, Some("1.0.0".into()));
        assert_eq!(config.version_files, vec!["Cargo.toml", "package.json"]);
        assert_eq!(config.unreleased_dir, "changelogs/unreleased");
        assert_eq!(config.released_dir, "changelogs/released");
        assert_eq!(config.types, vec!["feat", "fix", "chore"]);
    }

    #[test]
    fn test_load_missing_config_returns_defaults() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join(".changelog.yml");
        // File doesn't exist
        let config = load_config_from(&config_path).unwrap();
        assert!(config.default_author.is_none());
        assert!(config.current_version.is_none());
        assert!(config.version_files.is_empty());
        assert_eq!(config.unreleased_dir, "changelogs/unreleased");
        assert_eq!(config.released_dir, "changelogs/released");
        assert!(!config.types.is_empty());
    }
}
