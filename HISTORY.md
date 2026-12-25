# From Blood to Plasma

Blood is the systems language and native compiler from Anomaly. The build here uses version 0.0.20. The work in this project is the Plasma engine, tooling and scene port. The compiler is an external dependency, pinned because this early version of Blood changes quickly.

## How we got here

| Milestone | Work carried forward |
| --- | --- |
| Early Blood experiments | GUAP TIME, GUAP CUT and GUAP REDRAW tested the idea of building native creative tools in Blood. They remain independent projects. This repo contains the renderer and its scenes. |
| Prisma renderer port | We froze the same posed Pinstripe geometry for two implementations. Blood took over vector math, BVH construction and traversal, camera rays, surface shading, adaptive sampling, parallel tiles and image export. The frozen .pbp path remains useful for isolating renderer differences. |
| Plasma character core | The generator, tailoring, braids, skeletal hierarchy, weighted deformation, gait and animated GLB export moved into Blood. Pinstripe could be created directly by Plasma. Reusing mesh and acceleration storage reduced repeated allocation. |
| 0.3 · Studio rendering | Added the original examples, fruit meshes, studio glass and perfume, metal, velvet fibers, particle and fluid studies, OBJ input, image sequences, declarative recipes and comparisons. See [Recipes](Recipes) and [Engine/FORMAT.md](Engine/FORMAT.md). |
| 0.4 · Native scene editor | .p4 documents, an X11 viewport, object placement, picking, joint editing, FK, IK, automatic mesh fitting and custom rigs. [Engine/SCENE.md](Engine/SCENE.md) covers the document grammar. |
| 0.5 · Live playback | Parallel rasterization, timed presentation and interpolated motion. The 32-key walk keeps its original duration when played at 60 Hz. Live display timing and offline exports have separate code paths. |
| 0.6 · Character and material tools | Material and character editing, shot direction, layered performances, actor-specific colors and effects, plus separate geometry budgets for larger casts. |
| 0.7 · Cinema | Portrait rendering, focus and aperture, light transport and more efficient skinning and batching for larger scenes. Cinema and the live viewport target different time budgets. |
| 0.8 · Live portraits | Facial targets, gaze, studio skin lighting, GPU depth for dynamic shadows with CPU fallback and distance-based detail. [Studio guide](STUDIO.md) and [previous measurements](RESULTS-0.8.md). |
| 0.9 · Flight | A complete timed film in the same executable. Blood reconstructs the cast, solves cloth, rasterizes surfaces, evaluates the reflective disc, integrates volumetric clouds, applies motion blur and draws the optical effects. |
| 1.0 · Live 60 fps Flight | Brings the entire Flight pipeline — 120 Hz XPBD cloth physics, volumetric clouds, motion blur, optical FX, bloom, filmic tonemapping, and a live studio HUD — into the interactive native X11 viewport at 60 fps (1280 × 720), coded 100% in pure Blood with AVX2 SIMD, zero-allocation worker bins, dual-stop volumetric raymarching, and tile-guided shutter gather (`Engine/src/flight10_*.blood`). |

## The Flight boundary

The original Prisma scene is procedural C++. Its C++ authoring code computes highly specific gestures, finger placement, cloth styling, camera curves and the chase. The importer evaluates the character performances at all 804 times and factors the positions into per-patch deformation modes. It also extracts the undeformed silk, the case, disc, material attributes, two baked irradiance states and the camera and placement keys. [The packer](import/clouds) resamples the original three density and light volumes into a sparse asset.

The runtime reads those assets. It never needs to open a film, start Prisma or call a C++ rendering function. The source performances remain sampled, so changing the choreography itself means rebuilding those keys. The two fabric surfaces have no imported animation. The necktie adds physical movement to the authored pose. The live .p4 editor and Flight use the same executable and math primitives, with separate scene formats and rendering paths.

## Follow a frame in the code

1. [flight9_load](Engine/src/flight9_load.blood) reads bounded scene data and checks topology, patch offsets, counts and numeric inputs.
2. [flight9_pose](Engine/src/flight9_pose.blood) evaluates the local modes, tie and camera-relative placements. [flight9](Engine/src/flight9.blood) drives the clock, reconstructs collision history on seek and retains the previous screen positions.
3. [cloth9](Engine/src/cloth9.blood) integrates pressure, drag, moving supports, contact and XPBD constraints. [cloth9_surface](Engine/src/cloth9_surface.blood) transfers the simulated motion to the original detailed surfaces.
4. [flight9_raster](Engine/src/flight9_raster.blood) bins faces into 16-row strips. Workers resolve subpixel visibility locally. [flight9_light](Engine/src/flight9_light.blood) and [disc9](Engine/src/disc9.blood) shade the reconstructed normals.
5. [sky9_world](Engine/src/sky9_world.blood) combines the volumetric sky, foreground fog, rider contact and the chase. [shutter9](Engine/src/shutter9.blood) uses the previous projected points and optical depth.
6. [fx9_flight](Engine/src/fx9_flight.blood) coordinates the launch, streaks, aura and highlights. [flight9_post](Engine/src/flight9_post.blood) finishes with highlight diffusion, exposure, tint, grain and fade. The resulting stream is RGB24.

The full source and tests are in [Engine/src](Engine/src). The [original Flight source](reference/Prisma/Source), [adapter](import) and [offline review tool](Review/index.html) are distinct from the engine.
