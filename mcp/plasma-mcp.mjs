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
import zlib from "node:zlib";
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
const RIG_GUIDE = "plasma://joint-shape";
const RIG_RULES = "For rigs and meshes, read plasma://joint-shape first. Preserve the outside contour and allow overlap inside a crease. Keep automatic face avoidance off. Inspect weights, clothing, fingers, toes and contacts on both sides through the bend and back to rest. Keep the original bind and upgrade only a new copy.";
const GUIDES = new Map([
  ["plasma://agent-spec", "AGENT_SPEC.md"],
  [RIG_GUIDE, "JOINT-SHAPE.md"],
  ["plasma://sakuga", "SAKUGA.md"],
  ["plasma://surfaces", "Engine/Relief/README.md"],
  ["plasma://motion", "Engine/Motion/README.md"],
  ["plasma://witness", "Engine/Witness/README.md"],
  ["plasma://face52", "Engine/Witness/FACE52.md"],
]);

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


const PNG_SIG = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

function paethPredictor(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a);
  const pb = Math.abs(p - b);
  const pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  if (pb <= pc) return b;
  return c;
}

/**
 * Tiny pure-JS PNG decoder -> 8-bit RGBA.
 * Supports non-interlaced 8-bit grayscale, RGB, palette, gray+alpha, RGBA (Plasma writes 8-bit RGB).
 */
function decodePng(buf) {
  if (buf.length < 33 || !buf.subarray(0, 8).equals(PNG_SIG)) throw new Error("Not a PNG file.");
  let pos = 8;
  let ihdr = null;
  let palette = null;
  let trns = null;
  const idats = [];
  while (pos + 12 <= buf.length) {
    const len = buf.readUInt32BE(pos);
    const type = buf.toString("latin1", pos + 4, pos + 8);
    const data = buf.subarray(pos + 8, pos + 8 + len);
    if (type === "IHDR") {
      ihdr = {
        width: data.readUInt32BE(0),
        height: data.readUInt32BE(4),
        bitDepth: data[8],
        colorType: data[9],
        interlace: data[12],
      };
    } else if (type === "PLTE") palette = data;
    else if (type === "tRNS") trns = data;
    else if (type === "IDAT") idats.push(data);
    else if (type === "IEND") break;
    pos += 12 + len;
  }
  if (!ihdr) throw new Error("PNG missing IHDR.");
  if (ihdr.bitDepth !== 8) throw new Error("Unsupported PNG bit depth " + ihdr.bitDepth + " (only 8-bit supported).");
  if (ihdr.interlace !== 0) throw new Error("Interlaced PNGs are not supported.");
  const channelsByType = { 0: 1, 2: 3, 3: 1, 4: 2, 6: 4 };
  const bpp = channelsByType[ihdr.colorType];
  if (!bpp) throw new Error("Unsupported PNG color type " + ihdr.colorType + ".");
  if (ihdr.colorType === 3 && !palette) throw new Error("Palette PNG missing PLTE.");

  const { width, height } = ihdr;
  const stride = width * bpp;
  const raw = zlib.inflateSync(Buffer.concat(idats));
  if (raw.length < (stride + 1) * height) throw new Error("PNG pixel data is truncated.");

  const px = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    const src = y * (stride + 1) + 1;
    const row = y * stride;
    const prev = row - stride;
    for (let x = 0; x < stride; x++) {
      const f = raw[src + x];
      const a = x >= bpp ? px[row + x - bpp] : 0;
      const b = y > 0 ? px[prev + x] : 0;
      const c = y > 0 && x >= bpp ? px[prev + x - bpp] : 0;
      let v;
      switch (filter) {
        case 0: v = f; break;
        case 1: v = f + a; break;
        case 2: v = f + b; break;
        case 3: v = f + ((a + b) >> 1); break;
        case 4: v = f + paethPredictor(a, b, c); break;
        default: throw new Error("Invalid PNG filter type " + filter + ".");
      }
      px[row + x] = v & 0xff;
    }
  }

  const rgba = Buffer.alloc(width * height * 4);
  for (let i = 0, n = width * height; i < n; i++) {
    const s = i * bpp;
    const d = i * 4;
    switch (ihdr.colorType) {
      case 0:
        rgba[d] = rgba[d + 1] = rgba[d + 2] = px[s];
        rgba[d + 3] = trns && trns.length >= 2 && px[s] === trns[1] ? 0 : 255;
        break;
      case 2:
        rgba[d] = px[s]; rgba[d + 1] = px[s + 1]; rgba[d + 2] = px[s + 2];
        rgba[d + 3] = trns && trns.length >= 6 && px[s] === trns[1] && px[s + 1] === trns[3] && px[s + 2] === trns[5] ? 0 : 255;
        break;
      case 3: {
        const idx = px[s];
        rgba[d] = palette[idx * 3] ?? 0; rgba[d + 1] = palette[idx * 3 + 1] ?? 0; rgba[d + 2] = palette[idx * 3 + 2] ?? 0;
        rgba[d + 3] = trns && idx < trns.length ? trns[idx] : 255;
        break;
      }
      case 4:
        rgba[d] = rgba[d + 1] = rgba[d + 2] = px[s];
        rgba[d + 3] = px[s + 1];
        break;
      default:
        rgba[d] = px[s]; rgba[d + 1] = px[s + 1]; rgba[d + 2] = px[s + 2]; rgba[d + 3] = px[s + 3];
    }
  }
  return { width, height, rgba, colorType: ihdr.colorType };
}

