use anyhow::Result;
use std::path::Path;
use wasmtime::AsContextMut;

/// WASM plugin runtime using Wasmtime
pub struct PluginRuntime {
    engine: wasmtime::Engine,
    plugins: Vec<PluginInstance>,
}

/// A loaded plugin instance
struct PluginInstance {
    name: String,
    version: String,
    store: wasmtime::Store<()>,
}

impl PluginRuntime {
    /// Create a new plugin runtime
    pub fn new() -> Result<Self> {
        let engine = wasmtime::Engine::default();
        Ok(Self {
            engine,
            plugins: Vec::new(),
        })
    }

    /// Load a plugin from a WASM file
    pub fn load_plugin(&mut self, path: &Path) -> Result<()> {
        let module = wasmtime::Module::from_file(&self.engine, path)?;

        let mut store = wasmtime::Store::new(&self.engine, ());
        let instance = wasmtime::Instance::new(&mut store, &module, &[])?;

        // Get plugin name and version
        let name = self.get_plugin_name(&instance, &mut store)?;
        let version = self.get_plugin_version(&instance, &mut store)?;

        tracing::info!("Loaded plugin: {} v{}", name, version);

        self.plugins.push(PluginInstance {
            name,
            version,
            store,
        });

        Ok(())
    }

    /// Get plugin name from WASM instance
    fn get_plugin_name(
        &self,
        instance: &wasmtime::Instance,
        store: &mut wasmtime::Store<()>,
    ) -> Result<String> {
        let name_func = instance.get_typed_func::<(), i32>(store.as_context_mut(), "plugin_name")?;
        let name_ptr = name_func.call(store.as_context_mut(), ())?;
        // TODO: Read string from WASM memory
        Ok(format!("plugin_{}", name_ptr))
    }

    /// Get plugin version from WASM instance
    fn get_plugin_version(
        &self,
        instance: &wasmtime::Instance,
        store: &mut wasmtime::Store<()>,
    ) -> Result<String> {
        let version_func =
            instance.get_typed_func::<(), i32>(store.as_context_mut(), "plugin_version")?;
        let version_ptr = version_func.call(store.as_context_mut(), ())?;
        // TODO: Read string from WASM memory
        Ok(format!("0.1.{}", version_ptr))
    }

    /// Call a plugin function
    pub fn call_plugin(&self, _name: &str, _function: &str) -> Result<()> {
        // TODO: Implement plugin function calls
        Ok(())
    }

    /// Get list of loaded plugins
    pub fn plugins(&self) -> Vec<(&str, &str)> {
        self.plugins
            .iter()
            .map(|p| (p.name.as_str(), p.version.as_str()))
            .collect()
    }
}

impl Default for PluginRuntime {
    fn default() -> Self {
        Self::new().expect("Failed to create plugin runtime")
    }
}
