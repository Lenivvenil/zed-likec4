// A small LSP client over stdio.
import { spawn } from "node:child_process";
import { pathToFileURL } from "node:url";

const TIMEOUT = 60_000;

export async function startServer({ command, args, env }, directory) {
  const child = spawn(command, args, { cwd: directory, env: { ...process.env, ...Object.fromEntries(env) }, stdio: ["pipe", "pipe", "pipe"] });
  let stderr = "";
  child.stderr.on("data", (data) => (stderr += data));

  const replies = new Map();
  const published = new Map(); // uri -> { version, diagnostics }
  const waiting = new Set();
  let nextId = 1;
  const send = (message) => {
    const body = JSON.stringify({ jsonrpc: "2.0", ...message });
    child.stdin.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
  };
  const within = (what, register) =>
    new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error(`no ${what} in ${TIMEOUT / 1000} s\n${stderr}`)), TIMEOUT);
      child.once("exit", (code) => reject(new Error(`the server exited with ${code}\n${stderr}`)));
      register((value) => (clearTimeout(timer), resolve(value)), (error) => (clearTimeout(timer), reject(error)));
    });
  const request = (method, params) =>
    within(`answer to ${method}`, (resolve, reject) => {
      const id = nextId++;
      replies.set(id, ({ result, error }) => (error ? reject(new Error(`${method}: ${error.message}`)) : resolve(result)));
      send({ id, method, params });
    });

  function receive(message) {
    if (message.id !== undefined && !message.method) {
      replies.get(message.id)?.(message);
      replies.delete(message.id);
    } else if (message.method === "textDocument/publishDiagnostics") {
      published.set(message.params.uri, message.params);
      for (const check of waiting) check();
    } else if (message.id !== undefined) {
      // Requests of the server: configuration has one answer per item, the rest needs none.
      send({ id: message.id, result: message.method === "workspace/configuration" ? message.params.items.map(() => null) : null });
    }
  }
  let buffer = Buffer.alloc(0);
  child.stdout.on("data", (data) => {
    buffer = Buffer.concat([buffer, data]);
    for (;;) {
      const end = buffer.indexOf("\r\n\r\n");
      const length = end < 0 ? 0 : Number(buffer.subarray(0, end).toString().match(/Content-Length: (\d+)/i)[1]);
      if (end < 0 || buffer.length < end + 4 + length) return;
      receive(JSON.parse(buffer.subarray(end + 4, end + 4 + length)));
      buffer = buffer.subarray(end + 4 + length);
    }
  });

  let version = 0;
  const diagnostics = (uri) =>
    within("diagnostics", (resolve) => {
      const check = () => {
        const last = published.get(uri);
        if (!last || (last.version ?? version) < version) return;
        waiting.delete(check);
        resolve(last.diagnostics);
      };
      waiting.add(check);
      check();
    });

  const rootUri = pathToFileURL(directory).href;
  await request("initialize", {
    processId: process.pid,
    rootUri,
    workspaceFolders: [{ uri: rootUri, name: "project" }],
    capabilities: { textDocument: { publishDiagnostics: { versionSupport: true } }, workspace: { configuration: true, workspaceFolders: true } },
  });
  send({ method: "initialized", params: {} });

  return {
    request,
    diagnostics,
    async open(uri, text) {
      send({ method: "textDocument/didOpen", params: { textDocument: { uri, languageId: "likec4", version: ++version, text } } });
    },
    async change(uri, text) {
      published.delete(uri);
      send({ method: "textDocument/didChange", params: { textDocument: { uri, version: ++version }, contentChanges: [{ text }] } });
      return diagnostics(uri);
    },
    stop: () => child.removeAllListeners("exit").kill(),
  };
}
