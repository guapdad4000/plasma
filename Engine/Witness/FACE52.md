# Facial performance in Plasma

The Blood runtime reads raw Witness scan/face.csv or scan/face/face.csv. Use the original case-sensitive coefficient names. The timestamp is in seconds. Independent samples are interpolated at 60 Hz. Out-of-range times and gaps longer than 125 ms return a neutral pose. A duplicate or incomplete set fails import, except for the legacy two smiles, two blinks and jawOpen schema. Values must be finite and within 0 to 1.

Run from Engine. The included Face52.witness is synthetic. It deliberately reverses the CSV header order and activates each coefficient alone in turn.

```sh
bin/plasma witness inspect Witness/Face52.witness
bin/plasma witness face Witness/Face52.witness 18
bin/plasma witness rig-check "$ACTOR"
bin/plasma witness render "$ROOM" 180 1280 720 "$ACTOR" /tmp/face180.png 120 "$FACE"
```

The last command samples the room at tick 180 and the separate facial performance at local tick 60. The start tick 120 aligns the first facial sample with the room timeline. Without a start tick the original host clocks are used. When rendering a standalone face take use its folder as ROOM and omit both trailing arguments. The face command is relative to the first face sample. The older sample command retains its three summary values. The rig-check command outputs channel name, number of vertices displaced more than a micrometre and peak displacement in millimetres. It fails if any control moves no vertices.

## Actor layout

WAC1 part modes 0 and 1 remain static and legacy smile/blink/part respectively. Mode 52 adds 52 little-endian XYZ float32 position deltas per vertex after the base position, normal and RGB. Sum these deltas with the named weights. This is the general artist-authored path. Normals stay at rest. The actor file limit is 256 MiB.

Mode 2 is the procedural Pearl XVII adapter. Each vertex has the legacy three position deltas followed by a little-endian u32 Pearl material ID 60 through 67. Use the original portrait rest coordinates in metres and the original left/right orientation. The adapter rotates eyeballs individually, splits the native smiles and blinks, and shapes the remaining controls using spatial masks specific to Pearl. Use mode 52 for other characters. Performance drives local facial geometry only. Head transform, gaze target, audio and actor placement remain separate. The synthetic exercise checks movement and mapping. Likeness and expressive range still need review on the recorded performer.

## Mode 52 order, zero based

- 0 browDownLeft
- 1 browDownRight
- 2 browInnerUp
- 3 browOuterUpLeft
- 4 browOuterUpRight
- 5 cheekPuff
- 6 cheekSquintLeft
- 7 cheekSquintRight
- 8 eyeBlinkLeft
- 9 eyeBlinkRight
- 10 eyeLookDownLeft
- 11 eyeLookDownRight
- 12 eyeLookInLeft
- 13 eyeLookInRight
- 14 eyeLookOutLeft
- 15 eyeLookOutRight
- 16 eyeLookUpLeft
- 17 eyeLookUpRight
- 18 eyeSquintLeft
- 19 eyeSquintRight
- 20 eyeWideLeft
- 21 eyeWideRight
- 22 jawForward
- 23 jawLeft
- 24 jawOpen
- 25 jawRight
- 26 mouthClose
- 27 mouthDimpleLeft
- 28 mouthDimpleRight
- 29 mouthFrownLeft
- 30 mouthFrownRight
- 31 mouthFunnel
- 32 mouthLeft
- 33 mouthLowerDownLeft
- 34 mouthLowerDownRight
- 35 mouthPressLeft
- 36 mouthPressRight
- 37 mouthPucker
- 38 mouthRight
- 39 mouthRollLower
- 40 mouthRollUpper
- 41 mouthShrugLower
- 42 mouthShrugUpper
- 43 mouthSmileLeft
- 44 mouthSmileRight
- 45 mouthStretchLeft
- 46 mouthStretchRight
- 47 mouthUpperUpLeft
- 48 mouthUpperUpRight
- 49 noseSneerLeft
- 50 noseSneerRight
- 51 tongueOut
