#!/usr/bin/env node
/**
 * Plasma 1.0 MCP Server (zero-dependency Node.js ESM over stdio)
 * Wraps the native Blood 'plasma' CLI for AI coding agents (Claude, Cursor, etc.).
 *
 * Binary resolution order:
 *   1. --plasma-bin <path>
 *   2. PLASMA_BIN environment variable
 *   3. <repo>/Engine/bin/plasma
 *   4. 'plasma' on PATH
 */
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import readline from "node:readline";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const REPO_ROOT = path.resolve(__dirname, "..");

function parseCliFlag(flag) {
  const idx = process.argv.indexOf(flag);
  return idx !== -1 && idx + 1 < process.argv.length ? process.argv[idx + 1] : null;
}

const PLASMA_CWD = parseCliFlag("--cwd") || process.env.PLASMA_CWD || REPO_ROOT;

function resolvePlasmaBin() {
  const explicit = parseCliFlag("--plasma-bin") || process.env.PLASMA_BIN;
  if (explicit) return explicit;
  const repoLocal = path.join(REPO_ROOT, "Engine", "bin", "plasma");
  if (fs.existsSync(repoLocal)) return repoLocal;
  return "plasma";
}

const PLASMA_BIN = resolvePlasmaBin();

function readPngDimensions(filePath) {
  try {
    const fd = fs.openSync(filePath, "r");
    const buf = Buffer.alloc(24);
    const n = fs.readSync(fd, buf, 0, 24, 0);
    fs.closeSync(fd);
    if (n === 24 && buf[0] === 0x89 && buf[1] === 0x50 && buf[2] === 0x4e && buf[3] === 0x47) {
      return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
    }
  } catch {
    // Non-PNG or unreadable
  }
  return null;
}

function runPlasma(args, timeoutMs = 120000) {
  return new Promise((resolve) => {
    const t0 = performance.now();
    const child = spawn(PLASMA_BIN, args, {
      cwd: PLASMA_CWD,
      stdio: ["ignore", "pipe", "pipe"],
    });
    let stdout = "";
    let stderr = "";
    let killed = false;
    const timer = setTimeout(() => {
      killed = true;
      child.kill("SIGKILL");
    }, timeoutMs);

    child.stdout.on("data", (d) => { stdout += d.toString("utf8"); });
    child.stderr.on("data", (d) => { stderr += d.toString("utf8"); });
    child.on("error", (err) => {
      clearTimeout(timer);
      resolve({
        ok: false,
        exitCode: -1,
        elapsedMs: Math.round((performance.now() - t0) * 100) / 100,
        command: [PLASMA_BIN, ...args].join(" "),
        stdout,
        stderr: `Failed to spawn ${PLASMA_BIN}: ${err.message}. Build Plasma with './scripts/build' or set PLASMA_BIN.`,
      });
    });
    child.on("close", (code) => {
      clearTimeout(timer);
      resolve({
        ok: !killed && code === 0,
        exitCode: killed ? -1 : (code ?? -1),
        elapsedMs: Math.round((performance.now() - t0) * 100) / 100,
        command: [PLASMA_BIN, ...args].join(" "),
        stdout: stdout.trim(),
        stderr: killed ? `Timed out after ${timeoutMs} ms` : stderr.trim(),
      });
    });
  });
}

function materializeScene(scenePath, sceneSource) {
  if (scenePath) {
    return { resolvedPath: scenePath, tempDir: null };
  }
  if (typeof sceneSource === "string" && sceneSource.trim().length > 0) {
    const tempDir = fs.mkdtempSync(path.join(os.tmpdir(), "plasma-mcp-"));
    const resolvedPath = path.join(tempDir, "scene.p4");
    fs.writeFileSync(resolvedPath, sceneSource, "utf8");
    return { resolvedPath, tempDir };
  }
  return { resolvedPath: null, tempDir: null };
}

function cleanupTempDir(tempDir) {
  if (tempDir) {
    try { fs.rmSync(tempDir, { recursive: true, force: true }); } catch {}
  }
}

