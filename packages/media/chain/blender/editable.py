"""Native Blender VSE checkpoint proof, not an FCPXML/EDL importer."""
import bpy
import hashlib
import struct
import zlib
from pathlib import Path


def png(path, rgb):
    def chunk(tag, data):
        return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag+data))
    path.write_bytes(b'\x89PNG\r\n\x1a\n' +
                     chunk(b'IHDR', struct.pack('>IIBBBBB', 16, 16, 8, 2, 0, 0, 0)) +
                     chunk(b'IDAT', zlib.compress((b'\0'+bytes(rgb)*16)*16)) + chunk(b'IEND', b''))


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def strips(scene):
    e = scene.sequence_editor
    return e.strips if hasattr(e, 'strips') else e.sequences


def inspect(scene):
    result = []
    for s in sorted(strips(scene), key=lambda s: s.frame_final_start):
        p = Path(bpy.path.abspath(s.directory)) / s.elements[0].filename
        result.append((s.name, int(s.frame_final_start), int(s.frame_final_end),
                       int(s.channel), bool(s.mute), digest(p)))
    return result


root = Path.cwd()
a, b = root/'a.png', root/'b.png'
png(a, (255, 0, 0))
png(b, (0, 0, 255))
scene = bpy.context.scene
scene.render.fps = 25
scene.render.fps_base = 1.0
scene.sequence_editor_create()
first = strips(scene).new_image('A', str(a), channel=1, frame_start=1)
first.frame_final_duration = 3
pre = root/'before.blend'
bpy.ops.wm.save_as_mainfile(filepath=str(pre))
before = digest(pre)
second = strips(scene).new_image('B', str(b), channel=1, frame_start=4)
second.frame_final_duration = 4
expected = [('A',1,4,1,False,digest(a)), ('B',4,8,1,False,digest(b))]
assert inspect(scene) == expected, inspect(scene)
post = root/'after.blend'
bpy.ops.wm.save_as_mainfile(filepath=str(post))
assert digest(pre) == before and pre != post
bpy.ops.wm.open_mainfile(filepath=str(post))
scene = bpy.context.scene
assert (scene.render.fps, scene.render.fps_base) == (25, 1.0)
assert inspect(scene) == expected, inspect(scene)
bpy.ops.wm.open_mainfile(filepath=str(pre))
assert inspect(bpy.context.scene) == expected[:1]
assert digest(pre) == before
print('ADF_NATIVE_VSE_PASS=before/after checkpoints, 2 linked image strips, 7 frames, exact reopen')
