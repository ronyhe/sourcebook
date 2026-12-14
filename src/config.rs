use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const DEFAULT_CONFIG_PATH: &str = "sourcebook.toml";

const DEFAULT_ROOT_DIR: &str = ".";
const DEFAULT_FILES_GLOB: &str = "**/*.sb.md";
const DEFAULT_OUT_DIR: &str = "out";

const DEFAULT_SECTIONS: &[&str] = &["prologue", "declarations", "body", "epilogue"];

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    root_dir: Option<PathBuf>,
    files: Option<Vec<String>>,
    out_dir: Option<PathBuf>,
    sections: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct UnresolvedConfig {
    root_dir: PathBuf,
    files: Vec<String>,
    out_dir: PathBuf,
    sections: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct Config {
    pub root_dir: PathBuf,
    pub files: Vec<String>,
    pub out_dir: PathBuf,
    pub sections: Vec<String>,
}

pub fn load_config(
    cwd: &Path,
    explicit_path: Option<&Path>,
    read_file: impl FnOnce(&Path) -> std::io::Result<String>,
) -> Result<Config> {
    let (raw_config, config_path) = get_raw_config(cwd, explicit_path, read_file)?;
    let unresolved_config = UnresolvedConfig::from_raw_config(raw_config);
    validate_sections(&unresolved_config.sections)?;
    let config_dir = config_path
        .parent()
        .context("Failed to get parent directory of config path")?;
    let config = Config::from_unresolved_config(config_dir, unresolved_config);

    Ok(config)
}

fn validate_sections(sections: &[String]) -> Result<()> {
    let mut seen = std::collections::HashSet::new();
    for section in sections {
        ensure!(!section.trim().is_empty(), "Section names cannot be empty");
        ensure!(
            seen.insert(section),
            "Duplicate section name found in configuration: {section}",
        );
    }
    Ok(())
}

fn get_raw_config(
    cwd: &Path,
    explicit_path: Option<&Path>,
    read_file: impl FnOnce(&Path) -> std::io::Result<String>,
) -> Result<(RawConfig, PathBuf)> {
    let is_explicit = explicit_path.is_some();
    let config_path =
        explicit_path.map_or_else(|| cwd.join(DEFAULT_CONFIG_PATH), |path| cwd.join(path));

    let raw_config = match read_file(&config_path) {
        Ok(content) => toml::from_str(&content).with_context(|| {
            format!(
                "Failed to parse configuration file {}",
                config_path.display()
            )
        })?,
        Err(error) if !is_explicit && error.kind() == ErrorKind::NotFound => RawConfig::default(),
        Err(error) => {
            return Err(error).with_context(|| {
                format!(
                    "Failed to read configuration file {}",
                    config_path.display()
                )
            });
        }
    };

    Ok((raw_config, config_path))
}

impl UnresolvedConfig {
    fn from_raw_config(raw_config: RawConfig) -> Self {
        Self {
            root_dir: raw_config
                .root_dir
                .unwrap_or_else(|| PathBuf::from(DEFAULT_ROOT_DIR)),
            files: raw_config
                .files
                .unwrap_or_else(|| vec![DEFAULT_FILES_GLOB.to_string()]),
            out_dir: raw_config
                .out_dir
                .unwrap_or_else(|| PathBuf::from(DEFAULT_OUT_DIR)),
            sections: raw_config
                .sections
                .unwrap_or_else(|| DEFAULT_SECTIONS.iter().map(|s| s.to_string()).collect()),
        }
    }
}

impl Config {
    fn from_unresolved_config(base_path: &Path, unresolved: UnresolvedConfig) -> Self {
        Self {
            root_dir: base_path.join(unresolved.root_dir),
            files: unresolved.files,
            out_dir: base_path.join(unresolved.out_dir),
            sections: unresolved.sections,
        }
    }
}

#[cfg(test)]
mod tests;
