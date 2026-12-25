# Flight verification · Plasma 1.0 & 0.9

## Plasma 1.0 live 60 fps Flight viewport (pure Blood)

Plasma 1.0 adds a dedicated real-time 60 Hz interactive Flight engine (`Engine/src/flight10_*.blood`), coded 100% in pure Blood with AVX2 8-wide SIMD (`std.simd.f32x8` / `u32x8`), parallel 2-panel 120 Hz XPBD cloth physics with 24 Hz collider caching, persistent zero-allocation 24-worker band rasterization with closed-surface backface culling, `480 × 270` quincunx-checkerboard volumetric clouds with depth-aware 4-neighbor reconstruction & Flight-0.9 low-frequency lighting octaves, tile-guided directional shutter blur, SIMD optical flares, quarter-res bloom + AVX2 sqrt-LUT filmic tonemapping, and a Living Vascular native X11 studio UI (pulsing liquid-glass Heart play/pause organ, single-pass 3D glass-tube vessels with animated blood corpuscles, live ECG pulse monitor, and interactive node menus).

All live measurements below ran on the AMD Ryzen AI 9 HX PRO 370 (12 physical cores / 24 logical CPUs) at **1280 × 720** with **120 Hz cloth physics ON, Flight-0.9-grade volumetric clouds ON, shutter motion blur ON, all optical FX ON, bloom ON, and the Living Vascular Plasma 1.0 HUD ON**.

### Full 33.5-second continuous real native X11 60 Hz desktop trial

Measured end-to-end across all **2,010 frames** (`0.0 s` → `33.5 s`) in a live native X11 window (`flight trial 2010 1280 0.0 --ui`) with per-frame `fence5` X11 server acknowledgement (`3,686,788` bytes/frame):

| Run | Resolution | Triangles | Measured FPS | Mean | p50 | p95 | Present mean | Skipped slots | Repeated slots | Peak RSS |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Full 33.5 s X11 trial](Proof/Flight10/trial-full.json) | 1280 × 720 | 328,280 (Auto) | **60.00 fps** | **14.73 ms** | 14.73 ms | 16.65 ms | 1.37 ms | **0 / 2010** | **0** | **547.4 MiB** |

### Per-act uncapped benchmarks and real X11 trials (1280 × 720, Cloth + Clouds + All FX + Vascular HUD ON)

Uncapped 60-frame [Auto (328k tris) bench](Proof/Flight10/bench-acts.jsonl), 30-frame [Full (954k tris) bench](Proof/Flight10/bench-full954k.jsonl), and 60-frame paced native X11 [desktop trials](Proof/Flight10/trial-acts.jsonl):

| Act (start) | Auto uncapped FPS | Auto mean (max) | Full 954k uncapped FPS | Real X11 trial FPS | X11 mean / p95 | X11 skipped slots |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 Silk (`0.0s`) | **73.4 fps** | 13.62 ms (14.93 ms) | **60.0 fps** | **60.09 fps** | 14.89 / 15.62 ms | **0** |
| 2 Charge (`5.5s`) | **63.5 fps** | 15.74 ms (20.23 ms) | **57.9 fps** | **60.90 fps** | 15.99 / 17.70 ms | **0** |
| 3 Launch (`7.5s`) | **70.6 fps** | 14.15 ms (15.87 ms) | **56.1 fps** | **60.40 fps** | 14.57 / 16.91 ms | **0** |
| 4 Board (`11.0s`) | **71.4 fps** | 14.00 ms (20.37 ms) | **68.2 fps** | **59.85 fps** | 14.66 / 15.69 ms | **0** |
| 5 Chase (`18.0s`) | **74.2 fps** | 13.48 ms (15.63 ms) | **65.1 fps** | **59.97 fps** | 14.71 / 15.36 ms | **0** |
| 6 Portrait (`29.5s`) | **69.9 fps** | 14.30 ms (16.93 ms) | **55.3 fps** | **59.93 fps** | 15.96 / 18.43 ms | **0** |
| 7 Finale (`31.0s`) | **70.5 fps** | 14.18 ms (16.94 ms) | **60.3 fps** | **60.10 fps** | 14.96 / 16.80 ms | **0** |

