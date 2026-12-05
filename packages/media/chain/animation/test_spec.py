import unittest
from fractions import Fraction
from spec import DEFAULTS, resolve
class SceneSpecTest(unittest.TestCase):
 def test_defaults(self):
  for name in DEFAULTS:
   with self.subTest(name=name):
    _,total,active=resolve(name,{})
    self.assertEqual(total,active)
 def test_step_and_branch_variants(self):
  self.assertEqual(resolve('steps',{'steps':5})[1],Fraction('3.8'))
  self.assertEqual(resolve('branching',{'depth':9,'hold':'1/2'})[1],Fraction('4.5'))
 def test_refuse_factual_misuse(self):
  for name,s in [('route',{'schematic':False}),('science',{'tag':'Always fits'}),('exploded',{'illustrative':False}),('steps',{'steps':2})]:
   with self.subTest(name=name),self.assertRaises(ValueError): resolve(name,s)
 def test_new_route_and_phone_inputs(self):
  from tempfile import TemporaryDirectory
  from pathlib import Path
  from spec import prepare
  route={'destination':'Library','distance':1.6,'minutes':12,'unit':'km','schematic':True,'places':['','','','','']}
  phone={'title':'Phone internals','illustrative':True,'labels':[['Glass','Protection'],['Display','Image'],['Frame','Support'],['Board','Logic'],['Battery','Energy'],['Back glass','Cover']]}
  with TemporaryDirectory() as tmp:
   for name, supplied, frames, required_text in [('route',route,120,'Library'),('exploded',phone,126,'Phone internals')]:
    with self.subTest(name=name):
     dest=Path(tmp)/name
     result=prepare(name,supplied,dest)
     self.assertEqual(result['frames'],frames)
     html=(dest/'index.html').read_text()
     self.assertIn(required_text,html)
     self.assertNotIn('__SPEC__',html)
     self.assertIn('Illustrative',html)
     with self.assertRaises(FileExistsError): prepare(name,supplied,dest)
