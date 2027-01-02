# Plasma Neural Cloud Shader v7 (100% Pure Blood)

A real, trainable, pure-Blood **Neural Volumetric Cloud Engine** for Plasma 1.0 — zero C++, zero GLSL, zero external ML or graphics libraries.

Now upgraded with **CloudLab 8-Family Volumetric Meteorology** (adapted in 100% pure Blood from [`lovisdotio/cloud-lab`](https://github.com/lovisdotio/cloud-lab), MIT License, Copyright (c) 2026 Lovis Odin) fused directly with Plasma's **8-wide AVX2 `ScatterNet`** multiple-scattering MLP.

## Architecture

1. **`HashDensityNet` (`16,794` parameters)** — Seamlessly periodic 4-level 3D Instant-NGP spatial hash-grid (`res = [4, 8, 16, 32]`, `T = 2048`, `F = 2`) + periodic Fourier positional encoding + `14 -> 24 -> 2` SiLU Shape MLP trained with analytical backpropagation & Adam directly in Blood.
2. **`ScatterNet` (`612` parameters, 2.4 KB L1-hot, 8-wide AVX2 SIMD)** — `16 -> 16 -> 16 -> 4` LeakyReLU Residual MLP trained in pure Blood against an unbiased 36-bounce 3D Woodcock Delta-Tracking + Next-Event-Estimation volumetric path tracer, evaluated 8 rays at a time via `std.simd.f32x8.fma`.
3. **CloudLab 8-Family Volumetric Engine (`cloudlab_cpu.blood`)** — Pure-Blood parallel `96³` RGBA8 seamless Value+Worley 3D noise generator, 8 seeded meteorological cloud families (`cumulus`, `cumulonimbus`, `cirrus`, `lenticular`, `mammatus`, `stratocumulus`, `supercell`, `sea`) built from smooth-union ellipsoid SDF scaffolds (`112×80×112`), 4-level eroded density & 4-channel lighting mip pyramids (`sun_vis`, `open_sky`, `neighbor_irradiance`, `lower_bounce`), deterministic closed-form 4D airflow advection, 4-lobe Henyey-Greenstein silver lining (`g=0.89`), 3D clear-air god-rays, screen-space radial shafts, and edge-preserving bilateral denoise — fused live with `ScatterNet`.

## Commands

Run from `Plasma-1.0/`:

```bash
# Train HashDensityNet + Woodcock Path-Traced ScatterNet from scratch in pure Blood
./Engine/bin/plasma-clouds train NeuralClouds/neural_clouds_v6.pnc

# Render any of the 8 seeded CloudLab meteorological families + 8 spectral lighting rigs (pure Blood AVX2 CPU!)
# Families: cumulus | cumulonimbus | cirrus | lenticular | mammatus | stratocumulus | supercell | sea
# Lights:   alpine | silver | dawn | gold | ember | storm | moon | street
./Engine/bin/plasma-clouds render cumulus.png 1280 720 --family cumulus --light gold --seed 18 --neural 0.45 --steps 160 --weights NeuralClouds/neural_clouds_v6.pnc
./Engine/bin/plasma-clouds render anvil.png 1280 720 --family cumulonimbus --light ember --seed 18 --neural 0.45 --steps 160 --weights NeuralClouds/neural_clouds_v6.pnc
./Engine/bin/plasma-clouds render supercell.png 1280 720 --family supercell --light storm --seed 18 --neural 0.45 --steps 160 --weights NeuralClouds/neural_clouds_v6.pnc
./Engine/bin/plasma-clouds render sea.png 1280 720 --family sea --light dawn --seed 18 --neural 0.45 --steps 160 --weights NeuralClouds/neural_clouds_v6.pnc

# Classic Horizon-style canyon & airship presets (canyon, golden, shinkai, sunset, storm, dawn)
./Engine/bin/plasma-clouds render canyon.png 1280 720 --preset canyon --airship --weights NeuralClouds/neural_clouds_v6.pnc

# Split-screen comparison: Textured | Classic | Neural
./Engine/bin/plasma-clouds render split3.png 1280 720 --preset canyon --airship --split3 --weights NeuralClouds/neural_clouds_v6.pnc

# Benchmark pure-Blood AVX2 CloudLab throughput
./Engine/bin/plasma-clouds bench 640 360 --family cumulus --light gold --frames 12 --steps 96 --weights NeuralClouds/neural_clouds_v6.pnc
```

## Build & Verify Tests

```bash
cd NeuralClouds
blood check
blood lint
blood test --release
blood test --release --guard
blood build --release --opt 3 --lto full -o ../Engine/bin/plasma-clouds
```

## Attribution

- **Cloud Lab** (`lovisdotio/cloud-lab`): MIT License, Copyright (c) 2026 Lovis Odin — 8 meteorological cloud formation scaffolds, seamless Value+Worley 3D noise design, 4-channel 3D light cache, closed-form 4D advection, 4-lobe HG phase, and spectral lighting rigs.
- **Neural Clouds / Charles Grassi**: Path-traced multi-scale mip pyramid & compact multiple-scattering MLP architecture.
