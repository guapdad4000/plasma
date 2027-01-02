# Plasma surfaces

![Native Blood renders of five surface presets](../../docs/media/relief-gallery.png)

Five seamless materials ship with the native Blood engine. Use the viewer to find the right angle, then pass a material name or a portable `.relief` file to the render command. Run the examples from the Plasma package root. Each file command below uses a fresh output name.

```sh
P=./Engine/bin/plasma
"$P" texture cobble live --size 1100 660
"$P" texture gallery five.png --size 1280 720 --spp 8 --quality macro --zoom 1.6
"$P" texture grass still turf.png --sun 78 23 --view -20 33 --zoom 1.6 --spp 8
"$P" texture tile still glaze.png --quality macro --wet 0.8 --sun 38 22
```

## Built-in materials

| Key | Material | Repeating patch in metres | Height range | Character |
| --- | --- | --- | --- | --- |
| 1 | `cobble` | 1.60 × 1.44 | 32 mm | Staggered stone, chipped edges, mineral veins, moss in low joints |
| 2 | `grass` | 0.64 × 0.64 | 11 mm | Clusters of bent blades, dry strands and darker roots |
| 3 | `tile` | 0.96 × 0.96 | 9 mm | Green glaze, rolled lips, recessed matte grout |
| 4 | `concrete` | 1.80 × 1.80 | 13 mm | Cast panels with tie holes, aggregate, pinholes and fine cracks |
| 5 | `gravel` | 0.72 × 0.72 | 21 mm | Fine stones, rounded pebbles and angular fragments |

The ranges describe the full black-to-white height scale. The material may occupy only part of it. Each seed keeps the same physical scale. The default preset resolution is 1024² and the default seed is 71263.

## Viewer

The native X11 or XWayland window uses the same Blood sampler as file output. Click a swatch or use its number. The extra **0** swatch returns to a file loaded at launch. The controls below also work when the HUD is hidden.

| Action | Control |
| --- | --- |
| Move the sun | Left-drag the image. Arrow keys adjust the sun when comparison is off. |
| Orbit the camera | Right-drag or Shift-drag |
| Zoom | Wheel or `-` and `+` |
| Toggle side-by-side comparison | `C` or **Compare**, then drag the divider or use the left and right arrow keys |
| Change quality | `Q` cycles through all four modes. Select **Flat** to close the comparison. |
| Toggle surface water | `W` or **Dry** / **Wet** |
| Sweep the light | Space, the compass, or **Sweep** |
| Hide or restore controls | `H` |
| Return to the starting material, camera and light | `R` or **Reset** |
| Close | Escape |

The interactive draft uses one sample per pixel at up to 600 pixels on its long edge. Release the drag or pause the sweep to restore full resolution and the requested sample count. The viewer caches each chosen preset during the session. A 1024² mip chain takes approximately 27 MiB. No redraws are scheduled while idle.

## Use in a scene

```sh
P=./Engine/bin/plasma
"$P" rainline Examples/Rainline.rain still 53 street.png --relief cobble --walk concrete
"$P" cinema Examples/Studio.p4 studio.png 960 540 16 0 0 --relief tile --quality macro
```

* **Rainline** accepts `--relief` for roads and `--walk` for sidewalks on `still` and `movie`. Use one or both. Add `--quality` for both surfaces. Lane paint, drainage, tread, foam, snow and reflections stay in the road pass. Pooled water and ice reduce surface distortion. Simulation height, contact, checkpoints and the audit are independent of the texture.
* **Cinema** accepts `--relief MATERIAL [--quality MODE]` after the positional arguments of `cinema` and `cinema60`. Each floor hit uses the shot lens, existing area lights, mesh shadows, contact occlusion and glossy bounce. A sequence builds one mip chain and reuses it.
* These flags apply to the render invocation. Omit them for the existing look. Saved `.rain` and `.p4` documents, previous shots, the editor viewport and unrelated GPU passes keep their existing behavior. Record the flags with the shot for reproducibility.

## Portable maps

```sh
P=./Engine/bin/plasma
mkdir -p surfaces
"$P" texture gravel maps surfaces/river --resolution 2048 --seed 387
"$P" texture surfaces/river.relief live
"$P" texture surfaces/river.relief still river.png --depth 0.016 --zoom 2 --quality macro
"$P" rainline Examples/Rainline.rain still 53 river-road.png --relief surfaces/river.relief
```

`maps` writes a matched set of four PNGs and a descriptor. Use an existing directory and an unused filename prefix with letters, digits, hyphens, underscores or dots. The command checks all five paths before writing, commits each file atomically, and writes the descriptor last. If an I/O error interrupts export, earlier maps may already have been written.

