# Contributing to Plasma 1.0

Thank you for your interest in contributing to **Plasma**, an open-source 3D studio renderer, XPBD cloth simulator, neural volumetric cloud engine, and real-time 60 fps viewport written **100% in pure Blood**.

---

## Rig and mesh reviews

Read [AGENTS.md](AGENTS.md) and [JOINT-SHAPE.md](JOINT-SHAPE.md) before touching a rig, mesh, skin, garment or bind. Preserve the outside of a bend, allow overlap in the inner crease and keep automatic face avoidance off. Check both sides, including fingers, toes, grips, plants and the return to rest. Run `Engine/bin/plasma joints audit FILE.p4`. Inspect the posed mesh and its layers. Keep the original and use a new path for `joints support`.

Include the actor and bind version, affected joints, sample angles and observed contact or width errors in your review. Use `scripts/check-upgrades` and `node mcp/test-rigs.mjs`. Keep private assets and intermediate renders local.

## Ground Rules

1. **100% Pure Blood Engine Code:** Core rendering, physics, neural inference, math, and UI code live in `.blood` files with zero C++, zero GLSL shaders, and zero external graphics/ML libraries. System FFI in `Engine/src/package.blood` is intentionally limited to minimal `libEGL` / `libGL` symbols for the optional hardware depth pass (`device8.blood`).
2. **Deterministic Rendering:** Seeked stills and sequential frames MUST remain byte-identical for the same seed and timestamp. Never introduce unseeded randomness or nondeterministic parallel reduction order into pixel output.
3. **Zero Regression Policy:** Every PR touching `Engine/src/`, `NeuralClouds/`, or `ThreadFit/` must pass static checks, linting, release tests, and guarded release tests with **zero skipped or refused tests**.
4. **Honest, Reproducible Benchmarks:** Any performance claim must be backed by a reproducible command, exact hardware/compiler metadata, warm trials under quiet CPU load (`loadavg < 4.0`), and peak RSS (`/usr/bin/time -f %M`). Never compare different triangle counts or sample counts as if they were matched.
5. **Respect Asset & Brand Licensing Boundaries:** Do NOT submit proprietary logos, third-party `.blend` / `.glb` files without clear permissive licenses (MIT / Apache-2.0 / CC0), or large rendered `.mp4` / `.rgb` artifacts into Git. See [CREDITS.md](CREDITS.md) and [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md).

---

## Development Setup

1. Install **Blood 0.0.20** (from [anomalyco/blood v0.0.20](https://github.com/anomalyco/blood/releases/tag/v0.0.20)) plus **Clang 16+**, **LLD**, **FFmpeg**, and Linux `libEGL`/`libGL` headers.
2. Put `blood` on `PATH` (or unpack the release tarball into `build/compiler/` and `export PATH="$PWD/build/compiler:$PATH"`).
3. Build and run the full check suite:

```bash
./scripts/build
./scripts/check
```

For standalone sub-packages:

```bash
# NeuralClouds (Instant-NGP + AVX2 ScatterNet)
(cd NeuralClouds && blood check && blood lint && blood test --release && blood test --release --guard)

# ThreadFit (AVX2 8-Wide XPBD Cloth)
(cd ThreadFit && blood check && blood lint && blood test --release && blood test --release --guard)
```

---

## Coding Conventions in Pure Blood

- **Effects & Failure Signatures:** Keep effect lists explicit (`needs { std.tasks.Tasks }`, `needs { std.sys.Fs }`) and keep pure math/shading kernels effect-free so they remain trivially testable and parallelizable.
- **SIMD Style:** Use `std.simd.f32x8`, `std.simd.i32x8`, and `std.simd.u32x8` with explicit `std.simd.f32x8.fma` in hot loops (volumetric raymarching, neural MLP evaluation, XPBD disjoint constraint batches, and post-processing). Always provide a scalar parity test verifying `< 1e-4` (or `0.0 mm` for cloth) divergence.
- **Zero-Allocation Hot Loops:** Pre-allocate worker bins, framebuffers, and scratch slices once per session/resolution (`flight10_raster.blood`, `CloudFrame`, `Part`) rather than allocating inside per-frame loops.
- **Copy Structs:** Keep hot `@derive(Copy)` value structs compact (`<= 64 bytes`) to stay register/L1-friendly.
- **File Organization:**
  - Core engine modules: `Engine/src/<feature>.blood` + matching `Engine/src/<feature>_tests.blood`.
  - Standalone libraries/CLIs: `NeuralClouds/`, `ThreadFit/`.
  - Benchmarks: `benchmarks/` + runner `scripts/bench_all`.

---

## Submitting a Pull Request

1. Fork the repository and create a topic branch (`feat/...`, `fix/...`, `perf/...`, `docs/...`).
2. Add unit tests covering new behavior in `*_tests.blood` and verify:
   - `blood check` passes with 0 errors
   - `blood lint` reports 0 findings
   - `blood test --release` and `blood test --release --guard` both report 0 failures / 0 skips
   - `./Engine/bin/plasma --self-check` passes
   - For performance PRs: attach before/after outputs from `./scripts/bench_all` or `plasma flight ... bench`
3. Keep PRs focused and include screenshots or JSON metrics when changing visual output or frame timing.
