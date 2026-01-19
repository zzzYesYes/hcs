use anyhow::Context;
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf};

const TEMPLATE_CONTENT: &str = include_str!("../templates/config.yaml");

#[derive(Parser)]
#[command(name = "hcs", about = "Helm Cart Syncer")]
pub struct Args {
    #[arg(required = true, help = "Path to source helm chart")]
    pub source: String,
    #[arg(help = "Path to the target OCI registry")]
    pub target: Option<String>,
}

#[derive(Serialize, Deserialize, Default)]
pub struct GlobalConfig {
    pub local_registry: String,
}

pub struct Env {
    pub config: GlobalConfig,
    pub url_mappings: HashMap<String, String>,
    pub root_dir: PathBuf,
}

impl Env {
    pub fn init() -> anyhow::Result<Self> {
        let home = home::home_dir().context("Could not find home dir.");
        let root = home?.join(".config/hcs");
        if !root.exists() {
            fs::create_dir_all(&root)?;
        }

        let config_path = root.join("config.yaml");
        if !config_path.exists() {
            fs::write(&config_path, TEMPLATE_CONTENT)
                .context("Failed to load default config file")?;
        }
        let config_data = fs::read_to_string(&config_path)?;
        let config: GlobalConfig = serde_yaml::from_str(&config_data)?;

        let mapping_path = root.join("mapping");
        let url_mappings = if mapping_path.exists() {
            serde_yaml::from_str(&fs::read_to_string(&mapping_path)?)?
        } else {
            HashMap::new()
        };

        Ok(Self { config, url_mappings, root_dir: root})
    }

    pub fn save_url_mappings(&self) -> anyhow::Result<()> {
        let data = serde_yaml::to_string(&self.url_mappings)?;
        fs::write(self.root_dir.join("mappings"), data)?;
        Ok(())
    }
}
