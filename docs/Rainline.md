# Rainline

Rainline runs eleven connected systems inside Plasma. A tire crosses slush, a case hits the curb, a sheet of ice comes loose and water collects behind the obstruction. The surface, props, garments and inspection tools read one world. All simulation, drawing, replay and tests live in `Engine/src/*.blood`. No external physics package or GPU is required.

![Crossing at frame 113, rendered by the Blood street camera](../Images/rainline-crossing.png)

## Try the street

Build with Blood 0.0.20 at the repository root. Use a new output directory for your study.

```sh
./scripts/build
engine=./Engine/bin/plasma
plan=Examples/Rainline.rain
out=$(mktemp -d)
"$engine" rainline check
"$engine" rainline "$plan" still 113 "$out/crossing.png" --actor Examples/Crossing.p4 0
"$engine" rainline "$plan" map 179 "$out/inspector.png"
"$engine" rainline "$plan" events > "$out/contacts.ndjson"
"$engine" rainline "$plan" inspect 179 0.977 1.139
printf '%s\n' "$out"
```

The [street plan](../Examples/Rainline.rain) works on its own. Its five authored steps and initial throw give a repeatable control. Attaching [Crossing](../Examples/Crossing.p4) replaces those steps with sampled shoes and releases the case from the moving left hand. The two performances produce slightly different collisions. The still above shows the actor performance. The map and measurements below use the control.

## Change one thing

```sh
"$engine" rainline "$plan" save 58 "$out/before.rls"
"$engine" rainline "$plan" audit 179 --from "$out/before.rls"
"$engine" rainline "$plan" audit 179 --from "$out/before.rls" --branch clear
```

At frame 58 the case is about to hit the curb. The first catch opens on physical sample 188, the second on 189, about 4.17 ms apart. Six welds break. The straps first take load at sample 235. Both branches see the impact. In the second, the inlet ignores the debris.

| Standard plan at frame 179 | Normal | Clear inlet |
| --- | ---: | ---: |
| Inlet area covered for the flow calculation | 80.16% | 0% |
| Mean water depth at the inlet | 1.43 mm | 0.25 mm |
| Physical sample | 596 | 596 |

These are measurements of the example on the reference build. `inlet_mm` averages the openings. `inspect` measures one cell. `covered` is a fraction. `residual_ml` tracks the remaining water balance error, including sleeping tiles and water carried by shoes.

![Top-down inspection of the control at frame 179](../Images/rainline-inspector.png)

The map puts +Z to the right and +X down. The small arrows sample local air. Red rectangles locate tires. The timeline shows contact onsets, the slow interval and the current exposure. The map, reflection, shadow and still passes never advance the simulation.

## Connect a scene

A scene only needs a plan and one state per world. Existing projects run as before unless they opt in. In a new `.rain` file, start small.

```text
RAINLINE 1
frames 240
patch 96 128 0.04 -1.92 -2.56
water 0.0008 0.008 0.000012 0 -0.42
wind 0.48 0.02 0.1
drops 500
actor stride free
```

This gives four seconds of wet pavement. There is no automatic car, loose case or impact. Attach a visible Pinstripe actor by zero-based object index. Its on-screen walk and its contact points use the same root travel. Set the studio camera to a downward pitch of 2–89° for street pictures. A map or audit does not need a camera.

For a Blood scene inside `namespace plasma`, parse the plan once and keep the world alive. For a cue-only shot, `rain_expose(mut state,plan)?` advances one complete exposure. A host with its own rig can replace any input at each physical sample.

```blood
fn street_sample(mut state:Rainline,plan:RainPlan,pose:RainPose,yaw:f32) fails {std.Malformed} {
    rain_prepare(mut state,plan)?
    let input=rain_cues(plan,state)
    rain_plant_pose(state,pose,mut input)
    if state.ground.prop.mode==0 {rain_attach(plan,pose,yaw,mut input)}
    rain_step(mut state,plan,input)?
}
```

Create `plan` with `rain_parse(text)?` and `state` with `rain_scene(plan)?`. Call the sample function while `state.ground.tick` equals the display frame being exposed. Evaluate the pose at `state.weather.next` after preparing any page move. For contact probes already on the sole, set both height offsets in `RainPose` to zero. Supply the world-space heel and toe of each shoe, the chest and both grips. To omit one or both feet, leave those `RainInput.feet` entries at their inactive defaults instead of sending a dummy pose.

