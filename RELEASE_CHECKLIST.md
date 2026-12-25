# Plasma 1.0 Public Open-Source Release Checklist

This checklist prepares **Plasma 1.0** for a clean, legally sound, lightweight (< 25 MB clone) public GitHub release that **any developer or AI coding agent** can clone, compile with Blood 0.0.20, and use to render procedural 3D characters, XPBD cloth, neural volumetric clouds, and 60 fps live viewports — while keeping proprietary **GUAP.DAD / Handsome Helpdesk / Dashing Digital** brand assets and private `Flight.zip` production files strictly out of the public history.

---

## 1. Pre-Publish Audit: Public Engine vs. Private Brand Pack

### Safe & Ready for Public Open-Source Repository (`plasma-engine`)
- [x] `Engine/src/` — Core Plasma 1.0 pure-Blood engine, X11 `.p4` studio editor, BVH raytracer, Cinema DoF, EGL/GL light-space depth pass, Flight 0.9/1.0 real-time engine (`flight9_*.blood`, `flight10_*.blood`, `cloth9*.blood`, `sky9*.blood`, `fx9*.blood`).
- [x] `NeuralClouds/` — Standalone pure-Blood Instant-NGP `HashDensityNet` + AVX2 `ScatterNet` volumetric cloud trainer & renderer (`plasma-clouds`).
- [x] `ThreadFit/` — Standalone pure-Blood AVX2 8-wide disjoint-batch XPBD cloth simulator (`plasma-threadfit`).
- [x] `Assets/NeuralClouds.pnc` — 70 KB CRC32-verified neural weights trained from scratch in pure Blood.
- [x] `Examples/` & `Recipes/` — 36 `.p4` scenes, `.rig4` skeletons, `Model.obj`, `Claw/` generator, `.plasma` recipes.
- [x] `benchmarks/` & `scripts/bench_all` — Reproducible Blood vs. C++ vs. Rust vs. Blender benchmark harnesses and `benchmarks/results.json`.
- [x] `Engine/notices/` — Mandatory Blood MIT `LICENSE`, `THIRD-PARTY-NOTICES.md`, `UNICODE-LICENSE.txt`, and `DejaVu.txt`.
- [x] Public Docs — `README.md`, `BENCHMARKS.md`, `AGENT_AUTHORING_GUIDE.md`, `CREDITS.md`, `REPO_LEDGER.md`, `CONTRIBUTING.md`, `HISTORY.md`, `STUDIO.md`, `CLOTH.md`, `BUILD.md`, `RESULTS.md`, `RESULTS-0.8.md`, `AGENTS.md`, `Engine/FORMAT.md`, `Engine/SCENE.md`.
- [x] `Proof/*.jsonl`, `Proof/Flight/*.json`, `Proof/Flight10/*`, `Proof/Comparison.jsonl` — Machine-verifiable benchmark & regression proofs.

### MUST EXCLUDE / SEPARATE Before Pushing Publicly
- [ ] **Proprietary Brand Logos (`Assets/*.pimg`):**
  - `Assets/HandsomeHelpdeskLogo.pimg`
  - `Assets/DashingDigitalColor.pimg`
  - `Assets/DashingDigitalSilver.pimg`
  - `Assets/GuapDadLogo.pimg`
  - `Assets/PixelGuap.pimg`
  - *Action:* Move to private `guap-brand-pack` repo (already excluded by `.gitignore`).
- [ ] **Third-Party Rig Asset Pending License Audit:**
  - `Assets/StylizedHands.phands` (exported from `Stylized-Hands.zip` / `Ruce.blend`).
  - *Action:* Confirm original artist's license allows open-source redistribution before tracking, OR provide an export script so users convert their own `.blend` hand rig into `.phands`.
- [ ] **Private `Flight.zip` Production Files & C++ Reference:**
  - `reference/Prisma/` (original C++ Flight scene source from private `Flight.zip`).
  - `Dependencies/prisma-render/` (local header snapshot without top-level license file).
  - `Dependencies/blood-0.0.20-linux-x86_64.tar.gz` (120 MB — link official GitHub release URL instead of committing).
  - `scene/Flight.wav`, `scene/camera.p9`, `scene/motion.p9`, `scene/stage.p9`, `scene/sky.vol` (221 MB derived from private `Flight.zip`).
  - *Action:* Keep in private production repo / archive; provide a clean open-source procedural demo `.pflight` scene (or sample `.p4` + `NeuralClouds` + `ThreadFit` demos) in the public repo.
- [ ] **Brand-Specific Production Scenes (User Decision):**
  - `Engine/src/intro_*.blood` (Handsome Helpdesk Anime Intro)
  - `Engine/src/field_desk*.blood` & `Engine/src/eclipse*.blood` (GUAP.DAD showcase scenes)
  - *Action:* Decide whether to (a) keep them in a private showcase branch, or (b) include them as MIT-licensed reference examples while stripping references to private `Assets/*.pimg` logos and `StylizedHands.phands` (replacing missing logos with clean procedural placeholders).
