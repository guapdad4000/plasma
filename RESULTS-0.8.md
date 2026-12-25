# Plasma 0.8 verification

[Portrait8](Examples/Portrait8.p4) held **60.005 fps** for 600 frames at 1120 × 760 with the Face panel open. The viewport drew the full 613,155-triangle character and a fresh GPU shadow map every frame. One frame took more than 16.67 ms. No timeline slot was skipped or repeated. The moving camera and purple suit in [Headliner8](Examples/Headliner8.p4) cost a little more. The Full version missed one slot, and the Stage version completed all 600 measured frames within budget.

![Face controls in the native editor](Images/Native.png)

## Native desktop

This machine has an AMD Ryzen AI 9 HX PRO 370 and Radeon 890M integrated graphics. Each live5 trial ran in its own native Linux window with the editor visible. It waited for an X11 server reply after presenting the changed regions of each image. This measures application and display-server work up to the acknowledgement. Physical monitor scanout and input latency remain unmeasured.

| Trial | Final triangles | Frames | FPS | Mean ms | p95 ms | Max ms | Over 16.67 ms | Skips | Repeats | Peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Long-Portrait8](Proof/Long-Portrait8.jsonl) | 613,155 | 600 | 60.005 | 14.29 | 15.64 | 17.04 | 1 | 0 | 0 | [200.8](Proof/Long-Portrait8.rss) |
| [Desktop-Headliner8](Proof/Desktop-Headliner8.jsonl) | 613,155 | 600 | 59.895 | 14.88 | 16.47 | 19.79 | 22 | 1 | 0 | [199.6](Proof/Desktop-Headliner8.rss) |
| [Long-Stage8](Proof/Long-Stage8.jsonl) | 130,390 | 600 | 59.998 | 11.36 | 12.80 | 15.31 | 0 | 0 | 0 | [130.9](Proof/Long-Stage8.rss) |
| [Desktop-Stage8](Proof/Desktop-Stage8.jsonl) | 130,390 | 360 | 60.016 | 11.34 | 12.99 | 16.25 | 0 | 0 | 0 | [128.8](Proof/Desktop-Stage8.rss) |
| [Desktop-Quartet8](Proof/Desktop-Quartet8.jsonl) | 521,560 | 360 | 60.021 | 12.80 | 14.77 | 16.95 | 1 | 0 | 0 | [375.9](Proof/Desktop-Quartet8.rss) |
| [Long-Company8](Proof/Long-Company8.jsonl) | 618,696 | 600 | 60.002 | 15.03 | 17.36 | 19.11 | 59 | 0 | 0 | [239.6](Proof/Long-Company8.rss) |
| [Desktop-Company8](Proof/Desktop-Company8.jsonl) | 618,696 | 360 | 60.001 | 14.31 | 15.95 | 17.66 | 3 | 0 | 0 | [226.1](Proof/Desktop-Company8.rss) |
| [Desktop-Zoom8](Proof/Desktop-Zoom8.jsonl) | 613,155 | 360 | 59.996 | 10.66 | 14.42 | 17.89 | 1 | 0 | 0 | [244.1](Proof/Desktop-Zoom8.rss) |

A frame can exceed its work budget and recover before a whole slot is missed. Both the over-budget count and timeline skips are reported. The first 13 frames warm up the device, actor data, worker threads, cached lighting and display. Each timed run starts after the last warmup acknowledgement. Peak RSS is the maximum resident memory of the process over its lifetime, including mapped driver pages. GPU memory was not separately measured. On this integrated device RSS cannot establish total system or graphics memory usage.

- **Portrait8** uses Full with Auto, HDR, skin and cloth shading, the animated face, joint tracks, a walking rig and hardware shadows. The camera is fixed. Stage water and particles are off.
- **Headliner8** and **Stage8** use the same moving light, camera keys, gait, facial controls, hair, cloth, HDR, particles and water flags. The floor is outside the portrait crop. Stage8 manually locks 130,390 triangles. Its 600-frame peak was 130.9 MiB, against 199.6 MiB for the Full version.
- **Quartet8** starts with 2,452,620 triangles. Auto selects four Stage actors totaling 521,560 triangles. The process retains the original meshes for authoring. A project with four Stage meshes authored directly uses less memory.
- **Company8** uses 24 Crowd actors, 1,416 joints, phase offsets, water, particles, HDR and a keyed light and camera. [The visibility audit](Proof/Company-Audit.json) found all 24 actors in 16 sampled views. The 600-frame trial includes 14,712 hardware draws with warmup. This establishes a tested count. It leaves the upper limit open. The earlier 0.7 crowd timings used a different lighting path.
- **Zoom8** changes size and framing across all three levels. It had 20 changes including warmup in the desktop trial. The [one-cycle export](Proof/Zoom-Loop.jsonl) had four changes, returning to Full. Triangle counts are taken on the last draw.

