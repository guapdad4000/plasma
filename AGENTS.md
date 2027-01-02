# Plasma 1.0 agent guide

Work from this package root. Core engine code and tests live in Engine/src and compile with Blood 0.0.20. The Linux executable is Engine/bin/plasma. Keep the earlier release separate. This is a local build.

## Before changing any rig or mesh

Read [JOINT-SHAPE.md](JOINT-SHAPE.md) when importing, painting, retargeting, simplifying, skinning or replacing a mesh. Reuse the measured bind for returning characters. Measure any replacement topology. Preserve the source and pinned scenes.

- Keep the outside silhouette through a bend. Allow overlap inside the crease. Never shrink a limb, displace faces away from one another or add automatic intersection prevention to a bind. Address visible clipping locally after checking the weights, axes and edge loops.
- Check both sides, skin and clothing separately. Test shoulders, forearm twist, elbows, knees, wrists, fingers, ankles and toes through rest, 45°, 90°, 130° and rest again where anatomically appropriate. Watch the motion between poses. Check seams, grips, plants and releases. Verify the actual mesh under any impact frame.
- With the current native binary, run `Engine/bin/plasma joints check` and `Engine/bin/plasma joints audit FILE.p4`. Investigate invalid and stray weights. A branch can be legitimate. `joints proof NEW.png` draws a synthetic comparison. Inspect the actor in addition to that diagnostic.
- For older `.p4` files run `joints support INPUT.p4 NEW.p4` on a fresh path. Keep the original. Never stack a second sleeve, trouser or helper correction on an already supported character. Check exported rigs in the receiving player.

## Build and verify changes

From the repository root use `scripts/build`, then `scripts/check`. Run `node mcp/test-rigs.mjs` after changes affecting agents. Use `scripts/check-upgrades` for a quick integration pass. Report any unavailable private fixtures separately. Never publish actor bundles, captures, pinned film projects or scratch renders.

- [Sakuga](SAKUGA.md) covers the 60 Hz clock, contact, whole-plate holds, seek and recovery. Leave quiet shots unaccented.
- [Surfaces](Engine/Relief/README.md) covers cobble, grass, tile, concrete and gravel in Cinema and Rainline.
- [Body motion](Engine/Motion/README.md) covers clip sampling and contact review. Use the bundled motion data without modifying the originals.
- [Witness](Engine/Witness/README.md) and [face channels](Engine/Witness/FACE52.md) include synthetic fixtures for tests. Keep captures local.
- [Scene format](Engine/SCENE.md) covers the six `.p4` revisions. [NeuralClouds](NeuralClouds/README.md) builds separately.

## 1.0 Live 60 fps Flight

- `Engine/src/flight10_*.blood` implements the 100% pure-Blood real-time 60 Hz interactive Flight engine while keeping all `flight9_*.blood` offline commands byte-compatible:
  - `flight10_simd.blood`: 8-wide AVX2 SIMD noise, fractal, Padé `exp(-x)`, and 4096-entry sqrt-mapped filmic LUT.
  - `flight10_cloth.blood` + `flight10_pose.blood`: 2-panel parallel 120 Hz XPBD cloth solver with 0.5 s checkpoints, 24 Hz collider sphere caching, Auto (328k tris) / Full (954k tris) structured-grid LOD with closed-surface culling flags, AVX2 mode expansion, and 60 Hz continuous keyframe interpolation.
  - `flight10_raster.blood`: persistent zero-allocation 24-worker face bins, 8-row L2-hot scanline-clipped rasterization, deferred Flight studio/CD shading, and inline shutter velocity clamping.
  - `flight10_sky.blood`: single-pass quarter-res AVX2 dual-stop volumetric clouds & foreground mist with Interleaved Gradient Noise and bilinear shoe-contact step shelf.
  - `flight10_post.blood`: tile-guided directional gather shutter blur, tight-ROI briefcase aura, SIMD optical flares, quarter-res bloom, and AVX2 sqrt-LUT filmic tonemap.
  - `flight10_ui.blood` + `flight10_live.blood`: SIMD-blended dark-glass HUD, native X11 60 Hz interactive loop (`plasma scene/Flight.pflight` or `plasma flight scene/Flight.pflight live`), `bench`, X11 server-fenced `trial`, and headless `snap`.
- Verify live performance with `bench` and real native X11 `trial` (`Proof/Flight10/`), reporting `work_over_16ms67`, `slots_skipped`, `repeated_slots`, `p95`, and peak RSS. Keep all 197 Blood tests passing in both `--release` and `--release --guard`, with zero lint findings.

## 0.9 Flight (offline delivery)