function round2(n) {
  return Math.round(n * 100) / 100;
}

/** Pixel diff between two decoded RGBA images of equal size. */
function diffImages(cur, ref, comparedTo) {
  if (cur.width !== ref.width || cur.height !== ref.height) {
    return {
      comparedTo,
      error: "Dimension mismatch: current " + cur.width + "x" + cur.height + " vs reference " + ref.width + "x" + ref.height + ". Render both at the same size to compare.",
    };
  }
  const { width, height } = cur;
  const A = cur.rgba;
  const B = ref.rgba;
  let changed = 0;
  let sumAbs = 0;
  let maxDiff = 0;
  let xMin = width, yMin = height, xMax = -1, yMax = -1;
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const i = (y * width + x) * 4;
      let pixelChanged = false;
      for (let c = 0; c < 4; c++) {
        const d = Math.abs(A[i + c] - B[i + c]);
        if (d > 0) {
          pixelChanged = true;
          sumAbs += d;
          if (d > maxDiff) maxDiff = d;
        }
      }
      if (pixelChanged) {
        changed++;
        if (x < xMin) xMin = x;
        if (x > xMax) xMax = x;
        if (y < yMin) yMin = y;
        if (y > yMax) yMax = y;
      }
    }
  }
  const total = width * height;
  return {
    comparedTo,
    changedPixelsPct: round2((changed / total) * 100),
    meanAbsDiff: round2(sumAbs / (total * 4)),
    maxChannelDiff: maxDiff,
    changedBbox: changed > 0 ? [xMin, yMin, xMax, yMax] : null,
    identical: changed === 0,
  };
}

// Last rendered image per session key (scenePath | "inline" | "preset:<name>"), kept in memory.
const lastRenders = new Map();
const MAX_TRACKED_RENDERS = 32;

function renderSessionKey(args) {
  if (args.mode === "still") return "preset:" + args.preset;
  if (args.scenePath) return "scene:" + path.resolve(PLASMA_CWD, args.scenePath);
  return "inline";
}

