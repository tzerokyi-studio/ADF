"""Synthetic scene; all edits and renders stay inside the test directory."""
import bpy
from mathutils import Vector
import sys
from pathlib import Path
import json
sys.path.insert(0,str(Path(__file__).resolve().parent))
from observe import observe

bpy.ops.wm.read_factory_settings(use_empty=True)
scene=bpy.context.scene
scene.unit_settings.system='METRIC'
scene.unit_settings.scale_length=1
scene.render.fps=10
scene.frame_start=1
scene.frame_end=3
arm=bpy.data.armatures.new('fixture-skeleton')
rig=bpy.data.objects.new('rig',arm)
scene.collection.objects.link(rig)
rig.location.x=1.5
bpy.context.view_layer.objects.active=rig
rig.select_set(True)
bpy.ops.object.mode_set(mode='EDIT')
root=arm.edit_bones.new('root');root.head=(0,0,.8);root.tail=(0,0,1.8)
for side,x in (('L',-.5),('R',.5)):
    bone=arm.edit_bones.new('foot.'+side);bone.head=(x,0,.2);bone.tail=(x,.5,.2);bone.parent=root
bpy.ops.object.mode_set(mode='OBJECT')

def material(name,color):
    m=bpy.data.materials.new(name);m.diffuse_color=(*color,1)
    m.use_nodes=True
    m.node_tree.nodes.get('Principled BSDF').inputs['Base Color'].default_value=(*color,1)
    return m

def shoe(name,x,bone,mat):
    bpy.ops.mesh.primitive_cube_add(size=1,location=(0,0,0))
    obj=bpy.context.object;obj.name=name
    for v in obj.data.vertices:
        v.co.x=v.co.x*.35+x;v.co.y=v.co.y*.65+.2;v.co.z=v.co.z*.16+.1
    obj.parent=rig
    obj.location=(0,0,0)
    group=obj.vertex_groups.new(name=bone);group.add(list(range(8)),1,'REPLACE')
    mod=obj.modifiers.new('deform','ARMATURE');mod.object=rig
    obj.data.materials.append(mat)
    return obj

left=shoe('shoe.L',-.5,'foot.L',material('left-red',(1,.01,.01)))
right=shoe('shoe.R',.5,'foot.R',material('right-green',(.01,1,.01)))
bpy.ops.mesh.primitive_cube_add(size=1,location=(1.5,0,1.15))
body=bpy.context.object;body.name='body-marker';body.scale=(.6,.4,.7);body.data.materials.append(material('body-blue',(.01,.02,1)))
bpy.ops.object.empty_add(location=(0,0,0))
proxy=bpy.context.object;proxy.name='helper-not-character';proxy.hide_render=True
for frame,x,y,z,travel,scale in [(1,0,0,0,0,1),(2,0,.20,-.05,-.08,1),(3,1.10,.20,0,-.16,1.2)]:
    scene.frame_set(frame)
    rig.location.y=travel;rig.keyframe_insert('location',frame=frame)
    foot=rig.pose.bones['foot.L'];foot.location=(x,y,z);foot.scale=(scale,scale,scale)
    foot.keyframe_insert('location',frame=frame);foot.keyframe_insert('scale',frame=frame)
scene.frame_set(1)
before=observe(scene,'rig',['shoe.L','shoe.R'],[1])
scene.frame_set(2,subframe=.25)
result=observe(scene,'rig',['shoe.L','shoe.R'],[3,1,2,3])
assert scene.frame_current==2 and abs(scene.frame_subframe-.25)<1e-6
s3,s1,s2,again=result['samples']
assert s3==again and s1==before['samples'][0]
def close(a,b,t=1e-5):
    assert abs(a-b)<t,(a,b)
for s in (s1,s2,s3):
    assert s['meshes']['shoe.L']['vertices']==8
    assert s['meshes']['shoe.L']['modifiers']==['ARMATURE']
    assert s['meshes']['shoe.L']['materials']==['left-red']
    f=s['bones']['foot.L'];close(f['tail'][1]-f['head'][1],.5*(1.2 if s is s3 else 1))
close(s1['meshes']['shoe.L']['world']['min'][2],.02)
close(s2['meshes']['shoe.L']['world']['min'][2],-.03)
close(s2['meshes']['shoe.L']['world']['min'][1]-s1['meshes']['shoe.L']['world']['min'][1],.12)
close(s2['bones']['foot.R']['head'][1]-s1['bones']['foot.R']['head'][1],-.08)
close(s2['meshes']['shoe.R']['world']['min'][1]-s1['meshes']['shoe.R']['world']['min'][1],-.08)
assert s1['bones']['foot.L']['head'][0]<s1['bones']['foot.R']['head'][0]
assert s3['bones']['foot.L']['head'][0]>s3['bones']['foot.R']['head'][0]
assert s3['rig_origin'][1]<s1['rig_origin'][1] and s1['bones']['foot.L']['tail'][1]>s1['bones']['foot.L']['head'][1]
size=lambda s: s['meshes']['shoe.L']['world']['max'][0]-s['meshes']['shoe.L']['world']['min'][0]
close(size(s3)/size(s1),1.2)
assert any(o['name']=='helper-not-character' and o['hide_render'] for o in result['inventory'])
Path('rig-observation.json').write_text(json.dumps(result,indent=2,allow_nan=False))
print('ADF_BLENDER_OBS='+json.dumps({'left_floor':[s1['meshes']['shoe.L']['world']['min'][2],s2['meshes']['shoe.L']['world']['min'][2]],'left_travel':s2['meshes']['shoe.L']['world']['min'][1]-s1['meshes']['shoe.L']['world']['min'][1],'right_travel':s2['meshes']['shoe.R']['world']['min'][1]-s1['meshes']['shoe.R']['world']['min'][1],'scale':size(s3)/size(s1)}))
print('ADF_BLENDER_PASS=evaluated-rig-contact-orientation-scale')
scene.render.engine='CYCLES'
scene.cycles.device='CPU'
scene.cycles.samples=4
scene.cycles.use_denoising=False
scene.render.resolution_x=160;scene.render.resolution_y=90;scene.render.resolution_percentage=100
scene.render.image_settings.file_format='PNG'
scene.render.image_settings.color_mode='RGB'
scene.view_settings.view_transform='Standard'
scene.world=bpy.data.worlds.new('fixture-world');scene.world.use_nodes=True
scene.world.node_tree.nodes.get('Background').inputs['Color'].default_value=(.5,.5,.5,1)
scene.world.node_tree.nodes.get('Background').inputs['Strength'].default_value=.8
bpy.ops.object.camera_add(location=(1.5,-4.5,4.0))
cam=bpy.context.object;cam.rotation_euler=(Vector((1.5,0,.55))-cam.location).to_track_quat('-Z','Y').to_euler()
cam.data.type='ORTHO';cam.data.ortho_scale=3.5;scene.camera=cam
bpy.ops.object.light_add(type='AREA',location=(1.5,-2,4))
bpy.context.object.data.energy=250;bpy.context.object.data.shape='DISK';bpy.context.object.data.size=4
for i,f in enumerate((1,2,3,1)):
    scene.frame_set(f)
    scene.cycles.seed=7
    scene.render.filepath=str(Path(f'rig-{i}.png').resolve())
    bpy.ops.render.render(write_still=True)
print('ADF_BLENDER_RENDERED=4')
