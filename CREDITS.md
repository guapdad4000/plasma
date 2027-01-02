# Credits, Attributions & Licensing Boundaries

**Plasma 1.0** is a pure-Blood 3D character studio, cloth physics simulator, neural volumetric cloud renderer, and real-time 60 fps viewport. This file formally credits every upstream language, compiler, renderer lineage, solver architecture, 3D asset, academic reference, and system tool incorporated into or referenced by the repository, and draws a clear licensing boundary between open-source engine code and proprietary brand/production assets.

---

## 1. Language, Compiler & Runtime

### BloodLang (`blood 0.0.20`)
- **Authors / Maintainer:** Anomaly (`anomalyco/blood`)
- **Version Pinned:** `blood 0.0.20` (`#46d1449e`, store vintage `#c0ae8ad1`)
- **Archive Reference:** `Dependencies/blood-0.0.20-linux-x86_64.tar.gz` (SHA-256: `84c56ebaf9043debfb346ecb1e1463bfe58f95ad533884f2b26b890d7d7d91c7`)
- **Upstream URL:** <https://github.com/anomalyco/blood>
- **License:** MIT License — full license and upstream third-party notices preserved in [Engine/notices/LICENSE](Engine/notices/LICENSE) and [Engine/notices/THIRD-PARTY-NOTICES.md](Engine/notices/THIRD-PARTY-NOTICES.md).
- **What Plasma uses from Blood:**
  - Native LLVM-backed AOT compiler (`blood build --release --opt 3 --lto full`)
  - Explicit algebraic effect system (`needs { std.tasks.Tasks, std.sys.Fs, ... }`, `fails { ... }`) and memory-safe generational/region value semantics
  - First-class 8-wide AVX2 SIMD primitives (`std.simd.f32x8`, `std.simd.i32x8`, `std.simd.u32x8`, fused multiply-add `fma`)
  - Built-in work-stealing thread pool (`std.tasks.PoolTasks`, `std.tasks.par_for_chunks_mut`)
  - Zero-dependency standard library (`std.bytes`, `std.hash.crc32`, `std.sync.Atomic`, `std.sys.Unix` / X11 socket I/O)

### Blood Compiler Third-Party Notices
The pinned Blood 0.0.20 standard library and toolchain include derived tables/algorithms documented verbatim in [Engine/notices/THIRD-PARTY-NOTICES.md](Engine/notices/THIRD-PARTY-NOTICES.md), including:
- **Unicode Character Database** (Unicode License V3 — [Engine/notices/UNICODE-LICENSE.txt](Engine/notices/UNICODE-LICENSE.txt))
- **DejaVu / Bitstream Vera Fonts** ([Engine/notices/DejaVu.txt](Engine/notices/DejaVu.txt))
- **Zstandard** (BSD License, Meta Platforms), **libdeflate** (MIT, Eric Biggers / Google LLC), **Ghostty / `libghostty-vt`** (MIT, Mitchell Hashimoto), **notcurses** (Apache 2.0, Nick Black), **Project Wycheproof** (Apache 2.0, Google LLC), **musl** (MIT, Rich Felker), **FDLIBM** (Sun Microsystems permissive notice), **Brotli RFC 7932** (MIT), **image-rs** (MIT/Apache 2.0), and **tree-sitter-javascript** (MIT).

---

## 2. Engine Lineage & Incorporated Subsystems

### Plasma Engine (`0.3` → `1.0`)
- **Scope:** Core 3D geometry, BVH acceleration, procedural character tailoring & 59-joint skeletal rigging, native X11 editor (`.p4` revisions 1–5), Studio HDR / Cinema depth-of-field raytracer, EGL/GL light-space depth pass, and the 100% pure-Blood real-time 60 fps Flight 1.0 viewport (`Engine/src/`).
The core implementation is in `Engine/src/`. Run `scripts/check` for release and guarded tests. The standalone packages have separate tests.

### Prisma C++ Reference & `Flight` Scene Architecture
- **Upstream Reference:** `Mdx2025/prisma-render` (header snapshot at commit `f07344515cd99cd001a8ac2b4f629a60ac960b66`, kept locally in `Dependencies/prisma-render/include/` for controlled benchmarking & asset reimport only) and the original procedural C++ `Flight` scene source in `reference/Prisma/Source/`.
- **What was ported / rebuilt:**
  - Frozen Pinstripe `.pbp` validation fixtures (`Proof/Prisma/`, `Recipes/Controls.plasma`) and `atelier_models.blood` / `lab_mist.blood` parity baselines.
  - The `Flight` 33.5 s film pipeline was re-architected and rebuilt in pure Blood (`Engine/src/flight9_*.blood` for offline 1080p24 delivery and `Engine/src/flight10_*.blood` for interactive 60 fps real-time playback), replacing harmonic silk curves with true 120 Hz XPBD cloth physics (`cloth9.blood` / `flight10_cloth.blood`).
