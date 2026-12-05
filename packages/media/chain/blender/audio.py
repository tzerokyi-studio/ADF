"""Native VSE sound project persistence and mixdown, not DAW/MIDI parity."""
import bpy
import hashlib
import math
import struct
import subprocess
import wave
from pathlib import Path


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def tone(path, hz):
    values = [round(6000*math.sin(2*math.pi*hz*i/48000)) for i in range(48000)]
    with wave.open(str(path), 'wb') as w:
        w.setparams((1, 2, 48000, 0, 'NONE', 'not compressed'))
        w.writeframes(struct.pack('<'+'h'*len(values), *values))


def strips(scene):
    editor = scene.sequence_editor
    return editor.strips if hasattr(editor, 'strips') else editor.sequences


def inspect(scene):
    return [(s.name, int(s.frame_final_start), int(s.frame_final_end),
             int(s.channel), bool(s.mute), digest(Path(bpy.path.abspath(s.sound.filepath))))
            for s in sorted(strips(scene), key=lambda s: s.frame_final_start)]


def mix(path):
    result = bpy.ops.sound.mixdown(filepath=str(path), container='WAV', codec='PCM', format='S16')
    assert 'FINISHED' in result and path.is_file(), result
    raw = subprocess.check_output(['ffmpeg','-nostdin','-v','error','-i',str(path),
                                   '-map','0:a:0','-ac','1','-ar','48000','-f','s16le','-'],
                                  timeout=30)
    return [v for (v,) in struct.iter_unpack('<h',raw)]


def window(pcm, a, b):
    result = pcm[round(a*48000):round(b*48000)]
    assert len(result) == round(b*48000)-round(a*48000)
    return result


def verify_tone(pcm, a, b, hz):
    signal = window(pcm,a,b)
    rms = math.sqrt(sum(x*x for x in signal)/len(signal))
    positive_crossings = sum(x<=0<y for x,y in zip(signal,signal[1:]))
    assert rms>500, rms
    assert abs(positive_crossings/(b-a)-hz)<5, positive_crossings


def verify_silence(pcm,a,b):
    assert max(abs(x) for x in window(pcm,a,b))<=2


root = Path.cwd()
a,b = root/'a.wav', root/'b.wav'
tone(a,440); tone(b,880)
source_digests = digest(a),digest(b)
scene = bpy.context.scene
scene.render.fps = 10
scene.render.fps_base = 1.0
scene.frame_start,scene.frame_end = 1,30
scene.sequence_editor_create()
first = strips(scene).new_sound('A',str(a),channel=1,frame_start=1)
second = strips(scene).new_sound('B',str(b),channel=1,frame_start=21)
second.mute = True
expected = [('A',1,11,1,False,digest(a)),('B',21,31,1,True,digest(b))]
assert inspect(scene)==expected, inspect(scene)
pre = root/'before.blend'
bpy.ops.wm.save_as_mainfile(filepath=str(pre))
before = digest(pre)
second.mute = False
expected_after = [expected[0],('B',21,31,1,False,digest(b))]
post = root/'after.blend'
bpy.ops.wm.save_as_mainfile(filepath=str(post))
for project, expected_state, name in [(pre,expected,'before'),(post,expected_after,'after')]:
    bpy.ops.wm.open_mainfile(filepath=str(project))
    scene = bpy.context.scene
    assert (scene.render.fps,scene.render.fps_base)==(10,1.0)
    assert inspect(scene)==expected_state, inspect(scene)
    pcm = mix(root/(name+'.wav'))
    verify_tone(pcm,.2,.8,440)
    verify_silence(pcm,1.2,1.8)
    if name=='before':
        verify_silence(pcm,2.2,2.8)
    else:
        verify_tone(pcm,2.2,2.8,880)
assert digest(pre)==before and (digest(a),digest(b))==source_digests
print('ADF_NATIVE_AUDIO_PASS=linked audio, saved mute difference, decoded tone and silence windows')
