# Plasma project and skeleton files

A .p4 project is bounded UTF-8 text. Blank lines and lines beginning with # are ignored. Each record occupies one line. All six revisions use Z up, meters by convention, degrees and zero-based indices. The orthographic camera looks toward +Y at zero yaw and pitch. World transforms are translation, Euler rotation and uniform scaling. A new project uses frame 4.

~~~text
PLASMA4 1
view 0 0 0.93 -22 7 1 -15 1 1 0
item pinstripe
transform 0 0 0 0 0 0 1 1 1 1 1 1
angle 5 0 0 10
key 20 0 0 0 0
key 20 12 -40 0 0
select 0 20 12
~~~

- view gives camera target XYZ, yaw, pitch, zoom, key light rotation, grid, bones and wire flags.
- Start each object with item and a source. Sources include pinstripe, mannequin, obj, auto and supported procedural mesh names. For obj and auto follow with asset and the rest of the line as a .obj path. Relative paths start at the project folder.
- Custom skeletons add one bone line per record in the format below, before transform. The hierarchy is embedded. Materials, rest geometry and weights are regenerated from source.
- transform gives position XYZ, rotation XYZ, size, tint RGB multipliers, visibility and walk flags. Flags are 0 or 1. Walk needs a compatible skeleton.
- angle sets the base XYZ rotation of one joint. key gives joint, frame from 0 through 31 and XYZ rotation. A keyed track supersedes the base value until its last key is removed. A single key holds. Duplicate keys on the same frame of a track are invalid.
- The final select gives object index, joint index and displayed frame. For an unrigged object use joint 0.

## Studio lighting in 0.5

The revision 2 header is PLASMA4 2. Append one extra flag to the view record after wire for Studio HDR. All remaining records have the same layout. For example, [Studio.p4](../Examples/Studio.p4) begins with these lines.

~~~text
PLASMA4 2
view 0 0 0.93 -22 7 1 -15 1 0 0 1
~~~

The 0.5 writer uses revision 1 when Studio HDR is disabled. Use that setting to exchange projects with 0.4. Preview playback speed, smooth camera, turntable and sweep toggles are transient. The camera and light angles are part of the saved view. The 32 editable frames always occupy 1.28 seconds.

## Revision 3 for Plasma 0.6

New scenes with only legacy features retain revision 1 or 2. Any new motion, Stage mesh, director or appearance data uses PLASMA4 3 with the same view line as revision 2. Store effects and shot keys after view, before the first item. Store the stage, motion, tailor and coat records after their item and before its transform. [Pulse](../Examples/Pulse.p4) is a complete three-character example.

~~~text
PLASMA4 3
view 0 0 0.94 -15 5 0.86 -20 0 0 0 1
effects 1 1
shot 0 0 0 0.94 -15 5 0.86 -20
shot 16 0 0 0.98 12 4 0.98 28
item pinstripe
stage 1
motion 7 1
tailor 1.04 1 1.24 0.9 1 1
coat 0 1 13834822 0.85 0.64
transform 0 0 0 0 0 0 1 1 1 1 1 1
select 0 5 0
~~~

| Record | Fields and limits |
| --- | --- |
| effects | Water and particle flags. Omit when both are off. |
| shot | Unique frame 0–31, target XYZ, yaw, pitch, zoom and light. Samples wrap, ease and take the shortest rotation. |
| stage | Use 1 for a Pinstripe Stage mesh. Omit for Full. This resolution is also used by exports. |
| motion | Walk phase in whole frames 0–31, then a flag for Pinstripe hair and clothing dynamics. |
| tailor | Pinstripe shoulder width 0.80–1.24, head scale 0.86–1.16, braid length 0–1.6, stripe frequency 0–3, case and tie flags, optional haircut 0 braids, 1 crop, 2 fade. |
| coat | Part 0–7, finish 0–5, decimal sRGB packed as R × 65536 + G × 256 + B, color amount 0–1 and roughness 0–1. One record per part. |

Pinstripe parts in order are suit, shirt, tie, shoes, skin, hair, case and hardware. Other objects accept only slot 0. Finishes in order are original, fabric, chrome, glaze, gel and glass. A zero braid length hides the loose braids. A zero stripe frequency makes solid cloth. Original shading uses the authored material response. Texture detail and color gain depend on the material region.

The saved view is the paused view. Playback, seeking and animated rendering use the shot track when present. To put the opening camera exactly on a key, use the same view values and frame as that key.

## Revision 4 for Plasma 0.7

PLASMA4 4 retains the revision 3 grammar and adds two records. A saved document uses this revision when it needs any new field or contains more than twelve objects. Existing projects stay on the earliest compatible revision. The scene limits are 96 actors, 3 million total vertices and 2 MiB of UTF-8 source.