| System | Where to connect it |
| --- | --- |
| 01 · Wet surface and grip | `rain_sample` reads height, normal, water, wear and material response. `rain_glaze` adds live clay and snow traction for rubber. |
| 02 · Contact and spray | Consume new entries of `state.ground.bus.events` after a step. Trigger once on `RAIN_BEGIN`, modulate on `RAIN_STAY`, finish on `RAIN_END`. Fractures emit `RAIN_DETACH`. `rain_audio_at` returns the 48 kHz cue position. |
| 03 · Tracks and sleeping tiles | `state.ground.road.field` holds wet marks, waves and scars. `state.weather.bed.layer` holds ruts, tread and rubber. `rain_move` pages them together in 16 × 16 cell blocks. |
| 04 · Checkpoints and replay | `rain_snapshot` and `rain_restore` round-trip the world and the studio garment state. Pass the same plan and identity key. `rain_seek` resumes cue input, `rain_seek_actor` resumes the studio binding. |
| 05 · Fracture | `state.ground.graph` holds blocks, welds, seams and connected islands. `rain_courses` can seed a custom block assembly. |
| 06 · Catches, hinge and straps | `state.ground.prop` gives the case transform. Use `rain_local_hinge` and `rain_anchor` with `state.weather.joint` for the lid and straps. Applied impulses are in N·s. Latch thresholds are force and torque. |
| 07 · Tires | Sample the four wheels of `state.weather.car`. `rain_axle` locates each hub. Drive and brake torques feed normal load, slip, displacement and spray. |
| 08 · Runoff | `state.weather.bed.grate` tracks the exposed area, inlet depth and discharge. Loose stone and ice can cover or uncover slots. |
| 09 · Snow and clay | `rain_bulk` converts snow water and density into height. Melting returns water to the same surface. Heat, rut depth and compaction persist with the material. |
| 10 · Local air | `rain_local_air` drives precipitation and vapor. `rain_air_on` transforms the flow into a moving rig’s local basis. `rain_actor_wind` and `rain_dress` connect it to the studio coat and tie. |
| 11 · Physical time | `rain_sample_at`, `rain_exposure` and `rain_screen_at` map between 240 Hz samples and 60 Hz pictures. A one-step exposure plays at quarter speed. |

## Camera, sound and replay

```sh
"$engine" rainline "$plan" save 58 "$out/actor.rls" --actor Examples/Crossing.p4 0
"$engine" rainline "$plan" still 100 "$out/after.png" \
  --actor Examples/Crossing.p4 0 --from "$out/actor.rls"
"$engine" rainline "$plan" movie 1600 99 2 \
  --actor Examples/Crossing.p4 0 --from "$out/actor.rls" \
  > "$out/two-frames.rgb" 2> "$out/final-frame.json"
```

`movie WIDTH FIRST COUNT` streams top-down RGB24 to stdout, at 16∶9 with widths from 160 to 1920 in multiples of 16. The last frame above has the same RGB bytes as the decoded still. Feed this stream to an encoder at 60 fps. This is offline output. The simulation rate is independent of rendering speed.

`still` writes a 1600 × 900 PNG. With no actor, the camera follows the active patch and exposes the chassis. With an actor, the studio shot keys frame the action and a coupe body follows the running gear. The study uses a dedicated orthographic ground pass, depth-tested hardware, a mirrored camera and projected shadows. It does not import studio lens effects or change the live editor viewport.

`audit [FRAME]` returns JSON. `events [FRAME]` returns the entire event prefix as one JSON object per line. Omitting the frame selects the last exposure. Each event includes the episode ID, body, phase, source, sample, display frame, substep and `audio_48k`. Use the cue positions for foley. This stream contains no soundtrack. Shoe impulses are kinematic estimates. The dynamic case uses collision impulses.

`save FRAME STATE.rls` writes an atomic same-build checkpoint. `--from STATE.rls` accepts the saved frame or a later one. To scrub backward, start again or choose an earlier state. The command checks the plan text and, when bound, the actor document and index. Keep any referenced external assets fixed. A native host must also checkpoint its own controller, garments and random streams. Preserve the whole production and its exact engine for archival use.

