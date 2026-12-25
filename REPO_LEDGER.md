# Plasma 1.0 Repository Provenance Ledger

This ledger tracks every directory, source subsystem, binary asset, proof artifact, and external dependency in `/home/falcon/Documents/New project/Plasma-1.0`, classifying each item by **origin**, **code volume**, **ownership**, and **public GitHub release disposition**.

**Repository Snapshot:** Branch `main` (base commit `ad619b3`: *"Plasma 0.9 — Flight scene, Blood cloth, renderer, comparison and studio"*) + Plasma 1.0 real-time engine, NeuralClouds, ThreadFit, Field Desk, Crimson Eclipse, Handsome Helpdesk Anime Intro, and Benchmark Suite additions.

---

## 1. Pure-Blood Source Code Inventory

| Directory | Files | Lines of Blood | Standalone Binary | Architecture & Provenance | Public Repo Status |
| --- | ---: | ---: | --- | --- | --- |
| `Engine/src/` (Core + Studio + Flight 0.9/1.0) | 197 | 31,905 | `Engine/bin/plasma` | Original pure-Blood 3D engine: math, BVH, raytracer, X11 `.p4` studio editor, 59-joint rig, EGL/GL depth, Flight 0.9 offline (`flight9_*`, `cloth9*`, `sky9*`, `fx9*`) and Flight 1.0 60 fps real-time (`flight10_*`) | **Publish (Core Engine)** |
| `Engine/src/field_desk*.blood`, `eclipse*.blood` | 4 | 2,630 | `Engine/bin/plasma` | GUAP.DAD showcase procedural scenes (`fielddesk`, `eclipse`) built on Plasma 1.0 | **Review / Brand-Specific** |
| `Engine/src/intro_*.blood` (V6 Canonical Master) | 10 | **23,279** | `Engine/bin/plasma` | Handsome Helpdesk 74.9 s 5-Act Anime Intro (`intro_core`, `intro_act1..5`, `intro_v6`, `intro_threadfit`, `intro_neural_clouds`, `intro_tests`) — Canonical `mini.hpp` Guapagatchi V6 Master (`210/210` core tests PASS, `0` lint findings) | **Brand Showcase (Optional Separate Pack)** |
| `NeuralClouds/` | 8 | 4,228 | `Engine/bin/plasma-clouds` | Pure-Blood trainable Instant-NGP 4-level periodic `HashDensityNet` + AVX2 `ScatterNet` volumetric cloud shader + X11 live viewer + Adam backprop | **Publish (Open Source)** |
| `ThreadFit/` | 13 | 9,890 | `Engine/bin/plasma-threadfit` | Pure-Blood AVX2 8-wide disjoint-batch XPBD cloth engine, `DRF3`/`MSH1` codec, 9 fabrics, swept capsule contacts, pocket pressure, crowd LOD, dynamic cutting | **Publish (Open Source)** |
| **Total Pure-Blood Source** | **232** | **71,932** | 3 binaries | **Zero C++ / Zero GLSL / Zero external graphics or ML crates** | — |

> **Canonical V6 Intro Master Verification:** `Masters/Handsome-Helpdesk-Intro-Plasma-1080p30.mp4` (`334.58 MB`, SHA-256 `616ac16aeb0f41b631f66d8bb5eb586f65e8ee85337199ce14350d0cef272ae8`) — built from the 10-module, 23,279-LOC intro pipeline with `210/210` Blood tests passing and `0` lint findings.

---

## 2. Directory-by-Directory Provenance & Size Ledger

