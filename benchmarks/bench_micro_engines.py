#!/usr/bin/env python3
"""
Plasma 1.0 (Pure Blood) vs Micro 3D Render Engines Speed Benchmark
Measured on local host with /usr/bin/time -f '%e %M' across 1 warmup + 3 trials.

Engines benchmarked directly on this machine:
  1. Plasma 1.0 (Pure Blood — Real-Time Software Rasterizer & CPU Path Tracer)
  2. Bob 1.2 (bob-linux-x86_64, Sculta-Pipe compatible 1.16 MB micro 3D engine)
  3. Prisma Render (C++20 CPU path tracer)
  4. Blender 5.2.3 LTS (C++ Cycles CPU, 24 threads)
  5. Three.js (Headless Chrome WebGL / SwiftShader)
  6. Ink Studio (Node.js CPU Gaussian Splat renderer, if runnable)

Two matched simple-and-fast tests (all 800x800, 4 spp where path-traced):
  Test A: Simple Studio Trefoil Knot / Primitive (cold CLI start -> final image)
  Test B: Full Hero Character ('Pinstripe') Still (cold CLI start -> final image)
"""
import json, math, os, shutil, statistics, subprocess, sys, tempfile, time

ROOT = "/home/falcon/Documents/New project/Plasma-1.0"
CODEX_BOB = "/home/falcon/Documents/Codex/2026-12-20/https-github-com-bndrwe-bob-https/work"
PLASMA_BIN = f"{ROOT}/Engine/bin/plasma"
BOB_BIN = f"{CODEX_BOB}/bob23/engine/dist/bob-linux-x86_64"
PRISMA_KNOT = f"{CODEX_BOB}/prisma-render/build/knot"
PRISMA_PINSTRIPE = f"{CODEX_BOB}/prism/pinstripe"
BOB_PINSTRIPE_PIPE = f"{CODEX_BOB}/bob23/Pinstripe.pipe"
BOB_PINSTRIPE_GLB = f"{CODEX_BOB}/bob23/Pinstripe.glb"
SARTO_NM = f"{CODEX_BOB}/sarto/node_modules"
BLENDER_BIN = shutil.which("blender") or "/home/falcon/.local/bin/blender"
CHROME_BIN = shutil.which("google-chrome") or "google-chrome"
NODE_BIN = shutil.which("node") or "node"
TIME_BIN = "/usr/bin/time"

OUT_JSON = f"{ROOT}/benchmarks/micro_engines_results.json"
WORK_DIR = f"{ROOT}/build/micro_bench"
os.makedirs(WORK_DIR, exist_ok=True)