function rememberRender(key, entry) {
  lastRenders.delete(key);
  lastRenders.set(key, entry);
  while (lastRenders.size > MAX_TRACKED_RENDERS) {
    lastRenders.delete(lastRenders.keys().next().value);
  }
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

async function inspectJoints(scene) {
  const res = await runPlasma(["joints", "audit", scene]);
  if (!res.ok) return { error: { ...res, guide: RIG_GUIDE } };
  try {
    const report = JSON.parse(res.stdout);
    if (!Array.isArray(report.actors) || report.invalid !== 0) throw new Error("Invalid joint report");
    return { report, elapsedMs: res.elapsedMs };
  } catch {
    return { error: { ...res, ok: false, error: "Expected a Plasma joint audit. Rebuild the engine.", guide: RIG_GUIDE } };
  }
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
    description: "Render a 3D still image via Plasma 1.0: either a built-in preset ('still'), or a .p4 scene file / inline .p4 source via 'snapshot' (real-time rasterizer), 'trace' (CPU path tracer), or 'cinema' (depth-of-field raytracer). Returns the PNG inline (image content block) plus JSON metadata: dimensions, file size, wall time, and a pixel 'diff' vs the previous render of the same scene/preset (or 'compareTo').",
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
        includeImage: { type: "boolean", description: "Return the rendered PNG inline as an MCP image content block so vision models see it in the same turn (default: true). Set false for JSON-only." },
        compareTo: { type: "string", description: "Optional PNG path to diff this render against. If omitted, the diff compares against the previous render of the same scene/preset/inline source in this MCP session." },
      },
      required: ["mode"],
      additionalProperties: false,
    },
  },
  {
    name: "plasma_inspect",
    description: "Inspect a .p4 file or inline sceneSource for geometry, visibility, skinning mode and per-actor single, chain, other and invalid weight counts. Review non-chain transitions manually. Optionally benchmark the scene. " + RIG_RULES,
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
    description: "Export geometry, animated glTF, a skeleton or a point cloud. Scene exports run a joint audit first. Verify the skinning in the receiving viewer. " + RIG_RULES,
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
    description: "Create, cast or fit a scene. Use support to enable shape-preserving skinning in a fresh copy of a rigged .p4. Use validate for a .plasma batch. " + RIG_RULES,
    inputSchema: {
      type: "object",
      properties: {
        action: {
          type: "string",
          enum: ["new", "cast", "fit", "support", "validate"],
          description: "Scene operation to run.",
        },
        template: { type: "string", description: "For 'new': 'pinstripe', 'mannequin', or a preset name." },
        count: { type: "integer", minimum: 1, maximum: 96, description: "For 'cast': actor count (max 8 full / 37 stage / 96 crowd)." },
        detail: { type: "string", enum: ["full", "stage", "crowd"], description: "For 'cast': detail tier." },
        modelObj: { type: "string", description: "For 'fit': input .obj path." },
        rigPath: { type: "string", description: "For 'fit': optional custom .rig4 path." },
        scenePath: { type: "string", description: "Existing .p4 path for support. The source stays unchanged." },
        shotsPath: { type: "string", description: "For 'validate': path to .plasma batch file." },
        outputPath: { type: "string", description: "Destination .p4 path for new, cast, fit or support. Use a fresh name." },
      },
      required: ["action"],
      additionalProperties: false,
    },
  },
];


const RENDER_MODES = ["still", "snapshot", "trace", "cinema"];
const EXPORT_TARGETS = ["bake_obj", "skin_glb", "skin60_glb", "bones_rig4", "preset_mesh", "preset_rig", "preset_points"];
const SCENE_ACTIONS = ["new", "cast", "fit", "support", "validate"];
const CAST_DETAILS = ["full", "stage", "crowd"];
const LENS_OPTIONS = ["full", "bust", "head", "weave", "case", "grip"];
const FALLBACK_PRESETS = ["pinstripe", "triangle", "knot", "glass", "raspberry", "strawberry", "perfume", "marine", "alloy", "lens", "nectar", "ruby", "smooth", "front", "macro", "velvet", "coins", "clear", "strip", "crown", "mist", "flow", "water"];
const TOOL_NAMES = TOOLS.map((t) => t.name);