const TOOLS = [
  {
    name: "plasma_catalog",
    description: "List Plasma 1.0's 23 built-in 3D presets (with supported export formats and flags), scene commands, and example .p4 scenes in Examples/.",
    inputSchema: {
      type: "object",
      properties: {
        includeExamples: {
          type: "boolean",
          description: "Include .p4 scene files found in Examples/ (default: true).",
        },
      },
      additionalProperties: false,
    },
  },
  {
    name: "plasma_render",
    description: "Render a 3D still image via Plasma 1.0: either a built-in preset ('still'), or a .p4 scene file / inline .p4 source via 'snapshot' (real-time rasterizer), 'trace' (CPU path tracer), or 'cinema' (depth-of-field raytracer). Returns dimensions, file size, and wall time.",
    inputSchema: {
      type: "object",
      properties: {
        mode: {
          type: "string",
          enum: ["still", "snapshot", "trace", "cinema"],
          description: "Render mode: 'still' for built-in presets, 'snapshot' for fast real-time .p4 raster, 'trace' for .p4 path trace, 'cinema' for .p4 DoF raytrace.",
        },
        preset: {
          type: "string",
          description: "Built-in preset name (for mode='still'), e.g. 'knot', 'pinstripe', 'perfume', 'glass', 'strawberry', 'water'.",
        },
        scenePath: {
          type: "string",
          description: "Path to a .p4 scene file (for snapshot/trace/cinema), e.g. 'Examples/Pinstripe.p4'.",
        },
        sceneSource: {
          type: "string",
          description: "Inline PLASMA4 .p4 scene text (alternative to scenePath for snapshot/trace/cinema).",
        },
        outputPath: {
          type: "string",
          description: "Output image path (e.g. '/tmp/render.png'). Defaults to a file in the system temp dir.",
        },
        size: { type: "integer", minimum: 64, maximum: 4096, description: "Square image size in px (for 'still' and 'trace')." },
        width: { type: "integer", minimum: 64, maximum: 4096, description: "Image width in px (for 'cinema')." },
        height: { type: "integer", minimum: 64, maximum: 4096, description: "Image height in px (for 'cinema')." },
        spp: { type: "integer", minimum: 1, maximum: 256, description: "Samples per pixel (for 'still', 'trace', 'cinema')." },
        yaw: { type: "number", description: "Camera yaw in degrees (for 'still')." },
        pose: { type: "number", description: "Pose frame for 'pinstripe' preset (-1 rest, 0..31 walk loop)." },
        lens: { type: "string", description: "Camera lens for 'pinstripe' preset: full|bust|head|weave|case|grip." },
        label: { type: "string", description: "Bottle label text for 'perfume'/'marine' preset." },
        rough: { type: "number", description: "Surface roughness (for supported 'still' presets)." },
        aperture: { type: "number", description: "Depth-of-field aperture (for 'cinema' or supported 'still' presets)." },
        focus: { type: "number", description: "Focus plane offset (for 'cinema')." },
        ui: { type: "boolean", description: "Include studio UI overlay on 'snapshot' (--ui)." },
      },
      required: ["mode"],
      additionalProperties: false,
    },
  },
  {
    name: "plasma_inspect",
    description: "Audit a .p4 scene (or inline .p4 source) via 'plasma audit' to get exact actor count, 16-sample visibility, triangles, vertices, joints, and flags. Optionally run 'plasma bench5' for warm real-time FPS and p50/p95 frame times.",
    inputSchema: {
      type: "object",
      properties: {
        scenePath: { type: "string", description: "Path to a .p4 scene file, e.g. 'Examples/Pinstripe.p4'." },
        sceneSource: { type: "string", description: "Inline PLASMA4 .p4 scene text (alternative to scenePath)." },
        benchmark: { type: "boolean", description: "Also run 'plasma bench5' for steady-state FPS (default: false)." },
        benchFrames: { type: "integer", minimum: 10, maximum: 600, description: "Frame count for bench5 (default: 60)." },
      },
      additionalProperties: false,
    },
  },
  {
    name: "plasma_export",
    description: "Export 3D geometry, rigged animated glTF (.glb), skeleton (.rig4), or point cloud (.ply) from a .p4 scene or built-in preset.",
    inputSchema: {
      type: "object",
      properties: {
        target: {
          type: "string",
          enum: ["bake_obj", "skin_glb", "skin60_glb", "bones_rig4", "preset_mesh", "preset_rig", "preset_points"],
          description: "Export operation matching Plasma CLI: bake_obj (scene->.obj), skin_glb/skin60_glb (scene->animated .glb), bones_rig4 (scene->.rig4), preset_mesh (preset->.glb/.obj), preset_rig (pinstripe->.glb), preset_points (water/mist/flow->.ply).",
        },
        scenePath: { type: "string", description: "Path to .p4 scene (for bake_obj, skin_glb, skin60_glb, bones_rig4)." },
        sceneSource: { type: "string", description: "Inline PLASMA4 .p4 scene text (alternative to scenePath)." },
        preset: { type: "string", description: "Built-in preset name (for preset_mesh, preset_rig, preset_points)." },
        outputPath: { type: "string", description: "Destination file path (.obj, .glb, .rig4, or .ply)." },
        time: { type: "number", description: "Simulation time for preset_points (--time N)." },
      },
      required: ["target", "outputPath"],
      additionalProperties: false,
    },
  },
  {
    name: "plasma_scene",
    description: "Create, crowd-cast, or validate Plasma scenes: 'new' (scaffold .p4 from pinstripe/mannequin/preset), 'cast' (populate N actors at full/stage/crowd LOD), 'fit' (fit an .obj mesh into a .p4 scene), or 'validate' (check a .plasma batch file).",
    inputSchema: {
      type: "object",
      properties: {
        action: {
          type: "string",
          enum: ["new", "cast", "fit", "validate"],
          description: "Scene operation to run.",
        },
        template: { type: "string", description: "For 'new': 'pinstripe', 'mannequin', or a preset name." },
        count: { type: "integer", minimum: 1, maximum: 96, description: "For 'cast': actor count (max 8 full / 37 stage / 96 crowd)." },
        detail: { type: "string", enum: ["full", "stage", "crowd"], description: "For 'cast': detail tier." },
        modelObj: { type: "string", description: "For 'fit': input .obj path." },
        rigPath: { type: "string", description: "For 'fit': optional custom .rig4 path." },
        shotsPath: { type: "string", description: "For 'validate': path to .plasma batch file." },
        outputPath: { type: "string", description: "Destination .p4 path (for new, cast, fit)." },
      },
      required: ["action"],
      additionalProperties: false,
    },
  },
];

