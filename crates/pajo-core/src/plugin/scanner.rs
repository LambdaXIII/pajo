//! 插件扫描器
//!
//! 本模块提供插件扫描功能，用于发现和解析插件清单。

use std::fs;
use std::path::{Path, PathBuf};

use super::manifest::PluginManifest;
use crate::core::PluginError;

pub struct PluginScanner {
    executable_dir: PathBuf,
    data_dir: PathBuf,
}

impl PluginScanner {
    pub fn new() -> Self {
        let executable_dir = std::env::current_exe()
            .map(|p| p.parent().unwrap_or(&p).to_path_buf())
            .unwrap_or_default();
        let data_dir = Self::get_data_dir();

        Self {
            executable_dir,
            data_dir,
        }
    }

    fn get_data_dir() -> PathBuf {
        if let Ok(data_dir) = std::env::var("PAJO_DATA_DIR") {
            PathBuf::from(data_dir)
        } else {
            dirs::data_dir()
                .map(|p| p.join("pajo"))
                .unwrap_or_else(|| PathBuf::from(".pajo"))
        }
    }

    pub fn scan(&self) -> Result<Vec<PluginManifest>, PluginError> {
        let mut manifests = Vec::new();

        let plugin_dirs = vec![
            self.executable_dir.join("plugins"),
            self.data_dir.join("plugins"),
        ];

        for dir in plugin_dirs {
            if dir.exists() {
                match self.scan_dir(&dir) {
                    Ok(mut found) => manifests.append(&mut found),
                    Err(e) => {
                        tracing::warn!("扫描插件目录 {:?} 失败: {}", dir, e);
                    }
                }
            }
        }

        Ok(manifests)
    }

    pub fn scan_dir(&self, path: &Path) -> Result<Vec<PluginManifest>, PluginError> {
        if !path.exists() {
            return Err(PluginError::NotFound(format!(
                "插件目录不存在: {:?}",
                path
            )));
        }

        let mut manifests = Vec::new();

        let entries = fs::read_dir(path).map_err(|e| {
            PluginError::Other(format!("读取目录失败: {}", e))
        })?;

        for entry in entries.flatten() {
            let entry_path = entry.path();
            if entry_path.is_dir() {
                let manifest_path = entry_path.join("pajo.toml");
                if manifest_path.exists() {
                    match self.parse_manifest(&manifest_path) {
                        Ok(manifest) => {
                            tracing::info!("发现插件: {}", manifest);
                            manifests.push(manifest);
                        }
                        Err(e) => {
                            tracing::warn!("解析插件清单 {:?} 失败: {}", manifest_path, e);
                        }
                    }
                }
            }
        }

        Ok(manifests)
    }

    pub fn parse_manifest(&self, path: &Path) -> Result<PluginManifest, PluginError> {
        let content = fs::read_to_string(path).map_err(|e| {
            PluginError::Other(format!("读取清单文件失败: {}", e))
        })?;

        PluginManifest::parse(&content).map_err(|e| {
            PluginError::Other(format!("清单解析失败 ({}): {}", path.display(), e))
        })
    }
}

impl Default for PluginScanner {
    fn default() -> Self {
        Self::new()
    }
}