- **Licensing Note:** The local `prisma-render` header snapshot had no top-level license file and `reference/Prisma/Source/` originates from the private `Flight.zip` archive (SHA-256 `d6d173767314a8c254888253f39945cec636530c405ae7b469de8c8bf5830710`). **Do NOT include `Dependencies/prisma-render/` or `reference/Prisma/` in a public open-source push** without explicit upstream license clearance.

### ThreadFit XPBD Cloth Simulation Engine (`ThreadFit/` → `Engine/src/intro_threadfit.blood`)
- **Origin:** Pure-Blood architectural port & native implementation of the ThreadFit garment physics specification (`Dynamics.h`, `batches.inl`, `Project8.inl`, `Wind.inl`, `WindBatch.inl`, `Inertia.inl`, `Pressure.inl`, `Contact.inl`, `Surfaces.cpp`, `OrderedLayers.inl`, `Flow.cpp`, `Draw.inl`, `Crowd.cpp`, and the 9 physical fabrics in `materials.json` + Wind-1 presets).
- **Blood Implementation:** `ThreadFit/` (13 `.blood` files, 9,890 LOC, standalone CLI `plasma-threadfit`) and integrated engine module `Engine/src/intro_threadfit.blood` (908 LOC).
- **Key Features:** Bit-exact `DRF3` / `MSH1` binary codec, 8-wide AVX2 disjoint-batch XPBD constraint scheduler (`EightBatch`), swept capsule collision with Coulomb friction, 3-band cubic B-spline wind gusts, cavity pocket pressure solver, non-inertial frame inertia, continuous camera-projection crowd LOD, dynamic area-preserving cloth cutting, and 9 physical fabrics (`gauze`, `silk`, `cotton`, `linen`, `denim`, `winter`, `sheet`, `quilt`, `comforter`).
- **Academic Foundations:**
  - Macklin, Müller, & Chentanez (2016), *"XPBD: Position-Based Simulation of Compliant Constrained Dynamics"*, ACM SIGGRAPH Motion in Games (MIG 2016).

### NeuralClouds Volumetric Cloud Engine (`NeuralClouds/` → `Engine/src/intro_neural_clouds.blood`)
- **Origin:** Built from scratch in 100% pure Blood (`NeuralClouds/`, 9 `.blood` files, standalone CLI `plasma-clouds` + integrated `Engine/src/intro_neural_clouds.blood`, checkpoint `NeuralClouds/neural_clouds_v6.pnc`).
- **Neural Architecture:**
  - `HashDensityNet` (16,794 parameters): Seamlessly periodic 4-level 3D multi-resolution spatial hash-grid (`res = [4, 8, 16, 32]`, `T = 2048`, `F = 2`) + periodic Fourier encoding + `14 -> 24 -> 2` SiLU MLP trained with analytical backpropagation & Adam directly in Blood.
  - `ScatterNet` (612 parameters, 2.4 KB L1-hot): `16 -> 16 -> 16 -> 4` Residual LeakyReLU MLP with smooth Softplus HDR output, evaluated 8 rays at a time via `std.simd.f32x8.fma`, distilled from an unbiased 36-bounce 3D Woodcock Delta-Tracking + NEE volumetric path tracer in pure Blood.
