//! 插件动态加载器
//!
//! 本模块提供了基于 libloading 的动态插件加载功能。

use libloading::{Library, Symbol};
use std::ffi::c_void;
use std::path::{Path, PathBuf};

use crate::core::PluginError;
use crate::plugin::Plugin;

/// FFI-safe 的插件指针表示
///
/// `Box<dyn Plugin>` 是一个 fat pointer（16字节），不能直接通过 FFI 传递。
/// 这个结构体将 fat pointer 拆分为两个 thin pointer，可以安全地通过 FFI 传递。
#[repr(C)]
pub struct PluginPtr {
    pub data: *mut c_void,
    pub vtable: *mut c_void,
}

impl PluginPtr {
    /// 将 PluginPtr 转换为 Box<dyn Plugin>
    ///
    /// # Safety
    /// 调用者必须确保：
    /// 1. `self.data` 是由有效的 `Box<dyn Plugin>` 转换而来的数据指针
    /// 2. `self.vtable` 是对应的 vtable 指针，且指向的 vtable 仍然有效（DLL 未被卸载）
    /// 3. 这个 PluginPtr 只能被转换一次（避免双重释放）
    ///
    /// # 实现说明
    /// 由于 Rust stable 版没有提供安全的 trait object 重建 API（`std::raw::TraitObject`
    /// 已移除，`std::ptr::DynMetadata` 不稳定），我们使用 `std::mem::transmute` 进行
    /// 底层转换。这是当前 Rust stable 下处理跨 FFI 传递 trait object 的标准做法。
    pub unsafe fn to_box(self) -> Box<dyn Plugin> {
        debug_assert!(!self.data.is_null(), "PluginPtr.data is null");
        debug_assert!(!self.vtable.is_null(), "PluginPtr.vtable is null");
        std::mem::transmute::<(*mut c_void, *mut c_void), Box<dyn Plugin>>(
            (self.data, self.vtable),
        )
    }

    /// 将 Box<dyn Plugin> 转换为 PluginPtr
    ///
    /// # Safety
    /// 这个函数会消耗 Box，调用者不应该再使用原来的 Box。
    /// 返回的 PluginPtr 必须且只能被转换回 Box 一次。
    pub unsafe fn from_box(plugin: Box<dyn Plugin>) -> Self {
        let (data, vtable): (*mut c_void, *mut c_void) = std::mem::transmute(plugin);
        debug_assert!(!data.is_null(), "Box<dyn Plugin> data pointer is null");
        debug_assert!(!vtable.is_null(), "Box<dyn Plugin> vtable pointer is null");
        Self { data, vtable }
    }
}

/// 插件加载结果，包含插件实例和对应的库句柄
pub struct LoadedPlugin {
    pub plugin: Box<dyn Plugin>,
    pub lib: Library,
}

pub struct PluginLoader {
    search_dirs: Vec<PathBuf>,
}

impl PluginLoader {
    pub fn new() -> Self {
        Self {
            search_dirs: Self::default_search_dirs(),
        }
    }

    fn default_search_dirs() -> Vec<PathBuf> {
        let mut dirs = Vec::new();

        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                // 生产环境：exe 同级目录下的 plugins 文件夹
                dirs.push(exe_dir.join("plugins"));

                // 开发环境：从 target/debug/deps 或 target/release/deps 向上两级到 target/{profile}
                // 然后查找 plugins 目录或 deps 目录本身
                if exe_dir.file_name().map_or(false, |n| n == "deps") {
                    if let Some(target_dir) = exe_dir.parent() {
                        dirs.push(target_dir.join("plugins"));
                        // 也搜索 deps 目录本身（开发时插件DLL可能在这里）
                        dirs.push(exe_dir.to_path_buf());
                    }
                }
            }
        }

        if let Some(data_dir) = dirs::data_local_dir() {
            dirs.push(data_dir.join("Pajo").join("plugins"));
        }

        dirs
    }

    pub fn scan_plugins(&self) -> Vec<PathBuf> {
        let mut plugins = Vec::new();

        for dir in &self.search_dirs {
            if dir.is_dir() {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if Self::is_plugin_lib(&path) {
                            plugins.push(path);
                        }
                    }
                }
            }
        }

        plugins
    }

    fn is_plugin_lib(path: &Path) -> bool {
        match path.extension().and_then(|e| e.to_str()) {
            Some("dll") | Some("so") | Some("dylib") => true,
            _ => false,
        }
    }

    pub unsafe fn load_plugin(&self, path: &Path) -> Result<LoadedPlugin, PluginError> {
        let lib = Library::new(path)
            .map_err(|e| PluginError::LoadFailed(format!("failed to load {}: {}", path.display(), e)))?;

        type CreatePluginFn = unsafe extern "C" fn() -> PluginPtr;
        let create_fn: Symbol<CreatePluginFn> = lib
            .get(b"create_plugin")
            .map_err(|e| PluginError::SymbolNotFound(format!(
                "{} is not a Pajo plugin: create_plugin symbol not found: {}",
                path.display(),
                e
            )))?;

        let plugin_ptr = create_fn();

        if plugin_ptr.data.is_null() {
            return Err(PluginError::CreateFailed("create_plugin returned null pointer".into()));
        }

        let plugin = unsafe { plugin_ptr.to_box() };
        let plugin_id = plugin.id().clone();

        tracing::info!("Loaded plugin: {} from {}", plugin_id, path.display());

        Ok(LoadedPlugin { plugin, lib })
    }
}

impl Default for PluginLoader {
    fn default() -> Self {
        Self::new()
    }
}