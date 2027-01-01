// The editor's side of the extension API, version 0.6 (wit/since_v0.6.0 in zed_extension_api).
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { WASIShim } from "@bytecodealliance/preview2-shim/instantiation";

const here = path.dirname(fileURLToPath(import.meta.url));

/**
 * Turns the WebAssembly module into a component, as Zed does, and starts it.
 * `workDir` is the extension's own directory, the only one that it can see.
 */
export async function loadExtension({ wasm, workDir, buildDir, settings, offline = false }) {
  const jco = (...args) => execFileSync(path.join(here, "node_modules/.bin/jco"), args, { stdio: ["ignore", "ignore", "inherit"] });
  const script = path.join(buildDir, "extension.js");
  if (!fs.existsSync(script)) {
    const component = path.join(buildDir, "extension.component.wasm");
    jco("new", wasm, "--wasi-reactor", "--output", component);
    jco("transpile", component, "--out-dir", buildDir, "--name", "extension", "--instantiation", "sync", "--no-typescript");
    fs.writeFileSync(path.join(buildDir, "package.json"), '{"type": "module"}');
  }

  const names = [];
  const status = [];
  const npm = (...args) => execFileSync("npm", args, { cwd: workDir, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
  const zed = {
    currentPlatform: () => [{ darwin: "mac", win32: "windows" }[process.platform] ?? "linux", process.arch === "arm64" ? "aarch64" : "x8664"],
    nodeBinaryPath: () => process.execPath,
    npmPackageLatestVersion: (name) => {
      if (offline) throw "offline";
      return npm("view", name, "version").trim();
    },
    npmPackageInstalledVersion: (name) => {
      const manifest = path.join(workDir, "node_modules", name, "package.json");
      return fs.existsSync(manifest) ? JSON.parse(fs.readFileSync(manifest, "utf8")).version : undefined;
    },
    npmInstallPackage: (name, version) => void npm("install", "--no-audit", "--no-fund", `${name}@${version}`),
    getSettings: (location, category, key) => {
      if (category !== "lsp" || key !== "likec4-language-server" || location?.worktreeId !== 1n) throw new Error(`unexpected settings: ${category}.${key}`);
      return JSON.stringify(settings);
    },
    setLanguageServerInstallationStatus: (_name, { tag }) => void status.push(tag),
  };
  for (const [name, call] of Object.entries(zed)) zed[name] = (...args) => (names.push(name), call(...args));

  class Worktree {
    id = () => 1n;
  }
  const { instantiate } = await import(pathToFileURL(script).href);
  const extension = instantiate(
    (file) => new WebAssembly.Module(fs.readFileSync(path.join(buildDir, file))),
    {
      ...new WASIShim({ sandbox: { preopens: { [workDir]: workDir, ".": workDir }, env: { PWD: workDir } } }).getImportObject(),
      worktree: { default: Worktree },
      project: { default: class {} },
      "key-value-store": { default: class {} },
      "get-settings": { default: zed.getSettings },
      "set-language-server-installation-status": { default: zed.setLanguageServerInstallationStatus },
      "zed:extension/nodejs": zed,
      "zed:extension/platform": zed,
    },
  );
  extension.initExtension();
  return { extension, worktree: new Worktree(), calls: { names, status, available: Object.keys(zed) } };
}
