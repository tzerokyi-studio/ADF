import copy
import sys
import unittest
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from ui_runtime_evidence import validate

def fixture():
    nav=[dict(capsule=[0,0,200,36],icon=[12,9,30,27],label=[38,0,188,36],theme=t,locale=l)
         for t in ("light","dark") for l in ("ko","en")]
    sliders=[]
    for state,scale in (("idle",1),("hover",1),("pressed",.85),("released",1),("disabled",1)):
        sliders.append(dict(state=state,fraction=.5,rail=[10,9,110,13],fill=[10,9,60,13],
            thumb=[60-3.5*scale,11-7*scale,60+3.5*scale,11+7*scale],
            hit=[0,0,120,22],fill_contrast=2))
    return dict(schema="tzaim/native-feedback@1",capture_kind="native-desktop",revision="test",
        backend="test",platform="test",capture_id="synthetic-validator-fixture",
        navigation=nav,sliders=sliders,viewport=dict(radius=12,corner_clear=[True]*4,
            right_drag_projected_dx=10,left_drag_projected_dx=-10,incremental_delta=True),
        window=dict(root=[0,0,640,480],caption_slots=[[594,10,630,46],[554,10,590,46],[514,10,550,46]],
            seam_color_delta=0,first_press_trials=[dict(press_count=1,os_move_started=True)]*10,
            caption_excludes_grab=True,release_cleared=True,
            resize=dict(frame_ms=[16]*120,final_settle_ms=30,last_render_size=[640,480],
                final_size=[640,480],duration_ms=1920,heavy_rebuilds=30,backend="test")))

class EvidenceTests(unittest.TestCase):
    def test_contract_accepts_complete_measurements(self):
        self.assertEqual(validate(fixture())["errors"],[])
    def test_missing_measurement_is_not_pass(self):
        self.assertTrue(validate({})["errors"])
    def test_regressions_reject(self):
        cases=[
            ("NAV_INSET",lambda d:d["navigation"][0].update(icon=[0,9,18,27])),
            ("SLIDER_THUMB",lambda d:d["sliders"][0].update(thumb=[53,4,67,18])),
            ("SLIDER_FILL",lambda d:d["sliders"][0].update(fill=[10,9,10,13])),
            ("VIEWPORT_ORBIT",lambda d:d["viewport"].update(right_drag_projected_dx=-1)),
            ("VIEWPORT_CORNERS",lambda d:d["viewport"].update(corner_clear=[False]*4)),
            ("CHROME_EQUAL_CORNER_INSET",lambda d:d["window"]["caption_slots"].__setitem__(0,[580,10,616,46])),
            ("CHROME_BACKGROUND_SEAM",lambda d:d["window"].update(seam_color_delta=30)),
            ("CHROME_FIRST_PRESS",lambda d:d["window"]["first_press_trials"][0].update(press_count=2)),
            ("RESIZE_MAX",lambda d:d["window"]["resize"]["frame_ms"].__setitem__(0,500)),
            ("RESIZE_FINAL_SIZE",lambda d:d["window"]["resize"].update(last_render_size=[600,400])),
        ]
        for expected,change in cases:
            d=copy.deepcopy(fixture());change(d)
            self.assertIn(expected,validate(d)["errors"])

    def test_navigation_requires_theme_locale_pairs(self):
        data = fixture()
        rows = data["navigation"]
        data["navigation"] = [rows[0], rows[0], rows[3], rows[3]]
        self.assertIn("NAV_THEME_LOCALE", validate(data)["errors"])

    def test_invalid_numeric_observations_reject(self):
        cases = [
            ("SLIDER_FILL_CONTRAST", lambda d: d["sliders"][0].update(fill_contrast=float("inf"))),
            ("VIEWPORT_CORNERS", lambda d: d["viewport"].update(radius=True)),
            ("VIEWPORT_ORBIT", lambda d: d["viewport"].update(right_drag_projected_dx=float("inf"))),
            ("CHROME_BACKGROUND_SEAM", lambda d: d["window"].update(seam_color_delta=-1)),
            ("CHROME_FIRST_PRESS", lambda d: d["window"]["first_press_trials"][0].update(press_count=True)),
            ("RESIZE_FINAL_SIZE", lambda d: d["window"]["resize"].update(final_settle_ms=-1)),
            ("RESIZE_FINAL_SIZE", lambda d: d["window"]["resize"].update(final_size=[0, 0], last_render_size=[0, 0])),
        ]
        for expected, change in cases:
            with self.subTest(expected=expected):
                data = fixture()
                change(data)
                self.assertIn(expected, validate(data)["errors"])

    def test_malformed_observations_do_not_escape(self):
        for data in (None, [], {"schema": 10}):
            with self.subTest(data=data):
                self.assertEqual(validate(data)["status"], "NATIVE_EVIDENCE_REJECTED")
        data = fixture()
        data["sliders"][0]["fraction"] = 10**500
        self.assertEqual(validate(data)["status"], "NATIVE_EVIDENCE_REJECTED")

    def test_repeated_midpoint_samples_cannot_hide_unstable_hit(self):
        data = fixture()
        bad = copy.deepcopy(data["sliders"][2])
        bad["hit"] = [-1, 0, 120, 22]
        data["sliders"].insert(2, bad)
        self.assertIn("SLIDER_HIT_STABLE", validate(data)["errors"])

    def test_repeated_midpoint_samples_cannot_hide_failed_hold(self):
        data = fixture()
        bad = copy.deepcopy(data["sliders"][0])
        bad["state"] = "pressed"
        data["sliders"].insert(2, bad)
        self.assertIn("SLIDER_HOLD_RELEASE", validate(data)["errors"])

    def test_repeated_consistent_midpoint_samples_are_supported(self):
        data = fixture()
        data["sliders"].extend(copy.deepcopy(data["sliders"]))
        self.assertEqual(validate(data)["errors"], [])