| Path | Approximate Size | Origin & Contents | Git Tracked? | Public Open-Source Disposition |
| --- | ---: | --- | --- | --- |
| `Engine/src/` | ~1.2 GB (incl. `.blood/` cache) | 211 `.blood` files (57,814 LOC) + local `.blood/` compiler cache (`Engine/src/.blood/` is gitignored) | Source: Yes / `.blood/`: No | **Include `.blood` source**; NEVER push `.blood/` cache |
| `Engine/bin/` | 6.6 MB | Compiled Linux x86-64 binaries (`plasma`, `plasma-clouds`, `plasma-threadfit`) | No (gitignored) | **Exclude from Git**; publish via GitHub Releases |
| `Engine/notices/` | 44 KB | Blood MIT `LICENSE`, `THIRD-PARTY-NOTICES.md`, `UNICODE-LICENSE.txt`, `DejaVu.txt` | Yes | **Include (Mandatory Compliance)** |
| `NeuralClouds/` | 95 MB (incl. `.blood/` cache) | 8 `.blood` files + `README.md` (`.blood/` cache gitignored) | Source: Yes / `.blood/`: No | **Include `.blood` source + `README.md`** |
| `ThreadFit/` | 86 MB (incl. `.blood/` cache) | 13 `.blood` files (`.blood/` cache gitignored) | Source: Yes / `.blood/`: No | **Include `.blood` source** |
| `Examples/` | 3.3 MB | 36 `.p4` studio scenes, `.rig4` skeletons, `Model.obj`, `Claw/` generator | Yes | **Include (Open Source Examples)** |
| `Recipes/` | 28 KB | 6 `.plasma` declarative render/verification recipes | Yes | **Include** |
| `scripts/` | 36 KB | `build`, `check`, `benchmark`, `bench_all`, `measure.py`, `reimport`, `render`, `render60`, `review` | Yes | **Include** |
| `benchmarks/` | < 5 MB | Reproducible Blood vs C++ vs Rust vs Blender + Micro 3D Engine (`Bob 1.2`, `Prisma C++20`, `Three.js`, `Blender 5.2.3`) harnesses (`run_suite.py`, `bench_micro_engines.py`) + `results.json` & `micro_engines_results.json` | Yes (source + JSON) | **Include source + JSON**; gitignore `benchmarks/bin/` & `benchmarks/out/` |
| `Proof/` | 64 MB | Historical verification outputs: `Comparison.jsonl`, 0.8 desktop trials, `Flight/` & `Flight10/` timings, `Prisma/` `.ppm` references | Yes | **Include JSON/JSONL/time logs**; consider Git LFS or release asset for `Proof/Prisma/*.ppm` |
| `Images/` | 21 MB | Documentation PNG/JPG renders (`Flight-live.png`, `Native.png`, `Materials.png`, etc.) | Yes | **Include key README images** (keep repo slim) |
| `Assets/NeuralClouds.pnc` | 70 KB | Trained CRC32-verified neural cloud weights (trained from scratch in pure Blood) | Untracked (addable) | **Safe to Publish** (100% original Blood-trained weights) |
| `Assets/Company.glb`, `Assets/Headliner.glb` | 21.1 MB | Plasma-exported procedural GLB character meshes | Yes | **Optional / Git LFS or Regenerate via `plasma glb`** |
| `Assets/StylizedHands.phands` | 388 KB | Exported 17-bone DQS hand rig from `Stylized-Hands.zip` / `Ruce.blend` | Untracked | **Audit upstream `.blend` license before public push** |
| `Assets/*Logo.pimg`, `DashingDigital*.pimg`, `PixelGuap.pimg` | 2.5 MB | Proprietary GUAP.DAD / Handsome Helpdesk / Dashing Digital brand logos | Untracked | **EXCLUDE from public repo (Proprietary Brand Pack)** |
| `scene/` | 221 MB | Imported `Flight` binary tracks (`*.p9`, `sky.vol`, `Flight.wav`, `Flight.pflight`) | Yes (local snapshot) | **EXCLUDE from public GitHub** (derived from private `Flight.zip`) |
| `reference/Prisma/` | 6.7 MB | Original C++ `Flight` scene source from `Flight.zip` | Yes (local snapshot) | **EXCLUDE from public GitHub** (private upstream archive) |
| `import/` | 32 KB | C++20 `extract.cpp` & Blood `clouds` packer for Flight reimport | Yes | **Keep as optional importer docs / verify Prisma boundary** |
| `Dependencies/` | 120 MB | `blood-0.0.20-linux-x86_64.tar.gz` + `prisma-render/include/` | No (gitignored) | **EXCLUDE from Git** (link official Blood release URL instead) |
| `Review/` | 275 MB | Offline synchronized browser player (`index.html`) + rendered `*.mp4` | `index.html` Yes / `*.mp4` No | **Keep `index.html`; exclude `*.mp4` from Git** |
| `Masters/` | 489 MB | Rendered 1080p PNG/MP4 masters (`Flight-Plasma-1.0-1080p60.mp4`, `Handsome-Helpdesk-Intro-Plasma-1080p30.mp4`, etc.) | No (should be gitignored) | **EXCLUDE from Git** (host via Releases / CDN / social) |
| `Launch/` | Variable | Editable launch walkthrough, viral tweet copy, screenshots, infographics, and launch videos | Docs: Yes / Media: No | **Keep Markdown docs; gitignore large generated videos/images** |
| `build/` | 256 MB | Extracted local Blood compiler (`build/compiler/`), scratch outputs | No (gitignored) | **EXCLUDE from Git** |