*Note: X11 `fence5` measures full client render + Unix-socket transfer + X11 server processing. Physical monitor scanout requires separate measurement.*

### Visual fidelity vs Plasma 0.9 offline Flight (1280 × 720, clean viewport)

Comparing Plasma 1.0 real-time clean `snap` renders (with upgraded `480 × 270` quincunx clouds + sculpted low-frequency cumulus lighting) against Plasma 0.9 offline `still` (`1280 1`):

| Hero frame | Act | SSIM vs 0.9 offline | PSNR vs 0.9 offline | 0.9 offline time | 1.0 live time |
| --- | --- | ---: | ---: | ---: | ---: |
| 12 | Silk | **0.9455** | **31.87 dB** | 126.1 ms | 13.6 ms |
| 476 | Chase | **0.9679** | **36.56 dB** | 56.1 ms | 13.5 ms |
| 713 | Portrait | **0.9096** | **31.14 dB** | 64.7 ms | 14.3 ms |
| 787 | Finale | **0.8512** | **32.78 dB** | 59.3 ms | 8.5 ms |

---

## Plasma 0.9 offline 1080p delivery (preserved)

The complete Plasma take and the new Prisma build both delivered **804 frames at 1920 × 1080, 24 fps, 33.5 seconds**. Each used a 3 × 3 surface sample grid. The original mix was muxed once per film. Both 48 kHz stereo streams decode to identical signed 16-bit PCM. The [full picture report](Proof/Flight/picture.json) includes the hashes.

## What changed on screen

![Prisma on the left and Plasma on the right, at frames 23, 181, 476 and 787](Images/Flight-pairs.jpg)

- **23** shows the opening silk bending through the foreground cloud. The original uses harmonics. Plasma drives the two sheets with gravity, pressure, physical constraints and the moving lift track.
- **181** shows the launch, including the hand, case aura and fabric exit. In Plasma the canopy and loop lift differently.
- **476** shows the pursuit. Inspect the cloud detail and the spacing of the speed lines.
- **787** has the lowest whole-frame similarity. The camera faces an empty sky. This is where cloud resolution and optical reconstruction are easiest to see.

[Open the draggable comparison](Review/index.html) or [inspect a full-resolution opening frame](Images/Flight-silk.png).

## Controlled timing

The same computer ran Prisma, Plasma, Plasma, Prisma sequentially. Each process loaded the scene and emitted the same ten raw RGB frames. Five adjacent pairs exercise the opening, case, disc, chase and portrait. Frame IDs were 11/12, 141/142, 269/270, 453/454 and 713/714. Each pair starts without a previous exposure. Plasma still reconstructs the moving contact history before its sample. Both engines produced byte-identical RGB on their two respective runs.

| 1080p, 3 × 3 | Run A | Run B | Mean wall time | Highest peak RSS |
| --- | ---: | ---: | ---: | ---: |
| Prisma C++ | 7.82 s | 7.18 s | 7.500 s | 1,732.9 MiB |
| Plasma Blood | 3.01 s | 2.90 s | 2.955 s | 640.3 MiB |

This Plasma pipeline finished the sample **2.54× as fast** and reduced peak resident memory by **63.1%**. These are pipeline results on this scene. Both had their production assets prepared. Plasma uses precomputed deformation modes and reduced cloud fields, reconstructs the distant sky at a lower resolution and uses strip-local sample buffers. Prisma evaluates the original procedural poses and uses its full volumes. Asset preparation and encoding are outside this test. A language-only comparison would require identical algorithms and inputs.

[Command](scripts/benchmark) · [Numbers](Proof/Flight/Matched/summary.json) · [Raw output hashes](Proof/Flight/Matched/raw.sha256). Each .time file in that directory records wall seconds, peak KiB, user seconds and system seconds.

