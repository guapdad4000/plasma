# Plasma studio guide

[Headliner](Examples/Headliner8.p4) opens on Pinstripe under a moving studio light. Press **E** to work on the face. Try **Curious**, drag **Gaze** past the center, then press **Space** to see the change in motion.

![Live headliner with Face controls](Images/Face.png)

[Read the historical 0.8 frame times](RESULTS-0.8.md)

## Launch on Linux

Open a copy so you can save your own take.

~~~sh
cp Examples/Headliner8.p4 MyShot.p4
./Engine/bin/plasma edit MyShot.p4 --play --face
~~~

The supplied Linux x86-64 build requires libc, libm, libEGL and desktop libGL. The editor uses a local X11 or XWayland display with 24-bit TrueColor, at least 800 × 600. Offline renders and GPU probes work without a window. Run `./Engine/bin/plasma gpu` to identify the driver and test a depth triangle. A value of 1 means the renderer passed the hardware probe. A 0 selects the screen-space fallback. Both paths need the system graphics libraries installed.

The engine, interface and tests are Blood. Blood submits posed vertices and retained triangle buffers to the system OpenGL driver using EGL. The GPU rasterizes a 512 × 512 depth map from the key light. Blood's CPU workers perform skinning, face movement, primary visibility, materials, shadow filtering, postprocessing and display updates. The driver uses fixed-function calls. There are no separate engine modules in C++ or shader source files.

Use **Space** to pause. Click the drop or **File** for projects, **View** for framing and **Export** for files. **H** shows the clean render. Click an actor in the scene or choose it from Objects. **Ctrl+Z** and **Ctrl+Y** undo and redo changes.

## Live portrait controls

| Control | What changes |
| --- | --- |
| **E** or **Character → Face** | Neutral, Smile, Stern and Curious set the mouth, eyebrows and eye direction of the selected Pinstripe. Sliders accept signed values. **Blink** closes the lids once per 1.28-second cycle. **Alive** adds small eye, brow and lip movements. Reset also turns both switches off. |
| **P** | Toggle live lighting and dynamic shadows together. **D** opens the separate light and shadow controls. |
| **Director → Live light** | The Cinema set colors, warm key, cool rim, hair light, skin grain, wet eyes, lip highlights and woven cloth respond to the pose and light. Move the **Light** field or press **J** for a sweep. |
| **Director → Shadows** | Click to cycle from off to GPU with automatic fallback, then forced CPU, then off. **GPU shadow** means the latest frame used a hardware map. **CPU fallback** means the request fell back to the visible depth buffer. Wireframe bypasses shadows. |
| **Character → Auto** | The scene switches meshes by projected pixel height. The highlighted size shows the active mesh of the selected actor. Choosing Full, Stage or Crowd disables Auto for the scene and sets the selected actor's authored mesh. |

New projects created in the editor start with live lighting, shadow mapping and Auto. Existing projects keep their saved setup. For an older scene, press **P**, then **C** and **Auto**. Opening Face on a non-Pinstripe object shows the Character workspace. The facial sculpt is specific to Pinstripe. Other rigs retain their normal animation controls.

**Auto** uses screen size because the viewport camera is orthographic. Zoom changes size, while moving straight along the view axis leaves a subject the same size. A growing character enters Stage at 235 px and Full at 780 px. A shrinking character leaves Full at 625 px and Stage at 184 px. Separate thresholds keep a tiny camera move from flipping between meshes. Offscreen actors can use Crowd. The selected and central subjects take priority within memory limits. First use and changes in shape or resolution can cost additional frames. The editor preserves the original mesh for rig binding, Cinema, OBJ and GLB.

### Try the same character at two budgets

[Headliner8](Examples/Headliner8.p4) runs the portrait on Full with Auto. [Stage8](Examples/Stage8.p4) holds Stage on the same shot for more playback headroom. [Portrait8](Examples/Portrait8.p4) and [Iris8](Examples/Iris8.p4) move in closer. [Zoom8](Examples/Zoom8.p4) crosses both detail thresholds in each direction. [Quartet8](Examples/Quartet8.p4) keeps four Full meshes in the file and shows Stage in the wide view. [Company8](Examples/Company8.p4) starts with 24 Crowd actors.

[0.7 viewport](Images/Before.png) · [0.8 live](Images/Live.png) · [0.8 Stage](Images/Stage.png) · [0.8 Cinema](Images/Cinema8.png) · [CPU fallback](Images/Fallback.png)

Use **Export → Viewport PNG** or **Loop APNG** to render clean frames at window dimensions. The output uses the clean camera framing. Both commands write beside the scene and wait for completion. The loop starts at tick zero and restores the saved frame and camera afterward.

