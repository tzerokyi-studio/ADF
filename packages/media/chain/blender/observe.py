"""Read-only selected-rig observation using the actual Blender dependency graph."""
import bpy
import math
from mathutils import Vector


def vec(v):
    return [float(x) for x in v]


def bounds(points):
    if not points:
        raise ValueError("empty evaluated geometry")
    return {"min": [min(p[i] for p in points) for i in range(3)],
            "max": [max(p[i] for p in points) for i in range(3)]}


def observe(scene, rig_name, mesh_names, frames):
    """Explicit rig and named mesh ownership; no automatic semantic rig inference."""
    rig = scene.objects[rig_name]
    if rig.type != 'ARMATURE' or not frames or any(type(f) is not int for f in frames):
        raise ValueError("rig and integral frame requests required")
    if not mesh_names or len(set(mesh_names)) != len(mesh_names):
        raise ValueError("explicit distinct selected meshes required")
    for name in mesh_names:
        if scene.objects[name].type != 'MESH':
            raise ValueError("selected object is not mesh")
    start, subframe = scene.frame_current, scene.frame_subframe
    inventory = [{"name": o.name, "type": o.type,
                  "parent": o.parent.name if o.parent else None,
                  "hide_render": o.hide_render, "hide_viewport": o.hide_viewport}
                 for o in scene.objects]
    samples = []
    try:
        for frame in frames:
            scene.frame_set(frame)
            depsgraph = bpy.context.evaluated_depsgraph_get()
            evaluated = rig.evaluated_get(depsgraph)
            bones = {}
            for b in evaluated.pose.bones:
                bones[b.name] = {"head": vec(evaluated.matrix_world @ b.head),
                                 "tail": vec(evaluated.matrix_world @ b.tail),
                                 "rest_head_local": vec(b.bone.head_local),
                                 "rest_tail_local": vec(b.bone.tail_local),
                                 "parent": b.parent.name if b.parent else None,
                                 "constraints": [c.type for c in b.constraints],
                                 "matrix_world": [vec(r) for r in evaluated.matrix_world @ b.matrix]}
            meshes = {}
            for name in mesh_names:
                original = scene.objects[name]
                obj = original.evaluated_get(depsgraph)
                mesh = obj.to_mesh()
                if mesh is None:
                    raise ValueError("evaluated mesh unavailable")
                try:
                    local = [v.co.copy() for v in mesh.vertices]
                    points = [obj.matrix_world @ v for v in local]
                    meshes[name] = {"local": bounds(local), "world": bounds(points),
                                    "vertices": len(points),
                                    "materials": [m.name if m else None for m in mesh.materials],
                                    "modifiers": [m.type for m in original.modifiers]}
                finally:
                    obj.to_mesh_clear()
            samples.append({"frame": frame, "rig_origin": vec(evaluated.matrix_world.translation),
                            "bones": bones, "meshes": meshes})
    finally:
        scene.frame_set(start, subframe=subframe)
    return {"provider": bpy.app.version_string, "fps": scene.render.fps / scene.render.fps_base,
            "unit_scale": scene.unit_settings.scale_length,
            "inventory": inventory, "samples": samples}