let presetCache = null;
async function getPresetNames() {
  if (presetCache) return presetCache;
  const res = await runPlasma(["catalog"]);
  if (res.ok) {
    try {
      const names = JSON.parse(res.stdout).presets.map((p) => p.name);
      if (names.length) { presetCache = names; return names; }
    } catch {}
  }
  return FALLBACK_PRESETS;
}

function invalid(error, extra = {}) {
  return { isError: true, payload: { ok: false, error, ...extra } };
}

function checkUnknownFields(toolName, args) {
  const tool = TOOLS.find((t) => t.name === toolName);
  if (!tool || !args || typeof args !== "object") return null;
  const validFields = Object.keys(tool.inputSchema.properties || {});
  const unknown = Object.keys(args).filter((k) => !validFields.includes(k));
  if (!unknown.length) return null;
  return invalid("Unknown argument(s) for " + toolName + ": " + unknown.join(", ") + ".", { tool: toolName, unknownFields: unknown, validFields });
}

function checkEnum(toolName, field, value, valid, required = true) {
  if (value == null) {
    return required ? invalid(toolName + " requires '" + field + "'.", { tool: toolName, field, validOptions: { [field]: valid } }) : null;
  }
  if (!valid.includes(value)) {
    return invalid("Invalid " + field + " " + JSON.stringify(value) + " for " + toolName + ".", { tool: toolName, field, received: value, validOptions: { [field]: valid } });
  }
  return null;
}

async function checkPreset(toolName, preset, required) {
  const presets = await getPresetNames();
  if (preset == null) {
    return required ? invalid(toolName + " requires 'preset'.", { tool: toolName, field: "preset", validOptions: { preset: presets } }) : null;
  }
  if (!presets.includes(preset)) {
    return invalid("Invalid preset " + JSON.stringify(preset) + ".", { tool: toolName, field: "preset", received: preset, validOptions: { preset: presets } });
  }
  return null;
}

function checkFormat(toolName, outputPath, allowedExts) {
  if (typeof outputPath !== "string") return null;
  const ext = path.extname(outputPath).slice(1).toLowerCase();
  if (!ext || !allowedExts.includes(ext)) {
    return invalid("Unsupported output format " + JSON.stringify(ext ? "." + ext : "(no extension)") + " for " + outputPath + ".", {
      tool: toolName, field: "outputPath", received: outputPath, validOptions: { format: allowedExts.map((e) => "." + e) },
    });
  }
  return null;
}

function missingScene(toolName, label) {
  return invalid(label + " requires 'scenePath' or 'sceneSource'.", { tool: toolName, requiredOneOf: ["scenePath", "sceneSource"] });
}

function hasScene(args) {
  return Boolean(args.scenePath) || (typeof args.sceneSource === "string" && args.sceneSource.trim().length > 0);
}

