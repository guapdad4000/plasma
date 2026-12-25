# Plasma Neural Cloud Shader (100% Pure Blood)

A real, trainable, pure-Blood **Neural Volumetric Cloud Shader** for Plasma 1.0 — zero C++, zero GLSL, zero external ML or graphics libraries.

## Neural Architecture

Two coupled trainable neural networks trained from scratch in pure Blood with analytical backpropagation (finite-difference gradient verified) and the Adam optimizer:

1. **`HashDensityNet` (`16,794` parameters)** — Seamlessly periodic 4-level 3D **Instant-NGP Multi-Resolution Spatial Hash-Grid** (`res = [4, 8, 16, 32]`, `T = 2048` slots/level, `F = 2` latent floats -> `16,384` hash parameters) + periodic Fourier positional encoding + `14 -> 24 -> 2` SiLU Shape MLP (`410` parameters). Trained against a seamlessly tileable 3D spherical-puff Perlin-Worley cauliflower cumulus volume (`~30.5 dB` validation PSNR).
2. **`ScatterNet` (`1,012` parameters, 4 KB L1-hot, 8-wide AVX2 SIMD)** — `12 -> 24 -> 24 -> 4` Residual SiLU MLP with Smooth Softplus HDR output, evaluated 8 rays at a time via `std.simd.f32x8.fma`. Trained against a physical 8-order Wrenninge/Oz + 16-path stratified Monte Carlo multi-bounce cloud radiosity teacher (`~44.8 dB` validation PSNR across all sun elevations and scattering angles).

Both networks serialize to a CRC32-verified binary checkpoint (`Assets/NeuralClouds.pnc`, ~71 KB).

## Commands

Run from `Plasma-1.0/`:

```bash
# Train both neural networks from scratch in pure Blood (~6s on 24 threads)
./Engine/bin/plasma-clouds train Assets/NeuralClouds.pnc --density-epochs 36 --scatter-epochs 120

# Render HD/1080p cloudscapes (presets: golden, shinkai, sunset, storm, dawn)
./Engine/bin/plasma-clouds render out.png 1920 1080 --preset golden --weights Assets/NeuralClouds.pnc --steps 136
./Engine/bin/plasma-clouds render out.png 1920 1080 --preset shinkai --weights Assets/NeuralClouds.pnc --steps 136

# Split-screen comparison: Left = Naive Single-Scattering | Right = Plasma Neural Multi-Scattering
./Engine/bin/plasma-clouds render compare.png 1920 1080 --preset golden --weights Assets/NeuralClouds.pnc --compare

# Interactive native Linux X11 viewport (1-5 presets, drag orbit, scroll zoom, N split, Space drift, S snap)
./Engine/bin/plasma-clouds live 1280 720 --preset golden --weights Assets/NeuralClouds.pnc

# Stream raw RGB24 animation frames to FFmpeg
./Engine/bin/plasma-clouds movie 1280 720 180 30 --preset golden --weights Assets/NeuralClouds.pnc | \
  ffmpeg -f rawvideo -pix_fmt rgb24 -s 1280x720 -r 30 -i - -c:v libx264 -crf 18 -pix_fmt yuv420p clouds.mp4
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
