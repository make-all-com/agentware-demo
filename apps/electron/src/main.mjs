import { app, BrowserWindow } from "electron";
import { spawn } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const sharedUi = path.resolve(__dirname, "..", "..", "shared-web", "index.html");
let backendProcess;
const baseUrl = process.env.AGENTODO_BASE_URL || "http://127.0.0.1:7331";

function resolveBackendServeArgs() {
  try {
    const url = new URL(baseUrl);
    return ["serve", "--host", url.hostname, "--port", url.port || "7331"];
  } catch {
    return ["serve"];
  }
}

function resolveBackendCommand() {
  const serveArgs = resolveBackendServeArgs();

  if (process.env.AGENTODO_NO_SPAWN === "1") {
    return null;
  }

  if (process.env.AGENTODO_BIN) {
    return { command: process.env.AGENTODO_BIN, args: serveArgs };
  }

  if (!app.isPackaged) {
    return {
      command: "cargo",
      args: ["run", "-p", "agentodo-app", "--", ...serveArgs],
    };
  }

  return null;
}

function startBackend() {
  const resolved = resolveBackendCommand();
  if (!resolved) {
    return;
  }
  const dataFile =
    process.env.AGENTODO_DATA_FILE || path.join(app.getPath("userData"), "todos.json");

  backendProcess = spawn(resolved.command, resolved.args, {
    cwd: path.resolve(__dirname, "..", "..", ".."),
    env: {
      ...process.env,
      AGENTODO_BASE_URL: baseUrl,
      AGENTODO_DATA_FILE: dataFile,
      RUST_LOG: process.env.RUST_LOG || "agentodo_app=info",
    },
    stdio: "inherit",
  });

  backendProcess.on("exit", (code) => {
    if (code !== 0 && code !== null) {
      console.error(`Agent To Do backend exited with code ${code}`);
    }
  });
}

function createWindow() {
  const window = new BrowserWindow({
    width: 1260,
    height: 860,
    minWidth: 980,
    minHeight: 720,
    backgroundColor: "#f4efe5",
    webPreferences: {
      preload: path.resolve(__dirname, "preload.cjs"),
      contextIsolation: true,
      sandbox: false,
    },
  });

  window.loadFile(sharedUi);
}

app.whenReady().then(() => {
  startBackend();
  createWindow();

  app.on("activate", () => {
    if (BrowserWindow.getAllWindows().length === 0) {
      createWindow();
    }
  });
});

app.on("window-all-closed", () => {
  if (process.platform !== "darwin") {
    app.quit();
  }
});

app.on("before-quit", () => {
  if (backendProcess && !backendProcess.killed) {
    backendProcess.kill();
  }
});
