//! 配置面板 UI 组件
//!
//! 本模块提供插件配置面板，用于显示和管理已加载插件的启用/禁用状态。

use eframe::egui;

use pajo_core::{Config, PluginManifest, PluginSystem};

pub struct ConfigPanel {
    is_open: bool,
    config: Config,
}

impl ConfigPanel {
    pub fn new() -> Self {
        Self {
            is_open: false,
            config: Config::load().unwrap_or_default(),
        }
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    pub fn show(&mut self, ctx: &egui::Context, plugin_system: &mut PluginSystem) {
        if !self.is_open {
            return;
        }

        let mut is_open = self.is_open;
        egui::Window::new("插件配置")
            .open(&mut is_open)
            .show(ctx, |ui| {
                self.render_content(ui, plugin_system);
            });
        self.is_open = is_open;
    }

    fn render_content(&mut self, ui: &mut egui::Ui, plugin_system: &mut PluginSystem) {
        ui.heading("已加载插件");
        ui.separator();

        let plugins = plugin_system.plugins_metadata();

        if plugins.is_empty() {
            ui.label("没有已加载的插件");
        } else {
            for manifest in plugins {
                self.render_plugin_item(ui, manifest);
            }
        }

        ui.separator();

        if ui.button("保存配置").clicked() {
            if let Err(e) = self.config.save() {
                tracing::error!("保存配置失败: {}", e);
            }
        }
    }

    fn render_plugin_item(&mut self, ui: &mut egui::Ui, manifest: &PluginManifest) {
        let plugin_id = manifest.plugin.id.as_str();
        let is_enabled = self.config.is_plugin_enabled(plugin_id);

        ui.horizontal(|ui| {
            let mut enabled = is_enabled;
            if ui.checkbox(&mut enabled, "").clicked() {
                self.config.set_plugin_enabled(plugin_id.to_string(), enabled);
            }

            ui.label(format!(
                "{} v{}",
                manifest.plugin.name, manifest.plugin.version
            ));

            if let Some(desc) = &manifest.plugin.description {
                ui.label(format!(" - {}", desc));
            }
        });
    }
}

impl Default for ConfigPanel {
    fn default() -> Self {
        Self::new()
    }
}