~~~text
PLASMA4 4
view 0 -0.078 1.662 12 1 5.4 0 0 0 0 1
lens 15 0.07 1
effects 1 1
item pinstripe
stage 2
motion 4 1
transform 0 0 0 0 0 0 1 1 1 1 1 1
select 0 5 12
~~~

- Place one optional `lens aperture focus aspect` after view and before the first item. Aperture ranges from 0 to 100 in the renderer’s blur scale. Positive focus shifts the in-focus plane toward the viewer in world units. Values must lie between -10000 and 10000 and keep the plane in front of the lens at render time. Aspect 0 is Auto, 1 square, 2 widescreen, 3 portrait. The default is `lens 14 0 0`. The lens applies to the entire sequence.
- On Pinstripe items, omit stage or use `stage 0` for Full, `stage 1` for Stage, `stage 2` for Crowd. All three share the same joint names, bind origins, pose keys and surface IDs. The alternate detail levels are resampled parameter grids. They are inappropriate for comparing close facial and stitch detail.
- `audit` counts draw IDs at 16 evenly spaced times, excluding the editor docks. It reports the least number of visible pixels on any actor over the samples. A sampled visibility check cannot prove continuous visibility or the absence of partial occlusion.

## Revision 5 for Plasma 0.8

Revision 5 adds two optional records. The writer uses the earliest compatible revision when all live settings and expressions are reset. An older editor cannot load revision 5. The versioned example below enables the live light, GPU-preferred shadows, automatic detail and a face performance.

~~~text
PLASMA4 5
view 0 -0.076 1.594 -12 2 4.2 -15 0 0 0 1
live 1 1 1
item pinstripe
face 0.72 0.43 0.12 1 1
motion 0 1
transform 0 0 0 0 0 0 1 1 1 1 1 1
select 0 5 0
~~~

- Put at most one `live` record after view and before the first item. Fields are live light (0 or 1), shadow mode (0 off, 1 hardware preferred, 2 screen space), and automatic mesh detail (0 or 1). Defaults are zero. A device fallback leaves the saved preference unchanged.
- Put at most one `face` record between `item pinstripe` and its transform. Fields are smile, brow and gaze (each from −1 to 1), blink and alive (both flags). The defaults are zero. Motion phase also shifts these facial movements. The original 59-joint Pinstripe rig drives the face. A replacement custom skeleton is outside the supported facial workflow.
- Automatic meshes, frame timings, the GPU device and the choice of open inspector are session state. The `stage` field remains the authored resolution. Scene and pose exports preserve the authored geometry. The animated GLB format here carries the skeletal pose. Facial deformation is visible in the editor, rendered images and posed OBJ. It has no GLB morph track.

## Revision 6 for supported bends

A `PLASMA4 6` header permits one `skin shape` record per rigged item, before `transform`. It inherits revision 5 fields. An omitted record keeps linear skinning. The record is invalid for a static item. The writer uses revision 6 only when an actor requests support. Earlier files keep their original behavior. New rigged scenes, casts, added rigged actors and rebinds use shape support.

```text
PLASMA4 6
view 0.0 0.0 0.93 -22.0 7.0 1.0 -15.0 1 0 0 0
item mannequin
skin shape
transform 0.0 0.0 0.0 0.0 0.0 0.0 1.0 1.0 1.0 1.0 1 1
select 0 5 4
```

Inspect weights with `plasma joints audit FILE.p4`. Copy a legacy project with `plasma joints support OLD.p4 NEW.p4`. Keep the old file and the referenced OBJ. Read [Joint shape](../JOINT-SHAPE.md) for the rigid chain rules and the required pose checks. A GLB viewer can choose a different blend.

## Skeleton exchange

.rig4 lists a name, its parent name and bind coordinates in unscaled object space, Z up. To convert an OBJ point, use (x, -z, y). Names must be unique and contain at most 48 ASCII letters, digits, periods, hyphens or underscores. A single dash identifies the missing parent on the first joint. Parents must precede children. Adjacent pivots must be distinct.

~~~text
Base - 0 0 0
Lift Base 0 0 0.75
Tip Lift 0.5 0 1
~~~

The file describes pivots, without animation or explicit vertex weights. Import recalculates smooth bindings. Pinstripe's original procedural weights are retained by item pinstripe. Exporting its .rig4 alone and fitting another OBJ will estimate new weights. GLB is the interchange format for the actual animated skin. Projects link their meshes, so use a consistent asset folder when sharing and keep an unchanged copy of any referenced OBJ.

## Surface materials

See [Plasma surfaces](Relief/README.md) for the live material viewer, five built-in ground materials, portable height maps and render options for Cinema and Rainline. Surface options belong to the render command. They leave saved project data unchanged.

## Body motion

[Plasma motion library](Motion/README.md) covers 223 Ajian clips, body and prop sampling, contact review, step matching, neutral playback and JSON, BVH and GLB export. Run `Engine/bin/plasma motion --help` from the package root.
