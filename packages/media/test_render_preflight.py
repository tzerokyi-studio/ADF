import unittest
from render_preflight import comfy_api_graph, exact_clip_metadata
from sound_edit import automate_bed


class RenderPreflightTests(unittest.TestCase):
    def test_graph(self):
        classes = {"load": {"inputs": {"size": "literal"}, "outputs": 1},
                   "save": {"inputs": {"image": "link"}, "outputs": 0}}
        graph = {"b": {"class_type": "save", "inputs": {"image": ["a", 0]}},
                 "a": {"class_type": "load", "inputs": {"size": [512, 512]}}}
        result = comfy_api_graph(graph, classes)
        self.assertEqual(result["verdict"], "PASS")
        self.assertEqual(result["order"], ("a", "b"))
        graph["b"]["inputs"]["image"] = ["a", 1]
        self.assertEqual(comfy_api_graph(graph, classes)["verdict"], "FAIL")
        graph["b"]["inputs"]["image"] = ["missing", 0]
        self.assertEqual(comfy_api_graph(graph, classes)["verdict"], "FAIL")
        graph["b"]["inputs"]["image"] = ["a", 0]
        self.assertEqual(comfy_api_graph(graph, {"load": classes["load"]})["verdict"], "UNKNOWN")

    def test_cycle_and_literal(self):
        classes = {"x": {"inputs": {"a": "link"}, "outputs": 1}}
        graph = {k: {"class_type": "x", "inputs": {"a": [v, 0]}}
                 for k,v in [("1", "2"), ("2", "1")]}
        self.assertIn(("", "cycle"), comfy_api_graph(graph, classes)["errors"])
        classes["x"]["inputs"]["a"] = "either"
        self.assertEqual(comfy_api_graph(graph, classes)["verdict"], "UNKNOWN")

    def test_timed_clips(self):
        check = lambda rows: exact_clip_metadata(rows, "30000/1001", 60)
        result = check([("a", 0, "1001/1000", 0, True)])
        self.assertEqual(result["spans"], (("a", 0, 30, 0),))
        self.assertEqual(result["verdict"], "PASS")
        self.assertEqual(check([("a", 0, 1, 0, True)])["verdict"], "FAIL")
        self.assertEqual(check([("a", None, 1, 0, True)])["verdict"], "UNKNOWN")
        self.assertEqual(check([])["verdict"], "UNKNOWN")

    def test_bed_molecule(self):
        pcm = (1.,) * 100
        result = automate_bed(pcm, [("voice", 20, 40)], 100,
                              {"voice": ("under", 0, 6, 0, 0)})
        self.assertEqual(result["verdict"], "PASS")
        self.assertAlmostEqual(result["pcm"][20], 10**(-6/20))
        self.assertEqual(result["pcm"][40], 1.)
        self.assertEqual(pcm, (1.,)*100)
        blocked = automate_bed(pcm, [("voice",20,40)],100,{})
        self.assertEqual(blocked["verdict"], "UNKNOWN")
        self.assertIsNone(blocked["pcm"])


if __name__ == "__main__":
    unittest.main()