async function validateArgs(name, args) {
  if (!TOOL_NAMES.includes(name)) {
    return invalid("Unknown tool: " + name, { validOptions: { tool: TOOL_NAMES } });
  }
  const unk = checkUnknownFields(name, args);
  if (unk) return unk;

  if (name === "plasma_render") {
    let e = checkEnum(name, "mode", args.mode, RENDER_MODES);
    if (e) return e;
    if (args.mode === "still") {
      e = await checkPreset(name, args.preset, true);
      if (e) return e;
      if (args.lens != null && !LENS_OPTIONS.includes(String(args.lens))) {
        return invalid("Invalid lens " + JSON.stringify(args.lens) + ".", { tool: name, field: "lens", received: args.lens, validOptions: { lens: LENS_OPTIONS } });
      }
    } else if (!hasScene(args)) {
      return missingScene(name, "mode='" + args.mode + "'");
    }
    if (args.outputPath != null) {
      e = checkFormat(name, args.outputPath, ["png"]);
      if (e) return e;
    }
    if (args.compareTo != null) {
      if (typeof args.compareTo !== "string" || !fs.existsSync(path.resolve(PLASMA_CWD, args.compareTo))) {
        return invalid("compareTo PNG not found: " + args.compareTo, { tool: name, field: "compareTo", hint: "Pass a path to an existing .png, or omit compareTo to diff against the previous render of the same scene/preset." });
      }
    }
    if (args.includeImage != null && typeof args.includeImage !== "boolean") {
      return invalid("includeImage must be a boolean.", { tool: name, field: "includeImage", validOptions: { includeImage: [true, false] } });
    }
  }

  if (name === "plasma_inspect") {
    if (!hasScene(args)) return missingScene(name, "plasma_inspect");
  }

  if (name === "plasma_export") {
    let e = checkEnum(name, "target", args.target, EXPORT_TARGETS);
    if (e) return e;
    if (!args.outputPath) return invalid("plasma_export requires 'outputPath'.", { tool: name, field: "outputPath", missing: ["outputPath"] });
    const t = args.target;
    if (["bake_obj", "skin_glb", "skin60_glb", "bones_rig4"].includes(t)) {
      if (!hasScene(args)) return missingScene(name, "target='" + t + "'");
    } else {
      e = await checkPreset(name, args.preset, true);
      if (e) return e;
    }
    const exts = t === "bake_obj" ? ["obj"] : t === "bones_rig4" ? ["rig4"] : t === "preset_points" ? ["ply"] : t === "preset_mesh" ? ["glb", "obj"] : ["glb"];
    e = checkFormat(name, args.outputPath, exts);
    if (e) return e;
  }

  if (name === "plasma_scene") {
    let e = checkEnum(name, "action", args.action, SCENE_ACTIONS);
    if (e) return e;
    const need = { new: ["template", "outputPath"], cast: ["count", "detail", "outputPath"], fit: ["modelObj", "outputPath"], support: ["scenePath", "outputPath"], validate: ["shotsPath"] }[args.action];
    const missing = need.filter((k) => args[k] == null || args[k] === "");
    if (missing.length) {
      const extra = { tool: name, action: args.action, missing };
      if (missing.includes("detail")) extra.validOptions = { detail: CAST_DETAILS };
      if (missing.includes("template")) extra.validOptions = { template: [...new Set(["pinstripe", "mannequin", ...(await getPresetNames())])] };
      return invalid("action='" + args.action + "' requires " + need.map((k) => "'" + k + "'").join(", ") + ". Missing: " + missing.join(", ") + ".", extra);
    }
    if (args.action === "cast") {
      e = checkEnum(name, "detail", args.detail, CAST_DETAILS);
      if (e) return e;
    }
    if (args.action === "new") {
      const templates = [...new Set(["pinstripe", "mannequin", ...(await getPresetNames())])];
      if (!templates.includes(args.template)) {
        return invalid("Invalid template " + JSON.stringify(args.template) + ".", { tool: name, field: "template", received: args.template, validOptions: { template: templates } });
      }
    }
  }
  return null;
}

