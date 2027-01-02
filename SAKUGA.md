# Sakuga in Plasma

![Contact, six ink drawings and release from the Force exposure sheet](docs/media/sakuga-force.png)

Start with contact. The audience should see the object or body take the load before the first ink drawing. Check the bare pose, both feet, hand contact, silhouette and camera at full speed and a frame at a time. A quiet shot can have an empty track.

## Preview a hit

The following example contains **flashing images**. `plan` prints JSON without showing any images. The proof draws simple moving shapes so timing, recoil and ink can be checked without loading a character.

```sh
P=./Engine/bin/plasma
OUT=$(mktemp -d)
"$P" sakuga plan Examples/Force.p34
"$P" sakuga proof Examples/Force.p34 "$OUT/still.png" 19
"$P" sakuga proof Examples/Force.p34 "$OUT/impact.png" 0 40 640
```

The first tick is zero. One tick lasts 1/60 second. A single tick writes PNG, a range writes animated PNG. Use a fresh path. Choose 1–240 ticks and a width divisible by 16 from 160 through 1920. The aspect is 16 by 9. The proof is limited to 48 million pixels across all frames.

## Write the exposure sheet

```text
PLASMA_SAKUGA 1
frames 40
#   contact delay x   y   degrees art   palette hold   recoil settle seed
hit 10      4     0.5 0.5 18      force solar   weight 0.82   22     1489
```

Use one command per line. The `hit` fields are positional.

| Field | What it changes |
| --- | --- |
| Contact and delay | The physical contact tick, then 1–60 ticks before ink. Place cues in order and leave room for recovery. |
| X, Y, degrees | Normalized screen position and the direction of force in degrees. |
| Art | `force`, `fan`, `burst`, `orbit` or `lance`. Pick a shape that follows the action. |
| Palette | `solar`, `ice`, `carbon` or `iris`. Keep the subject legible. |
| Hold | `weight` gives 2, 2, 3, 3, 2, 2 ticks. `detonate` shows each drawing once. `crack` and `jab` skip drawings for shorter hits. |
| Recoil and settle | A camera response from 0 to 1 and a recovery of 3–60 ticks. |
| Seed | Unsigned 32-bit integer. A stable seed makes the same drawing reproducible on a seek. |

Append `reduced` to a hit to lower the ink intensity and suppress its recoil. Bright changes can remain. Omit the hit for a flash-free track. For camera response alone use `kick 10 18 0.5 16` in place of the hit.

For `Examples/Force.p34` the contact is tick 10. Ink starts at 14. The six drawings start at 14, 16, 18, 21, 24 and 26. Motion resumes at 28. Check the frame before the first drawing and the first moving frame after the last drawing for a broken grip, a pose flip or a camera jump.

## Integrate with a shot

Read `Engine/src/impact34.blood`, `ink34.blood` and `sakuga_proof34.blood` together. Validate the track with `issue34`. Use `print_tick34` to hold the whole plate. Sample all moving layers at that tick, including camera, cloth, shadows and particles. Use `recoil34` on fresh camera keys and `plate34` with the resolved anchors for the ink. Preserve the raw controls and the unaccented performance. Check equal pixels within each hold and a different drawing at each intended cut. Scrub a middle tick independently and compare it with the same tick in the sequence.

The sheet and proof are standalone. A scene has to call the plate functions or use the Studio impact kit to put the hit in the shot. A proof never edits a scene.