---

## 3. Evolution & Commit Lineage Summary

| Generation | Milestone | Key Modules Added | Verified Proof Files |
| --- | --- | --- | --- |
| **0.3** | Studio Raytracer & Procedural Character Core | `engine`, `pin`, `form`, `tailor`, `hair`, `carry`, `atelier`, `recipe`, `stage`, `glb` | `Proof/Comparison.jsonl` (64/75 pixel-exact vs C++ Prisma) |
| **0.4** | Native X11 `.p4` Editor & Rig Fitting | `document`, `native_*`, `rig4*`, `builder4`, `raster4`, `interface4`, `picker4` | `Engine/SCENE.md`, `STUDIO.md` |
| **0.5** | Parallel 60 Hz Playback & Studio HDR | `raster5`, `camera5`, `light5`, `timing5`, `native_present5` | `Proof/Live.jsonl` |
| **0.6** | Character, Material & Director Tools | `look6*`, `motion6*`, `crowd6`, `inspector6`, `veins6`, `tools6` | `Proof/Materials.jsonl`, `Proof/Director.jsonl` |
| **0.7** | Cinema DoF Raytracer & SIMD Multi-Actor Skinning | `skin7`, `batch7`, `cast7`, `crowd7`, `cinema7*`, `lens7`, `reel7` | `Proof/Quartet-Audit.json` |
| **0.8** | Live Facial Performance, GPU Depth & Auto LOD | `face8*`, `light8*`, `lod8`, `device8`, `reel8` | `RESULTS-0.8.md`, `Proof/Long-Portrait8.jsonl` (60.005 fps, 0 skips) |
| **0.9** | Offline `Flight` Film & 120 Hz Blood Cloth | `flight9*`, `cloth9*`, `sky9*`, `disc9`, `shutter9`, `fx9*` | `RESULTS.md`, `Proof/Flight/Matched/summary.json` (2.54× faster vs Prisma C++, 63.1% less RSS) |
| **1.0** | Live 60 fps `Flight` + NeuralClouds + ThreadFit + Canonical V6 Intro | `flight10_*`, `NeuralClouds/`, `ThreadFit/`, `field_desk`, `eclipse`, `intro_*` (incl. `intro_v6`, 10 modules / 23,279 LOC) | `Proof/Flight10/trial-full.json` (60.000 fps, 0/2010 skips, 547.4 MiB RSS), `benchmarks/results.json`, `benchmarks/micro_engines_results.json` (`178.89 FPS` `bench5`, `20.8×` vs Bob 1.2), `210/210` tests PASS |

---

## 4. Clean Separation Policy (Open-Source Engine vs. Private Brand Pack)

To keep the public GitHub repository **legally clean, lightweight (< 25 MB clone), and 100% reproducible**:
1. **Public Repo (`plasma-engine`)**: Contains `Engine/src/` (core + studio + Flight engine + ThreadFit + NeuralClouds), `NeuralClouds/`, `ThreadFit/`, `Examples/`, `Recipes/`, `Assets/NeuralClouds.pnc`, `benchmarks/`, `scripts/`, `Engine/notices/`, and all technical Markdown documentation.
2. **Private Brand / Production Pack (kept local or in private repo)**: Contains `Assets/*Logo.pimg`, `Assets/DashingDigital*.pimg`, `Assets/PixelGuap.pimg`, `Assets/StylizedHands.phands` (until `.blend` license verified), `scene/*.p9`, `scene/sky.vol`, `scene/Flight.wav`, `reference/Prisma/`, `Dependencies/`, `Masters/`, and `Review/*.mp4`.
3. See [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) for the exact step-by-step sanitization and `git` publishing procedure.
