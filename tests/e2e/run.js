// End-to-end test: load the built extension the way Zed does, start the language server that it
// installs, and edit a LikeC4 file with it.
//
// Zed itself needs a screen, so this script takes its place. It implements the part of the extension
// API that the extension calls (zed.js) with the real npm, and talks to the language server as an
// editor would. The queries run on the grammar commit that extension.toml pins.
//
// Usage: npm test    after: cargo build --release --target wasm32-wasip1
// Needs a network, git and a C compiler. Writes only into a temp directory; KEEP=1 keeps it.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { loadExtension } from "./zed.js";
import { startServer } from "./lsp.js";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.join(here, "../..");
const wasm = process.argv[2] ?? path.join(root, "target/wasm32-wasip1/release/zed_likec4.wasm");
const temp = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), "zed-likec4-")));
const dir = (name) => {
  fs.mkdirSync(path.join(temp, name));
  return path.join(temp, name);
};
const step = (text) => console.log(`  ok   ${text}`);

const SERVER = "likec4-language-server";
const SHOP = `specification {
  element system
}
model {
  shop = system 'Shop'
  payments = system 'Payments'
  shop -> payments 'charges'
}
views {
  view index {
    include *
  }
}
`;

async function languageServer() {
  console.log("language server");
  const settings = { settings: { a: 1 }, initialization_options: { b: 2 } };
  const { extension, worktree, calls } = await loadExtension({ wasm, workDir: dir("extension"), buildDir: dir("build"), settings });

  const command = extension.languageServerCommand(SERVER, worktree);
  assert.equal(command.command, process.execPath);
  assert.ok(fs.existsSync(command.args[0]), `${command.args[0]} does not exist`);
  assert.deepEqual(calls.status, ["checking-for-update", "downloading"]);
  step("the extension installs @likec4/lsp from npm and returns a command");

  extension.languageServerCommand(SERVER, worktree);
  assert.equal(calls.names.filter((name) => name === "npmInstallPackage").length, 1);
  step("a second start does not install it again");

  // A new session, as after a restart of the editor, finds the server on disk.
  const next = await loadExtension({ wasm, workDir: path.join(temp, "extension"), buildDir: path.join(temp, "build"), settings });
  assert.deepEqual(next.extension.languageServerCommand(SERVER, next.worktree), command);
  assert.ok(next.calls.names.includes("npmPackageInstalledVersion"));
  assert.ok(!next.calls.names.includes("npmInstallPackage"));
  step("neither does a new session");

  const offline = (workDir) => loadExtension({ wasm, workDir, buildDir: path.join(temp, "build"), settings, offline: true });
  const installed = await offline(path.join(temp, "extension"));
  assert.deepEqual(installed.extension.languageServerCommand(SERVER, installed.worktree), command);
  const empty = await offline(dir("empty"));
  assert.throws(() => empty.extension.languageServerCommand(SERVER, empty.worktree), /offline/);
  step("offline the installed server starts, and without one the error is shown");

  assert.deepEqual(JSON.parse(extension.languageServerWorkspaceConfiguration(SERVER, worktree)), settings.settings);
  assert.deepEqual(JSON.parse(extension.languageServerInitializationOptions(SERVER, worktree)), settings.initialization_options);
  step("settings from Zed reach the server");

  const missing = calls.available.filter((name) => ![...calls.names, ...next.calls.names].includes(name));
  assert.deepEqual(missing, []);
  step(`every function of Zed that the extension uses was called (${calls.available.length})`);

  const project = dir("project");
  const file = path.join(project, "shop.c4");
  fs.writeFileSync(file, SHOP);
  const uri = pathToFileURL(file).href;
  const server = await startServer(command, project);
  try {
    await server.open(uri, SHOP);
    assert.deepEqual(await server.diagnostics(uri), []);
    step("the server starts and accepts a correct file");

    const broken = SHOP.replace("shop -> payments", "shop -> paymnts");
    const [error] = await server.change(uri, broken);
    assert.match(error.message, /paymnts/);
    assert.equal(error.range.start.line, 6);
    step("a wrong name is reported on its line");
    assert.deepEqual(await server.change(uri, SHOP), []);

    const definition = [await server.request("textDocument/definition", {
      textDocument: { uri },
      position: { line: 6, character: SHOP.split("\n")[6].indexOf("payments") + 1 },
    })].flat();
    assert.equal((definition[0].targetSelectionRange ?? definition[0].range).start.line, 5);
    step("go to definition finds the element");

    const completion = await server.request("textDocument/completion", { textDocument: { uri }, position: { line: 6, character: 0 } });
    const items = completion.items ?? completion;
    assert.ok(items.some((item) => item.label === "shop"), items.map((item) => item.label).join());
    const labels = extension.labelsForCompletions(SERVER, items.map(zedCompletion));
    const keyword = labels[items.findIndex((item) => item.label === "element")];
    assert.deepEqual(keyword?.spans, [{ tag: "literal", val: { text: "element", highlightName: "keyword" } }]);
    step("the server completes a known element, and the extension highlights a keyword");

    const [symbol] = extension.labelsForSymbols(SERVER, [{ kind: { tag: "class" }, name: "shop" }]);
    assert.equal(symbol.spans[0].val.highlightName, "type.class");
    step("the extension labels a symbol");
  } finally {
    server.stop();
  }
}