## Full renders

| Complete delivery | Elapsed | Maximum RSS | Average production rate |
| --- | ---: | ---: | ---: |
| [Prisma](Proof/Flight/Prisma/full.time) | 582.46 s | 1,733.0 MiB | 1.38 fps |
| [Plasma rerun](Proof/Flight/plasma-full.time) | 175.66 s | 718.6 MiB | 4.58 fps |

The machine had an AMD Ryzen AI 9 HX PRO 370 and 24 logical CPUs. The encoder used libx264 slow, CRF 14, six threads, BT.709 limited-range YUV420p and a 24-frame GOP. GNU time reports the largest single resident set in the process tree. It does not sum concurrent processes. Both runs overlapped other work, including backup computation during Prisma, and the original script also produced a poster. Use the controlled timing above for the speed comparison. Playback at 24 fps is offline delivery. A live 60 fps Flight viewport remains future work.

The first Plasma run left a complete validated file but its command returned a nonzero status after delivery. The wrapper now finishes after installing the movie and clearing its staging directory. A second full render completed successfully and produced the [same movie hash](Proof/Flight/repeat.txt). [Per-frame log](Proof/Flight/plasma.frames.tsv) reports rendering nanoseconds before output. Median frame time was 185.2 ms. The [Prisma run](Proof/Flight/Prisma/README.md) completed in one piece and scored 0.993587 mean SSIM against the original movie from the archive.

## Image measurements

FFmpeg compared every decoded frame in YUV420p. Higher SSIM indicates closer structure, with 1.0 representing equality. PSNR uses average per-frame mean square error. The cloth is expected to differ, so these measurements quantify similarity to Prisma and do not score the physical realism of the motion.

| Frames, inclusive | Mean SSIM | PSNR |
| --- | ---: | ---: |
| 0–803, complete | 0.965843 | 31.16 dB |
| 0–215, panels active | 0.945537 | 26.32 dB |
| 216–803, after the panels | 0.973303 | 37.21 dB |

The main approximations are reduced sky fields, optical depth and contact estimation, reconstructed subframe camera motion and some highlights and steering cues. The highest omitted component residual during deformation fitting was about 0.038 mm in local space. The measurement describes individual rejected components during fitting. Final world-space vertex error can differ.

## Cloth and regression checks

[Cloth audit](Proof/Flight/cloth.json) covers the first 216 frames, 1,111 integration steps including settling and 4,250 particle contact corrections. The solver held 51 pinned points with zero drift. Mean absolute structural strain was 0.333%, the largest isolated strain was 10.95%, and peak simulated displacement was 19.6 cm. The tie reached 3.51 cm from its guide. The cloth has elastic supports and one-way contact with 13 moving spheres. Tight folds may intersect because there is no self-collision or sheet-to-sheet collision. See [the artist guide](CLOTH.md).

- Both release configurations passed [192 tests](Proof/Flight/tests.txt) each, with zero skips. Check and lint were clean.
- The saved frame 12 and the 13th sequential frame were byte-identical at 640 × 360 with SS 2. A mesh export produced 512,843 vertices and 954,024 triangles.
- Re-running all [75 earlier comparison cases](Proof/Comparison.jsonl) reproduced their prior report exactly. That report contains 64 pixel-exact cases against the original C++ images.
- [Chrome playback](Proof/Flight/player.txt) passed chapter seeking, play and pause, forward and backward stepping, keyboard wipe and switching between views. [Desktop](Images/Flight.png) and [phone-sized viewport](Images/Phone.png) were inspected. These checks ran in a headless browser.
- Running [the complete importer](scripts/reimport) on a fresh source copy reproduced the [seven scene files](Proof/Flight/reimport.sha256) byte for byte on this machine. The script obtains the two light caches from the original Flight executable first. Baking inside the separately compiled adapter had produced tiny floating-point differences.