~~~sh
./Engine/bin/plasma viewport8 Examples/Headliner8.p4 live.png
./Engine/bin/plasma viewport8 Examples/Headliner8.p4 panel.png --face
./Engine/bin/plasma live60 Examples/Headliner8.p4 loop.png
./Engine/bin/plasma live60 Examples/Zoom8.p4 zoom.png
./Engine/bin/plasma cinema Examples/Headliner8.p4 cinema.png 1120 760 16
~~~

The live view approximates the studio look. Cinema still uses offline CPU ray tracing, perspective, lens blur and multi-sample lighting. The live shadow map has finite resolution and a limited area around the camera. Transparent geometry casts opaque shadows. The CPU fallback can see only surfaces visible from the main camera. Legacy snapshot and play60 commands use the authored mesh with CPU contact shadows when shadows are enabled. Use viewport8 and live60 to reproduce the hardware and Auto paths.

## Stage a cast

Choose **File → New cast** and a count. This creates an unsaved Crowd project. Use **Save as** to give it a name. Every actor has a separate 59-joint skeleton, angle tracks, material slots and braid and hem motion. The cast generator varies the suits, head turns and gait offsets. There are 32 available walk offsets, so larger casts reuse phases. HDR, water, particles and a four-key camera and light move start enabled.

In **Character**, choose **Full**, **Stage** or **Crowd** for an individual actor. Try Full in the front row and Crowd farther away. The Objects list scrolls. The ring beside each item hides it. The authored resolution is saved. With Auto enabled, live playback may show a different mesh.

| Mesh | Points | Triangles | Starting count limit | Best use |
| --- | ---: | ---: | ---: | --- |
| Full | 335,855 | 613,155 | 8 | Close-ups and final portraits |
| Stage | 79,658 | 130,390 | 37 | Mid shots and rehearsal |
| Crowd | 18,165 | 25,779 | 96 | Wide shots and ensembles |

Counts describe a stock Pinstripe with braids, case and tie. The scene has a 3,000,000 point budget and a 96-object limit. The starting limits reflect geometry capacity. Use [the playback trials](RESULTS-0.8.md) for performance. Converting an entire large cast to Full can exceed that budget. Switch only the featured actors or use a smaller cast.

~~~sh
./Engine/bin/plasma cast 8 stage Octet.p4
./Engine/bin/plasma audit Octet.p4
./Engine/bin/plasma detail Octet.p4 crowd Wide.p4
./Engine/bin/plasma edit Wide.p4 --play --character
~~~

## Cinema lens

![Native focus and aperture controls in the 0.7 reference](Images/Lens.png)

1. Open [Portrait](Examples/Portrait.p4) or press **3** to frame the selected character’s head. Press **D** and open **Lens**.
2. Click **Pick**, then click an eye in the live view. This stores a focus depth relative to the camera target. It stays fixed through a camera move. Drag **Focus** to fine-tune, or hold Shift while dragging for smaller changes. Changing the shot can require a new focus pick.
3. Set **Aperture** to zero for a pinhole. Higher values soften out-of-focus details. Start around 4 for full bodies or 15 for faces. Choose Auto, square, widescreen or portrait. Auto gives a square for one object and 3:2 for a cast.
4. Click **Preview** to ray trace the current frame with four samples. Click again anywhere to return. The preview and final render use perspective. Live editing uses orthographic projection. Choose **Render cinema PNG** for a 1024-pixel-high still beside the project. The editor waits for CPU rendering. Save changes to retain lens settings.

![Reference 0.7 preview after picking focus](Images/Proof.png)

Use the command line for higher sampling, custom dimensions and animated shots. Width, height and samples go together. The two optional trailing values override aperture and focus on the saved shot. The default command-line still uses 32 samples per pixel. The editor export uses up to 16 with adaptive sampling.

~~~sh
./Engine/bin/plasma cinema Examples/Portrait.p4 portrait.png 1600 1600 80
./Engine/bin/plasma cinema Examples/Iris.p4 eyes.png 2048 1024 64 18 0.03
./Engine/bin/plasma cinema60 Examples/Headliner.p4 portrait-loop.png 960 540 24
./Engine/bin/plasma cycle60 Examples/Legion.p4 cast-loop.png
~~~

**cinema60** samples one 1.28-second walk and writes an APNG. **cycle60** uses the live renderer and writes five walks over 384 uniformly spaced 60 Hz frames. Cinema evaluates posed meshes, dyes, hair, fabric, camera and light with its own set, floor, lens and three studio lights. The live stage has separate screen-space water, ember and HDR effects. Use **live60** for the current live camera, mesh selection and GPU shadows.