- [ ] **Large Generated Binaries & Video Masters (Excluded by `.gitignore`):**
  - `Engine/bin/`, `benchmarks/bin/`, `benchmarks/out/`, `build/`, `.blood/`, `Masters/`, `Review/*.mp4`, `Launch/videos/*.mp4`, `Launch/infographics/*.png`, `Launch/screenshots/*.png`.
  - *Action:* Attach prebuilt Linux x86-64 binaries (`plasma`, `plasma-clouds`, `plasma-threadfit`) and 1080p showcase videos to **GitHub Releases**, never to Git commit history.

---

## 2. Choose an Open-Source Engine License

Add a root `LICENSE` file before the initial public push:
- **Recommended:** Dual-licensed **MIT OR Apache-2.0** (matching Rust & Blood ecosystems, maximum adoption by studios, indie devs, and AI agents).
- Add a brief trademark notice in `README.md` / `CREDITS.md` clarifying that **GUAP.DAD**, **Handsome Helpdesk**, **Dashing Digital**, and **Guapagatchi** names/logos are trademarks of their respective owners and not granted by the MIT/Apache-2.0 code license.

---

## 3. Verification Gates Before Tagging `v1.0.0`

Run all checks from a clean shell with Blood 0.0.20 + Clang/LLD on `PATH`:

```bash
# 1. Core Plasma engine check, lint, release & guarded tests, self-check
./scripts/build
./scripts/check

# 2. Standalone NeuralClouds package checks & tests
(cd NeuralClouds && blood check && blood lint && blood test --release && blood test --release --guard)

# 3. Standalone ThreadFit package checks & tests
(cd ThreadFit && blood check && blood lint && blood test --release && blood test --release --guard)

# 4. Reproducible benchmark suite (run on quiet machine, loadavg < 4.0)
./scripts/bench_all

# 5. Verify no large artifacts or private files are staged
git status --ignored -s
```

---

## 4. Clean Public GitHub Publishing Commands (Orphan Clean History)

Because the local `main` branch snapshot (`ad619b3`) tracked `scene/` (221 MB) and `reference/Prisma/` (6.7 MB), **do NOT push `main` directly** to a public GitHub repo — that would expose private `Flight.zip` files in Git history! Instead, export a fresh, clean public branch or worktree:

```bash
# 1. Create a fresh clean staging directory outside Plasma-1.0
mkdir -p ../plasma-public && cd ../plasma-public
git init -b main

# 2. Copy ONLY public open-source files from Plasma-1.0
SRC="../Plasma-1.0"
cp "$SRC"/{.gitignore,.gitattributes,README.md,BENCHMARKS.md,AGENT_AUTHORING_GUIDE.md,CREDITS.md,REPO_LEDGER.md,CONTRIBUTING.md,RELEASE_CHECKLIST.md,HISTORY.md,STUDIO.md,CLOTH.md,BUILD.md,RESULTS.md,RESULTS-0.8.md,AGENTS.md} .
mkdir -p Engine Assets
cp -r "$SRC"/Engine/{FORMAT.md,SCENE.md,notices,src} Engine/
cp -r "$SRC"/{NeuralClouds,ThreadFit,Examples,Recipes,scripts,benchmarks,Images} .
cp "$SRC"/Assets/NeuralClouds.pnc Assets/
cp -r "$SRC"/Proof/Flight10 Proof/ 2>/dev/null || (mkdir -p Proof && cp -r "$SRC"/Proof/Flight10 Proof/)
cp "$SRC"/Proof/Comparison.jsonl "$SRC"/Proof/Long-Portrait8.jsonl "$SRC"/Proof/Long-Company8.jsonl Proof/
mkdir -p Proof/Flight/Matched
cp "$SRC"/Proof/Flight/Matched/summary.json Proof/Flight/Matched/

# 3. Clean compiler caches & private/brand files from the public staging tree
rm -rf Engine/src/.blood NeuralClouds/.blood ThreadFit/.blood benchmarks/cloth_blood/.blood
rm -rf benchmarks/bin benchmarks/out
# Optional: remove GUAP.DAD brand-specific scene files if keeping them private
# rm -f Engine/src/intro_*.blood Engine/src/field_desk*.blood Engine/src/eclipse*.blood

# 4. Add your chosen root LICENSE file (e.g., MIT)
# cp /path/to/MIT-LICENSE ./LICENSE

# 5. Verify repo size (< 30 MB) & run clean build + test
du -sh .
git status -s

# 6. Commit & push to GitHub (only when you are ready!)
git add .
git commit -m "feat: Plasma 1.0 — Pure-Blood 3D Engine, ThreadFit XPBD Cloth, NeuralClouds & Benchmarks"
git tag -a v1.0.0 -m "Plasma 1.0.0 Open-Source Release"
# git remote add origin git@github.com:<your-handle>/plasma.git
# git push -u origin main --tags
```

---

## 5. GitHub Release Assets Checklist (`v1.0.0`)

Upload compiled binaries and media to the GitHub Release page (NOT in Git):
- [ ] `plasma-1.0.0-linux-x86_64.tar.gz` (`plasma`, `plasma-clouds`, `plasma-threadfit` + `Engine/notices/` + `SHA256SUMS`)
- [ ] Attach `benchmarks/results.json` and hero 1080p stills (`NeuralClouds-Golden-1080p.png`, `ThreadFit-Drape9-720p.png`, `Images/Flight-live.png`)
- [ ] Link `Launch/WALKTHROUGH.md` / YouTube / X demo video in the Release Notes