- Read README.md and CLOTH.md. The .pflight movie is a separate offline command. Use STUDIO.md for the live .p4 editor. Keep the supplied source and the raw reference measurements intact.
- Start with scripts/check. Work in build/ for new outputs. Use scripts/build to replace the local binary. For controlled tests, run scripts/benchmark against a baked Prisma tree with no competing render jobs.
- Engine/src/flight9.blood handles the timeline and delivery. The loader reads geometry and mode coefficients, pose applies them, cloth9 integrates both silk panels, and neck9 runs the tie. Keep preroll9 and the collision spans in sync. Seeked and sequential frames must match.
- Coverage and shading live in flight9_raster and flight9_light. Keep raw pixels binary on stdout and durations on stderr. Inspect the silk loop, reach, takeoff, board, close-up and last fade when changing sky9, disc9, shutter9, fx9 or flight9_post.
- Preserve the .p9 files and sky.vol until a complete reimport has passed. Never infer parity or live frame rates from encoded playback. Keep this handoff local.

## 0.8 live portraits

Run these from the package root. Give each export a fresh path.

~~~sh
./Engine/bin/plasma gpu
./Engine/bin/plasma viewport8 Examples/Headliner8.p4 face.png --face
./Engine/bin/plasma live60 Examples/Zoom8.p4 zoom.png
./Engine/bin/plasma bench5 Examples/Headliner8.p4 240 --face
./Engine/bin/plasma live5 Examples/Headliner8.p4 600 --face
~~~

- Read the revision 5 fields in [SCENE.md](Engine/SCENE.md). For old files keep the original and opt into live features on a copy. Compare emitted documents after save, undo, redo and export.
- device8 owns one thread-local GL context per active editor. The EGL and GL symbols are declared in package.blood. Issue depth after pose evaluation and read it before compositing the same frame. Reset stream keys on topology changes. Check the reported renderer and successful map count. In particular, llvmpipe selects the CPU fallback.
- timing5 owns live sequencing and the per-frame time budget. reel8 streams the identical view to an atomic PNG or APNG. The native file export temporarily lends the world and GL context to a fresh editor. Verify frame and camera restoration after success and failure. Avoid initiating an export with an actor proxy swapped in.
- face8 files implement sparse bind-space targets and panel actions. light8 files implement stable material detail, tiled close-up coverage and the studio background. lod8 exchanges geometry for the draw and restores the authored data before save, undo and export. Keep surface picking aligned with the visible geometry. Preserve IDs across 63 and 64. Mesh detail is based on projected size.
- Distinguish uncapped renderer timings, X11 server acknowledgements, and encoded playback rate. Recheck both Full and Stage when changing skinning. For the 24-person trial, use Company8 with --character. Include work over budget and actual skipped slots. Never infer physical display scans from these timings.
- The binary requires the system EGL and GL loader libraries even with forced CPU shadows. The native editor requires local X11 or XWayland. Keep the Blood sources and tests complete, without build caches or external adapters.

## First checks

1. Use ./Engine/bin/plasma --help and catalog to discover the commands. Follow STUDIO.md for the native edit and export workflows. Start from a copy of Examples/Pinstripe.p4 for pose work. Use a new destination for exports and recipe runs.
2. For automated character tasks use fit or a .p4 document as described in Engine/SCENE.md. Smoke-test with snapshot, then skin60 and play60. Validate both one sampled pose and the loop seam. Use the native edit command to review joint edits on a local display.
3. Preserve Proof/Prisma as the original comparison inputs. Compare against Proof/Comparison.jsonl. Keep benchmarks separate from correctness checks. Count all refused, skipped or failed tests, including when a compiler job was superseded.
4. The optional Examples/Claw/generator directory is a separate Blood program. Build there and run its binary in a fresh destination directory to regenerate the OBJ assets.

~~~sh
cd Engine/src
blood check
blood lint
blood test --release
blood test --release --guard
blood build --release --opt 3 --lto full -o ../bin/plasma
cd ../..
./Engine/bin/plasma verify Recipes/Controls.plasma Proof/Prisma > replay.jsonl
cmp replay.jsonl Proof/Comparison.jsonl
./Engine/bin/plasma bench5 Examples/Pinstripe.p4 200
~~~

With a local X11 display, run ./Engine/bin/plasma live5 Examples/Pinstripe.p4 1200 for a separate paced window. Record work_over_16ms67, slots_skipped and repeated_slots alongside the frame rate. Avoid timing the renderer during other intensive work. The display server acknowledges each frame. Physical scanout needs separate measurement.

