# Plasma 1.0 Authoring Guide — For Developers & AI Coding Agents

**Plasma 1.0** lets any developer or AI coding agent author, simulate, preview at **60 fps** in native Linux X11, and render **1080p** Blender-like 3D characters, rigs, XPBD cloth, neural volumetric clouds, and full multi-act animated films — **100% in pure Blood** (zero C++, zero GLSL, zero Python runtime dependencies).

This handbook gives you (or your coding agent) everything needed to install Blood, build Plasma, author scenes procedurally or declaratively, preview deterministically, and export production 1080p masters.

---

Read [AGENTS.md](AGENTS.md) and [JOINT-SHAPE.md](JOINT-SHAPE.md) before touching a rig, mesh, skin, garment or bind. Preserve the outside of a bend, allow overlap in the inner crease and keep automatic face avoidance off. Check both sides, including fingers, toes, grips, plants and the return to rest. Run `Engine/bin/plasma joints audit FILE.p4`. Inspect the posed mesh and its layers. Keep the original and use a new path for `joints support`.

For motion, contact timing, materials and capture, open the appropriate guide in the [engine index](README.md#rigs-motion-and-surfaces).

## 1. Quickstart: Install Blood 0.0.20 & Build Plasma 1.0

### Prerequisites (Linux `x86_64`)
- **Blood `0.0.20`** ([official release](https://github.com/anomalyco/blood/releases/tag/v0.0.20))
- **Clang 16+ & LLD** (`sudo apt install clang lld`)
- **OpenGL & EGL loaders** (`libegl1`, `libgl1`, `libegl-dev`, `libgl-dev`)
- **FFmpeg** (`libx264`, `aac`, `ffprobe`) for H.264 video mastering
- **X11 or XWayland** (`$DISPLAY`) for interactive 60 fps viewports (headless rendering requires no display!)

### Build All Three Pure-Blood Binaries

```bash
# 1. Put Blood 0.0.20 on PATH (if using the local tarball in Dependencies/)
mkdir -p build/compiler
tar -xzf Dependencies/blood-0.0.20-linux-x86_64.tar.gz -C build/compiler
export PATH="$PWD/build/compiler:$PATH"

# 2. Build & self-check core Plasma 1.0 engine (-> Engine/bin/plasma)
./scripts/build

# 3. Build standalone NeuralClouds engine (-> Engine/bin/plasma-clouds)
(cd NeuralClouds && blood build --release --opt 3 --lto full -o ../Engine/bin/plasma-clouds)

# 4. Build standalone ThreadFit XPBD cloth engine (-> Engine/bin/plasma-threadfit)
(cd ThreadFit && blood build --release --opt 3 --lto full -o ../Engine/bin/plasma-threadfit)

# 5. Run full test & determinism suite (release and guarded builds)
./scripts/check
```

---

## 2. Three Ways to Author 3D Scenes in Plasma 1.0

### Path A: Declarative `.p4` Studio Scenes (Fastest for Agents & Rapid Iteration)
`.p4` files are human- and LLM-readable UTF-8 text scenes (Z-up, meters, degrees — full grammar in [Engine/SCENE.md](Engine/SCENE.md)):

```text
PLASMA4 5
view 0 -0.076 1.594 -12 2 4.2 -15 0 0 0 1
live 1 1 1
effects 1 1
shot 0 0 -0.076 1.594 -18 2 4.0 -20
shot 16 0 -0.076 1.594 18 4 4.4 25
item pinstripe
stage 0
face 0.72 0.43 0.12 1 1
motion 0 1
tailor 1.06 1.0 1.20 1.0 1 1
coat 0 1 13834822 0.85 0.64
transform 0 0 0 0 0 0 1 1 1 1 1 1
select 0 5 0
```

Run it immediately:
```bash
# Interactive 60 fps X11 studio editor (orbit, pose joints, edit face/materials live!)
./Engine/bin/plasma edit build/my_scene.p4 --play --face

# Deterministic 60 fps preview loop PNG/APNG
./Engine/bin/plasma play60 build/my_scene.p4 build/loop.png

# Offline Cinema Depth-of-Field raytrace (1920x1080, 16 spp, aperture 14)
./Engine/bin/plasma cinema build/my_scene.p4 build/hero_1080p.png 1920 1080 16 14

# Export rigged animated character to Blender/glTF (.glb)
./Engine/bin/plasma skin60 build/my_scene.p4 build/character.glb
```

You can also auto-generate crowd scenes (`cast N full|stage|crowd out.p4`), import `.obj` meshes and auto-fit a skeleton (`plasma fit model.obj out.p4 [custom.rig4]`), or batch-render contact sheets from `.plasma` recipes (`plasma run Recipes/Gallery.plasma build/gallery`).

---

### Path B: Procedural 3D Worlds, Rigs & Path-Traced Shots in Pure Blood
Want full Blender-level procedural control (custom terrains, multi-character choreography, Dual-Quaternion Skinning, custom materials, raytraced reflections, 1-bounce GI, volumetric fire/clouds)? Author a Blood scene module inside `Engine/src/` (follow [Engine/src/eclipse.blood](Engine/src/eclipse.blood) or [Engine/src/field_desk.blood](Engine/src/field_desk.blood) as clean templates):

1. **Build Procedural Geometry (`Mesh`):**
   - Call `let m = mesh_new()`, append vertices with `put(mut m, Vertex { p, n, local, attr })` and triangles with `tri(mut m, a, b, c, kind)`.
   - Pack custom material IDs into `attr.x` and surface UV/stress coordinates into `attr.y`, `attr.z`.
   - Call `build(mut m)` once to construct Plasma's SAH BVH acceleration structure.
2. **Add Rigged Procedural Characters:**
   - Generate a 59-joint procedural Pinstripe actor via `pinstripe()` (or custom `.rig4` skeleton), pose with `walk_pose(...)` / FK/IK joint angles, deform via `pose_mesh(move model, pose)` (or Dual-Quaternion Skinning for zero joint collapse), and append into your world `Mesh`.
3. **Simulate Real Cloth (`ThreadFit` AVX2 8-Wide XPBD):**
   - Use `ThreadFit/` (`plasma-threadfit`) for standalone garments (`DRF3` + `MSH1`) or integrate `EightBatch` disjoint-batch XPBD directly into your scene step (`Engine/src/cloth9.blood`, `Engine/src/flight10_cloth.blood`, `Engine/src/intro_threadfit.blood`):
     - Pick from 9 physical fabrics (`gauze`, `silk`, `cotton`, `linen`, `denim`, `winter`, `sheet`, `quilt`, `comforter`).
     - Drive with 3-band cubic B-spline wind gusts + swept body capsule colliders.
4. **Add Neural Volumetric Skies (`NeuralClouds`):**
   - Load [Assets/NeuralClouds.pnc](Assets/NeuralClouds.pnc) (or train custom cloud weights from scratch in ~6 seconds via `./Engine/bin/plasma-clouds train my_clouds.pnc`) and evaluate `HashDensityNet` + 8-wide AVX2 `ScatterNet` for multi-scattered volumetric clouds with Mie silver linings and crepuscular god-rays.
5. **Render Deterministically & Stream Raw RGB24 to FFmpeg:**
   - For raytraced cinema stills/video: call `integrate_ppm(shot, RenderOptions { size: 1080, width: 1920, spp: 4, workers: 24, tolerance: 0.0, seed: 20261224 })`.
   - Stream raw `rgb24` bytes to `stdout` via `std.sys.Stdio.write_out_or_broken_pipe(rgb)` and pipe directly into FFmpeg with zero intermediate PNG disk churn!

```bash
# Stream a 1080p30 procedural Blood scene straight to H.264 BT.709 MP4 (zero temp frames!)
./Engine/bin/plasma eclipse movie 1920 1080 8 180 30 --cam hero | \
  ffmpeg -nostdin -f rawvideo -pix_fmt rgb24 -s 1920x1080 -r 30 -i - \
    -vf 'scale=in_range=pc:out_range=tv:out_color_matrix=bt709,format=yuv420p' \
    -c:v libx264 -crf 16 -preset slow -pix_fmt yuv420p -movflags +faststart build/eclipse_1080p.mp4
```

---

### Path C: Standalone `NeuralClouds` & `ThreadFit` Studio Workflows

#### NeuralClouds (Trainable Instant-NGP + AVX2 ScatterNet)
```bash
# Train from scratch in pure Blood (~6 s on 24 threads) -> 70 KB CRC32 .pnc weights
./Engine/bin/plasma-clouds train build/my_clouds.pnc --density-epochs 36 --scatter-epochs 120

# Render 1080p volumetric cloudscapes (presets: golden, shinkai, sunset, storm, dawn)
./Engine/bin/plasma-clouds render build/clouds_1080p.png 1920 1080 --preset golden --weights Assets/NeuralClouds.pnc --steps 136

# Split-screen: Naive Single-Scattering vs. Neural Multi-Scattering
./Engine/bin/plasma-clouds render build/compare.png 1920 1080 --preset golden --weights Assets/NeuralClouds.pnc --compare

# Interactive native Linux X11 live cloud viewer (1-5 presets, orbit, zoom, Space drift)
./Engine/bin/plasma-clouds live 1280 720 --preset shinkai --weights Assets/NeuralClouds.pnc
```

#### ThreadFit (AVX2 8-Wide XPBD Cloth Physics)
```bash
# Verify all 9 fabrics + 50-garment multi-core crowd benchmark (197 Hz full / 263 Hz LOD)
./Engine/bin/plasma-threadfit check --bench

# Render all 9 physical fabrics side-by-side under gusting wind
./Engine/bin/plasma-threadfit render drape9 build/drape9.png 1280 720 --frame 110

# Render dynamic area-preserving cloth cutting over a rod
./Engine/bin/plasma-threadfit render cut build/cut.png 1280 720 --material silk --frame 110

# Interactive native Linux X11 real-time cloth viewer
./Engine/bin/plasma-threadfit live courier 1024 640 --material linen
```

---

## 3. Deterministic 60 fps X11 Previews & Verification Loop (Agent Best Practices)

When an AI coding agent iterates on a Plasma scene, follow this deterministic loop:
1. **Check & Lint First (Sub-Second Static Feedback):**
   ```bash
   (cd Engine/src && blood check && blood lint)
   ```
   Blood's effect checker catches missing `needs { ... }`, memory/lifetime errors, and second-class closure issues before codegen.
2. **Low-Res Fast Iteration (`640×360` or `960×540`, `2 spp`):** Render key beats as PNGs in `build/` and visually inspect them.
3. **Verify Live 60 fps Budget (Uncapped `bench` + X11 Server-Fenced `trial`):**
   ```bash
   ./Engine/bin/plasma flight scene/Flight.pflight bench 60 1280 0.0 --ui
   ./Engine/bin/plasma flight scene/Flight.pflight trial 600 1280 0.0 --ui
   # Or for .p4 studio scenes:
   ./Engine/bin/plasma bench5 Examples/Headliner8.p4 240 --face
   ./Engine/bin/plasma live5 Examples/Headliner8.p4 600 --face
   ```
   Always check `work_over_16ms67`, `slots_skipped`, `repeated_slots`, `p95`, and peak RSS (`/usr/bin/time -f %M`).
4. **Guard Determinism:** Verify that a single seeked frame matches continuous sequential playback byte-for-byte (as enforced by [scripts/check](scripts/check)).
5. **Render 1080p Masters:** Pipe raw `rgb24` directly to FFmpeg (`scripts/render`, `scripts/render60`, or `plasma <scene> movie ... | ffmpeg ...`) with explicit BT.709 color tags (`-colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv`).

---

## 4. Pure-Blood Performance Playbook (For Engine Contributors & Agents)

- **Use `std.simd.f32x8` + `fma` for 8-Ray / 8-Constraint Batches:** Pack 8 rays (`ScatterNet`, volumetric raymarch, post-FX) or 8 vertex-disjoint XPBD springs (`EightBatch`) into `simd<f32, 8>` lanes.
- **Keep Hot Loops Allocation-Free:** Pre-allocate `Vec` bins, framebuffers, and scratch arrays outside the per-frame loop and reuse via `.items.set(i, v)`.
- **Use `std.tasks.par_for_chunks_mut` Across 24 Threads:** Chunk by 2–8 scanlines (renderers) or 1 garment (cloth crowds) so Blood's `PoolTasks` work-stealer saturates all cores with near-zero synchronization overhead.
- **Use Exact Padé `exp(-x)` & Sqrt-Mapped Filmic LUTs:** See `Engine/src/flight10_simd.blood` and `NeuralClouds/math_simd.blood` for `< 1e-5` error branchless 8-wide exponentials, sigmoids, and Softplus activations.
- **No Unnecessary `unsafe`:** Plasma's 1.636 billion solves/sec XPBD cloth benchmark runs with **zero `unsafe` blocks** and full bounds checking — let LLVM + `--opt 3 --lto full` eliminate redundant checks automatically.