async function handleToolCall(name, args = {}) {
  if (name === "plasma_catalog") {
    const res = await runPlasma(["catalog"]);
    if (!res.ok) return { isError: true, payload: res };
    let catalog = null;
    try { catalog = JSON.parse(res.stdout); } catch { catalog = { raw: res.stdout }; }
    let examples = [];
    if (args.includeExamples !== false) {
      const exDir = path.join(PLASMA_CWD, "Examples");
      if (fs.existsSync(exDir)) {
        examples = fs.readdirSync(exDir).filter((f) => f.endsWith(".p4")).sort().map((f) => `Examples/${f}`);
      }
    }
    return {
      isError: false,
      payload: { ok: true, elapsedMs: res.elapsedMs, plasmaBin: PLASMA_BIN, catalog, examples },
    };
  }

  if (name === "plasma_render") {
    const mode = args.mode;
    const outputPath = args.outputPath || path.join(os.tmpdir(), `plasma_${mode}_${Date.now()}.png`);
    fs.mkdirSync(path.dirname(path.resolve(PLASMA_CWD, outputPath)), { recursive: true });

    let tempDir = null;
    try {
      let cliArgs = [];
      if (mode === "still") {
        if (!args.preset) return { isError: true, payload: { ok: false, error: "mode='still' requires 'preset'." } };
        cliArgs = ["still", args.preset, outputPath];
        if (args.size != null) cliArgs.push("--size", String(args.size));
        if (args.spp != null) cliArgs.push("--spp", String(args.spp));
        if (args.yaw != null) cliArgs.push("--yaw", String(args.yaw));
        if (args.pose != null) cliArgs.push("--pose", String(args.pose));
        if (args.lens) cliArgs.push("--lens", String(args.lens));
        if (args.label) cliArgs.push("--label", String(args.label));
        if (args.rough != null) cliArgs.push("--rough", String(args.rough));
        if (args.aperture != null) cliArgs.push("--aperture", String(args.aperture));
      } else {
        const mat = materializeScene(args.scenePath, args.sceneSource);
        tempDir = mat.tempDir;
        if (!mat.resolvedPath) {
          return { isError: true, payload: { ok: false, error: `mode='${mode}' requires 'scenePath' or 'sceneSource'.` } };
        }
        if (mode === "snapshot") {
          cliArgs = ["snapshot", mat.resolvedPath, outputPath];
          if (args.ui) cliArgs.push("--ui");
        } else if (mode === "trace") {
          cliArgs = ["trace", mat.resolvedPath, outputPath];
          if (args.size != null) {
            cliArgs.push(String(args.size));
            if (args.spp != null) cliArgs.push(String(args.spp));
          }
        } else if (mode === "cinema") {
          cliArgs = ["cinema", mat.resolvedPath, outputPath];
          if (args.width != null && args.height != null) {
            cliArgs.push(String(args.width), String(args.height), String(args.spp ?? 8));
            if (args.aperture != null) {
              cliArgs.push(String(args.aperture));
              if (args.focus != null) cliArgs.push(String(args.focus));
            }
          }
        }
      }

      const res = await runPlasma(cliArgs);
      if (!res.ok) return { isError: true, payload: res };
      const absOut = path.resolve(PLASMA_CWD, outputPath);
      const stats = fs.existsSync(absOut) ? fs.statSync(absOut) : null;
      const dims = stats ? readPngDimensions(absOut) : null;
      return {
        isError: false,
        payload: {
          ok: true,
          mode,
          command: res.command,
          outputPath: absOut,
          outputBytes: stats ? stats.size : 0,
          width: dims ? dims.width : null,
          height: dims ? dims.height : null,
          elapsedMs: res.elapsedMs,
          stdout: res.stdout || undefined,
        },
      };
    } finally {
      cleanupTempDir(tempDir);
    }
  }

  if (name === "plasma_inspect") {
    const { resolvedPath, tempDir } = materializeScene(args.scenePath, args.sceneSource);
    if (!resolvedPath) {
      return { isError: true, payload: { ok: false, error: "Provide 'scenePath' or 'sceneSource'." } };
    }
    try {
      const auditRes = await runPlasma(["audit", resolvedPath]);
      if (!auditRes.ok) return { isError: true, payload: auditRes };
      let audit = null;
      try { audit = JSON.parse(auditRes.stdout); } catch { audit = { raw: auditRes.stdout }; }

      let bench = null;
      if (args.benchmark) {
        const frames = args.benchFrames ?? 60;
        const benchRes = await runPlasma(["bench5", resolvedPath, String(frames)]);
        if (!benchRes.ok) return { isError: true, payload: { audit, benchError: benchRes } };
        try { bench = JSON.parse(benchRes.stdout); } catch { bench = { raw: benchRes.stdout }; }
      }
      return {
        isError: false,
        payload: {
          ok: true,
          scene: args.scenePath || "<inline>",
          elapsedMs: auditRes.elapsedMs,
          audit,
          ...(bench ? { bench5: bench } : {}),
        },
      };
    } finally {
      cleanupTempDir(tempDir);
    }
  }

  if (name === "plasma_export") {
    const { target, outputPath } = args;
    fs.mkdirSync(path.dirname(path.resolve(PLASMA_CWD, outputPath)), { recursive: true });
    let tempDir = null;
    try {
      let cliArgs = [];
      if (["bake_obj", "skin_glb", "skin60_glb", "bones_rig4"].includes(target)) {
        const mat = materializeScene(args.scenePath, args.sceneSource);
        tempDir = mat.tempDir;
        if (!mat.resolvedPath) {
          return { isError: true, payload: { ok: false, error: `target='${target}' requires 'scenePath' or 'sceneSource'.` } };
        }
        const sub = target === "bake_obj" ? "bake" : target === "skin_glb" ? "skin" : target === "skin60_glb" ? "skin60" : "bones";
        cliArgs = [sub, mat.resolvedPath, outputPath];
      } else {
        if (!args.preset) {
          return { isError: true, payload: { ok: false, error: `target='${target}' requires 'preset'.` } };
        }
        const sub = target === "preset_mesh" ? "mesh" : target === "preset_rig" ? "rig" : "points";
        cliArgs = [sub, args.preset, outputPath];
        if (target === "preset_points" && args.time != null) {
          cliArgs.push("--time", String(args.time));
        }
      }
      const res = await runPlasma(cliArgs);
      if (!res.ok) return { isError: true, payload: res };
      const absOut = path.resolve(PLASMA_CWD, outputPath);
      const stats = fs.existsSync(absOut) ? fs.statSync(absOut) : null;
      return {
        isError: false,
        payload: {
          ok: true,
          target,
          command: res.command,
          outputPath: absOut,
          outputBytes: stats ? stats.size : 0,
          elapsedMs: res.elapsedMs,
        },
      };
    } finally {
      cleanupTempDir(tempDir);
    }
  }

  if (name === "plasma_scene") {
    const { action } = args;
    let cliArgs = [];
    if (action === "new") {
      if (!args.template || !args.outputPath) return { isError: true, payload: { ok: false, error: "action='new' requires 'template' and 'outputPath'." } };
      cliArgs = ["new", args.template, args.outputPath];
    } else if (action === "cast") {
      if (!args.count || !args.detail || !args.outputPath) return { isError: true, payload: { ok: false, error: "action='cast' requires 'count', 'detail', and 'outputPath'." } };
      cliArgs = ["cast", String(args.count), args.detail, args.outputPath];
    } else if (action === "fit") {
      if (!args.modelObj || !args.outputPath) return { isError: true, payload: { ok: false, error: "action='fit' requires 'modelObj' and 'outputPath'." } };
      cliArgs = ["fit", args.modelObj, args.outputPath];
      if (args.rigPath) cliArgs.push(args.rigPath);
    } else if (action === "validate") {
      if (!args.shotsPath) return { isError: true, payload: { ok: false, error: "action='validate' requires 'shotsPath'." } };
      cliArgs = ["validate", args.shotsPath];
    }
    const res = await runPlasma(cliArgs);
    if (!res.ok) return { isError: true, payload: res };
    const absOut = args.outputPath ? path.resolve(PLASMA_CWD, args.outputPath) : null;
    const stats = absOut && fs.existsSync(absOut) ? fs.statSync(absOut) : null;
    return {
      isError: false,
      payload: {
        ok: true,
        action,
        command: res.command,
        ...(absOut ? { outputPath: absOut, outputBytes: stats ? stats.size : 0 } : {}),
        elapsedMs: res.elapsedMs,
        stdout: res.stdout || undefined,
      },
    };
  }

  return { isError: true, payload: { ok: false, error: `Unknown tool: ${name}` } };
}

