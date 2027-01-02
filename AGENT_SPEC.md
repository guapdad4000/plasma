# Plasma 1.0 — Compact Agent Spec

Read [AGENTS.md](AGENTS.md) and [JOINT-SHAPE.md](JOINT-SHAPE.md) before touching a rig, mesh, skin, garment or bind. Preserve the outside of a bend, allow overlap in the inner crease and keep automatic face avoidance off. Check both sides, including fingers, toes, grips, plants and the return to rest. Run `Engine/bin/plasma joints audit FILE.p4`. Inspect the posed mesh and its layers. Keep the original and use a new path for `joints support`.

MCP clients can read `plasma://joint-shape`. `plasma_inspect` reports the skinning mode and weight counts for each actor. To upgrade a copy use `plasma_scene` with `action: "support"`, `scenePath` and a fresh `outputPath`. See [Sakuga](SAKUGA.md), [surfaces](Engine/Relief/README.md), [motion](Engine/Motion/README.md) and [Witness](Engine/Witness/README.md).

Plasma 1.0 is a native 3D engine written 100% in Blood (zero C++, zero GLSL, zero Python runtime). It combines a real-time 60+ fps software rasterizer, an offline linear HDR CPU path tracer, 19/59-joint character rigging, 120 Hz AVX2 XPBD cloth physics, and trained neural volumetric clouds in one binary.

## 1. Setup (CLI or MCP)

Build once on Linux x86_64 (needs Blood 0.0.20, Clang, LLD, libegl-dev, libgl-dev):
```bash
./scripts/build          # writes Engine/bin/plasma
./Engine/bin/plasma --self-check
```

Add the zero-dependency MCP server to Claude Desktop, Cursor, or any MCP client:
```json
{
  "mcpServers": {
    "plasma": {
      "command": "node",
      "args": ["/path/to/plasma/mcp/plasma-mcp.mjs"]
    }
  }
}
```
Set `PLASMA_BIN` if your binary is not at `Engine/bin/plasma`, or pass `--plasma-bin /path/to/plasma`.

## 2. MCP Tools (5 Tools)

| Tool | Wraps | Use for |
|---|---|---|
| `plasma_catalog` | `plasma catalog` + `Examples/` | Discover all 23 presets, valid flags, export formats, and example `.p4` scenes. |
| `plasma_render` | `still`, `snapshot`, `trace`, `cinema` | Render a preset or `.p4` scene (file path OR inline `sceneSource`) to PNG. Returns the PNG inline as an MCP image block (plus JSON: size, ms, pixel `diff`). |
| `plasma_inspect` | `audit`, `joints audit` (+ optional `bench5`) | Get exact JSON geometry/visibility diagnostics (actors, triangles, vertices, joints, 16-sample visibility) and optional steady-state FPS. |
| `plasma_export` | `bake`, `skin`, `skin60`, `bones`, `mesh`, `rig`, `points` | Export `.obj`, rigged animated `.glb`, `.rig4` skeleton, or `.ply` point cloud. |
| `plasma_scene` | `new`, `cast`, `fit`, `support`, `validate` | Scaffold a `.p4` scene, populate up to 96 actors (`full`/`stage`/`crowd`), fit an `.obj` mesh, or validate a `.plasma` batch. |

## 3. Core CLI Commands

```bash
# Built-in presets (23 total: knot, pinstripe, perfume, glass, strawberry, water, ...)
plasma catalog
plasma still knot out.png --size 800 --spp 4
plasma still pinstripe hero.png --size 800 --spp 4 --yaw 18 --lens full --pose -1
plasma animate pinstripe walk.png --lens full --frames 32 --fps 25
plasma mesh strawberry fruit.glb
plasma rig pinstripe walk.glb
plasma points water hit.ply --time 10

# Declarative .p4 studio scenes (headless — no X11 display needed)
plasma new pinstripe scene.p4
plasma snapshot scene.p4 preview.png              # fast real-time raster (~215 ms)
plasma trace scene.p4 traced.png 800 4            # CPU path tracer
plasma cinema scene.p4 hero.png 1920 1080 16 14   # DoF raytrace (W H spp aperture [focus])
plasma audit scene.p4                             # JSON: actors, tris, verts, joints, visibility
plasma bench5 scene.p4 120                        # JSON: 120-frame warm FPS & p50/p95 ms
plasma bake scene.p4 model.obj                    # export static mesh
plasma skin scene.p4 motion.glb                   # export rigged animated glTF
plasma bones scene.p4 skeleton.rig4               # export skeleton
plasma cast 37 stage crowd.p4                     # crowd scene (max 8 full / 37 stage / 96 crowd)

# Interactive X11 studio editor (requires $DISPLAY)
plasma edit scene.p4 --play --face
```

## 4. Minimal `.p4` Scene Grammar (Z-up, meters, degrees)

Limits: 96 actors, 3M total vertices, 2 MiB UTF-8. Full grammar in `Engine/SCENE.md`.
```text
PLASMA4 5
view 0 -0.076 1.594 -12 2 4.2 -15 0 0 0 1
lens 14 0 0
live 1 1 1
effects 1 1
item pinstripe
stage 0
face 0.72 0.43 0.12 1 1
motion 0 1
tailor 1.06 1.0 1.20 1.0 1 1
coat 0 1 13834822 0.85 0.64
transform 0 0 0 0 0 0 1 1 1 1 1 1
select 0 5 0
```
- `stage`: `0` Full (613k tris), `1` Stage, `2` Crowd.
- `lens aperture focus aspect`: aperture `0..100`, aspect `0` auto / `1` square / `2` 16:9 / `3` portrait.
- `shot frame cx cy cz yaw pitch dist keyYaw`: camera keyframes between `view` and `item`.

## 5. Recommended Agent Loop

1. Call `plasma_catalog` once to see valid presets and `Examples/*.p4`.
2. Author or edit a `.p4` scene and pass it as `sceneSource` to `plasma_inspect` — check `visible_all_16_samples == 1` and `min_actor_pixels > 0`.
3. Preview fast with `plasma_render(mode="snapshot")` (~215 ms) and view the inline PNG. After each edit, check `diff` (vs the previous render of the same scene/preset, or `compareTo`): `identical: true` means nothing visible changed; otherwise `changedPixelsPct` and `changedBbox` show how much moved and where. Then upgrade to `trace` or `cinema` for final path-traced output.
4. On a bad argument, the JSON error lists `validOptions` — fix it in one step.
5. Export to Blender/web/game engines with `plasma_export(target="skin_glb")` or `bake_obj`.