A hand-authored descriptor can use your own photographs and height data. Keep every channel in the same directory as the descriptor. For example, save the following as `slate.relief`.

```text
PLASMA_RELIEF 1
tile 1.2 0.9
depth 0.021
albedo slate-albedo.png
height slate-height.png
roughness slate-roughness.png
```

* `tile` gives width and height in metres, each 0.01 to 1000. `depth` is in metres from zero to one quarter of the shorter side. White lies on the original plane. Black lies at maximum depth.
* The albedo uses sRGB. Height and roughness are linear data read from the first channel. Roughness is optional and defaults to 0.65. Use white for rough and black for polished. Match all dimensions. No lighting is baked into albedo.
* The exporter writes RGB8 albedo, grayscale16 height, grayscale8 roughness and RGB8 tangent normals. Red points toward increasing U, green toward increasing V (down the image), blue out of the surface. Decode normal RGB as `2 * rgb - 1`. Plasma derives normals from the filtered height and physical dimensions. The exported normal is for other renderers and does not have to be listed in the descriptor.
* Supported inputs are static non-interlaced grayscale, grayscale with alpha, RGB or RGBA PNGs at 8 or 16 bits per component, and binary P6 PPM at 8 bits. Alpha and colour-profile metadata are ignored. Prepare colours in sRGB and tile the edges in advance. Both dimensions must be at most 4096 pixels. Paletted, animated and interlaced PNGs require conversion.
* Descriptors are bounded UTF-8 text up to 16 KiB. Use simple local filenames without directories, spaces, leading dots or double dots. Empty lines and whole-line comments beginning with `#` are allowed. Input images are bounded to 140 MB each.

## Quality and camera

| Mode | Camera | Illumination |
| --- | --- | --- |
| `flat` | Original coordinates | Smooth normal and material roughness |
| `normal` | Original coordinates | Height-derived normal |
| `high` | Six steps and one refinement | Up to four shadow taps per light |
| `macro` | 18–60 steps and up to three refinements | Up to eight shadow taps per light |

**High** is the default. The march stops at its first bracket and refines the crossing inside that interval. Shadow rays start at the resampled height and read a coarser mip to limit dark edge artifacts. The renderer fades parallax near the horizon and when the pixel footprint is too large. Wrapped bilinear and trilinear sampling handle negative coordinates and odd image sizes. The scene can change the jitter phase without consuming a simulation sample.

* `--view YAW PITCH` and `--sun AZIMUTH ELEVATION` use degrees. Zero azimuth points along +Y. Positive azimuth turns toward +X. Start with `--view 24 31 --sun -62 21` for a low side light.
* `--zoom` runs from 0.1 to 8. `--wet` runs from 0 to 1 and changes the light response in the viewer, gallery and texture stills. Rainline reads its simulation for wetness.
* `--size W H` and `--spp N` set the texture preview dimensions and samples per pixel. The viewer follows the native window bounds, starting at a minimum of 800 × 600. The gallery needs at least 800 × 440. `--tick N` chooses a deterministic sample phase.
* `--resolution N` (64–2048) and `--seed N` apply to generated presets. A file retains its source dimensions and content. `--depth METRES` overrides a single surface, including when exporting its maps.

## Use in another Blood shader

Build or load a `ReliefMap` once outside the pixel loop. In a local orthonormal tangent frame, provide planar coordinates in metres, normalized eye and light directions pointing away from the surface, and a projected pixel width before grazing-angle correction. Z points out of the surface. Transform the normal back to world space if the rest of your shader uses world space.

```blood
let material=relief_preset(RELIEF_COBBLE,1024,71263)?
let query=ReliefQuery {p:point,view:eye,footprint:pixelMetres,
                       phase:relief_phase(pixel,tick),quality:RELIEF_HIGH}
let hit=relief_sample(material,query)
let visibility=relief_visibility(material,hit,light)
```

Use `hit.color`, `hit.normal` and `hit.rough` in your material model. Compute visibility for each direct light and combine it with existing scene shadows. The same hit feeds every light. Use `relief_light(material,hit,eye,sun,wet)` for the viewer's sky and sun model. A zero-initialized map disables the effect when guarded by `material.levels.len()!=0`.

This is a single-valued height field. It supports relief within a surface. It cannot change a silhouette, simulate overhangs, support a foot, or animate individual blades. Keep physical geometry for those jobs. The procedural generators, PNG handling, lighting, viewer and tests run in Blood on the CPU.

The view march and filtered self-shadowing follow the ideas described by Guillermo Siles in [Flat cobbles](https://guillerming.es/blog/flat-cobbles). Plasma generates the material data locally.
