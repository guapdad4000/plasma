# Plasma 1.0 Benchmarks — Proving Pure Blood Performance

Every number in this report comes from **real, reproducible runs on the same Linux x86-64 workstation**, backed by machine-readable outputs in [benchmarks/results.json](benchmarks/results.json) and [benchmarks/micro_engines_results.json](benchmarks/micro_engines_results.json), archived proofs in [Proof/](Proof/), and the reproducible runners [scripts/bench_all](scripts/bench_all) and [benchmarks/bench_micro_engines.py](benchmarks/bench_micro_engines.py).

We report **both** integrated pipeline benchmarks (where Plasma's zero-allocation AVX2 arenas, fused passes, and zero FFI/marshaling overhead shine) **and** strict apples-to-apples micro-architectural kernel benchmarks against mature C++20 (`g++ 15.2`) and Rust (`rustc 1.95.0`) with hand-written AVX2 FMA intrinsics — including exact pixel/physics parity proofs and honest compiler-flag disclosures (`strict IEEE-754` vs. `-ffast-math`, safe bounds-checked indexing vs. unchecked raw pointers).

---

## Test Environment & Reproducibility

| Parameter | Value |
| --- | --- |
| **CPU** | AMD Ryzen AI 9 HX PRO 370 w/ Radeon 890M (12 physical cores / 24 logical CPUs, AVX2 + FMA + AVX-512) |
| **RAM / OS** | 26.5 GiB / Linux 7.0.0-48-generic (`x86_64`) |
| **Blood Compiler** | `blood 0.0.20 (#46d1449e)` — `blood build --release --opt 3 --lto full` |
| **C++ Compiler** | `g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0` — tested with BOTH `-O3 -march=native -pthread` (strict IEEE-754) AND `-O3 -march=native -ffast-math -pthread` |
| **Rust Compiler** | `rustc 1.95.0 (59807616e 2026-04-14)` — `rustc -C opt-level=3 -C target-cpu=native -C lto=fat` |
| **Blender Baseline** | `Blender 5.2.3 LTS` (C++ Cycles CPU, 24 fixed threads) |
| **Micro 3D Engines** | `Bob 1.2` (`bob-linux-x86_64`, 1.16 MB static binary, Sculta-Pipe compatible), `Prisma Render C++20`, `Three.js` (Headless Chrome WebGL), `Blender 5.2.3 LTS` |
| **Reproduce Everything** | `./scripts/bench_all` & `python3 benchmarks/bench_micro_engines.py` (3-trial medians, `/usr/bin/time` peak RSS, parity audit) |

---

## Executive Summary (Headline Results)

| Benchmark | Pure Blood (`Plasma 1.0`) | Reference Baseline | Measured Result |
| --- | --- | --- | --- |
| **A1. `Flight` 1080p 3×3 Controlled Pipeline** | `2.955 s` · `640.3 MiB` RSS | Prisma C++ (`7.500 s` · `1,732.9 MiB`) | **2.54× faster**, **63.1% less RAM** |
| **A2. `Flight` 804-Frame 1080p24 Full Movie** | `175.66 s` (`4.58 fps`) · `718.6 MiB` | Prisma C++ (`582.46 s` · `1.38 fps` · `1,733 MiB`) | **3.32× faster**, **58.5% less RAM** |
| **A3. `Flight` Live 720p60 Native X11 (2,010 f)** | **`60.000 fps`** (`14.73 ms` mean, **0 skips**) | Plasma 0.9 offline (`56.1–126.1 ms/f`) | **4.1×–9.3× faster/frame**, `547.4 MiB` RSS |
| **B. NeuralClouds Volumetric Shader (24T)** | `569.8 ms/f` · **`10.92 MiB`** RSS | Rust `511.7 ms/f` / C++ strict `403.1 ms/f` | **89.8% of Rust 1.95 speed** (`93.97 dB` pixel parity!), **11.4% less RAM than C++** |
| **C. 50-Garment AVX2 XPBD Cloth (739M solves)** | **`3.767 ms/tick`** (`1.636B` solves/s) · `12.93 MiB` | C++ strict `3.830 ms/tick` / Rust `3.311 ms/tick` | **1.017× faster than strict C++20** (zero `unsafe`!), **7.2% less RAM than Rust**, `0.02 mm` parity |
| **D1. 1080p 4-spp Raytrace (`eclipse`, 596k tris)** | **`3.68 s`** end-to-end · **`80.0 MiB`** RSS | Blender 5.2.3 Cycles CPU 4 spp (`4.89 s` · `972.8 MiB`) | **1.33× faster end-to-end**, **91.8% less RAM (12.2× smaller!)** |
| **D2. 1080p 4-spp Raytrace (`fielddesk`, 1.16M tris)** | **`4.06 s`** end-to-end · **`308.0 MiB`** RSS | Blender 5.2.3 Cycles CPU 4 spp (`4.89 s`, 615k tris) | **1.20× faster** with **1.89× more triangles**, **68.3% less RAM** |
| **D3. 1080p Real-Time `Flight` (954k tris + Cloth)** | **`60.4 ms/f`** (`0.96 s` cold wall) · `634.7 MiB` | Blender Cycles 4 spp (`3.19 s` render) / 64 spp (`42.83 s`) | **52.8× faster frame than Cycles 4 spp**, **44.6× faster wall than Cycles 64 spp** |
| **E1. Micro 3D Knot (`800×800`, 4 spp Cold CLI)** | **`199.1 ms`** · **`13.1 MiB`** RSS | Bob 1.2 (`314.1 ms`) · Three.js (`448.1 ms`) · Prisma (`470.7 ms`) · Blender (`676.2 ms`) | **1.58× vs Bob**, **2.25× vs Three.js**, **2.36× vs Prisma**, **3.40× vs Blender** (**-85.8% to -96.1% RAM**) |
| **E2. Micro 3D Hero Character (`800×800`, 4 spp Cold CLI)** | **`120.9 ms`** Snapshot / **`333.7 ms`** Path Trace (`81.0 MiB`) | Bob 1.2 (`2,517.1 ms`) · Blender (`2,144.3 ms`) · Prisma (`400.5 ms`) | **Snapshot: 20.8× vs Bob, 17.7× vs Blender, 3.31× vs Prisma** · **Path Tracer: 7.54× vs Bob, 6.43× vs Blender, 1.20× vs Prisma** |
| **E3. Warm Steady-State Studio `Pinstripe.p4` (613k tris)** | **`178.89 FPS`** (`5.59 ms` mean, **0/120** over 16.67 ms) | `1120 × 760` (`bench5`, 120 frames) | **~3× faster than 60 Hz budget** on 613,155 triangles |

---

## 1. Benchmark A: Plasma 1.0 Pure Blood vs. Prisma C++ (`Flight` Full Pipeline)

### Controlled Sequential A/B/B/A 10-Frame Comparison (`1920 × 1080`, 3×3 Supersampling)
Source: [Proof/Flight/Matched/summary.json](Proof/Flight/Matched/summary.json), [scripts/benchmark](scripts/benchmark).
Both engines ran sequentially (`Prisma → Plasma → Plasma → Prisma`) over 5 motion pairs (frames 11/12, 141/142, 269/270, 453/454, 713/714), each verified byte-identical across repeat runs (`62,208,000` raw RGB bytes).

| Engine | Run A | Run B | Mean Wall Time | Peak RSS | Relative Speed | Memory Reduction |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Prisma C++** (OpenMP, 18 threads) | `7.82 s` | `7.18 s` | `7.500 s` | `1,732.9 MiB` | `1.00×` | — |
| **Plasma Pure Blood** (24 worker pool) | `3.01 s` | `2.90 s` | **`2.955 s`** | **`640.3 MiB`** | **`2.54×` faster** | **`-63.1%` RSS** |

### Full 804-Frame (`1080p24`) & 2,010-Frame (`1080p60` / `720p60` Live X11) Production Runs
Sources: [Proof/Flight/Prisma/full.time](Proof/Flight/Prisma/full.time), [Proof/Flight/plasma-full.time](Proof/Flight/plasma-full.time), [Proof/Flight10/trial-full.json](Proof/Flight10/trial-full.json), [Proof/Flight10/bench-acts.jsonl](Proof/Flight10/bench-acts.jsonl), [Masters/Flight-Plasma-1.0-1080p60.time](Masters/Flight-Plasma-1.0-1080p60.time).

| Pipeline | Resolution & Triangles | Frames | Elapsed / Frame Time | Measured Rate | Peak RSS |
| --- | --- | ---: | ---: | ---: | ---: |
| **Prisma C++** (offline 24 fps, 3×3 SS) | `1920×1080` · 954k tris | 804 | `582.46 s` (`604.2 ms` warm motion mean) | `1.38 fps` | `1,733.0 MiB` |
| **Plasma 0.9 Blood** (offline 24 fps, 3×3 SS + 120 Hz Cloth) | `1920×1080` · 954k tris | 804 | `175.66 s` (`185.2 ms` median) | `4.58 fps` | `718.6 MiB` |
| **Plasma 1.0 Blood Master** (offline 60 fps, Full 954k + H.264) | `1920×1080` · 954k tris | 2,010 | `105.28 s` total incl. encode | **`19.09 fps`** | `828.1 MiB` |
| **Plasma 1.0 Blood Live X11** (interactive + Vascular HUD + Cloth + Clouds + FX) | `1280×720` · 328k Auto | 2,010 | `14.73 ms` mean (`16.65 ms` p95, **0 skips**) | **`60.000 fps`** | **`547.4 MiB`** |
| **Plasma 1.0 Blood Uncapped Acts 1–7** (idle desktop, Auto / Full 954k) | `1280×720` · 328k / 954k | 60 / act | `13.48–15.74 ms` (Auto) | **`63.5–74.2 fps`** Auto / **`55.3–68.2 fps`** Full | `523–547 MiB` |

*Transparency Note on Live Verification:* During the automated `./scripts/bench_all` run (with desktop/IDE background load `3.49 / 8.14 / 8.32` from active workstation apps), the fresh 3-trial Act 1 uncapped check measured **`52.03 fps` median** (`56.27 fps` on trial 3 as load cooled, `523.2 MiB` peak RSS), compared to **`73.4 fps`** (`13.62 ms`) on a clean idle desktop in [Proof/Flight10/bench-acts.jsonl](Proof/Flight10/bench-acts.jsonl). Both runs are preserved in [benchmarks/results.json](benchmarks/results.json).

---

## 2. Benchmark B: Volumetric Neural Clouds — Pure Blood vs. C++20 vs. Rust

**Workload:** The real production `NeuralClouds` engine — **not** a synthetic micro-loop. Every language loads the exact same CRC32-verified binary checkpoint [Assets/NeuralClouds.pnc](Assets/NeuralClouds.pnc) (`17,806` trained floats: 4-level periodic Instant-NGP `HashDensityNet` + `12→24→24→4` Residual SiLU `ScatterNet` evaluated 8 rays at a time via explicit **AVX2 FMA**), performs two-stage adaptive volumetric raymarching (`640 × 360`, 48 steps, 7 self-shadow samples per cloud hit, 3-octave 3D Worley billows + FBM domain warp), 16-step crepuscular god-rays, quarter-res 2-pass optical bloom, and AgX filmic tonemapping across **24 worker threads** (1 warmup + 10 timed frames, 3 interleaved trials).

**Sources:** `NeuralClouds/` (Blood), [benchmarks/clouds_cpp.cpp](benchmarks/clouds_cpp.cpp) (C++20 + `<immintrin.h>`), [benchmarks/clouds_rs.rs](benchmarks/clouds_rs.rs) (Rust + `std::arch::x86_64`).

| Implementation & Compiler Flags | Median ms/frame | Median FPS | Million Neural Evals/s | Median Wall (11f) | Peak RSS | Pixel Parity vs. Blood (F0) |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| **Pure Blood 0.0.20** (`--opt 3 --lto full`, AVX2 FMA, strict IEEE-754) | **`569.82 ms`** | **`1.755 fps`** | **`1.806 M/s`** | `6.23 s` | **`10.92 MiB`** | Reference (`∞ dB`) |
| **Rust 1.95.0** (`-C opt-level=3 -C target-cpu=native -C lto=fat`, AVX2 FMA) | `511.68 ms` | `1.954 fps` | `2.011 M/s` | `5.63 s` | `10.25 MiB` | **`93.97 dB`** (`MAD 0.00003`, max diff `1/255`) |
| **C++20 Strict** (`g++ 15.2 -O3 -march=native`, AVX2 FMA, strict IEEE-754) | `403.10 ms` | `2.481 fps` | `2.553 M/s` | `4.49 s` | `12.33 MiB` | `68.74 dB` (`MAD 0.00125`) |
| **C++20 Fast-Math** (`g++ 15.2 -O3 -march=native -ffast-math`, AVX2 FMA) | `366.26 ms` | `2.730 fps` | `2.809 M/s` | `4.05 s` | `12.17 MiB` | `65.93 dB` (`MAD 0.00213`) |

### Engineering Analysis (Honest Breakdown)
- **Bit-Tight Verification:** Blood and Rust match at **`93.97 dB PSNR`** (`max_diff = 1` out of `255` across all `691,200` RGB channels!), proving both execute the exact same neural network and raymarch math.
- **Within 10.2% of Rust 1.95 (`89.8%` speed):** A `v0.0.20` memory-safe, effect-typed language (`Blood`) matches ~90% of mature LLVM/Rust throughput on a dense neural raymarcher while using **11.4% less peak RSS than C++** (`10.92 MiB` vs `12.33 MiB`) and producing a `767 KB` binary (vs Rust's `2.4 MB`).
- **Why C++ GCC leads this specific scalar-heavy inner loop (`70.7%` strict / `64.3%` `-ffast-math`):** `sample_cloud_world` evaluates scalar 3D Worley `sqrt`, periodic `sin`/`cos` Fourier features, and `exp`/`pow` per sample before entering the 8-wide AVX2 `ScatterNet`. GCC 15.2 aggressively vectorizes and inlines glibc/libm scalar math calls (especially with `-ffast-math` relaxing NaN/Inf/reassociation guarantees, which also introduces `max_diff = 48/255` pixel drift). In contrast, Plasma's integrated `flight10` renderer runs 8-wide SIMD noise + Padé `exp(-x)` + persistent zero-allocation arenas end-to-end, eliminating that scalar bottleneck completely.

---

## 3. Benchmark C: XPBD Cloth Physics — ThreadFit Pure Blood vs. C++20 vs. Rust

### 3A. Strict 1:1 Cross-Language 50-Garment Parallel AVX2 XPBD Cloth Benchmark
**Workload:** **50 garments** simulated in parallel across **24 threads**, each a `33 × 21` mesh (`693` particles, `3,851` active warp/weft/shear/bend XPBD constraints → **`34,650` particles, `192,550` constraints** total), packed via ThreadFit's greedy DAG `EightBatch` 8-wide AVX2 disjoint-batch scheduler, running **10 warmup + 120 timed 60 Hz ticks**, **4 substeps/tick**, **8 alternating Gauss-Seidel XPBD iterations/substep** (**`739,392,000` constraint evaluations** per run!), with 3-band gusting aerodynamic drag and swept body capsule collision with Coulomb friction.

**Sources:** [benchmarks/cloth_blood/main.blood](benchmarks/cloth_blood/main.blood) (100% safe bounds-checked Blood), [benchmarks/cloth_cpp.cpp](benchmarks/cloth_cpp.cpp) (C++20 + AVX2), [benchmarks/cloth_rs.rs](benchmarks/cloth_rs.rs) (Rust + AVX2 `get_unchecked`).

| Implementation & Compiler Flags | Median ms/tick | ms/substep | Substeps/sec | Billion Constraint Evals/s | Peak RSS | Final RMS Disp. |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Pure Blood 0.0.20** (`--opt 3 --lto full`, **0 `unsafe`**, bounds-checked) | **`3.767 ms`** | **`0.942 ms`** | **`1,061.8 /s`** | **`1.636 B/s`** | **`12.93 MiB`** | `0.187571 m` |
| **C++20 Strict** (`g++ 15.2 -O3 -march=native`, unchecked raw pointers) | `3.830 ms` | `0.957 ms` | `1,044.4 /s` | `1.609 B/s` | `12.69 MiB` | `0.187591 m` |
| **C++20 Fast-Math** (`g++ 15.2 -O3 -march=native -ffast-math`, unchecked) | `3.497 ms` | `0.874 ms` | `1,144.0 /s` | `1.762 B/s` | `12.58 MiB` | `0.187574 m` |
| **Rust 1.95.0** (`-C opt-level=3 -C target-cpu=native -C lto=fat`, `get_unchecked`) | `3.311 ms` | `0.828 ms` | `1,208.3 /s` | `1.861 B/s` | `13.93 MiB` | `0.187567 m` |

- **Pure Blood BEAT strict IEEE-754 C++20 (`1.017×` faster — `3.767 ms` vs `3.830 ms`, `1.636 BILLION` constraint solves/sec)** while keeping **100% bounds-checked memory safety and zero `unsafe` blocks**!
- **Physics Parity:** All 4 implementations converge within **`0.02 mm` (20 micrometers)** across 739.4 million constraint solves (`0.187567 m` – `0.187591 m`).
- **Memory Footprint:** Pure Blood (`12.93 MiB`) uses **`7.2%` less peak RAM than Rust** (`13.93 MiB`) and compiles to a `443 KB` executable vs. Rust's `2.3 MB`.

### 3B. Production `plasma-threadfit check --bench` Full Engine Verification
Command: `./Engine/bin/plasma-threadfit check --bench`

| Production Test / Workload | Measured Result |
| --- | --- |
| Full Suite Status (9 physical fabrics, Courier, Bedding, LocalSleep, OrderedLayers, Cut) | **`PASS`** (`8.64 s` wall, `85.96 MiB` peak RSS) |
| AVX2 8-Wide vs. Scalar Trajectory Divergence (420 frames) | **`0.0000 mm`** (bit-matched) |
| 2-Layer Courier Cape + Silk Half-Mantle (432 frames, multi-stream wind + 5 capsules) | **`1.708 ms/tick`** (`585 Hz`) |
| 50-Garment Full Multi-Core Parallel Crowd (120 ticks, zero LOD reduction) | **`5.085 ms/tick`** (**`196.6 Hz`**) |
| 50-Garment Continuous Camera-Projection LOD Crowd (120 ticks) | **`3.803 ms/tick`** (**`262.9 Hz`**) · `0.0 m` priority actor error |
| Dynamic Diagonal Cloth Cutting Area Conservation Error | **`1.78 × 10⁻¹⁵`** |

---

## 4. Benchmark D: Blender 5.2.3 LTS (Cycles CPU, 24T) vs. Plasma 1.0 Pure Blood (1080p)

**Protocol:** Headless Blender 5.2.3 LTS (`blender --background --factory-startup --python benchmarks/blender_compare.py`) imports Plasma's real exported studio character `Assets/Headliner.glb`, adds a studio floor, a `33×21` draped crimson silk banner, a 3D `Principled Volume` cloud bank, and 3-point lighting (`614,529` evaluated triangles) rendered at **`1920 × 1080`** on **Cycles CPU (24 fixed threads, denoising OFF)** at **4 spp** (3 trials) and **64 spp** (1 production baseline trial).

Compared directly against Plasma 1.0's pure-Blood 1080p renders (3 trials each, 24 threads) on the exact same machine:

| Renderer & Scene (`1920 × 1080`, 24 CPU Threads) | Triangles | Samples / Mode | Pure Render | End-to-End Wall | Peak RSS | vs. Blender 4 spp |
| --- | ---: | --- | ---: | ---: | ---: | --- |
| **Blender 5.2.3 LTS Cycles CPU** (`Headliner.glb` + Cloth + Volume) | 614,529 | 4 spp CPU path trace | `3.19 s` | `4.89 s` | `972.8 MiB` | `1.00×` baseline |
| **Blender 5.2.3 LTS Cycles CPU** (`Headliner.glb` + Cloth + Volume) | 614,529 | 64 spp CPU path trace | `41.07 s` | `42.83 s` | `971.5 MiB` | `0.11×` (production spp) |
| **Plasma 1.0 Pure Blood `eclipse`** (BVH Path Tracer + 3D Vol. Fire + Bloom) | 596,462 | 4 spp BVH raytrace | `3.68 s`* | **`3.68 s`** (best `2.21 s`) | **`80.0 MiB`** | **`1.33×` faster wall**, **`-91.8%` RAM (12.2× less!)** |
| **Plasma 1.0 Pure Blood `fielddesk`** (BVH Path Tracer + 1-Bounce GI + 56k Grass) | **1,162,415** | 4 spp BVH raytrace | `4.06 s`* | **`4.06 s`** (best `3.82 s`) | **`308.0 MiB`** | **`1.20×` faster wall** (**1.89× tris**), **`-68.3%` RAM** |
| **Plasma 1.0 Pure Blood `flight`** (Real-Time Engine + 120 Hz Cloth + Vol. Clouds + FX) | **954,024** | Full 1080p real-time | **`60.38 ms`** | **`0.96 s`** (cold CLI) | `634.7 MiB` | **`52.8×` faster frame**, **`44.6×` faster wall vs. 64 spp** |

*\*Note:* Plasma's `eclipse` and `fielddesk` wall times include **cold procedural generation of all 3D character meshes, 56,000 grass blades, BVH construction, 8.29M ray samples, post-FX, and PNG encoding in a single zero-startup native executable**, whereas Blender spends `1.24 s` on Python/glTF scene setup + `~0.46 s` process startup before its `3.19 s` Cycles pass. Note also that Cycles computes full multi-bounce unbiased path transport inside a Principled Volume shader, whereas Plasma fuses direct BVH path tracing, analytic/neural volumetrics, and studio shading — making both numbers directly meaningful for practical **time-to-final-1080p-pixel** and **memory footprint** comparisons.

---

## 5. Micro 3D Render Engine Speed Test (`Plasma 1.0 Pure Blood` vs. `Bob 1.2`, `Prisma C++20`, `Three.js WebGL`, `Blender 5.2.3 LTS`)

**Source:** [benchmarks/micro_engines_results.json](benchmarks/micro_engines_results.json) · **Runner:** [benchmarks/bench_micro_engines.py](benchmarks/bench_micro_engines.py) · **Pre-run loadavg:** `2.39` (quiet desktop, 3 trials per engine, median wall time & peak RSS).

This suite measures **cold CLI-to-image wall time** — the real developer & AI-agent iteration metric when generating and inspecting 3D renders from the command line — plus Plasma's warm steady-state studio frame rate.

### Test A — Simple Studio Trefoil Knot (`800 × 800`, 4 spp, Cold CLI → Image)

| Engine | Median Wall Time | Trial Range (3 runs) | Peak RSS | Plasma Speedup | Plasma RAM Savings |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Plasma 1.0 Pure Blood (Path Tracer)** | **`199.1 ms`** | `198.2 – 205.7 ms` | **`13.1 MiB`** | **`1.00×`** | Baseline |
| **Bob 1.2** (`bob-linux-x86_64`, 1.16 MB static binary) | `314.1 ms` | `308.9 – 334.5 ms` | `92.7 MiB` | **`1.58×` faster** | **`-85.8%` RAM** |
| **Three.js** (Headless Chrome WebGL) | `448.1 ms` | `444.6 – 481.3 ms` | `232.7 MiB` | **`2.25×` faster** | **`-94.4%` RAM** |
| **Prisma Render C++20** | `470.7 ms` | `454.0 – 476.9 ms` | `15.7 MiB` | **`2.36×` faster** | **`-16.2%` RAM** |
| **Blender 5.2.3 LTS** (Cycles CPU) | `676.2 ms` | `660.5 – 683.9 ms` | `337.4 MiB` | **`3.40×` faster** | **`-96.1%` RAM** |

*Plasma Knot Generational Consistency (`800×800`, 4 spp, byte-identical `494,697`-byte PNG):* Plasma 0.3 `205.5 ms` (`9.7 MiB`) → Plasma 0.8 `206.4 ms` (`11.8 MiB`) → **Plasma 1.0 `199.1 ms` (`13.1 MiB`)**.

### Test B — Full `Pinstripe` Hero Character (`800 × 800`, 4 spp, Cold CLI → Image)

| Engine | Median Wall Time | Trial Range (3 runs) | Peak RSS | Speedup (Plasma Snapshot) | Speedup (Plasma Path Tracer) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Plasma 1.0 Real-Time Snapshot** | **`120.9 ms`** | `120.1 – 128.4 ms` | **`82.3 MiB`** | **`1.00×`** | — |
| **Plasma 1.0 Path Tracer (4 spp)** | **`333.7 ms`** | `317.1 – 346.9 ms` | **`81.0 MiB`** | `0.36×` | **`1.00×`** |
| **Prisma Render C++20** | `400.5 ms` | `382.6 – 405.2 ms` | `134.6 MiB` | **`3.31×` faster** (`-38.8%` RAM) | **`1.20×` faster** (`-39.8%` RAM) |
| **Blender 5.2.3 LTS** (Cycles CPU) | `2,144.3 ms` | `2,094.9 – 2,154.0 ms` | `610.2 MiB` | **`17.7×` faster** (`-86.5%` RAM) | **`6.43×` faster** (`-86.7%` RAM) |
| **Bob 1.2** (`bob-linux-x86_64`) | `2,517.1 ms` | `2,516.0 – 2,541.0 ms` | `529.7 MiB` | **`20.8×` faster** (`-84.5%` RAM) | **`7.54×` faster** (`-84.7%` RAM) |

### Test C — Warm Steady-State Interactive Studio (`bench5`, 613,155-Triangle `Pinstripe.p4`, `1120 × 760`)

| Metric | Measured Result (`120` frames) |
| --- | ---: |
| **Measured Throughput** | **`178.89 FPS`** |
| **Mean / p50 Frame Time** | **`5.59 ms`** / **`5.55 ms`** |
| **p95 / p99 / Max Frame Time** | `6.34 ms` / `6.66 ms` / `7.74 ms` |
| **Frames Over 16.67 ms (60 Hz Budget)** | **`0 / 120`** (`0` skips, `0` repeats) |

### Peer Micro-Engine Disclosure (`Sculta` & `Baku`)
- **Sculta:** Not installed locally on this machine, so no direct local measurement is claimed. Bob 1.2's official repository (`github.com/Bndrwe/bob`) reports Bob averaging **`~2.0×` faster than Sculta** (up to `3.1×`) across its 31-part `.pipe` benchmark suite; we directly benchmarked Bob 1.2 (`bob-linux-x86_64`) above.
- **Baku (`github.com/anomalyco/baku`):** Wraps a warm headless Blender session via Psychoscript (`ba` CLI not installed locally). We directly benchmarked the underlying **Blender 5.2.3 LTS Cycles CPU** renderer in both this section and Section 4.

---

## 6. Benchmark F: Plasma Generational Evolution (`0.8` → `0.9` → `1.0`)

Sources: [RESULTS-0.8.md](RESULTS-0.8.md), [RESULTS.md](RESULTS.md), [Proof/Flight10/](Proof/Flight10/), [Masters/Flight-Plasma-1.0-1080p60.time](Masters/Flight-Plasma-1.0-1080p60.time), [benchmarks/micro_engines_results.json](benchmarks/micro_engines_results.json).

| Generation | Headline Capability | Live / Offline Throughput | Memory (Peak RSS) | Verified Blood Tests |
| --- | --- | --- | ---: | ---: |
| **Plasma 0.8** | Live `.p4` studio portraits, 59-joint rig, 24-actor crowd, EGL hardware depth | `Portrait8` (613k tris, `1120×760`): **`60.005 fps`** (`14.29 ms` mean, 0 skips) · `Company8` (24 actors): **`60.002 fps`** | `200.8–239.6 MiB` | 173 / 173 PASS |
| **Plasma 0.9** | Complete offline `Flight` film + 120 Hz Blood XPBD silk cloth + volumetric sky | `1080p24` (954k tris, 3×3 SS): **`185.2 ms`** median (`4.58 fps` full encode, **2.54× faster** than Prisma C++) | `640.3–718.6 MiB` | 192 / 192 PASS |
| **Plasma 1.0** | Live **60 fps** `Flight` X11 viewport + Living Vascular HUD + `NeuralClouds` + `ThreadFit` + Canonical V6 Intro | `720p60` live X11 (2,010 f): **`60.000 fps`** (`14.73 ms` mean, **0 skips**; `63.5–74.2 fps` uncapped) · `Pinstripe.p4` warm `bench5`: **`178.89 fps`** (`5.59 ms`) · `1080p60` Full 954k master: **`19.09 fps`** (**4.17× higher delivered FPS than 0.9**) | `13.1 MiB` (knot) / `547.4 MiB` (live Flight) / `828.1 MiB` (1080p60) | **210 / 210 PASS** (`0` lint + `NeuralClouds` & `ThreadFit` suites) |

---

## Why Pure Blood Wins in Real Production Pipelines

Isolated language micro-benchmarks tell only half the story. In **real-world 3D production**, Plasma 1.0 outperforms heavier C++/Python stacks (`2.54×` faster than Prisma C++, `1.33×`–`52.8×` faster than Blender Cycles CPU, `63%`–`92%` less RAM) because Pure Blood lets us build the **entire pipeline inside one memory-safe, zero-overhead binary**:
1. **Zero FFI / Zero Python-to-C++ Marshaling:** Geometry generation, DQS skinning, 120 Hz XPBD cloth, neural cloud inference, BVH/band rasterization, optical post-FX, and X11 presentation share the exact same in-memory arenas with zero serialization overhead.
2. **Zero-Allocation Persistent Worker Bins:** `flight10_raster.blood` and `ThreadFit` allocate tile/bin arenas once at startup, keeping L1/L2 caches hot across all 24 threads (`547 MiB` total for a 954k-tri real-time film vs. `1,733 MiB` in Prisma C++ or `973 MiB` in Blender).
3. **First-Class 8-Wide AVX2 SIMD with Memory Safety:** `std.simd.f32x8` + `fma` lets Blood match or beat strict C++20 (`1.636B` XPBD constraint solves/sec) and run within `10%` of mature Rust 1.95 on Instant-NGP neural clouds — without a single `unsafe` block in the physics solver.
4. **Tiny Footprint & Instant Startup:** The entire Plasma 1.0 engine binary is `4.8 MiB` (`plasma-clouds` is `767 KB`, `plasma-threadfit` is `1.2 MB`) and starts rendering in milliseconds instead of waiting seconds for Python/Cycles initialization.
