const existingConfig = window.__AGENTODO_CONFIG__ || {};

async function readTauriConfig() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) {
    return null;
  }

  try {
    const config = await invoke("backend_config");
    return {
      ...config,
      runtime: config.runtime || "tauri",
    };
  } catch (error) {
    console.warn("Unable to load Tauri runtime config", error);
    return {
      runtime: "tauri",
    };
  }
}

window.__AGENTODO_CONFIG_READY__ = (async () => {
  window.__AGENTODO_CONFIG__ = {
    ...existingConfig,
    ...(await readTauriConfig()),
  };

  return window.__AGENTODO_CONFIG__;
})();
