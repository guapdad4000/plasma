# Plasma motion library

Find a movement, inspect the contacts and use its exact ID in a scene. Plasma runs the motion code natively in Blood. Read [Joint shape](../../JOINT-SHAPE.md) before retargeting to a new rig. This library includes 223 clips in 49 families, with 245 object tracks and 1,108 timed markers. The library includes related variations of routes and object interactions.

Run these commands from the package root, the directory that contains `Engine`. Files created by `motion` need fresh names. Set `OUT` to an existing working directory or use the temporary one below.

```sh
P=./Engine/bin/plasma
OUT=$(mktemp -d)
"$P" motion --help
"$P" motion list featured
"$P" motion list ladder
"$P" motion inspect flight/RailDash
"$P" motion figure flight/RailDash 116 "$OUT/contact.png" --angle -68 --tilt 16
"$P" motion sample flight/RailDash 116
```

The list accepts an English, Chinese or Japanese substring. IDs are case-sensitive. For an offline visual index, open `index.html` in the extracted **Plasma Ajian Motion** asset pack. Use the ID button to copy the exact name. The pack's `markers.csv` gives the nearest engine tick and an English gloss for each original cue.

## Work with a take

| Operation | Meaning |
| --- | --- |
| `inspect ID` | Read source rate, duration, 60 Hz sample count, objects and events. |
| `sample ID TICK` | Inspect the interpolated pose, joint positions in metres and prop transforms. |
| `audit ID` | Find peak review ticks for foot slide, dip, pop, fingers, follow, fall, load, grip and balance. |
| `figure ID TICK NEW.png` | Render the Plasma calibration figure and props at 640 × 400. |
| `figure-rgb ID` | Stream packed RGB24 for the same view. Use `--fps 15`, `30` or `60`. Default is 60. Both figure commands take `--angle` and `--tilt` in degrees. |
| `export ID NEW.json` | Write an editable dense motion with event timing and animated object data. Keep the original when you need creation settings. |
| `glb ID NEW.glb` | Export animated glTF with the neutral skinned figure, object tracks and `animations[0].extras.events`. |
| `bvh ID NEW.bvh` | Write body motion in centimetres with ZXY channels. An unedited take keeps its source sample count and clock. |

An ID can also be a dense Ajian JSON file or a matching 51-joint portable BVH. Arbitrary BVH hierarchies need retargeting first. The portable rig is Y-up in metres with local XYZW quaternions. Tick zero is the first pose. The requested duration is rounded to the nearest whole number of 60 Hz intervals, at least one, then both endpoints are included. Timed file exports span the requested duration. The frame pipe gives every sample a full frame, including the last one.

Append `--from SEC` and `--to SEC` to trim on the source clock. Use `--speed 0.1` through `--speed 8`, `--reverse` or `--yaw DEG` within ±360°. The maximum edited length is 120 seconds. `--center` puts the starting horizontal root at the origin. `--in-place` removes horizontal root travel on every sample. Both change the object's frame of reference too. For fixed scenery keep the travel. Edited quaternions follow the shortest arc.

```sh
"$P" motion export flight/RailDash "$OUT/vault.json" --from 1.2 --to 2.8 --speed 0.5 --center
"$P" motion glb "$OUT/vault.json" "$OUT/vault.glb"
"$P" motion bvh "$OUT/vault.json" "$OUT/vault.bvh"
"$P" motion audit "$OUT/vault.json"
```

## Match two steps

```sh
"$P" motion join basics/walk basics/run "$OUT/walk-run.json" --match-step
"$P" motion audit "$OUT/walk-run.json"
"$P" motion glb "$OUT/walk-run.json" "$OUT/walk-run.glb"
```

The default overlap lasts 12 ticks. `--blend` accepts 1 through 240 within the available clips. `--turn` adds up to 180° in either direction to the matched heading. `--lift` offsets the second take vertically in metres. First export any trims or speed changes, then join those files.

Without `--match-step`, Plasma uses the tail and head as supplied. With it, Plasma can trim up to 36 ticks on each side, compares gait phases, scores the contact and acceleration through the overlap and adjusts for a supporting foot. The command reports the shortened regions and the actual blend ticks. The example above blends ticks 202–214 in a 410-sample take. A and B keep separate object tracks. Both can be visible in the overlap. A handoff of one shared prop needs direction.

Use `audit` as a list of frames to inspect. Its `watch` field compares a peak to a threshold. The ground estimate comes from the fifth percentile of the lowest foot samples. Stairs, ladders, stunts and deliberate slides can trigger legitimate warnings. This test analyses the portable skeleton. It cannot certify contact with a particular skinned costume or set.

## Bend a walk or layer a gesture

```sh
"$P" motion remix basics/walk "$OUT/wave.json" --arc 65 --gesture basics/06-wave --part right-arm --at 30 --span 180 --blend 22
"$P" motion audit "$OUT/wave.json"
"$P" motion figure "$OUT/wave.json" 120 "$OUT/wave.png" --angle 15
```

`--arc` changes the route progressively by up to 180° either way. For flat locomotion, Plasma bends the travel, turns during swing and compensates the planted ankle. Use a body-only track for this step. A fixed environment cannot follow a curved route without changing the authored contact points. Use `--yaw` on export for a single rigid turn of a scene and all its props.

`--gesture` imports local joint rotations and timed cues from another take. Pick `--part upper` for spine through fingertips, `head` for neck and head, `arms` for both arms or `left-arm` and `right-arm` for one shoulder through its fingertips. The gesture leaves the root, legs and opposite arm alone when just one arm is selected. Objects stay with the base take. Check for new collisions if either movement involves a prop.

`--at` is the first tick of the gesture. `--span` sets its total number of samples, including the endpoints, with a minimum of three. Omit the span to use the gesture's native duration or the remaining time, whichever is shorter. `--blend` eases each edge, defaulting to 18 ticks and shortening for a brief gesture. `--strength` sets the mix from zero to one. Arc and gesture can be used separately. The result works as another input to the editor, the figure renderer or a body plan.


## Integrity and provenance

```sh
"$P" motion check
"$P" motion check "$PACK/BVH"
```

Set `PACK` to the extracted pack for the optional second command. The library lookup uses `PLASMA_MOTION_LIBRARY` when set, otherwise `Engine/Motion/Ajian`, `Motion/Ajian` or `Ajian` relative to the current directory. The catalog and source hashes are pinned. Keep edits in separate files and pass their paths. `check` walks the catalog, decodes the motion and prop geometry, and can compare every original body pose with the paired BVH. Inspect mesh collisions separately.

The [Ajian Motion 6.5 snapshot](https://github.com/Ajian-Motion/ajian-motion/tree/f2fcfedcf6abe4a17a82ee0635134a606dac328e) supplies 200 catalog entries, 23 additional example tracks and the portable schema. The library includes the [MIT grant](Ajian/MOTIONS-LICENSE.txt), [notice](Ajian/NOTICE.md) and separate character terms for reference. Copyright © 2026 Ajian Motion contributors. The character, original application, trained models and upstream generator are excluded. Plasma uses its own Blood code, calibration mesh and renderer. The private Current Guap assets stay in their original package.
