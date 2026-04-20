//! 插件清单定义
//!
//! 本模块定义了插件清单的结构，用于描述插件的元信息和功能接口。

use crate::core::PluginId;

#[derive(Clone, Debug)]
pub struct PluginManifest {
    pub plugin: PluginMeta,
    pub file_formats: Vec<FileFormatSpec>,
}

#[derive(Clone, Debug)]
pub struct PluginMeta {
    pub id: PluginId,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug)]
pub struct FileFormatSpec {
    pub name: String,
    pub extensions: Vec<String>,
    pub mime_type: Option<String>,
}

impl PluginManifest {
    pub fn parse(content: &str) -> Result<Self, String> {
        Self::from_xml(content)
    }

    fn from_xml(content: &str) -> Result<Self, String> {
        let mut plugin_meta = PluginMeta {
            id: PluginId::new("unknown"),
            name: String::new(),
            version: String::new(),
            description: None,
        };
        let mut file_formats = Vec::new();

        let mut current_tag = String::new();
        let mut in_extensions = false;
        let mut current_format: Option<FileFormatSpec> = None;

        for line in content.lines() {
            let line = line.trim();

            if line.starts_with("<plugin>") {
                current_tag = "plugin".to_string();
            } else if line.starts_with("</plugin>") {
                current_tag.clear();
            } else if line.starts_with("<enabled>") {
                current_tag = "enabled".to_string();
            } else if line.starts_with("</enabled>") {
                current_tag.clear();
            } else if line.starts_with("<extensions>") {
                in_extensions = true;
            } else if line.starts_with("</extensions>") {
                in_extensions = false;
            } else if line.starts_with("<file_formats>") {
                current_tag = "file_formats".to_string();
            } else if line.starts_with("</file_formats>") {
                current_tag.clear();
            } else if line.starts_with("<format>") {
                current_format = Some(FileFormatSpec {
                    name: String::new(),
                    extensions: Vec::new(),
                    mime_type: None,
                });
            } else if line.starts_with("</format>") {
                if let Some(fmt) = current_format.take() {
                    file_formats.push(fmt);
                }
            } else if line.starts_with("<id>") && current_tag == "plugin" {
                let id = line.trim_start_matches("<id>").trim_end_matches("</id>");
                plugin_meta.id = PluginId::new(id);
            } else if line.starts_with("<name>") && current_tag == "plugin" {
                plugin_meta.name = line.trim_start_matches("<name>").trim_end_matches("</name>").to_string();
            } else if line.starts_with("<version>") && current_tag == "plugin" {
                plugin_meta.version = line.trim_start_matches("<version>").trim_end_matches("</version>").to_string();
            } else if line.starts_with("<description>") && current_tag == "plugin" {
                let desc = line.trim_start_matches("<description>").trim_end_matches("</description>");
                if !desc.is_empty() {
                    plugin_meta.description = Some(desc.to_string());
                }
            } else if line.starts_with("<name>") && current_tag == "file_formats" {
                if let Some(ref mut fmt) = current_format {
                    fmt.name = line.trim_start_matches("<name>").trim_end_matches("</name>").to_string();
                }
            } else if line.starts_with("<mime_type>") && current_tag == "file_formats" {
                if let Some(ref mut fmt) = current_format {
                    let mime = line.trim_start_matches("<mime_type>").trim_end_matches("</mime_type>");
                    if !mime.is_empty() {
                        fmt.mime_type = Some(mime.to_string());
                    }
                }
            } else if line.starts_with("<item>") && in_extensions {
                if let Some(ref mut fmt) = current_format {
                    let ext = line.trim_start_matches("<item>").trim_end_matches("</item>");
                    fmt.extensions.push(ext.to_string());
                }
            }
        }

        Ok(PluginManifest {
            plugin: plugin_meta,
            file_formats,
        })
    }

    pub fn to_xml(&self) -> String {
        let mut xml = String::new();
        xml.push_str(r#"<?xml version="1.0" encoding="UTF-8"?>"#);
        xml.push_str("\n<PluginManifest>\n");

        xml.push_str("  <plugin>\n");
        xml.push_str(&format!("    <id>{}</id>\n", self.plugin.id));
        xml.push_str(&format!("    <name>{}</name>\n", escape_xml(&self.plugin.name)));
        xml.push_str(&format!("    <version>{}</version>\n", self.plugin.version));
        if let Some(ref desc) = self.plugin.description {
            xml.push_str(&format!("    <description>{}</description>\n", escape_xml(desc)));
        }
        xml.push_str("  </plugin>\n");

        xml.push_str("  <file_formats>\n");
        for fmt in &self.file_formats {
            xml.push_str("    <format>\n");
            xml.push_str(&format!("      <name>{}</name>\n", escape_xml(&fmt.name)));
            xml.push_str("      <extensions>\n");
            for ext in &fmt.extensions {
                xml.push_str(&format!("        <item>{}</item>\n", escape_xml(ext)));
            }
            xml.push_str("      </extensions>\n");
            if let Some(ref mime) = fmt.mime_type {
                xml.push_str(&format!("      <mime_type>{}</mime_type>\n", escape_xml(mime)));
            }
            xml.push_str("    </format>\n");
        }
        xml.push_str("  </file_formats>\n");

        xml.push_str("</PluginManifest>\n");
        xml
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

impl std::fmt::Display for PluginManifest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} v{} ({})",
            self.plugin.name, self.plugin.version, self.plugin.id
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_manifest() {
        let xml_content = r#"<?xml version="1.0" encoding="UTF-8"?>
<PluginManifest>
  <plugin>
    <id>pajo.markdown</id>
    <name>Markdown Parser</name>
    <version>0.1.0</version>
    <description>提供 Markdown 支持</description>
  </plugin>
  <file_formats>
    <format>
      <name>Markdown Document</name>
      <extensions>
        <item>md</item>
        <item>markdown</item>
      </extensions>
      <mime_type>text/markdown</mime_type>
    </format>
  </file_formats>
</PluginManifest>"#;

        let manifest = PluginManifest::parse(xml_content).unwrap();
        assert_eq!(manifest.plugin.name, "Markdown Parser");
        assert_eq!(manifest.plugin.version, "0.1.0");
        assert_eq!(manifest.file_formats.len(), 1);
        assert_eq!(manifest.file_formats[0].extensions, vec!["md", "markdown"]);
    }
}