- **CloudLab 8-Family Volumetric Upgrade (`NeuralClouds/cloudlab_cpu.blood`):**
  - **Upstream Reference:** **Cloud Lab** (<https://github.com/lovisdotio/cloud-lab>) — **MIT License**, Copyright (c) 2026 **Lovis Odin**.
  - **What was ported into pure Blood:** 8 seeded meteorological cloud families (`cumulus`, `cumulonimbus`, `cirrus`, `lenticular`, `mammatus`, `stratocumulus`, `supercell`, `sea`) generated as smooth-union ellipsoid SDF scaffolds (`112×80×112`), parallel `96³` seamless Value+Worley 3D noise synthesis, 4-channel 3D volumetric visibility & neighbor-irradiance mip cache, deterministic closed-form 4D airflow advection, 4-lobe Henyey-Greenstein silver lining (`g=0.89`), 8 spectral lighting rigs, 3D clear-air god-rays, and edge-preserving bilateral denoise — fused directly with Plasma's 8-wide AVX2 `ScatterNet`.
- **Academic & Industry Foundations:**
  - Müller, Evans, Schied, & Keller (2022), *"Instant Neural Graphics Primitives with a Multiresolution Hash Encoding"* (Instant-NGP), ACM Transactions on Graphics (SIGGRAPH 2022).
  - Wrenninge (2013), *"Oz: The Great and Volumetric"*, SIGGRAPH 2013 Course: Production Volume Rendering (multi-octave multiple scattering approximation).
  - Schneider & Vos (2015), *"The Real-Time Volumetric Cloudscapes of Horizon: Zero Dawn"*, SIGGRAPH 2015 (Perlin-Worley cumulus morphology & Beer-Powder edge term).
  - Jimenez (2014), *"Next Generation Post Processing in Call of Duty: Advanced Warfare"* (Interleaved Gradient Noise raymarch jitter).
  - Troy Sobotka & Blender Foundation (AgX filmic color transform concepts).

### Stylized Hands (`Stylized-Hands.zip` / `Ruce.blend` → `Assets/StylizedHands.phands`)
- **Asset:** `Assets/StylizedHands.phands` (388 KB packed binary `PHND` v1 — dual-side 17-bone FK/DQS studio anime hand rig, 2,724 vertices with 4-weight bone skinning, nail/pigment channels, and 4 baked hand presets plus procedural pose blends).
- **Source Provenance:** Exported from `Ruce.blend` (`Stylized-Hands.zip`) into Plasma's binary `.phands` rig format for Dual-Quaternion Skinning (`IntroDualQuat` in `Engine/src/intro_core.blood`).
- **Academic Reference for DQS:** Kavan, Collins, Žára, & O'Sullivan (2007), *"Skinning with Dual Quaternions"*, ACM I3D 2007.
- **Licensing Note:** Verify the original creator license of `Stylized-Hands.zip` / `Ruce.blend` before bundling `Assets/StylizedHands.phands` in any public open-source distribution (see [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md)).

---

## 3. Proprietary Brand & Creative Assets (NOT Open-Sourced Under Engine License)

The following assets belong exclusively to **GUAP.DAD / Handsome Helpdesk / Dashing Digital** (`akeem-retro-hub` & GUAP.DAD Brand Bible). They are **All Rights Reserved** and are strictly separated from any MIT/Apache-2.0 open-source license applied to the Plasma engine code:

| Asset / File | Owner / Brand | Redistribution Status |
| --- | --- | --- |
| `Assets/HandsomeHelpdeskLogo.pimg` | GUAP.DAD / Handsome Helpdesk | **Proprietary — Keep Private** |
| `Assets/DashingDigitalColor.pimg` | Dashing Digital | **Proprietary — Keep Private** |
| `Assets/DashingDigitalSilver.pimg` | Dashing Digital | **Proprietary — Keep Private** |
| `Assets/GuapDadLogo.pimg` | GUAP.DAD | **Proprietary — Keep Private** |
| `Assets/PixelGuap.pimg` | GUAP.DAD | **Proprietary — Keep Private** |
| `scene/Flight.wav`, `scene/*.p9`, `scene/sky.vol` | Original `Flight.zip` production | **Private Production Archive — Do Not Redistribute** |
| `Masters/*.mp4`, `Review/*.mp4` | Rendered film/intro masters | **Showcase Media (Release Separately, Not in Git)** |
| `Engine/src/intro_*.blood`, `field_desk.blood`, `eclipse.blood` | GUAP.DAD / Handsome Helpdesk Productions | **Brand-Specific Scenes — Separate or Re-license Explicitly** |

---

## 4. Peer Micro-3D Engines & Rendering Baselines Benchmarked

Plasma 1.0 is benchmarked openly and respectfully against peer CLI/micro-3D and production renderers in [BENCHMARKS.md](BENCHMARKS.md) (`benchmarks/micro_engines_results.json` & `benchmarks/results.json`). None of the external binaries below are bundled in the public repository; they are credited as independent upstream projects:

- **Bob 1.2 (`bob-linux-x86_64`, 1.16 MB static binary):** <https://github.com/Bndrwe/bob> — Fast Sculta-Pipe compatible micro-3D CLI renderer benchmarked directly in Tests A & B (`314.1 ms` knot, `2,517.1 ms` Pinstripe hero).
- **Prisma Render (`Mdx2025/prisma-render`):** <https://github.com/Mdx2025/prisma-render> — C++20 path-tracing renderer and original reference baseline for Plasma's Pinstripe and `Flight` comparisons (`470.7 ms` knot, `400.5 ms` Pinstripe hero, `7.500 s` 10-frame 1080p 3×3 Flight).
- **Sculta:** Referenced honestly via Bob 1.2's published 31-part `.pipe` suite (~`2.0×` slower than Bob on average); not installed locally, so not directly timed.
- **Baku (`anomalyco/baku`):** <https://github.com/anomalyco/baku> — Psychoscript / warm headless Blender CLI wrapper by Anomaly; `ba` CLI not installed locally, with the underlying **Blender 5.2.3 LTS Cycles CPU** engine benchmarked directly instead.
- **Three.js (Headless Chrome WebGL):** <https://threejs.org/> — WebGL studio renderer benchmarked in Test A (`448.1 ms`, `232.7 MiB` RSS).
- **Blender 5.2.3 LTS (Blender Foundation, GPL-2.0+):** <https://www.blender.org/> — C++ Cycles CPU 24-thread baseline in both the 1080p suite and the `800×800` Micro 3D Engine Speed Test.

---

## 5. System Tooling & Verification Stack

- **LLVM / Clang 21 & LLD 21:** Code generation and LTO linking backend invoked by `blood build --release --opt 3 --lto full`.
- **X11 / XWayland Protocol & EGL / OpenGL System Loaders (`libEGL`, `libGL`):** Direct Unix-socket X11 window presentation (`native_window.blood`, `flight10_live.blood`) and optional hardware light-space depth pass (`device8.blood`).
- **FFmpeg (`libx264`, `aac`, `ffprobe`):** H.264 BT.709 video encoding, audio muxing, and YUV420p SSIM/PSNR quality auditing.
- **GCC (`g++ 15.2.0`) & Rust (`rustc 1.95.0`):** Cross-language benchmark harnesses in `benchmarks/` (and optional C++20/OpenMP reference importer in `import/`).
- **Blender 5.2.3 LTS:** Optional `.glb`/`.blend` asset export validation and CPU Cycles benchmark baseline (`benchmarks/blender_compare.py`).
- **GNU `time` & Python 3 (stdlib):** Wall-clock timing, peak resident memory (RSS) telemetry, and benchmark result aggregation.

## Garage R29

*Service Hours* is an 80M production. The field guide contains flattened production stills and diagrams for identifying the benchmark. The marks and the featured likeness remain with their owners. The standalone example contains the static environment and lens track. The actor, logo source files, sound mix and Studio project are excluded.

The environment uses surface information derived from [Poly Haven CC0 materials](https://polyhaven.com/license). Source artists and maps are listed below.

- Jenelle van Heerden — [Garage Floor](https://polyhaven.com/a/garage_floor)
- Dimitrios Savva — [Hangar Concrete Floor](https://polyhaven.com/a/hangar_concrete_floor) and [Smooth Concrete Floor](https://polyhaven.com/a/smooth_concrete_floor)
- Rob Tuytel — [Damaged Concrete Floor](https://polyhaven.com/a/damaged_concrete_floor), [Dirty Concrete](https://polyhaven.com/a/dirty_concrete) and [Concrete](https://polyhaven.com/a/concrete)

The wayfinding graphics use rasterized lettering from Liberation Sans and OSP-DIN. The example includes no font software.

## Motion, materials and capture

- The 223 standalone [Ajian Motion](Engine/Motion/README.md) tracks, portable skeleton and catalog come from the pinned Ajian Motion 6.5 snapshot. See the [MIT license](Engine/Motion/Ajian/LICENSE), [motion license](Engine/Motion/Ajian/MOTIONS-LICENSE.txt) and [license map](Engine/Motion/Ajian/NOTICE.md). No upstream character bundle is included.
- [Relief](Engine/Relief/README.md) credits Guillermo Siles for the surface rendering reference. The five procedural materials and shader implementation are in Blood.
- [Witness](Engine/Witness/README.md) reads the public Witness folder format. Both included test takes are simulated.
- The [Cloud Lab license](NeuralClouds/CloudLab-LICENSE) accompanies the standalone CloudLab implementation.
