# Plasma Witness

Run from the engine directory. This is a headless Blood capture workflow. Use a private working copy of an extracted [Witness v2 folder](https://github.com/anomalyco/witness/blob/main/docs/FORMAT.md). Keep the original archive, checksums and media intact. Never commit a real take. The small included take contains synthetic numbers and two triangles.

```sh
P=bin/plasma
T=Witness/Simulated.witness
$P witness catalog "$T"
$P witness inspect "$T"
$P witness sample "$T" 3
$P witness contact "$T" 3 0 0 0
$P witness render "$T" 3 960 540 - /tmp/plasma-witness-study.png
```

Use fresh output paths. Every tick is 1/60 s relative to the first pose or, without poses, the first rear video or face key. Use sensor orientation, metres, Y up and camera forward along local negative Z.

1. **Import** reads info.json, path, rear video timestamps, face coefficients and drops. Choose one rear stream per working copy. Missing optional files are allowed. No ZIP unpacking or manifest verification.
2. **Camera** uses interpolated orthonormal bases and rejects tracking loss, jumps over 90 degrees and gaps over 125 ms. Run `bin/plasma witness bake ROOT INPUT.bin SENSOR_HEIGHT OUTPUT.bin` for BloodGrip-compatible 1380-byte cinema ticks. Only bytes 12 through 63 change. Original focus and timing survive. The legacy track holds vertical tangent only. Use a valid director track and match the scene origin first.
3. **Lens** uses fx, fy, cx and cy in native pixel units. Render at the calibrated sensor dimensions. No radial distortion correction. Missing poses give a stationary preview camera. Missing calibration gives a centered preview lens.
4. **Room** uses take/room.obj or a shared-space scan/room.obj. A room masks a supplied plate or draws as a gray mesh. Triangles crossing the near plane are skipped.
5. **Depth** uses the closest room_depth.csv sample within 51 ms, reads the paired .bin and decodes LZFSE raw, LZVN or bvx2 blocks. The bin limit is 512 MiB. Use registered sensor-aligned depth at the same aspect ratio. No extrinsic reprojection. Supply decoded RGB24 frames as plates/INDEX.rgb indexed from zero in video order or TICK.rgb at the take root. Use the existing offline media decoder for HEVC and color management.
6. **Light** uses path ambient and temperature or nearby scan/lighting.csv values. This is an exposure and warm tint preview, without HDRI reconstruction.
7. **Face** supports all [52 independent controls](FACE52.md) and the legacy three-delta adapter. Run `bin/plasma witness render ROOT TICK WIDTH HEIGHT ACTOR OUTPUT.png [FACE_START_TICK [FACE_ROOT]]`. The optional alignment tick starts an independently recorded face at that point. Otherwise use host time. A dash skips the actor. Optional anchor.csv contains one x,y,z translation. WAC1 actor files begin with ASCII WAC1 followed by parts until EOF. Each part has three little-endian u32 fields for vertex count, triangle count and morph flag. Each vertex contains float32 XYZ, normal, display RGB and, if flagged, XYZ offsets for smile, blink and jaw. Follow with zero-based u32 triangle triples local to the part.
8. **Rainline** contact probes the highest walkable triangle below a world point with 5 cm penetration tolerance. It submits one contact to the Rainline event bus within 1 cm of the surface. Each invocation is an independent probe.
9. **Props** load an already reconstructed world-space prop.obj or scan/object/model.obj. Place the OBJ in room coordinates before import. The preview uses a gold material. Image-only scans need reconstruction upstream.
10. **Sound** runs `bin/plasma witness sound ROOT TICK X Y Z MONO.pcm OUTPUT.wav`. Use raw signed little-endian 16-bit mono at 48 kHz. The selected camera pose defines stereo pan, distance attenuation and interaural delay for the whole clip. This does not decode Apple APAC or ambisonics.
11. **Takes** compare multiple folders with `bin/plasma witness catalog ROOT1 ROOT2`. Check simulation flags, tracking coverage, drops, health and available assets before baking. The report lists file presence. Inspect individual samples to verify timing.

## Ordinary iPhone movie fallback

A Camera MOV has no Witness poses. In a separate private folder write info.json containing `{"format":"witness","version":2,"is_simulated":true}` to flag the synthetic setup. Supply TICK.rgb. Optional demuxed single-face QuickTime crec box and scene illuminance streams use box.bin and lux.bin with matching .csv packet indexes. Check track identities first. For each supported metadata track, set N to the stream index, F to the movie and NAME to box or lux.

```sh
ffprobe -v error -select_streams "$N" -show_entries packet=pts_time,size,pos -of csv=p=0 "$F" > "$NAME.csv"
ffmpeg -i "$F" -map "0:$N" -c copy -f data "$NAME.bin"
```

The normalized box is a framing reference only. The preview scales measured lux by ten as an artistic exposure heuristic. No facial performance, room geometry or camera motion is inferred. The Blood implementation uses the [LZFSE format reference](https://github.com/lzfse/lzfse) and links no external decoder.

For downscaled previews, add sensor.csv in a private working copy containing the original sensor width and height, for example 3840,2160. Keep the same aspect ratio. Device tracking value 2 indicates normal tracking. Missing depth more than 51 ms from a requested frame stops that render.