Keep the original 32 editable 25 Hz keys, 384-tick cycle and 1.28 s seam. Test all six project revisions. Guard the matching 25 Hz export and the 60 Hz closing GLB key. For native playback use edit Examples/Pinstripe.p4 --play. Studio.p4 is the HDR fixture. See RESULTS.md for sample counts, benchmark limitations and evidence.

The local X11 protocol and event loop are in native_*.blood. The editor uses document, events4, actions4, edits4, interface4, picker4, paint4 and view4. Rig fitting, FK, IK and glTF export are in rig4*.blood and builder4. The reference rasterizer is raster4. The parallel renderer is raster5, with raster_post for edges and native_present5 for display updates. Camera, studio lighting and frame scheduling are in camera5, light5 and timing5. The square studio renderer is still4. Command routing and exports are in main and studio4. The earlier offline paths use commands, engine, recipe, stage, sequence and render. Keep .blood caches, GUI automation, comparison tools and any personal assets outside the package.


## 0.7 cast and camera workflows

- Use cast7 and crowd7 for procedural casts and the wide-shot mesh. The camera fit and wardrobe depend only on the requested count. The extended scene format is in [SCENE.md](Engine/SCENE.md).
- Use skin7 for SIMD joint math and batch7 for the multi-actor raster paths. Preserve draw order, glass, ties, ID picking, bind mode, visibility, mask bits across IDs 63 and 64, and the bounded fallback. Keep bit parity with the scalar skin tests.
- Cinema lives in cinema7, cinema7_light, cinema7_surface and cinema7_set. The UI is in lens7. reel7 streams the posed sequence. Raster effects and the separate Cinema lighting model have different output. Keep live measurements and offline output cost separate.
- Use `cast 24 crowd checking.p4`, `audit checking.p4` and `live5 checking.p4 600 --materials`. For one featured character in a large shot, change only its stage field. Avoid changing baked source materials or removing braids to speed up a matched comparison.
- Read [RESULTS.md](RESULTS.md) for reproducible counts. Report separate p95, missed slots and peak RSS. An X11 fence stops at server processing. Monitor scanout requires a separate measurement.

## Earlier workflows

Start from a **copy** of Examples/Runway.p4 or Examples/Pulse.p4. Use the revision 3 fields in [SCENE.md](Engine/SCENE.md). The optional flags --materials, --character and --director go last on edit, live5, bench5 and snapshot. Avoid overwriting a working scene. Use a separate file for the Full mesh export. Shape changes rebuild from the bind pose. Retain 59 joints, the selected object and all tracks. After changing shape or stage quality, reset the hem cache and invalidate the evaluated pose. Offset the gait independently of authored joint keys.

~~~sh
./Engine/bin/plasma detail Examples/Pulse.p4 full review.p4
./Engine/bin/plasma snapshot review.p4 review.png --materials
./Engine/bin/plasma play60 review.p4 review-loop.png
./Engine/bin/plasma skin60 review.p4 actor.glb
./Engine/bin/plasma live5 Examples/Trio.p4 1200
./Engine/bin/plasma live5 Examples/Runway.p4 600 --materials
~~~

The matched Full and Stage trio scenes differ only in mesh resolution and the required format fields. Never compare them as if the triangle counts matched. The old engine uses TrioFull.p4. Inspect [performance evidence](RESULTS.md) before quoting a rate.

- Interface drawing is in interface4, inspector6, veins6 and paint4. Event handling uses actions4, events4, edits4 and tools6. Hit testing uses visible object IDs followed by a per-click surface test on the chosen mesh.
- stage_pin6 in crowd6 emits the lower-resolution patches. Normal Pinstripe generation remains in main. look6, look6_hair and look6_surface own bind edits, dyes and shading. look6_trace and look6_glb handle studio transmission and interchange.
- motion6, motion6_body and motion6_fx handle camera keys, light, phased gait, spring response and stage effects. The viewport and APNG render the same sampled scene. GLB carries the selected skeleton and materials. Avoid assuming that a GLB includes the entire stage.
- Check editor6_tests and the relevant geometry, motion, shader, GLB and native tests when adding commands or tools. Verify the old 25 Hz export separately. Do not include the build cache in a release.

## Garage R29 · realistic interiors

Use [the Garage R29 field guide](docs/garage-r29/README.md) as the benchmark for found-footage interiors. Reproduce local frame 178 and check the start and end of the walk after changes. Run `./scripts/check-garage29` after rebuilding. The portable P29A renderer is pure Blood. Keep the Studio master, production rigs, private audio, raw logo assets and compiler products out of this repository. Label public renders separately from the Studio stills.