def run_timed(cmd, cwd=None, check_path_fn=None, trials=3):
    """Run 1 warmup + `trials` measured invocations; return median wall_ms, min/max, rss_mib."""
    times_ms = []
    rss_kib_list = []
    last_size = 0
    for i in range(trials + 1):
        out_path = check_path_fn(i) if check_path_fn else None
        if out_path and os.path.exists(out_path):
            if os.path.isdir(out_path):
                shutil.rmtree(out_path)
            else:
                os.remove(out_path)
        tfile = os.path.join(WORK_DIR, f"time_{os.getpid()}_{i}.txt")
        full_cmd = [TIME_BIN, "-f", "%e %M", "-o", tfile] + cmd(i)
        t0 = time.perf_counter()
        proc = subprocess.run(full_cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        dt_ms = (time.perf_counter() - t0) * 1000.0
        if proc.returncode != 0:
            raise RuntimeError(f"Command failed ({proc.returncode}): {' '.join(full_cmd)}\nSTDERR:\n{proc.stderr[:600]}\nSTDOUT:\n{proc.stdout[:400]}")
        with open(tfile, "r") as tf:
            parts = tf.read().strip().splitlines()[-1].split()
            wall_s = float(parts[0])
            rss_kib = int(parts[1])
        if out_path:
            if os.path.isdir(out_path):
                files = [os.path.join(out_path, f) for f in os.listdir(out_path) if f.endswith((".ppm", ".png"))]
                assert files, f"No output images in {out_path}"
                last_size = sum(os.path.getsize(f) for f in files)
            else:
                assert os.path.exists(out_path) and os.path.getsize(out_path) > 1000, f"Missing/tiny output {out_path}"
                last_size = os.path.getsize(out_path)
        if i > 0:
            times_ms.append(dt_ms)
            rss_kib_list.append(rss_kib)
    return {
        "median_ms": round(statistics.median(times_ms), 2),
        "min_ms": round(min(times_ms), 2),
        "max_ms": round(max(times_ms), 2),
        "trials_ms": [round(x, 2) for x in times_ms],
        "peak_rss_mib": round(max(rss_kib_list) / 1024.0, 2),
        "output_bytes": last_size,
    }


def write_fixtures():
    # 1. Simple Studio Trefoil Knot in Bob 1.2 (.pipe) matching Plasma/Prisma knot
    bob_knot = os.path.join(WORK_DIR, "simple_knot.pipe")
    with open(bob_knot, "w") as f:
        f.write("""# Simple Studio Trefoil Knot for Bob 1.2 (matched to Plasma/Prisma knot)
pts = [((2.0 + cos(3*t)) * cos(2*t) * 0.35, (2.0 + cos(3*t)) * sin(2*t) * 0.35, sin(3*t) * 0.35) for t in linspace(0, 2*pi, 96)]
knot = tube(pts, r=0.14, segs=24) | mat(color=(0.18, 0.38, 0.88), metallic=0.1, roughness=0.22)
light("area", at=(-5, 5, 6), look=(0, 0, 0), power=85, size=2.0)
light("area", at=(5, 1, 1), look=(0, 0, 0), power=23, size=2.0)
light("area", at=(-2, -5, 2), look=(0, 0, 0), power=72, size=2.0)
camera((0, -4.6, 0.6), (0, 0, 0), fov=35)
render(size=(800, 800), spp=4)
""")

    # 2. Blender 5.2.3 LTS Simple Trefoil Knot script (800x800, 4 spp, Cycles CPU 24T)
    bl_knot = os.path.join(WORK_DIR, "blender_knot.py")
    with open(bl_knot, "w") as f:
        f.write("""import bpy, math, sys
out_path = sys.argv[-1]
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.engine = 'CYCLES'
scene.cycles.device = 'CPU'
scene.cycles.samples = 4
scene.cycles.use_denoising = False
scene.render.threads_mode = 'FIXED'
scene.render.threads = 24
scene.render.resolution_x = 800
scene.render.resolution_y = 800
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = 'PNG'
scene.render.filepath = out_path

# Build trefoil knot mesh (96x24 segments matching Plasma/Prisma/Bob)
import bmesh
bm = bmesh.new()
N, M, R = 96, 24, 0.14
rings = []
for i in range(N):
    t = 2.0 * math.pi * i / N
    cx = (2.0 + math.cos(3*t)) * math.cos(2*t) * 0.35
    cy = (2.0 + math.cos(3*t)) * math.sin(2*t) * 0.35
    cz = math.sin(3*t) * 0.35
    t2 = t + 0.001
    tx = (2.0 + math.cos(3*t2)) * math.cos(2*t2) * 0.35 - cx
    ty = (2.0 + math.cos(3*t2)) * math.sin(2*t2) * 0.35 - cy
    tz = math.sin(3*t2) * 0.35 - cz
    tl = math.sqrt(tx*tx + ty*ty + tz*tz)
    tx, ty, tz = tx/tl, ty/tl, tz/tl
    ux, uy, uz = (0.0, 0.0, 1.0) if abs(tz) < 0.9 else (1.0, 0.0, 0.0)
    bx = ty*uz - tz*uy; by = tz*ux - tx*uz; bz = tx*uy - ty*ux
    bl = math.sqrt(bx*bx + by*by + bz*bz); bx, by, bz = bx/bl, by/bl, bz/bl
    nx = by*tz - bz*ty; ny = bz*tx - bx*tz; nz = bx*ty - by*tx
    ring = []
    for j in range(M):
        a = 2.0 * math.pi * j / M
        ca, sa = math.cos(a), math.sin(a)
        v = bm.verts.new((cx + R*(ca*bx + sa*nx), cy + R*(ca*by + sa*ny), cz + R*(ca*bz + sa*nz)))
        ring.append(v)
    rings.append(ring)
for i in range(N):
    r0, r1 = rings[i], rings[(i+1)%N]
    for j in range(M):
        bm.faces.new((r0[j], r0[(j+1)%M], r1[(j+1)%M], r1[j]))
mesh = bpy.data.meshes.new("Knot")
bm.to_mesh(mesh); bm.free()
obj = bpy.data.objects.new("Knot", mesh)
scene.collection.objects.link(obj)
mat = bpy.data.materials.new("Glaze"); mat.use_nodes = True
bsdf = mat.node_tree.nodes["Principled BSDF"]
bsdf.inputs["Base Color"].default_value = (0.18, 0.38, 0.88, 1.0)
bsdf.inputs["Roughness"].default_value = 0.22
obj.data.materials.append(mat)

for idx, (pos, energy) in enumerate([((-5,5,6), 300), ((5,1,1), 100), ((-2,-5,2), 250)]):
    ld = bpy.data.lights.new(f"L{idx}", 'AREA'); ld.energy = energy; ld.size = 2.0
    lo = bpy.data.objects.new(f"L{idx}", ld); lo.location = pos
    scene.collection.objects.link(lo)

cam_d = bpy.data.cameras.new("Cam")
cam = bpy.data.objects.new("Cam", cam_d); cam.location = (0, -4.6, 0.6)
cam.rotation_euler = (math.radians(82.5), 0, 0)
scene.collection.objects.link(cam); scene.camera = cam
bpy.ops.render.render(write_still=True)
""")

    # 3. Blender 5.2.3 LTS Pinstripe GLB script (800x800, 4 spp, Cycles CPU 24T)
    bl_pin = os.path.join(WORK_DIR, "blender_pinstripe.py")
    with open(bl_pin, "w") as f:
        f.write(f"""import bpy, math, sys
out_path = sys.argv[-1]
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.engine = 'CYCLES'
scene.cycles.device = 'CPU'
scene.cycles.samples = 4
scene.cycles.use_denoising = False
scene.render.threads_mode = 'FIXED'
scene.render.threads = 24
scene.render.resolution_x = 800
scene.render.resolution_y = 800
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = 'PNG'
scene.render.filepath = out_path

bpy.ops.import_scene.gltf(filepath={BOB_PINSTRIPE_GLB!r})
for idx, (pos, energy) in enumerate([((-3,-4,4), 400), ((3,-2,3), 180), ((0,4,3), 220)]):
    ld = bpy.data.lights.new(f"L{{idx}}", 'AREA'); ld.energy = energy; ld.size = 2.0
    lo = bpy.data.objects.new(f"L{{idx}}", ld); lo.location = pos
    scene.collection.objects.link(lo)
cam_d = bpy.data.cameras.new("Cam")
cam = bpy.data.objects.new("Cam", cam_d); cam.location = (0, -3.2, 1.05)
cam.rotation_euler = (math.radians(88), 0, 0)
scene.collection.objects.link(cam); scene.camera = cam
bpy.ops.render.render(write_still=True)
""")

    # 4. Three.js simple Trefoil Knot HTML rendered via Headless Chrome (800x800)
    three_js = os.path.join(SARTO_NM, "three/build/three.min.js")
    if not os.path.exists(three_js):
        three_js = os.path.join(SARTO_NM, "three/build/three.cjs")
    three_mod = "/home/falcon/Documents/New project/akeem-retro-hub/node_modules/three/build/three.module.js"
    three_entry = os.path.join(WORK_DIR, "three_knot.mjs")
    with open(three_entry, "w") as f:
        f.write(f"""import * as THREE from {three_mod!r};
const r = new THREE.WebGLRenderer({{ antialias: true, preserveDrawingBuffer: true }});
r.setSize(800, 800);
document.body.style.margin = '0';
document.body.appendChild(r.domElement);
const scene = new THREE.Scene();
scene.background = new THREE.Color(0x040712);
const cam = new THREE.PerspectiveCamera(35, 1, 0.1, 100);
cam.position.set(0, 0.6, 4.6); cam.lookAt(0, 0, 0);
const geo = new THREE.TorusKnotGeometry(0.7, 0.16, 96, 24);
const mat = new THREE.MeshStandardMaterial({{ color: 0x2e61e0, roughness: 0.22, metalness: 0.1 }});
scene.add(new THREE.Mesh(geo, mat));
const l1 = new THREE.DirectionalLight(0xffffff, 2.2); l1.position.set(-5, 6, 5); scene.add(l1);
const l2 = new THREE.DirectionalLight(0xa6ddff, 1.1); l2.position.set(5, 1, 1); scene.add(l2);
const l3 = new THREE.DirectionalLight(0xff8c38, 1.4); l3.position.set(-2, 2, -5); scene.add(l3);
scene.add(new THREE.AmbientLight(0x202238, 1.0));
r.render(scene, cam);
""")
    esbuild_bin = os.path.join(SARTO_NM, ".bin/esbuild")
    three_bundle = os.path.join(WORK_DIR, "three_knot_bundle.js")
    three_html = os.path.join(WORK_DIR, "three_knot.html")
    if os.path.exists(esbuild_bin):
        subprocess.run([esbuild_bin, three_entry, "--bundle", "--minify", f"--outfile={three_bundle}"], check=True)
        with open(three_bundle) as bf:
            code = bf.read()
        with open(three_html, "w") as hf:
            hf.write(f"<!doctype html><html><body><script>{code}</script></body></html>")

    return bob_knot, bl_knot, bl_pin, three_html


def main():
    loadavg = open("/proc/loadavg").read().strip()
    bob_knot, bl_knot, bl_pin, three_html = write_fixtures()

    results = {
        "host": "AMD Ryzen AI 9 HX PRO 370 (12C / 24T)",
        "date": "2026-12-25",
        "pre_run_loadavg": loadavg,
        "notes": {
            "bob_version": "bob 1.2 (bob-linux-x86_64, 1.16 MB static binary, Sculta-Pipe compatible)",
            "sculta_reference": "Sculta binary not installed locally; Bob 1.2 official repo reports Bob averaging ~2.0x faster than Sculta (up to 3.1x) across its 31-part benchmark suite.",
            "baku_reference": "Baku wraps a warm headless Blender session via Psychoscript (ba CLI not installed locally; Blender 5.2.3 LTS Cycles CPU measured directly below)."
        },
        "test_a_simple_knot_800x800_4spp": {},
        "test_b_pinstripe_character_800x800_4spp": {},
        "test_c_realtime_single_frame_ms": {},
    }

    print("=== TEST A: Simple Studio Trefoil Knot (800x800, 4 spp, Cold CLI -> Image) ===")

    # A1. Plasma 1.0 (Pure Blood) CPU Path Tracer — still knot
    r = run_timed(
        lambda i: [PLASMA_BIN, "still", "knot", f"{WORK_DIR}/plasma_knot_{i}.png", "--size", "800", "--spp", "4"],
        cwd=ROOT,
        check_path_fn=lambda i: f"{WORK_DIR}/plasma_knot_{i}.png",
    )
    results["test_a_simple_knot_800x800_4spp"]["plasma_blood_pathtracer"] = r
    print("Plasma 1.0 (Blood Path Tracer):", r)

    # A2. Prisma Render (C++20) — exact matching knot scene
    r = run_timed(
        lambda i: [PRISMA_KNOT, "1", "800", "4", f"{WORK_DIR}/prisma_knot_{i}"],
        cwd=WORK_DIR,
        check_path_fn=lambda i: f"{WORK_DIR}/prisma_knot_{i}",
    )
    results["test_a_simple_knot_800x800_4spp"]["prisma_cpp20"] = r
    print("Prisma Render (C++20):", r)

    # A3. Bob 1.2 (bob-linux-x86_64) — matching trefoil knot .pipe
    r = run_timed(
        lambda i: [BOB_BIN, "render", "--out", f"{WORK_DIR}/bob_knot_{i}.png", "--size", "800x800", "--spp", "4", bob_knot],
        cwd=WORK_DIR,
        check_path_fn=lambda i: f"{WORK_DIR}/bob_knot_{i}.png",
    )
    results["test_a_simple_knot_800x800_4spp"]["bob_1_2"] = r
    print("Bob 1.2 (Sculta-Pipe):", r)

    # A4. Three.js (Headless Chrome WebGL) — 800x800 knot
    if os.path.exists(three_html):
        r = run_timed(
            lambda i: [
                CHROME_BIN, "--headless=new", "--disable-gpu-sandbox", "--no-sandbox",
                "--window-size=800,800", "--hide-scrollbars",
                f"--screenshot={WORK_DIR}/three_knot_{i}.png", f"file://{three_html}"
            ],
            cwd=WORK_DIR,
            check_path_fn=lambda i: f"{WORK_DIR}/three_knot_{i}.png",
        )
        results["test_a_simple_knot_800x800_4spp"]["threejs_chrome_webgl"] = r
        print("Three.js (Headless Chrome WebGL):", r)

    # A5. Blender 5.2.3 LTS Cycles CPU (24T, 800x800, 4 spp)
    r = run_timed(
        lambda i: [BLENDER_BIN, "--background", "--factory-startup", "--python", bl_knot, "--", f"{WORK_DIR}/blender_knot_{i}.png"],
        cwd=WORK_DIR,
        check_path_fn=lambda i: f"{WORK_DIR}/blender_knot_{i}.png",
    )
    results["test_a_simple_knot_800x800_4spp"]["blender_5_2_cycles_cpu"] = r
    print("Blender 5.2.3 LTS (Cycles CPU):", r)

    print("\n=== TEST B: Full Hero Character ('Pinstripe', 800x800, 4 spp, Cold CLI -> Image) ===")

    # B1. Plasma 1.0 (Pure Blood) Real-Time Software Rasterizer (snapshot Examples/Pinstripe.p4 -> PNG)
    r = run_timed(
        lambda i: [PLASMA_BIN, "snapshot", "Examples/Pinstripe.p4", f"{WORK_DIR}/plasma_pin_rt_{i}.png"],
        cwd=ROOT,
        check_path_fn=lambda i: f"{WORK_DIR}/plasma_pin_rt_{i}.png",
    )
    results["test_b_pinstripe_character_800x800_4spp"]["plasma_blood_realtime_snapshot"] = r
    print("Plasma 1.0 (Blood Real-Time Snapshot):", r)

    # B2. Plasma 1.0 (Pure Blood) CPU Path Tracer — still pinstripe 800x800 4spp
    r = run_timed(
        lambda i: [PLASMA_BIN, "still", "pinstripe", f"{WORK_DIR}/plasma_pin_pt_{i}.png", "--size", "800", "--spp", "4"],
        cwd=ROOT,
        check_path_fn=lambda i: f"{WORK_DIR}/plasma_pin_pt_{i}.png",
    )
    results["test_b_pinstripe_character_800x800_4spp"]["plasma_blood_pathtracer"] = r
    print("Plasma 1.0 (Blood Path Tracer):", r)

    # B3. Prisma Render (C++20) — work/prism/pinstripe 800 4 1
    r = run_timed(
        lambda i: [PRISMA_PINSTRIPE, f"{WORK_DIR}/prisma_pin_{i}.ppm", "-1", "-29", "full", "800", "4", "1"],
        cwd=f"{CODEX_BOB}/prism",
        check_path_fn=lambda i: f"{WORK_DIR}/prisma_pin_{i}.ppm",
    )
    results["test_b_pinstripe_character_800x800_4spp"]["prisma_cpp20"] = r
    print("Prisma Render (C++20):", r)

    # B4. Bob 1.2 (bob-linux-x86_64) — work/bob23/Pinstripe.pipe 800x800 4spp (single frame)
    r = run_timed(
        lambda i: [BOB_BIN, "render", "--out", f"{WORK_DIR}/bob_pin_{i}.png", "--size", "800x800", "--spp", "4", "--frames", "1", BOB_PINSTRIPE_PIPE],
        cwd=f"{CODEX_BOB}/bob23",
        check_path_fn=lambda i: f"{WORK_DIR}/bob_pin_{i}.png",
    )
    results["test_b_pinstripe_character_800x800_4spp"]["bob_1_2"] = r
    print("Bob 1.2 (Pinstripe.pipe):", r)

    # B5. Blender 5.2.3 LTS Cycles CPU — Pinstripe.glb 800x800 4spp
    r = run_timed(
        lambda i: [BLENDER_BIN, "--background", "--factory-startup", "--python", bl_pin, "--", f"{WORK_DIR}/blender_pin_{i}.png"],
        cwd=WORK_DIR,
        check_path_fn=lambda i: f"{WORK_DIR}/blender_pin_{i}.png",
    )
    results["test_b_pinstripe_character_800x800_4spp"]["blender_5_2_cycles_cpu"] = r
    print("Blender 5.2.3 LTS (Cycles CPU Pinstripe):", r)

    print("\n=== TEST C: Plasma 1.0 Warm Steady-State Interactive Frame Rate (bench5 Pinstripe) ===")
    proc = subprocess.run([PLASMA_BIN, "bench5", "Examples/Pinstripe.p4", "120"], cwd=ROOT, capture_output=True, text=True, check=True)
    results["test_c_realtime_single_frame_ms"]["plasma_bench5_pinstripe_raw"] = proc.stdout.strip()
    print(proc.stdout.strip())

    # Also test Plasma 0.3 vs 0.8 vs 1.0 on identical `still knot --size 800 --spp 4` if binaries exist
    results["plasma_evolution_knot_800x800_4spp"] = {
        "plasma_1_0": results["test_a_simple_knot_800x800_4spp"]["plasma_blood_pathtracer"]
    }
    for ver, path in [
        ("plasma_0_3", "/home/falcon/Documents/Codex/2026-12-19/wha/outputs/Plasma-0.3/Engine/bin/plasma"),
        ("plasma_0_8", "/home/falcon/Documents/Codex/2026-12-19/wha/outputs/Plasma-0.8/Engine/bin/plasma"),
    ]:
        if os.path.exists(path):
            try:
                rv = run_timed(
                    lambda i, p=path, v=ver: [p, "still", "knot", f"{WORK_DIR}/{v}_knot_{i}.png", "--size", "800", "--spp", "4"],
                    cwd=ROOT,
                    check_path_fn=lambda i, v=ver: f"{WORK_DIR}/{v}_knot_{i}.png",
                )
                results["plasma_evolution_knot_800x800_4spp"][ver] = rv
                print(f"{ver} knot:", rv)
            except Exception as e:
                print(f"Skipping {ver}: {e}")

    with open(OUT_JSON, "w") as jf:
        json.dump(results, jf, indent=2)
    print(f"\nSaved verified results to {OUT_JSON}")


if __name__ == "__main__":
    main()