/** LSP numbers the kinds, the extension API names them. */
function zedCompletion({ label, kind }) {
  const kinds = "text method function constructor field variable class interface module property unit value enum keyword snippet color file reference folder enum-member constant struct event operator type-parameter".split(" ");
  return { label, kind: kind && { tag: kinds[kind - 1] } };
}

function queries() {
  console.log("queries");
  const manifest = fs.readFileSync(path.join(root, "extension.toml"), "utf8");
  const [, repository, rev] = manifest.match(/\[grammars\.likec4\]\s+repository = "(.+)"\s+rev = "(.+)"/);
  const grammar = dir("grammar");
  const git = (...args) => execFileSync("git", ["-C", grammar, ...args]);
  git("init", "--quiet");
  git("fetch", "--quiet", "--depth=1", repository, rev);
  git("-c", "advice.detachedHead=false", "checkout", "--quiet", "FETCH_HEAD");

  const sample = path.join(temp, "sample.c4");
  fs.writeFileSync(sample, SHOP);
  const query = (file) =>
    execFileSync(path.join(here, "node_modules/.bin/tree-sitter"), ["query", "--captures", path.join(root, "languages/likec4", file), sample], {
      cwd: grammar,
      encoding: "utf8",
      env: { ...process.env, XDG_CACHE_HOME: path.join(temp, "cache") },
      stdio: ["ignore", "pipe", "pipe"],
    });
  // An unknown node name makes the whole query file invalid, and Zed then highlights nothing.
  const files = fs.readdirSync(path.join(root, "languages/likec4")).filter((file) => file.endsWith(".scm"));
  for (const file of files) query(file);
  step(`${files.join(", ")} fit the grammar at ${rev.slice(0, 7)}`);

  const captures = [...query("highlights.scm").matchAll(/capture: \d+ - ([\w.]+), start: \((\d+), \d+\), end: \(\d+, \d+\), text: `(.*?)`/g)];
  const highlight = (line, text) => captures.filter(([, , row, found]) => Number(row) === line && found === text).map(([, name]) => name);
  for (const [line, text, name] of [
    [0, "specification", "keyword"],
    [4, "'Shop'", "string"],
    [6, "->", "operator"],
    [9, "view", "keyword"],
  ]) {
    assert.ok(highlight(line, text).includes(name), `${text} in line ${line + 1}: ${highlight(line, text)}`);
  }
  step("keywords, strings and arrows are highlighted");

  const outline = query("outline.scm");
  for (const name of ["shop", "payments", "index"]) assert.match(outline, new RegExp(`name, .*text: \`${name}\``));
  step("elements and views are in the outline");
}

try {
  queries();
  await languageServer();
  console.log("All passed.");
} finally {
  if (process.env.KEEP) console.log(`kept: ${temp}`);
  else fs.rmSync(temp, { recursive: true, force: true });
}
