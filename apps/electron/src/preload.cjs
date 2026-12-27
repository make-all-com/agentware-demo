const { contextBridge } = require("electron");

contextBridge.exposeInMainWorld("agentodoDesktop", {
  baseUrl: process.env.AGENTODO_BASE_URL || "http://127.0.0.1:7331",
  runtime: "electron",
});