[Eye study](Images/Iris.png) · [Original studio comparison](Images/Portrait-Studio.png) · [Four-person lighting study](Images/Quartet-Cinema.png)

## Materials · A

![Four characters in the material editor](Images/Materials.png)

Click directly on the jacket, shirt, tie, shoes, skin, hair, case or metal trim to target it. You can also pick a region by name. Pick a finish, try a dye, then drag Color mix and Roughness. **RGB** reveals channel sliders. Scroll the wheel above a channel to nudge it one step. Reset restores just the selected surface. Imported meshes have one editable surface.

| Finish | Behavior |
| --- | --- |
| Original | Preserve authored shading, optionally recolor it |
| Fabric | Broad sheen and a soft grazing highlight |
| Chrome | Metallic reflections of the procedural studio lights |
| Glaze | Clear reflective coating over a colored base |
| Gel | Tinted material with partial transmission |
| Glass | Stronger transmission with an angle-dependent reflective edge |

The viewport blends transmitted light from the background and previously drawn actors. Use **Studio render** for refraction, internal reflection and absorption. The tracer limits dielectric paths to eight events, approximates the reflected studio environment and simplifies nested glass. GLB uses standard PBR materials and optional Khronos extensions, so the result depends on the receiving renderer.

## Character · C

![Character controls](Images/Character.png)

Choose **Braids**, **Crop** or **Fade**. Drag shoulder width, head size, braid length and stripe frequency. Shape changes rebuild the bind mesh on release. The tie and briefcase switch independently. Hair + cloth uses a damped spring response in the braids and lower jacket. The walk offset moves an actor up to 31 frames around the cycle while preserving the timing of custom joint keys. Reset restores the shape and accessories, leaving dyes and motion alone.

**Full**, **Stage** and **Crowd** rebuild the selected mesh and keep the authored transforms, keys, appearance and walk timing. New Pinstripes added via **+ Add** start on Stage with staggered gait. See [Spotlight](Examples/Spotlight.p4) for a single Full actor.

~~~sh
./Engine/bin/plasma detail Examples/Quartet.p4 full FullShot.p4
./Engine/bin/plasma detail FullShot.p4 stage StageShot.p4
./Engine/bin/plasma trace FullShot.p4 still.png 960 12
~~~

## Director · D

![Keyframing the camera and light](Images/Director.png)

1. Pause and scrub to the start. Orbit with the mouse, pan with right drag, zoom with the wheel and drag the light field. Press **K** to set the camera and light together.
2. Move to another frame, reframe and press **K** again. The small red dots under the timeline are shot keys. Previous and Next jump between them. **Cut** removes the key at the current frame.
3. Press **Space** to preview the cyclic move. Enable **Water** for ground ripples and screen-space reflections and **Particles** for embers and sparks. Step backward or scrub to revisit the same simulation sample.
4. **Export → Loop APNG** preserves the shot keys and effects. The separate spin and sweep exports replace the corresponding yaw or light channel with a full revolution. The studio still has its own lighting pass and omits the viewport effects.

Water responds to walking footfalls. The reflection uses visible geometry below the camera, with a limited pitch range. Hair and jacket dynamics are procedural, with no collision solver. Effects do not run a general fluid or cloth simulation.

## Frame and light a shot

Press **V** for View. Try **2** for a portrait, **L** for the studio reflections and **J** to watch the light move across the hair and stripes. Switch to **1** for the whole character and press **T** to orbit. Press **Esc** to stop the camera and light. **Space** controls the walk independently.

| Control | Action |
| --- | --- |
| 1 / 2 / 3 | Full body / portrait / head |
| 4 / 5 / 6 | Selected joint / grip / briefcase |
| M / mouse wheel | Toggle camera smoothing / zoom around the pointer |
| T / J | Toggle turntable / light sweep, each on a 12-second preview cycle |
| L | Toggle Studio HDR, also used by the square studio render |
| Click timeline rate | Switch the playback target between 60 and 25 fps |

Framing uses the current pose and selected object. Presets fall back to the nearest supported view on other rigs. The lower left rate is the target. The small number at lower right measures redraws while playing. Large windows, extreme closeups, complex scenes and other CPU work can reduce playback speed. Motion follows elapsed time if the renderer falls behind.

Studio HDR adds procedural softbox reflections. The [studio scene](Examples/Studio.p4) opens with this lighting enabled. Projects with only the original camera and pose settings can be saved for 0.4 by turning HDR off. Camera and lighting angles can be saved, while the preview switches for motion, smoothing and frame rate are session settings.

