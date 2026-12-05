import unittest
from gpu_readiness import raster_ready

class RasterGate(unittest.TestCase):
    def test_hardware(self):
        for v,r,b in [("NVIDIA Corporation","GeForce RTX 3080","OPENGL"),
                      ("AMD","Radeon RX 7900","VULKAN"),
                      ("Intel","Arc A770","OPENGL"),
                      ("Apple","Apple M3","METAL")]:
            with self.subTest(v=v):
                self.assertTrue(raster_ready(v,r,b,b,True))

    def test_shinhwa_regression(self):
        self.assertFalse(raster_ready("Mesa","llvmpipe (LLVM 23.1.5)","OPENGL","OPENGL",True))
        self.assertFalse(raster_ready("NVIDIA","GeForce RTX 3080","OPENGL","VULKAN",True))
        self.assertFalse(raster_ready("NVIDIA","GeForce RTX 3080","OPENGL","OPENGL",False))

    def test_software_and_unknown(self):
        for r in ("SwiftShader","lavapipe","softpipe","software rasterizer","unknown",""):
            with self.subTest(r=r):
                self.assertFalse(raster_ready("Mesa",r,"VULKAN","VULKAN",True))
        self.assertFalse(raster_ready("NVIDIA","llvmpipe","OPENGL","OPENGL",True))
        self.assertFalse(raster_ready("NVIDIA","RTX 3080",None,"OPENGL",True))
        self.assertFalse(raster_ready("NVIDIA","RTX 3080","OPENGL","OPENGL",1))
