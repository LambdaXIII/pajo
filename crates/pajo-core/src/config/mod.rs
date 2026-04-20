//! 配置管理模块
//!
//! 本模块提供应用配置管理功能，包括插件启用/禁用状态持久化。

use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub plugins: PluginsConfig,
}

#[derive(Debug, Clone)]
pub struct PluginsConfig {
    pub enabled: Vec<String>,
    pub disabled: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            plugins: PluginsConfig {
                enabled: vec!["pajo.markdown".to_string()],
                disabled: vec![],
            },
        }
    }
}

impl Config {
    pub fn load() -> Result<Self, ConfigError> {
        let config_path = Self::config_path()?;

        if !config_path.exists() {
            return Ok(Config::default());
        }

        let content = fs::read_to_string(&config_path)?;
        Self::from_xml(&content)
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        let config_path = Self::config_path()?;

        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = self.to_xml()?;
        fs::write(&config_path, content)?;
        Ok(())
    }

    fn config_path() -> Result<PathBuf, ConfigError> {
        let data_dir = Self::get_data_dir()?;
        Ok(data_dir.join("config.xml"))
    }

    fn get_data_dir() -> Result<PathBuf, ConfigError> {
        if let Ok(data_dir) = std::env::var("PAJO_DATA_DIR") {
            Ok(PathBuf::from(data_dir))
        } else {
            dirs::data_dir()
                .map(|p| p.join("pajo"))
                .ok_or_else(|| ConfigError::Other("无法获取数据目录".to_string()))
        }
    }

    pub fn is_plugin_enabled(&self, plugin_id: &str) -> bool {
        if self.plugins.disabled.contains(&plugin_id.to_string()) {
            return false;
        }
        if self.plugins.enabled.is_empty() {
            return true;
        }
        self.plugins.enabled.contains(&plugin_id.to_string())
    }

    pub fn set_plugin_enabled(&mut self, plugin_id: String, enabled: bool) {
        self.plugins.disabled.retain(|id| id != &plugin_id);
        self.plugins.enabled.retain(|id| id != &plugin_id);

        if enabled {
            self.plugins.enabled.push(plugin_id);
        } else {
            self.plugins.disabled.push(plugin_id);
        }
    }

    fn to_xml(&self) -> Result<String, ConfigError> {
        let mut xml = String::new();
        xml.push_str(r#"<?xml version="1.0" encoding="UTF-8"?>"#);
        xml.push_str("\n<Config>\n");
        xml.push_str("  <plugins>\n");

        xml.push_str("    <enabled>\n");
        for item in &self.plugins.enabled {
            xml.push_str(&format!("      <item>{}</item>\n", escape_xml(item)));
        }
        xml.push_str("    </enabled>\n");

        xml.push_str("    <disabled>\n");
        for item in &self.plugins.disabled {
            xml.push_str(&format!("      <item>{}</item>\n", escape_xml(item)));
        }
        xml.push_str("    </disabled>\n");

        xml.push_str("  </plugins>\n");
        xml.push_str("</Config>\n");
        Ok(xml)
    }

    fn from_xml(content: &str) -> Result<Self, ConfigError> {
        let mut plugins = PluginsConfig {
            enabled: Vec::new(),
            disabled: Vec::new(),
        };

        let mut current_section = String::new();
        let mut current_item = String::new();

        for line in content.lines() {
            let line = line.trim();

            if line == "<enabled>" {
                current_section = "enabled".to_string();
            } else if line == "</enabled>" {
                current_section.clear();
            } else if line == "<disabled>" {
                current_section = "disabled".to_string();
            } else if line == "</disabled>" {
                current_section.clear();
            } else if line.starts_with("<item>") && line.ends_with("</item>") {
                let item = line.trim_start_matches("<item>").trim_end_matches("</item>");
                let item = unescape_xml(item);

                match current_section.as_str() {
                    "enabled" => plugins.enabled.push(item),
                    "disabled" => plugins.disabled.push(item),
                    _ => {}
                }
            }
        }

        Ok(Config { plugins })
    }

    pub fn from_str(s: &str) -> Result<Self, ConfigError> {
        Self::from_xml(s)
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn unescape_xml(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("配置文件解析失败: {0}")]
    Parse(String),
    #[error("配置序列化失败: {0}")]
    Serialize(String),
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Other(String),
}