## Pose · Tab

Start with [Pinstripe](Examples/Pinstripe.p4) or [Solo](Examples/Solo.p4), paused in Pose at frame 12.

![Pose workspace](Images/Pose.png)

1. In Pose, choose **Reach IK**. Click the free hand, labeled **Hand.L**. The shoulder and elbow already have keys in this example. Drag the hand on frame 12 to change the reach. Undo and redo with **Ctrl+Z** and **Ctrl+Y**.
2. Scrub to a different frame and drag again. Once a joint has a key, editing it places or updates a key at the current frame. **K** toggles the current key. In IK mode it toggles both links of the chain. An unkeyed rotation affects the whole loop. Bright red diamonds show the active track and pink diamonds mark other tracks.
3. Switch to **Scene**. Click an object to select it. **+ Add** inserts another model. The small ring on its row toggles visibility. Drag numeric fields horizontally for position, rotation, scale and light. Use Shift for fine changes. Click a tint to adjust the material.
4. Save with **Ctrl+S**, then choose **Export**. Output files go next to the project with names like my-shot.p4.glb or my-shot.p4.loop60.png. Repeated exports replace the previous file at the same path. A render can occupy the window for some time, especially for long loops.

| Control | Action |
| --- | --- |
| Drag outside a joint, right or middle drag, wheel | Orbit, pan, zoom |
| G / R | Drag the selected object in the view plane / return to orbit |
| F / Home | Center on selected mesh / restore default camera |
| Tab / B / H | Scene or Pose / show bones / clean view |
| Space / left and right / timeline | Play or pause / step / scrub |
| Up and down or [ and ] | Select previous or next joint |
| K | Toggle a joint or IK chain key |
| Ctrl+O / Ctrl+L / Ctrl+N | Import OBJ / open project / new scene |
| Ctrl+S / Ctrl+Shift+S / Ctrl+E | Save / save as / export options |
| Delete | Remove selected object while keeping at least one |
| ? / Esc | Shortcuts / leave menus or clean view |

The timeline has 32 editable frames at 25 fps. The playback rate leaves those times intact. Joint tracks use eased shortest-angle interpolation across the loop. The Director adds camera and light keys. Actor transforms remain static. Undo holds up to 48 document states and reloads linked assets.

## Rig your own mesh

Use **Import** on a Wavefront OBJ with Y up, facing +Z. Keep the source .obj beside its .p4 document when moving a project. Saved documents store relative links. Mesh import consumes geometry and normals. Materials, texture maps, prior animation and existing skeletons in other formats require separate preparation.

- For a standing humanoid in an A or T pose, choose **Auto fit**. The 22-joint biped uses the silhouette to estimate limb and torso positions. Switch to **Bind** to drag pivots. Orbit for depth changes. Releasing a joint recomputes up to four influences per vertex. Use **Rotate** to return to the animated mesh. Toggle **Walk cycle** to animate over the rest pose.
- For other anatomy, select an unrigged imported mesh and choose **Pose → Start with root**. Move the pivot, click **+ Child**, then drag the new joint. Select any existing parent to branch. **Cut leaf** removes an extra childless joint and its keys. The standard biped joints and Pinstripe's authored weights are protected.
- For a prepared hierarchy use **Load rig**. Auto fit and Load rig replace previous weights and keys on the imported mesh. Undo restores the old document. The [mechanical claw](Examples/Claw/claw.p4) uses a custom 11-joint hierarchy. The editor supports up to 128 joints per mesh, 12 objects and three million vertices per scene.

The fitter estimates weights from distance to bone segments. Check touching limbs, long clothing, props, small joints and mechanical hinges by eye. A custom chain can use FK and two-link IK. Walk retargeting requires the standard first 22 biped names, parent relationships and order. See [the scene and rig formats](Engine/SCENE.md).

## Included projects

[Inspect the Face panel](Images/PortraitPanel.png). The original .p4 examples, reference Cinema stills and skeletal GLBs are retained from 0.7. Regenerate the live loops with the commands below.