async function handleToolCall(name, args = {}) {
  if (!args || typeof args !== "object" || Array.isArray(args)) args = {};
  const bad = await validateArgs(name, args);
  if (bad) return bad;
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
      payload: { ok: true, elapsedMs: res.elapsedMs, plasmaBin: PLASMA_BIN, catalog, examples, rigging: RIG_RULES, guides: Array.from(GUIDES.keys()) },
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
      const payload = {
        ok: true,
        mode,
        command: res.command,
        outputPath: absOut,
        outputBytes: stats ? stats.size : 0,
        width: dims ? dims.width : null,
        height: dims ? dims.height : null,
        elapsedMs: res.elapsedMs,
        stdout: res.stdout || undefined,
      };

      let pngBuf = null;
      let decoded = null;
      if (stats && dims) {
        try {
          pngBuf = fs.readFileSync(absOut);
          decoded = decodePng(pngBuf);
        } catch (err) {
          decoded = null;
          payload.imageNote = "PNG could not be decoded for diff/inline image: " + err.message;
        }
      }

      if (decoded) {
        const key = renderSessionKey(args);
        let ref = null;
        let comparedTo = null;
        if (args.compareTo != null) {
          comparedTo = path.resolve(PLASMA_CWD, args.compareTo);
          try {
            ref = decodePng(fs.readFileSync(comparedTo));
          } catch (err) {
            payload.diff = { comparedTo, error: "Could not decode compareTo PNG: " + err.message };
          }
        } else {
          const prev = lastRenders.get(key);
          if (prev) {
            comparedTo = "previous";
            ref = prev.decoded;
            if (ref.width !== decoded.width || ref.height !== decoded.height) {
              payload.diff = {
                comparedTo,
                previousOutputPath: prev.outputPath,
                skipped: "Previous render was " + ref.width + "x" + ref.height + ", current is " + decoded.width + "x" + decoded.height + "; diff needs matching dimensions.",
              };
              ref = null;
            }
          }
        }
        if (ref) {
          payload.diff = diffImages(decoded, ref, comparedTo);
          if (comparedTo === "previous") payload.diff.previousOutputPath = lastRenders.get(key).outputPath;
        } else if (!payload.diff) {
          payload.diffNote = "No previous render of this scene/preset in this session yet; the next render of it will include a pixel diff.";
        }
        rememberRender(key, { decoded, outputPath: absOut });
      }

      const result = { isError: false, payload };
      if (pngBuf && args.includeImage !== false) {
        result.image = { type: "image", data: pngBuf.toString("base64"), mimeType: "image/png" };
      }
      return result;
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

      const joints = await inspectJoints(resolvedPath);
      if (joints.error) return { isError: true, payload: { audit, jointError: joints.error } };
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
          elapsedMs: auditRes.elapsedMs + joints.elapsedMs,
          joints: joints.report,
          guide: RIG_GUIDE,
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
    let joints = null;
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
        joints = await inspectJoints(mat.resolvedPath);
        if (joints.error) return { isError: true, payload: joints.error };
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
          ...(joints ? { joints: joints.report, guide: RIG_GUIDE } : {}),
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
    } else if (action === "support") {
      cliArgs = ["joints", "support", args.scenePath, args.outputPath];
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
        ...(action !== "validate" ? { guide: RIG_GUIDE, rigging: RIG_RULES } : {}),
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
          instructions: RIG_RULES,
          serverInfo: { name: "plasma-mcp", version: "1.0.0" },
        },
      });
    } else if (method === "ping") {
      send({ jsonrpc: "2.0", id, result: {} });
    } else if (method === "tools/list") {
      send({ jsonrpc: "2.0", id, result: { tools: TOOLS } });
    } else if (method === "tools/call") {
      const { isError, payload, image } = await handleToolCall(params?.name, params?.arguments || {});
      const content = [{ type: "text", text: JSON.stringify(payload, null, 2) }];
      if (image && !isError) content.push(image);
      send({
        jsonrpc: "2.0",
        id,
        result: {
          content,
          ...(isError ? { isError: true } : {}),
        },
      });
    } else if (method === "resources/list") {
      send({
        jsonrpc: "2.0",
        id,
        result: {
          resources: Array.from(GUIDES, ([uri, filename]) => ({
            uri,
            name: filename,
            description: uri === RIG_GUIDE ? RIG_RULES : "Plasma guide for " + uri.slice(9),
            mimeType: "text/markdown",
          })),
        },
      });
    } else if (method === "resources/read") {
      const guide = GUIDES.get(params?.uri);
      if (guide) {
        const text = fs.readFileSync(path.join(REPO_ROOT, guide), "utf8");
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
