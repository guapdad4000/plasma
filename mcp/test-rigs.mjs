// Exercise the real stdio server and the native executable. No network required.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const tmp = mkdtempSync(join(tmpdir(), "plasma-mcp-rigs-"));
const child = spawn(process.execPath, ["mcp/plasma-mcp.mjs", "--cwd", root], {
  cwd: root, stdio: ["pipe", "pipe", "inherit"],
});
const reader = createInterface({ input: child.stdout });
const lines = reader[Symbol.asyncIterator]();
let id = 0;
async function ask(method, params = {}) {
  child.stdin.write(JSON.stringify({ jsonrpc: "2.0", id: ++id, method, params }) + "\n");
  const { value, done } = await lines.next();
  assert.ok(!done, "Unexpected end of MCP output");
  const reply = JSON.parse(value);
  assert.equal(reply.id, id);
  assert.equal(reply.error, undefined);
  return reply.result;
}
async function call(name, args, fail = false) {
  const result = await ask("tools/call", { name, arguments: args });
  const payload = JSON.parse(result.content[0].text);
  assert.equal(Boolean(result.isError), fail, JSON.stringify(payload).slice(0, 450));
  return payload;
}
try {
  const guide = "plasma://joint-shape";
  assert.ok((await ask("initialize")).instructions.includes(guide));
  const { tools } = await ask("tools/list");
  assert.ok(tools.find(t => t.name === "plasma_scene").inputSchema.properties.action.enum.includes("support"));
  const { resources } = await ask("resources/list");
  const catalog = await call("plasma_catalog", {});
  assert.deepEqual(catalog.guides, resources.map(r => r.uri));
  for (const { uri } of resources) {
    const { contents } = await ask("resources/read", { uri });
    assert.ok(contents[0].text.length > 250);
    if (uri === guide) assert.equal(contents[0].text, readFileSync(join(root, "JOINT-SHAPE.md"), "utf8"));
  }
  const scenePath = "Examples/Mannequin.p4";
  const sceneSource = readFileSync(join(root, scenePath), "utf8");
  const before = await call("plasma_inspect", { sceneSource });
  assert.equal(before.joints.actors[0].mode, "linear");
  const outputPath = join(tmp, "shape.p4");
  await call("plasma_scene", { action: "support", outputPath }, true);
  await call("plasma_scene", { action: "support", scenePath, outputPath });
  const copy = readFileSync(outputPath, "utf8");
  await call("plasma_scene", { action: "support", scenePath, outputPath }, true);
  assert.equal(readFileSync(outputPath, "utf8"), copy);
  assert.equal(readFileSync(join(root, scenePath), "utf8"), sceneSource);
  const after = await call("plasma_inspect", { scenePath: outputPath });
  assert.equal(after.joints.invalid, 0);
  assert.equal(after.joints.actors[0].mode, "shape");
  assert.equal(after.joints.actors[0].chain, before.joints.actors[0].chain);
  const exported = await call("plasma_export", {
    target: "bones_rig4", scenePath: outputPath, outputPath: join(tmp, "bones.rig4"),
  });
  assert.deepEqual(exported.joints, after.joints);
  assert.ok(statSync(exported.outputPath).size > 50);
  await call("plasma_export", {
    target: "bones_rig4", sceneSource: "bad scene", outputPath: join(tmp, "bad.rig4"),
  }, true);
  console.log("PASS MCP rig instructions, resources, audit, copy protection and export");
} finally {
  child.stdin.end();
  reader.close();
  rmSync(tmp, { recursive: true, force: true });
}
