#!/usr/bin/env python3
"""
Blender 5.2.3 LTS (C++ Cycles CPU, 24 threads) vs. Plasma 1.0 Pure Blood
1080p Studio Character + Draped Cloth + Volumetric Cloud Render Benchmark.

Usage:
  blender --background --factory-startup --python benchmarks/blender_compare.py -- \
    --glb Assets/Headliner.glb --samples 4 --out benchmarks/out/blender_1080p_4spp.png
"""
import argparse
import json
import math
import os
import sys
import time
import bpy


def parse_args():
    argv = sys.argv
    if "--" in argv:
        argv = argv[argv.index("--") + 1:]
    else:
        argv = []
    p = argparse.ArgumentParser()
    p.add_argument("--glb", default="Assets/Headliner.glb")
    p.add_argument("--width", type=int, default=1920)
    p.add_argument("--height", type=int, default=1080)
    p.add_argument("--samples", type=int, default=4)
    p.add_argument("--threads", type=int, default=24)
    p.add_argument("--denoise", action="store_true")
    p.add_argument("--out", default="benchmarks/out/blender_1080p.png")
    return p.parse_args(argv)


def main():
    args = parse_args()
    t_setup0 = time.perf_counter()

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene

    # Import Plasma's real exported 3D character mesh (Headliner.glb)
    glb_abs = os.path.abspath(args.glb)
    if os.path.exists(glb_abs):
        bpy.ops.import_scene.gltf(filepath=glb_abs)
    else:
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=5, radius=0.8, location=(0, 0, 1.0))

    # Add studio floor plane
    bpy.ops.mesh.primitive_plane_add(size=18.0, location=(0.0, 0.0, 0.0))
    floor = bpy.context.active_object
    floor.name = "StudioFloor"
    mat_floor = bpy.data.materials.new("StudioFloorMat")
    mat_floor.use_nodes = True
    bsdf_f = mat_floor.node_tree.nodes.get("Principled BSDF")
    if bsdf_f:
        bsdf_f.inputs["Base Color"].default_value = (0.12, 0.14, 0.18, 1.0)
        bsdf_f.inputs["Roughness"].default_value = 0.55
    floor.data.materials.append(mat_floor)

    # Add subdivided draped crimson silk cloth panel behind character (33x21 grid matching ThreadFit)
    bpy.ops.mesh.primitive_grid_add(x_subdivisions=20, y_subdivisions=32, size=1.4, location=(-0.65, 0.55, 1.05))
    cloth = bpy.context.active_object
    cloth.name = "SilkBanner"
    cloth.rotation_euler = (math.radians(82.0), 0.0, math.radians(-18.0))
    for v in cloth.data.vertices:
        v.co.z += 0.09 * math.sin(v.co.x * 5.0 + v.co.y * 2.5) + 0.04 * math.cos(v.co.y * 6.0)
    mat_silk = bpy.data.materials.new("CrimsonSilk")
    mat_silk.use_nodes = True
    bsdf_s = mat_silk.node_tree.nodes.get("Principled BSDF")
    if bsdf_s:
        bsdf_s.inputs["Base Color"].default_value = (0.68, 0.05, 0.08, 1.0)
        bsdf_s.inputs["Roughness"].default_value = 0.34
    cloth.data.materials.append(mat_silk)

    # Add 3D Volumetric Cloud Box behind the studio stage (Cycles Principled Volume + 3D Noise)
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0.0, 6.5, 2.8))
    cloud_box = bpy.context.active_object
    cloud_box.name = "VolumetricCloudBank"
    cloud_box.scale = (14.0, 4.0, 5.5)
    mat_vol = bpy.data.materials.new("VolumetricCloudMat")
    mat_vol.use_nodes = True
    nt = mat_vol.node_tree
    nt.nodes.clear()
    out_n = nt.nodes.new("ShaderNodeOutputMaterial")
    vol_n = nt.nodes.new("ShaderNodeVolumePrincipled")
    vol_n.inputs["Color"].default_value = (0.95, 0.91, 0.88, 1.0)
    vol_n.inputs["Anisotropy"].default_value = 0.65
    noise_n = nt.nodes.new("ShaderNodeTexNoise")
    noise_n.inputs["Scale"].default_value = 1.8
    noise_n.inputs["Detail"].default_value = 6.0
    ramp_n = nt.nodes.new("ShaderNodeValToRGB")
    ramp_n.color_ramp.elements[0].position = 0.44
    ramp_n.color_ramp.elements[0].color = (0.0, 0.0, 0.0, 1.0)
    ramp_n.color_ramp.elements[1].position = 0.72
    ramp_n.color_ramp.elements[1].color = (0.55, 0.55, 0.55, 1.0)
    nt.links.new(noise_n.outputs["Fac"], ramp_n.inputs["Fac"])
    nt.links.new(ramp_n.outputs["Color"], vol_n.inputs["Density"])
    nt.links.new(vol_n.outputs["Volume"], out_n.inputs["Volume"])
    cloud_box.data.materials.append(mat_vol)

    # World sky lighting
    world = bpy.data.worlds.new("StudioSky")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs["Color"].default_value = (0.14, 0.24, 0.48, 1.0)
        bg.inputs["Strength"].default_value = 0.8

    # 3-Point Studio Lighting (Key Sun + Cool Rim Area + Warm Fill Area)
    bpy.ops.object.light_add(type="SUN", location=(4.0, -4.0, 6.0))
    sun = bpy.context.active_object
    sun.data.energy = 3.2
    sun.data.color = (1.0, 0.94, 0.86)
    sun.rotation_euler = (math.radians(48.0), math.radians(12.0), math.radians(32.0))

    bpy.ops.object.light_add(type="AREA", location=(-2.4, -2.0, 2.2))
    fill = bpy.context.active_object
    fill.data.energy = 120.0
    fill.data.size = 2.0
    fill.data.color = (0.68, 0.80, 1.0)

    bpy.ops.object.light_add(type="AREA", location=(1.8, 2.6, 2.8))
    rim = bpy.context.active_object
    rim.data.energy = 180.0
    rim.data.size = 1.6
    rim.data.color = (1.0, 0.76, 0.56)

    # Camera framing the character & volumetric backdrop
    bpy.ops.object.camera_add(location=(0.15, -3.15, 1.18))
    cam = bpy.context.active_object
    cam.rotation_euler = (math.radians(84.5), 0.0, math.radians(3.0))
    cam.data.lens = 45.0
    scene.camera = cam

    # Count evaluated triangles
    depsgraph = bpy.context.evaluated_depsgraph_get()
    total_tris = 0
    total_verts = 0
    for obj in scene.objects:
        if obj.type == "MESH":
            ev = obj.evaluated_get(depsgraph)
            mesh = ev.to_mesh()
            mesh.calc_loop_triangles()
            total_tris += len(mesh.loop_triangles)
            total_verts += len(mesh.vertices)
            ev.to_mesh_clear()

    # Cycles CPU 24-thread configuration
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = args.samples
    scene.cycles.use_adaptive_sampling = False
    scene.cycles.use_denoising = args.denoise
    scene.cycles.max_bounces = 4
    scene.cycles.diffuse_bounces = 2
    scene.cycles.glossy_bounces = 2
    scene.cycles.volume_bounces = 1
    scene.render.threads_mode = "FIXED"
    scene.render.threads = args.threads
    scene.render.resolution_x = args.width
    scene.render.resolution_y = args.height
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.filepath = os.path.abspath(args.out)

    os.makedirs(os.path.dirname(scene.render.filepath), exist_ok=True)
    setup_s = time.perf_counter() - t_setup0

    t_ren0 = time.perf_counter()
    bpy.ops.render.render(write_still=True)
    render_s = time.perf_counter() - t_ren0

    result = {
        "engine": f"Blender {bpy.app.version_string} Cycles CPU",
        "width": args.width,
        "height": args.height,
        "samples": args.samples,
        "denoise": args.denoise,
        "threads": args.threads,
        "vertices": total_verts,
        "triangles": total_tris,
        "setup_s": round(setup_s, 4),
        "render_s": round(render_s, 4),
        "total_in_process_s": round(setup_s + render_s, 4),
        "output": args.out,
    }
    print("BLENDER_BENCH_JSON=" + json.dumps(result), flush=True)


if __name__ == "__main__":
    main()
