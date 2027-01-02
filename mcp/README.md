# Plasma 1.0 MCP Server

## Rig and mesh tools

The server sends the bend rules at initialization. Read `plasma://joint-shape` before changing a rig. Use `plasma_inspect` to get a `joints` report for an existing scene or inline source. Scene exports run the same check first. A non-chain influence can be intentional, so inspect the posed mesh. The guide lists the angles, layers and contacts to check.

To opt an older scene into shape support, pass the following arguments to `plasma_scene` with a new destination in an existing folder.

```json
{"action":"support","scenePath":"Examples/Mannequin.p4","outputPath":"supported.p4"}
```

Use the matching Plasma binary. `node mcp/test-rigs.mjs` runs the stdio workflow against the built executable. The catalog lists the additional Sakuga, material, motion and Witness guide URIs.

Zero-dependency Node.js (ESM, Node 18+) stdio MCP server for the **Plasma 1.0** pure-Blood 3D engine.

## Quick Start

1. Build Plasma 1.0 (from the repo root):
   ```bash
   ./scripts/build
   ```
2. Add to your MCP client config (Claude Desktop, Cursor, etc.):
   ```json
   {
     "mcpServers": {
       "plasma": {
         "command": "node",
         "args": ["/absolute/path/to/plasma/mcp/plasma-mcp.mjs"]
       }
     }
   }
   ```
   Or run via `npx` from this folder:
   ```bash
   npx --prefix /absolute/path/to/plasma/mcp plasma-mcp
   ```

### Environment Variables & Flags
- `PLASMA_BIN` / `--plasma-bin <path>`: Path to the `plasma` binary (defaults to `../Engine/bin/plasma`, then `plasma` on `$PATH`).
- `PLASMA_CWD` / `--cwd <dir>`: Working directory for resolving relative paths like `Examples/Pinstripe.p4` (defaults to repo root).

## Tools
- `plasma_catalog` — List all 23 built-in presets, flags, export formats, and `Examples/*.p4`.
- `plasma_render` — Render presets (`still`) or `.p4` scenes / inline `sceneSource` (`snapshot`, `trace`, `cinema`) to PNG. Returns two content blocks: JSON metadata (`text`) and the rendered PNG inline (`image`, `image/png`, base64) so vision models see the result in the same turn. Pass `includeImage: false` for JSON only.
  - **Pixel-diff feedback:** the JSON includes `diff` against the previous render of the same `scenePath`, preset, or inline source in this session (or against an optional `compareTo` PNG path): `comparedTo`, `changedPixelsPct`, `meanAbsDiff`, `maxChannelDiff`, `changedBbox` ([xMin, yMin, xMax, yMax], or `null` if identical), and `identical`. Diffs need matching dimensions.
  - **Self-correction hints:** invalid `mode`, `preset`, `lens`, output format, unknown fields, or missing required arguments return a structured JSON error with `validOptions` / `validFields` listing the exact valid choices (same for the other tools).
- `plasma_inspect` — Run `plasma audit`, `plasma joints audit` (and optional `plasma bench5`) on a `.p4` file or inline `sceneSource`.
- `plasma_export` — Export `.obj`, rigged animated `.glb`, `.rig4`, or `.ply`.
- `plasma_scene` — Run `new`, `cast`, `fit`, `support` or `validate`.

## Resource
- `plasma://agent-spec` — Serves the compact [`../AGENT_SPEC.md`](../AGENT_SPEC.md) reference directly to MCP clients.