function send(obj) {
  process.stdout.write(JSON.stringify(obj) + "\n");
}

const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });

rl.on("line", async (line) => {
  const trimmed = line.trim();
  if (!trimmed) return;
  let req;
  try {
    req = JSON.parse(trimmed);
  } catch (err) {
    send({ jsonrpc: "2.0", id: null, error: { code: -32700, message: `Parse error: ${err.message}` } });
    return;
  }

  const { id, method, params } = req;

  // Notifications have no id and expect no response
  if (id === undefined || id === null) return;

  try {
    if (method === "initialize") {
      const clientVersion = params?.protocolVersion || "2024-11-05";
      send({
        jsonrpc: "2.0",
        id,
        result: {
          protocolVersion: clientVersion,
          capabilities: { tools: {}, resources: {} },
          serverInfo: { name: "plasma-mcp", version: "1.0.0" },
        },
      });
    } else if (method === "ping") {
      send({ jsonrpc: "2.0", id, result: {} });
    } else if (method === "tools/list") {
      send({ jsonrpc: "2.0", id, result: { tools: TOOLS } });
    } else if (method === "tools/call") {
      const { isError, payload } = await handleToolCall(params?.name, params?.arguments || {});
      send({
        jsonrpc: "2.0",
        id,
        result: {
          content: [{ type: "text", text: JSON.stringify(payload, null, 2) }],
          ...(isError ? { isError: true } : {}),
        },
      });
    } else if (method === "resources/list") {
      send({
        jsonrpc: "2.0",
        id,
        result: {
          resources: [
            {
              uri: "plasma://agent-spec",
              name: "Plasma 1.0 Compact Agent Spec",
              description: "One-shot ~1,000-token reference for driving Plasma 1.0 via CLI or MCP.",
              mimeType: "text/markdown",
            },
          ],
        },
      });
    } else if (method === "resources/read") {
      if (params?.uri === "plasma://agent-spec") {
        const specPath = path.join(REPO_ROOT, "AGENT_SPEC.md");
        const text = fs.existsSync(specPath) ? fs.readFileSync(specPath, "utf8") : "AGENT_SPEC.md not found.";
        send({
          jsonrpc: "2.0",
          id,
          result: { contents: [{ uri: params.uri, mimeType: "text/markdown", text }] },
        });
      } else {
        send({ jsonrpc: "2.0", id, error: { code: -32602, message: `Unknown resource: ${params?.uri}` } });
      }
    } else {
      send({ jsonrpc: "2.0", id, error: { code: -32601, message: `Method not found: ${method}` } });
    }
  } catch (err) {
    send({ jsonrpc: "2.0", id, error: { code: -32603, message: err.message } });
  }
});