| Project | What to inspect |
| --- | --- |
| [Fleet](Examples/Fleet.p4) · [Quintet](Examples/Quintet.p4) | 48 Crowd for the desktop test or five Full characters |
| [Company8](Examples/Company8.p4) · [Original cast](Examples/Company.p4) · [Rig](Assets/Company.glb) | 24 Crowd actors and a skeletal export of the original selected actor |
| [Ensemble](Examples/Ensemble.p4) | 64 Crowd for the repeat trial, or load [Troupe](Examples/Troupe.p4) for 15 Stage actors |
| [Legion](Examples/Legion.p4) · [Parade](Examples/Parade.p4) · [Quartet](Examples/Quartet.p4) | 63 Crowd, 12 Stage and four Full actors |
| [Headliner8](Examples/Headliner8.p4) · [Original](Examples/Headliner.p4) · [Rig](Assets/Headliner.glb) | Moving key light and face performance. The rig is the original skeletal export. |
| [Portrait](Examples/Portrait.p4) · [Iris](Examples/Iris.p4) | Two views of the same Full character under the Cinema lens |
| [Pulse](Examples/Pulse.p4) · [Spotlight](Examples/Spotlight.p4) | Three alternate looks and a champagne-suit solo |
| [Fitting](Examples/Fitting.p4) | Saved walkthrough with a gold suit, changed shoulder width and both effects |
| [Runway](Examples/Runway.p4) | Three independently styled actors with different gait phases |
| [Trio](Examples/Trio.p4) · [TrioFull](Examples/TrioFull.p4) | Matched classic three-actor performance scenes |
| [Pinstripe](Examples/Pinstripe.p4) · [Solo](Examples/Solo.p4) | Original Full and Stage versions of the keyed walk |
| [Studio](Examples/Studio.p4) · [Walk](Examples/Walk.p4) · [Reach](Examples/Reach.p4) | Studio reflections, original walk and alternate hand reach |
| [Duet](Examples/Duet.p4) · [Adjusted](Examples/Adjusted.p4) | Two actors before and after repositioning an elbow |
| [Mannequin](Examples/Mannequin.p4) · [Auto](Examples/Auto.p4) · [Retarget](Examples/Retarget.p4) | Procedural robot, automatically fitted OBJ and supplied bones |
| [Claw](Examples/Claw/claw.p4) | An 11-joint mechanism with a Blood asset generator |

Motion files are looping APNGs. A still-only viewer shows the first frame.

## Render and export without a display

~~~sh
./Engine/bin/plasma snapshot Examples/Pulse.p4 swatches.png --materials
./Engine/bin/plasma snapshot Examples/Runway.p4 cast.png --character
./Engine/bin/plasma snapshot Examples/Spotlight.p4 shot.png --director
./Engine/bin/plasma new pinstripe fresh.p4
./Engine/bin/plasma fit Examples/Model.obj fitted.p4
./Engine/bin/plasma fit Examples/Claw/claw.obj claw-only.p4 Examples/Claw/claw.rig4
./Engine/bin/plasma snapshot Examples/Pinstripe.p4 editor.png --ui
./Engine/bin/plasma play60 Examples/Pinstripe.p4 loop.png
./Engine/bin/plasma turn60 Examples/Studio.p4 orbit.png 512
./Engine/bin/plasma sweep60 Examples/Studio.p4 lighting.png 512
./Engine/bin/plasma trace Examples/Pinstripe.p4 frame.png 1024 16
./Engine/bin/plasma skin60 Examples/Pinstripe.p4 take.glb
./Engine/bin/plasma bones Examples/Pinstripe.p4 structure.rig4
./Engine/bin/plasma bake Examples/Duet.p4 two-actors.obj
./Engine/bin/plasma bench5 Examples/Pinstripe.p4 200
~~~

The Export menu uses 60 fps for motion. **play60** exports one exact walk loop with 77 samples. **turn60** and **sweep60** each cover five walks in 384 evenly spaced frames at 60 fps. Omit the square size for the full 1120 × 760 view. **playblast** and **skin** retain the 25 fps path.

**skin60** writes the selected rigged mesh in local coordinates with skin weights, joint hierarchy and a loop-closing key. The GLB preserves gait offset and braid motion. Facial animation is a mesh deformation and is absent from the skeletal GLB. Jacket flex is a vertex deformation visible in images and posed OBJ exports. Water, particles, camera and lights stay in the scene. **Bones** writes only the selected bind hierarchy. **Bake** writes all visible meshes posed in world space to Y-up OBJ. **snapshot**, **play60** and **playblast** use the rectangular viewport. Add --ui for the editor overlay. **Trace** renders a square, shaded studio version with ambient occlusion and shadows. Glass and gel use a bounded dielectric pass. The separate offline glass renderer, simulations, recipe runner and other 0.3 commands remain available through --help and catalog.

See [validation and performance](RESULTS-0.8.md) and [developer commands](AGENTS.md). This is a local build. The Blood runtime and font notices are in [Engine/notices](Engine/notices).