## Uncapped rendering

| Trial | Final triangles | Frames | FPS | Mean ms | p95 ms | Max ms | Over 16.67 ms | Skips | Repeats | Peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Bench-Headliner8](Proof/Bench-Headliner8.jsonl) | 613,155 | 240 | 71.784 | 13.93 | 15.78 | 19.28 | 8 | 0 | 0 | [189.7](Proof/Bench-Headliner8.rss) |
| [Bench-Stage8](Proof/Bench-Stage8.jsonl) | 130,390 | 240 | 96.739 | 10.34 | 11.93 | 17.21 | 1 | 0 | 0 | [124.3](Proof/Bench-Stage8.rss) |
| [Bench-Company8](Proof/Bench-Company8.jsonl) | 618,696 | 240 | 71.981 | 13.89 | 15.64 | 17.06 | 1 | 0 | 0 | [222.7](Proof/Bench-Company8.rss) |
| [Bench-Iris8](Proof/Bench-Iris8.jsonl) | 613,155 | 240 | 52.470 | 19.06 | 20.51 | 21.88 | 240 | 0 | 0 | [192.9](Proof/Bench-Iris8.rss) |

Each bench5 run uses deterministic 60 Hz sample times and 12 warmup frames, omitting X11 presentation and pacing. Consequently its skip count does not measure desktop playback. [Iris8](Examples/Iris8.p4), the tightest eye crop, exceeds the frame budget even here. A 60 fps encoded file describes playback timing, not the speed of generating it.

## Repeat the trials

~~~sh
./Engine/bin/plasma gpu
./Engine/bin/plasma live5 Examples/Portrait8.p4 600 --face
./Engine/bin/plasma live5 Examples/Headliner8.p4 600 --face
./Engine/bin/plasma live5 Examples/Stage8.p4 600 --face
./Engine/bin/plasma live5 Examples/Quartet8.p4 360 --materials
./Engine/bin/plasma live5 Examples/Company8.p4 600 --character
./Engine/bin/plasma live5 Examples/Zoom8.p4 360 --director
./Engine/bin/plasma bench5 Examples/Iris8.p4 240 --face
~~~

Use bench5 with 240 frames and the same workspace flags to reproduce the other uncapped measurements. Short desktop repeats used 360 frames. On Linux, prefix a command with `/usr/bin/time -f %M` for peak RSS in KiB. Host load, window size, thermals and the selected driver can all change results.

## Quality checks

- [Blood 0.0.20](Proof/Tests-0.8.txt) passed check and lint. All 173 tests passed in optimized and guarded release configurations. Coverage includes animation, geometry, face motion, pose equivalence, projected detail, key-light transforms, partial shadow bands, compact controls, undo and revision 5 saves.
- [Device probe](Proof/Radeon.jsonl) rendered a depth triangle and checked its center and exterior. The [fallback probe](Proof/Fallback.jsonl) rejected software GL. Its output matched forced screen space byte for byte. The [live frame](Images/Live.png) and [fallback](Images/Fallback.png) differ. GPU work in this version is the light-space depth pass.
- [Native interaction check](Proof/Native.txt) used an isolated X11 display, changed the face preset and gaze, saved, exported, toggled shadows and Auto, undid the edits and resized to [800 × 600](Images/Compact.png). The still and complete 77-frame loop matched independent CLI renders of the reopened document byte for byte.
- [Legacy checks](Proof/Legacy.txt) matched the prior 25 fps Pinstripe playblast and reproduced the [75-case Prisma comparison](Proof/Comparison.jsonl) unchanged. Of those older reference cases, 64 were pixel-exact and 11 differed. This comparison covers the original controls. The live look intentionally changes the image.
- [Export validation](Proof/Exports.json) records PNG checksums, decoded animation frame counts and timing. Blood produced the stills and loops. FFmpeg encoded the separate silent comparison, portrait and showreel videos. The comparison pairs the original Headliner in 0.7 with Headliner8 in 0.8 using the same camera and suit, plus the new facial performance and lighting. The [Cinema reference](Images/Cinema8.png) is a separate offline render at 16 samples per pixel.