One optional branch changes the world from its current sample onward. `clear` bypasses drain occlusion, `parked` disables drive on a stationary car, `cold` disables thermal melt, `calm` clears the wind field and `locked` strengthens two still-closed catches. A moving car cannot be parked retroactively. Open catches cannot be reattached by a branch. Use a fresh destination for each PNG or checkpoint.

## Plan reference

The first non-comment line is `RAINLINE 1`. Use one directive per line. Whole-line comments start with `#`. Lengths are metres, velocities m/s, masses kg, gravity acts on Y, and +Z runs down the road. Frame numbers start at zero. `first` is inclusive and `end` exclusive. Supply ordered, nonoverlapping intervals per track. The parser rejects unknown and duplicate settings.

| Directive | Meaning |
| --- | --- |
| `frames N` · `seed N` | 1–36,000 exposures. The nonzero seed controls reproducible variation. |
| `patch nx nz cell x z` | Active grid, cell width and minimum XZ. Counts are multiples of 16 from 16 to 1,024, at most 262,144 cells total. |
| `pages N` · `move frame pageX pageZ` | Budget of 1–2,048 sleeping tiles. Moves address the lower corner in whole tiles relative to the starting patch. A move that would exceed the budget fails before eviction. |
| `road left right rise line` | Street limits, sidewalk rise and the center of the double stripe. |
| `water film pool rain x z` | Initial film, basin depth, rainfall in m/s and basin center. |
| `inlet x z capacity feed` | Drain location, capacity and upstream feed, both in m³/s. |
| `climate snow thaw heat` | Snowfall and thaw rates as water equivalents in m/s, plus a heat multiplier. |
| `bed x z halfX halfZ snow cold clay heat [edge]` | Layer centered at XZ. Snow is water equivalent. Cold, clay, heat and edge are 0–1. Zero edge gives a rectangle. A positive edge feathers an elliptical drift. Later beds blend over earlier beds. |
| `wind x y z` · `vent id x y z vx vy vz falloff` | Ambient air and up to two local jets, IDs 0 and 1. |
| `drops N` | Visible tracers, up to 20,000. Changing their count does not add water to the budget. |
| `step side first end x0 z0 x1 z1 yaw mass` | Plant or slide foot 0 or 1. Yaw is in radians. A studio actor supplies both feet instead. |
| `actor motion hand [vx vy vz]` | `stride` advances a walking Pinstripe rig. `fixed` keeps the document root. `free` uses the plan’s throw. `right` or `left` carries the case to the release frame and adds any specified velocity to the handle velocity. |
| `car x z axle gauge` | Longitudinal chassis center, half wheelbase and half track. Wheels 0 and 1 are at the front. |
| `drive first end front rear brake hold` | Motor and brake torque in N·m. Set hold to 1 to spin in place, 0 to travel. |
| `curb N` | Number of welded blocks along the right edge. Zero disables the breakable course. |
| `case frame x y z vx vy vz` | Release at a positive frame. The position and velocity specify the unbound launch. With a named grip, the hand supplies the initial state. |
| `ice id x y z` | Resting center of each of two optional curb sheets, IDs 0 and 1. Place them on the breakable course. |
| `catch id force torque` · `strap id length force` | Limits for catches and straps 0 and 1, in N, N·m and metres. |
| `slow first end steps` | 1–4 physical steps per picture from frame 1 onward. The ordinary rate is 4. Frame zero presents sample zero. |

## Boundaries

This is a bounded street simulation. A plan has one moving patch, one two-foot performance, one longitudinal vehicle, one hinged case, two ice sheets and one inlet. Sleeping tiles keep state while paused. Tire slip is longitudinal. The inlet is a capacity and coverage model. Cosmetic spray and vapor do not represent the liquid inventory. `rainline check` exercises these contracts independently of the demo assets.

[GroundsJS](https://github.com/maxliebscher/GroundsJS) and [Physika](https://github.com/voyager-so/physika) informed the design. Plasma implements the systems in Blood and loads neither project at runtime.
