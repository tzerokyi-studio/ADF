"""Candidate checks authored for the later aggregate verification wave."""
import unittest
from color_grade import SPACE
from color_grade_pipeline import load_recipes, resolve_recipe, apply_chain, chain_cube
from color_grade_fit import footage_shape, measure, aggregate, fit_frames, match_frames
from color_grade_io import select_indices, region_stats, prepare_look, export_look, render_look
from frame_observation import sample_frames, source_digest
import subprocess
from tempfile import TemporaryDirectory
from pathlib import Path


class ColorIntakeTests(unittest.TestCase):
    def test_all_recipe_groups_and_zero(self):
        data=load_recipes()
        self.assertEqual(len(data['presets']),21)
        self.assertEqual(len(data['creative']),6)
        self.assertEqual(len(data['export_names']),27)
        self.assertEqual(len(data['operations']),40)
        self.assertEqual(len(data['aliases']),4)
        for group in ('presets','creative','export_names'):
            for name in data[group]:
                for p in [(0.,0.,0.),(1.,1.,1.),(.8,.3,.1),(.1,.8,.9)]:
                    with self.subTest(group=group,name=name,p=p):
                        for model in ('linear','legacy'):
                            actual=apply_chain(p,resolve_recipe(name,0),model=model)
                            self.assertEqual(actual,p)
                            out=apply_chain(p,resolve_recipe(name),model=model)
                            self.assertTrue(all(0<=v<=1 for v in out))

    def test_prepared_look_handoff(self):
        look=prepare_look(resolve_recipe('studio_gold',.7),space=SPACE,size=3)
        self.assertEqual(look.cube,chain_cube(resolve_recipe('studio_gold',.7),size=3).encode())
        with TemporaryDirectory() as d:
            path=Path(d)/'look.cube'
            receipt=export_look(look,path)
            self.assertEqual(receipt['sha256'],look.sha256)
            self.assertEqual(path.read_bytes(),look.cube)
            with self.assertRaises(FileExistsError):
                export_look(look,path)

    def test_cube_and_chain_share_parameters(self):
        chain=resolve_recipe('studio_gold',.7)
        n=3
        rows=chain_cube(chain,size=n).splitlines()[3:]
        self.assertEqual(len(rows),n**3)
        for i,row in enumerate(rows):
            p=((i%n)/(n-1),((i//n)%n)/(n-1),(i//(n*n))/(n-1))
            for a,b in zip(map(float,row.split()),apply_chain(p,chain)):
                self.assertAlmostEqual(a,b,places=8)

    def test_profile_and_clip_refusal(self):
        dark=[(.2,.2,.2),(.25,.25,.25)]
        light=[(.7,.7,.7),(.8,.8,.8)]
        self.assertFalse(footage_shape(dark)['can_grade'])
        self.assertTrue(footage_shape(dark,declared=SPACE)['can_grade'])
        self.assertEqual(aggregate([dark,light],tolerances={'median':.1})['status'],'SPLIT')
        self.assertEqual(fit_frames([dark],space='log',targets={'median':.5},
                        max_new_endpoints=0,tolerances={})['status'],'UNKNOWN')
        self.assertEqual(match_frames(light,[dark],reference_space=SPACE,source_space='log',
                        max_new_endpoints=0,tolerances={})['status'],'UNKNOWN')

    def test_fit_observed_criteria(self):
        src=[(.2,.2,.2),(.3,.3,.3),(.4,.4,.4)]
        result=fit_frames([src,src],space=SPACE,targets={'median':.5},
                          max_new_endpoints=0,tolerances={'median':0})
        self.assertEqual(result['status'],'IMPROVED')
        self.assertLess(result['after'][0],result['before'][0])
        self.assertEqual(fit_frames([src],space=SPACE,targets={'median':.3},
                         max_new_endpoints=0,tolerances={})['status'],'IDENTITY')
        m=measure(src)
        self.assertEqual(m['colorfulness'],0)
        self.assertAlmostEqual(m['median'],.3)

    def test_actual_provider_identity_conversion_and_preview(self):
        with TemporaryDirectory() as d:
            root=Path(d)
            cube=root/'identity.cube'
            cube.write_text('LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n')
            look=prepare_look([],space=SPACE,size=2,conversion=cube,
                              conversion_output_space=SPACE)
            self.assertEqual(look.conversion_sha256,source_digest(cube))
            self.assertEqual(look.cube,chain_cube([],size=2).encode())
            src=root/'source.ppm'
            pixels=bytes([32,64,96,128,160,192,240,64,32,0,255,0])
            src.write_bytes(b'P6\n2 2\n255\n'+pixels)
            obs=sample_frames(src,samples=1,width=2,height=2)
            self.assertEqual(obs['source_sha256'],source_digest(src))
            self.assertEqual(obs['indices'],[0])
            self.assertEqual(bytes(round(v*255) for p in obs['frames'][0] for v in p),pixels)
            out=root/'preview.png'
            receipt=render_look(src,out,look)
            self.assertEqual(receipt['look_sha256'],look.sha256)
            actual=subprocess.run(['ffmpeg','-v','error','-i',str(out),
                                   '-pix_fmt','rgb24','-f','rawvideo','pipe:1'],
                                  stdout=subprocess.PIPE,check=True).stdout
            self.assertEqual(len(actual),len(pixels))
            self.assertLessEqual(max(abs(a-b) for a,b in zip(actual,pixels)),1)

    def test_region_and_indices(self):
        self.assertEqual(select_indices(1,12),[0])
        self.assertEqual(select_indices(3,12),[0,1,2])
        self.assertEqual(len(select_indices(100,12)),12)
        self.assertEqual(region_stats([(1.,0.,0.),(0.,1.,0.)],2,1,(0,0,1,1))['hue'],0)
        with self.assertRaises(ValueError):
            region_stats([(1.,0.,0.)],1,1,(0,0,2,1))


if __name__=='__main__':
    unittest.main()
