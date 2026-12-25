# Plasma 1.0 MCP Server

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
- `plasma_render` — Render presets (`still`) or `.p4` scenes / inline `sceneSource` (`snapshot`, `trace`, `cinema`) to PNG with metadata.
- `plasma_inspect` — Run `plasma audit` (and optional `plasma bench5`) on a `.p4` file or inline `sceneSource`.
- `plasma_export` — Export `.obj`, rigged animated `.glb`, `.rig4`, or `.ply`.
- `plasma_scene` — Run `new`, `cast`, `fit`, or `validate`.

## Resource
- `plasma://agent-spec` — Serves the compact [`../AGENT_SPEC.md`](../AGENT_SPEC.md) reference directly to MCP clients.
