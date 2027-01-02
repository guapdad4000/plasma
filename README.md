<p align="center"><img src="docs/media/plasma-logo.gif" width="420" alt="Plasma 1.0"></p>

# Plasma 1.0 — 3D Studio and MCP in Pure Blood

![Original Plasma 1.0 release banner](docs/media/hero-banner.png)

**Plasma is a 3D studio and renderer written in [Blood](https://github.com/anomalyco/blood).** It includes a real-time viewport, XPBD cloth, trainable volumetric clouds, the Garage R29 interior renderer, the Rainline street simulation and a standalone MCP server.

[Garage R29](docs/garage-r29/README.md) · [Rainline](#rainline) · [Why Plasma?](#why-plasma-10) · [Live Demos](#live-showcase) · [vs. Bob, Sculta & Blender](#full-3d-suite-vs-script-only-tools) · [AI Agents & MCP](#ai-agents--mcp-server) · [Benchmarks](BENCHMARKS.md) · [Agent Spec](AGENT_SPEC.md) · [Credits & Licensing](CREDITS.md)

---

## Rigs, motion and surfaces

![Four bend angles through Plasma's linear and dual quaternion skinning paths](docs/media/joint-shape.png)

[Joint shape](JOINT-SHAPE.md) is the starting point for new rigs and meshes. The editor and CLI preserve rigid chains through bends and twists. Existing projects keep their original skinning. Audit an older scene and write an upgraded copy to a fresh path.

```sh
./scripts/build
P=./Engine/bin/plasma
OUT=$(mktemp -d)
"$P" joints proof "$OUT/sections.png"
"$P" joints audit Examples/Mannequin.p4
"$P" joints support Examples/Mannequin.p4 "$OUT/bend.p4"
"$P" sakuga plan Examples/Force.p34
"$P" motion inspect flight/RailDash
"$P" witness inspect Engine/Witness/Face52.witness
"$P" texture gallery "$OUT/surfaces.png" --size 1280 720 --quality macro --spp 4 --zoom 1.6
```

| Workflow | In the engine |
| --- | --- |
| [Sakuga](SAKUGA.md) | Author contact, camera recoil and held drawings on a 60 Hz clock. Seek a tick or render an animated proof. The example contains flashes. |
| [Motion](Engine/Motion/README.md) | Inspect or retime 223 bundled tracks. Review contacts and props, layer a gesture, export JSON, BVH or GLB. |
| [Witness](Engine/Witness/README.md) | Check a take, align face and camera timing and test [52 facial channels](Engine/Witness/FACE52.md) using synthetic data. |
| [Relief](Engine/Relief/README.md) | Render cobble, grass, tile, concrete or gravel in Cinema and Rainline. Export the height and material maps. |
| [NeuralClouds](NeuralClouds/README.md) | Build the standalone CPU renderer with eight seeded CloudLab families. |
| [MCP](mcp/README.md) | Read the rig guide, inspect weights and upgrade a fresh scene copy. |

![Native cobble, grass, tile, concrete and gravel gallery](docs/media/relief-gallery.png)

See [BUILD.md](BUILD.md) for the Linux toolchain and verification. `scripts/check-upgrades` exercises the public fixtures without an actor download. The fitted Guap and Guapagachi assets, phone captures, private scene references and film projects stay in Studio.

## Service Hours · Garage R29

**A six-second found-footage benchmark from 80M.** Follow the same walk through an underground garage as fluorescent housings, stained concrete, uneven reflections and a small handheld camera replace the first blocking pass.

[![The original garage and approved R29 frame at the same camera tick](docs/garage-r29/before-after.jpg)](docs/garage-r29/README.md)

[Read the field guide](docs/garage-r29/README.md) · [Inspect the close-ups](docs/garage-r29/details.jpg) · [Trace a reflection](docs/garage-r29/reflection.jpg) · [Check the motion](docs/garage-r29/motion.jpg) · [See the public render](docs/garage-r29/public.jpg)

After [building Plasma](BUILD.md), render the public 3D set on the CPU. The Studio comparison above includes the original actor. The portable example carries the room, lights, wet floor and full camera track.

```sh
./Engine/bin/plasma garage29 Examples/P2.p29 garage.png 178 1920
./scripts/check-garage29
```

---

## Rainline

A case strikes a curb. Two catches open 4.17 milliseconds apart. Ice slides across a drain and the street starts holding water. **Eleven reusable systems** connect that sequence in pure Blood, from tire grip and shoe prints to the air moving the actor’s coat. The solver runs at 240 Hz, with one to four physical steps per 60 Hz picture.

[![Crossing, a native Plasma render of a performer, a braking coupe and a case at the curb](Images/rainline-crossing.png)](docs/Rainline.md)

```sh
./scripts/build
./Engine/bin/plasma rainline check
./Engine/bin/plasma rainline Examples/Rainline.rain still 113 crossing.png --actor Examples/Crossing.p4 0
./Engine/bin/plasma rainline Examples/Rainline.rain map 179 street.png
```

[Connect your scene](docs/Rainline.md) · [Edit the example](Examples/Rainline.rain) · [Inspect the surface](Images/rainline-inspector.png)

Rainline is opt-in. Existing projects keep their own physics and timing. Its headless street camera produces stills and raw RGB24 sequences. The simulation frequency describes physics time, independent of playback speed or rendering throughput.

## Why Plasma 1.0?

Huge LLMs have been burning tokens trying to drive bloated Blender setups. Newer lightweight agent-3D tools like **Bob** (`Bndrwe/bob`) and **Sculta** (formerly Forma) let an agent sculpt basic geometry, and then you still have to pull the export into another renderer or studio to animate, dress, light, or finish it — **they aren't a full suite, and despite their tiny binary sizes, they aren't even faster.**

**Plasma 1.0** puts the **entire 3D studio** into a single memory-safe Pure Blood binary — procedural character tailoring, 59-joint FK/IK/DQS rigging, 120 Hz AVX2 XPBD cloth physics, trainable Instant-NGP neural volumetric clouds, HDR CPU BVH path tracing, 60 fps band rasterization, optical post-FX, and a native X11 studio GUI — now exposed through a zero-dependency **MCP server** ([`mcp/plasma-mcp.mjs`](mcp/plasma-mcp.mjs)) and a ~1k-token [`AGENT_SPEC.md`](AGENT_SPEC.md).

Connect an AI agent to the Plasma MCP and get back **fully rendered, rigged, animated 3D on regular consumer hardware** — with faster render times and a fraction of the RAM.

---

## Live Showcase

| Real-Time Flight & Neural Volumetric Clouds | `.p4` Studio Character & 59-Joint Rig Editor |
| :---: | :---: |
| ![Real-time Flight volumetric clouds demo](docs/media/demo-flight.gif) | ![Plasma Studio Character Editor demo](docs/media/demo-studio-ui.gif) |
| **60 fps Flight Engine** — volumetric clouds, optical flares & holographic props | **Native `.p4` Studio** — live materials, 59-joint FK/IK skeleton & timeline |

| Living Vascular Native X11 UI & 120 Hz Cloth | *Handsome Helpdesk* Pure-Blood Anime Intro |
| :---: | :---: |
| ![Living Vascular UI and 120 Hz silk cloth demo](docs/media/demo-vascular-ui.gif) | ![Handsome Helpdesk Intro rendered in Plasma 1.0](docs/media/demo-anime-intro.gif) |
| **Vascular UI** — pulsing heart playhead, live wind/stiffness & 120 Hz XPBD silk | **Full Production Scenes** — procedural characters, grass fields & post-FX |

---

## Full 3D Suite vs. Script-Only Tools

![Plasma 1.0 vs. Bob v1.3, Sculta, and Blender 5.2.3](docs/media/vs-competitors.png)

### Head-to-Head vs. Bob v1.3 (`8-vCPU Intel Xeon VM · 800×800 · 4 spp · Cold CLI → PNG`)
3-trial median cold CLI wall time & peak RSS on the same 8-vCPU Linux VM (separate hardware from the 24-thread Ryzen 9 suite below):

| Scene | Plasma 1.0 (Pure Blood) | Bob v1.3 (`1.25 MB`) | Result |
| --- | --- | --- | --- |
| **Trefoil Knot** (procedural mesh) | **`741 ms`** · **`12.9 MiB`** RSS | `1,029 ms` · `75.5 MiB` RSS | **1.39× faster**, **82.9% less RAM** |
| **613k-Tri Hero Character** (`Pinstripe`, path trace) | **`646 ms`** · **`81.0 MiB`** RSS | `1,633 ms` · `382.4 MiB` RSS | **2.53× faster**, **78.8% less RAM** |
| **613k-Tri Hero Character** (`Pinstripe`, snapshot) | **`215 ms`** · **`81.6 MiB`** RSS | `1,633 ms` · `382.4 MiB` RSS | **7.61× faster**, **78.7% less RAM** |
| **Interactive Steady-State** (`bench5`, `1120×760`) | **`108.3 fps`** (`9.2 ms/f`) | Headless only (no GUI) | **Real-time 613k-tri viewport** |

### Full Suite Measured Performance (`AMD Ryzen AI 9 HX PRO 370 · 24 Logical CPUs`)
All numbers reproduced via [`./scripts/bench_all`](scripts/bench_all) & [`benchmarks/bench_micro_engines.py`](benchmarks/bench_micro_engines.py), stored in [`benchmarks/results.json`](benchmarks/results.json) & [`benchmarks/micro_engines_results.json`](benchmarks/micro_engines_results.json) (full methodology & parity checks in [`BENCHMARKS.md`](BENCHMARKS.md)):

| Benchmark | Pure Blood (`Plasma 1.0`) | Reference Baseline | Result |
| --- | --- | --- | --- |
| **Micro 3D Knot (`800×800`, 4 spp Cold CLI)** | **`199.1 ms`** · **`13.1 MiB`** RSS | Bob 1.2 (`314.1 ms`) · Three.js (`448.1 ms`) · Prisma (`470.7 ms`) · Blender (`676.2 ms`) | **1.58× vs Bob**, **2.25× vs Three.js**, **2.36× vs Prisma**, **3.40× vs Blender** (**-85.8% to -96.1% RAM**) |
| **Micro 3D Hero Character (`800×800`, 4 spp Cold CLI)** | **`120.9 ms`** Snapshot / **`333.7 ms`** Path Trace (`81.0 MiB`) | Bob 1.2 (`2,517.1 ms`) · Blender (`2,144.3 ms`) · Prisma (`400.5 ms`) | **Snapshot: 20.8× vs Bob, 17.7× vs Blender, 3.31× vs Prisma** · **Path Tracer: 7.54× vs Bob, 6.43× vs Blender, 1.20× vs Prisma** |
| **Warm Steady-State Studio (`Pinstripe.p4`, 613k tris)** | **`178.89 FPS`** (`5.59 ms` mean, **0/120** over 16.67 ms) | `1120 × 760` (`bench5`, 120 frames) | **~3× faster than 60 Hz budget** |
| **Flight 1080p 3×3 Controlled Pipeline** | `2.955 s` · `640.3 MiB` RSS | Prisma C++ (`7.500 s` · `1,732.9 MiB`) | **2.54× faster**, **63.1% less RAM** |
| **Flight 720p60 Live X11 Viewport (2,010 f)** | **`60.000 fps`** (`14.73 ms` mean, **0 skips**) | Plasma 0.9 offline (`56.1–126.1 ms/f`) | **4.1×–9.3× faster/frame**, `547.4 MiB` RSS |
| **50-Garment AVX2 XPBD Cloth (739M solves)** | **`3.767 ms/tick`** (`1.636B` solves/s, 0 `unsafe`) | C++20 strict `3.830 ms/tick` · Rust `3.311 ms/tick` | **1.017× faster than strict C++20**, `0.02 mm` parity |
| **NeuralClouds Instant-NGP + AVX2 ScatterNet** | `569.8 ms/f` · **`10.92 MiB`** RSS | Rust 1.95 `511.7 ms/f` · C++ strict `403.1 ms/f` | **89.8% of Rust speed** (`93.97 dB` PSNR parity) |
| **1080p 4-spp Raytrace (`eclipse`, 596k tris)** | **`3.68 s`** wall · **`80.0 MiB`** RSS | Blender 5.2.3 Cycles CPU 4 spp (`4.89 s` · `972.8 MiB`) | **1.33× faster end-to-end**, **91.8% less RAM** |
| **1080p Real-Time `Flight` (954k tris + Cloth)** | **`60.4 ms/f`** (`0.96 s` cold wall) | Blender Cycles 4 spp (`3.19 s`) / 64 spp (`42.83 s`) | **52.8× faster frame than Cycles 4 spp** |

---

## AI Agents & MCP Server

![Agent to Plasma MCP to Consumer Hardware to Finished 3D](docs/media/mcp-workflow.png)

AI coding agents can drive Plasma 1.0 directly from the CLI or through the zero-dependency stdio MCP server in [`mcp/`](mcp/). Start with the compact one-shot reference [`AGENT_SPEC.md`](AGENT_SPEC.md) (~1,076 tokens, also served as MCP resource `plasma://agent-spec`), which covers setup, the core CLI commands, the minimal `.p4` scene grammar, and the recommended agent loop.

The server exposes five tools, each mapped 1:1 to real Plasma CLI commands:

- `plasma_catalog` — list the 23 built-in presets, their flags and export formats, plus the example `.p4` scenes.
- `plasma_render` — render a preset (`still`) or a `.p4` scene (`snapshot`, `trace`, `cinema`) to PNG, from a file path or inline `sceneSource`. The PNG comes back inline in the MCP response so vision models see it immediately, and the JSON includes a pixel `diff` against the previous render (or a `compareTo` image) so an agent knows whether its edit changed the image and where.
- `plasma_inspect` — audit a `.p4` scene (actors, triangles, vertices, joints, visibility), with an optional `bench5` frame-rate run.
- `plasma_export` — export `.obj`, rigged animated `.glb`, `.rig4` skeletons, or `.ply` point clouds.
- `plasma_scene` — scaffold (`new`), crowd-cast (`cast`), fit an `.obj` (`fit`), or validate a `.plasma` batch (`validate`).

```bash
./scripts/build
node mcp/plasma-mcp.mjs
```

Point your MCP client at `node /absolute/path/to/plasma/mcp/plasma-mcp.mjs`. See [`mcp/README.md`](mcp/README.md) for client configuration and binary lookup options.

---

## Screenshots & Real Renders

| Native `.p4` Character & Rig Studio | Living Vascular 60 fps Flight UI |
| :---: | :---: |
| ![Plasma 1.0 Native .p4 Character Studio](docs/media/screenshot-studio.png) | ![Plasma 1.0 Living Vascular X11 UI](docs/media/screenshot-vascular-ui.png) |

| 613k-Tri Rigged Hero Path Trace (`646 ms`) | Procedural Trefoil Knot Path Trace (`741 ms · 12.9 MiB`) |
| :---: | :---: |
| ![Pinstripe 613k-tri path trace render](docs/media/render-pinstripe.png) | ![Trefoil knot path trace render](docs/media/render-knot.png) |

---

## Core Pure-Blood Subsystems

1. **Plasma 1.0 Real-Time 60 fps Flight Engine (`Engine/src/flight10_*.blood`):**
   - 8-wide AVX2 SIMD (`std.simd.f32x8`), parallel 2-panel 120 Hz XPBD cloth, persistent zero-allocation 24-worker band rasterization (Auto 328k / Full 954k tris), quincunx volumetric clouds, tile-guided shutter blur, SIMD optical flares, quarter-res bloom, and AVX2 sqrt-LUT filmic tonemapping.
   - **Living Vascular Native X11 Studio UI:** Pulsing liquid-glass Heart play/pause organ, arterial timeline with 7 chapter nodes, scrolling live ECG `60 FPS` badge, and collapsible right-side vascular control spine.
2. **ThreadFit XPBD Cloth Engine (`ThreadFit/` → `Engine/bin/plasma-threadfit`):**
   - 9 physical fabrics (`gauze` → `comforter`), greedy DAG `EightBatch` 8-wide AVX2 disjoint-batch XPBD solver (**196.6 Hz** full / **262.9 Hz** LOD for 50 garments), bit-exact `DRF3`/`MSH1` codecs, swept capsule contacts with Coulomb friction, cavity pocket pressure, and area-preserving dynamic cloth cutting.
3. **NeuralClouds Volumetric Shader (`NeuralClouds/` → `Engine/bin/plasma-clouds`):**
   - Two neural networks trained from scratch in pure Blood with analytical backprop + Adam (~6 s on 24 threads): periodic 4-level 3D Instant-NGP `HashDensityNet` (`16,794` params) + 8-wide AVX2 Residual SiLU `ScatterNet` (`1,012` params, 4 KB L1-hot) distilled from an 8-order + 16-path Monte Carlo cloud radiosity teacher, serialized into `70 KB` CRC32-verified [Assets/NeuralClouds.pnc](Assets/NeuralClouds.pnc).
4. **Native `.p4` Studio Editor & Cinema Path Tracer (`Engine/src/`):**
   - 59-joint procedural character tailoring, FK/IK/DQS rigging, facial targets, 24-actor crowds, hardware EGL/GL light-space shadows with CPU fallback, Cinema depth-of-field raytracer, `.obj` rig fitting, and `.glb` export.

---

## Live 60 fps Flight Viewport (100% Pure Blood)

From the package root on Linux with an X11 or XWayland display:

~~~bash
./Engine/bin/plasma scene/Flight.pflight
# or with options:
./Engine/bin/plasma flight scene/Flight.pflight live --width 1280
./Engine/bin/plasma flight scene/Flight.pflight live --width 1280 --full --clean
~~~

Inside the live viewport (Living Vascular Studio UI):
- **Pulsing Heart & Arterial Timeline**: Click the beating liquid-glass **Heart** (or press `Space`) to Play/Pause — it beats with a systolic lub-dub and swirling plasma corpuscles while playing, and shifts to a calm resting pulse with deflated dark veins when paused. Use `<`/`>` (`Left`/`Right`) to step 24 Hz frames, click any of the 7 vascular chapter nodes (`1`–`7`) to jump directly to Silk, Charge, Launch, Board, Chase, Portrait, or Finale, or scrub along the glowing Timeline Artery.
- **Floating Bento Nav & Right-Side Vascular Spine (`Nodes` / `Tab`)**: Headerless floating rounded bento blood pills (`Plasma 1.0 | Flight`, live scrolling ECG `60 FPS` pill, `Auto`/`Full`, `Nodes`, `Clean`, `Save`, `Snap`) are threaded by a live sky artery — clicking or hovering any pill sends an animated arterial blood bolus surging into the highlighted pill and down the far-right studio spine (**Cloth Physics** and **Effects & Film** hubs, curved inward capillaries into every toggle, slider, and liquid-drop Silk Dye preset, down to the bottom-right dock intake valve). Toggle `C` Cloth (120 Hz XPBD silk), `T` Tie physics, `F` Optics, `V` Volumetric clouds (`480 × 270` quincunx), `M` Shutter blur, `B` Bloom; drag vascular sliders for Wind, Stiffness, Exposure, Shutter, Bloom; click any of the 6 Silk Dye presets.
- **Camera, ECG Telemetry & Save**: Watch the live scrolling ECG heartbeat & FPS badge in the top bar; drag the canvas to pan, scroll wheel to zoom, `R` reset camera, `H` hide/show HUD (`Clean`), `Save` `.pflight`, `Snap` save PNG.

Reproducible Flight benchmarks and real native X11 server-fenced desktop trials:

~~~bash
./Engine/bin/plasma flight scene/Flight.pflight bench 60 1280 0.0 --ui
./Engine/bin/plasma flight scene/Flight.pflight trial 2010 1280 0.0 --ui
./Engine/bin/plasma flight scene/Flight.pflight snap 12 build/flight-live.png 1280 --ui
~~~

---

## Quickstart: NeuralClouds, ThreadFit, Studio `.p4` & Benchmarks

~~~bash
# 1. Interactive NeuralClouds live X11 viewer & 1080p render
./Engine/bin/plasma-clouds live 1280 720 --preset golden --weights Assets/NeuralClouds.pnc
./Engine/bin/plasma-clouds render build/clouds.png 1920 1080 --preset shinkai --weights Assets/NeuralClouds.pnc --steps 136

# 2. Interactive ThreadFit cloth simulator & 9-fabric studio showcase
./Engine/bin/plasma-threadfit live courier 1024 640 --material linen
./Engine/bin/plasma-threadfit render drape9 build/drape9.png 1280 720 --frame 110
./Engine/bin/plasma-threadfit check --bench

# 3. Interactive .p4 studio character editor (60 fps + live facial controls)
mkdir -p build
cp -n Examples/Headliner8.p4 build/Headliner.p4
./Engine/bin/plasma edit build/Headliner.p4 --play --face

# 4. Run the complete Blood vs. C++ vs. Rust vs. Blender benchmark suite
./scripts/bench_all
~~~

---

## Flight 0.9 Offline Delivery & Custom Takes (Preserved)

From the package root on Linux, render a 1080p still, run the cloth audit, or direct your own editable copy:

~~~bash
chmod +x Engine/bin/plasma scripts/{build,render,render60,review,check,reimport,benchmark,bench_all}
mkdir -p build
./Engine/bin/plasma flight scene/Flight.pflight still 12 build/silk.png 1920 3
./Engine/bin/plasma flight scene/Flight.pflight audit
cp -n scene/Flight.pflight scene/MyTake.pflight
~~~

Change the cloth line in the copy to `cloth 1 0.55 1.45 1` for a calmer take, keeping it beside the same data files:

~~~bash
./Engine/bin/plasma flight scene/MyTake.pflight still 12 build/quieter.png 1920 3
./Engine/bin/plasma flight scene/MyTake.pflight mesh 12 build/flight.obj
./scripts/render build/MyTake.mp4 1920 3 scene/MyTake.pflight
./scripts/render60 build/MyTake-60fps.mp4 1920 scene/MyTake.pflight
~~~

**Offline review desk:** Open [Review/index.html](Review/index.html) in a modern browser with H.264 support (when `Review/*.mp4` are present) to drag-compare Prisma C++ vs. Plasma Pure Blood frame-by-frame.

---

## Documentation Map

| Document | Purpose |
| --- | --- |
| [AGENT_SPEC.md](AGENT_SPEC.md) | ~1k-token one-shot CLI & `.p4` reference for AI coding agents (also `plasma://agent-spec`) |
| [mcp/README.md](mcp/README.md) | Zero-dependency Node stdio MCP server setup & tool reference |
| [BENCHMARKS.md](BENCHMARKS.md) | Complete Blood vs. C++ vs. Rust vs. Blender 5.2.3 LTS benchmark results & methodology |
| [AGENT_AUTHORING_GUIDE.md](AGENT_AUTHORING_GUIDE.md) | Handbook for developers & AI coding agents to build Blender-like 3D in pure Blood |
| [CREDITS.md](CREDITS.md) | Full upstream attribution (BloodLang, Prisma, ThreadFit, NeuralClouds, papers) & licensing boundaries |
| [REPO_LEDGER.md](REPO_LEDGER.md) | Complete file/LOC provenance inventory & public-vs-private separation map |
| [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) | Sanitized public GitHub release procedure & license checklist |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Pure-Blood coding standards, SIMD/determinism rules, and PR verification gates |
| [HISTORY.md](HISTORY.md) | Evolution from Blood 0.0.20 & Plasma 0.3 → 1.0 |
| [STUDIO.md](STUDIO.md) | Interactive `.p4` character, camera, material, face, rig, and recipe guide |
| [CLOTH.md](CLOTH.md) | Directing the silk & tie in Flight (wind, stiffness, dye, audit) |
| [RESULTS.md](RESULTS.md) & [RESULTS-0.8.md](RESULTS-0.8.md) | Detailed Flight 1.0/0.9 and Studio 0.8 verification reports |
| [BUILD.md](BUILD.md) | Offline Blood 0.0.20 compiler bundle, rebuild steps, and optional Prisma reimport |
| [AGENTS.md](AGENTS.md) | Low-level source map and regression commands for Plasma maintainers |

---

## Licensing & Attribution Notice

- **Blood Compiler (`0.0.20`)** is developed by Anomaly under the MIT License — notices preserved in [Engine/notices/](Engine/notices/).
- **Plasma Engine Core, `NeuralClouds/`, `ThreadFit/`, `benchmarks/`, `mcp/`** are pure-Blood engine & tooling code released under the MIT License (see [LICENSE](LICENSE)).
- **Proprietary Brand & Private Production Assets:** GUAP.DAD, Handsome Helpdesk, Dashing Digital logos (`Assets/*.pimg`), private `Flight.zip` source/tracks (`reference/Prisma/`, `scene/*.p9`, `scene/sky.vol`, `scene/Flight.wav`), and showcase videos are **All Rights Reserved** and are excluded from public open-source code redistribution. See [CREDITS.md](CREDITS.md) for full details.
