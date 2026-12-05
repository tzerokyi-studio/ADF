import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from action_ownership import evaluate, evaluate_batch, FIXED_ROLES, mission_with_fixed_ui


def ui(site, command='play.toggle', target='player', visible=True, enabled=True):
    return dict(site=site, channel='ui', command=command, target=target,
                visible=visible, enabled=enabled)


def frame(name, *actions, complete=True):
    return dict(id=name, complete=complete, actions=list(actions))


def doc(*frames):
    return dict(schema='adf/tzaim-action-observation@1', frames=list(frames))


class ActionOwnershipTests(unittest.TestCase):
    def verdict(self, expected, *frames):
        result = evaluate(doc(*frames))
        self.assertEqual(result['verdict'], expected, result)
        return result

    def test_visible_overlay_and_disabled_duplicate(self):
        result = self.verdict('FAIL', frame('drawer', ui('toolbar'), ui('drawer', enabled=False)))
        self.assertEqual(result['frames'][0]['duplicates'], [dict(command='play.toggle',
                         target='player', first='toolbar', second='drawer')])

    def test_different_targets_parameters_and_commands(self):
        self.verdict('PASS', frame('main', ui('a'), ui('b', target='other'),
                     ui('c', command='seek', target='player:10s'),
                     ui('d', command='seek', target='player:20s')))

    def test_non_ui_channels_and_hidden_control(self):
        self.verdict('PASS', frame('main', ui('play'), ui('hidden', visible=False),
                     *[dict(site=c, channel=c, command='play.toggle', target='player')
                       for c in ('shortcut', 'api', 'assistive_activation', 'os_chrome')]))

    def test_mutually_exclusive_frames(self):
        self.verdict('PASS', frame('editing', ui('edit')), frame('preview', ui('preview')))

    def test_incomplete_coverage_does_not_pass(self):
        self.verdict('UNKNOWN', frame('partial', ui('one'), complete=False))
        self.verdict('FAIL', frame('partial', ui('one'), ui('two'), complete=False))
        self.verdict('FAIL', frame('known', ui('one'), ui('two')), frame('partial', complete=False))

    def test_invalid_identity_and_channel(self):
        for row in [ui('one', target=''), ui('one', command=' play'),
                    ui('one', visible=1), ui('one', enabled=None),
                    ui('one') | {'channel': 'unknown'}]:
            self.verdict('UNKNOWN', frame('bad', row))
        self.verdict('UNKNOWN', frame('bad', ui('one'), ui('one')))
        with self.assertRaises(ValueError):
            evaluate(doc(frame('same'), frame('same')))

    def test_fixed_chrome_observations(self):
        settings = ui("gear", command="app.settings.open", target="app") | dict(
            component="settings_button", kind="icon_button", icons=["settings"], visible_text=[],
            accessible_name="설정")
        light = ui("switch", command="app.theme.toggle", target="app") | dict(
            component="theme_toggle", kind="switch", icons=["sun"], visible_text=[],
            accessible_name="Theme", theme="light", icon_inside=True, thumb_inside=True,
            thumb_side="left", settled=True)
        dark = light | dict(theme="dark", icons=["moon"], thumb_side="right")
        self.verdict("PASS", frame("light", settings, light), frame("dark", settings, dark))
        for invalid in (
            settings | dict(visible_text=["설정"]), settings | dict(icons=["menu"]),
            settings | dict(icons=["settings", "chevron"]), settings | dict(accessible_name=""),
            settings | dict(component="local_gear"), light | dict(icon_inside=False),
            dark | dict(icons=["sun"]), dark | dict(thumb_inside=False), dark | dict(thumb_side="left"),
            light | dict(kind="checkbox"), dark | dict(visible_text=["Dark mode"]),
        ):
            self.verdict("FAIL", frame("bad", invalid, complete=False))
        self.verdict("UNKNOWN", frame("missing", ui("gear", command="app.settings.open")))
        self.verdict("FAIL", frame("duplicate", settings, settings | dict(site="other")))
        self.verdict("PASS", frame("hidden", settings, settings | dict(site="other", visible=False)))
        self.verdict("PASS", frame("moving", dark | dict(settled=False, thumb_side="middle")))
        self.verdict("FAIL", frame("moving-wrong-glyph", dark | dict(
            settled=False, thumb_side="middle", icons=["sun"])))
        requirement = [dict(command="app.settings.open", target="app"),
                       dict(command="app.theme.toggle", target="app")]
        self.verdict("FAIL", frame("missing", settings) | dict(required_fixed_chrome=requirement))
        self.verdict("UNKNOWN", frame("partial", settings, complete=False) |
                     dict(required_fixed_chrome=requirement))
        self.verdict("PASS", frame("present", settings, dark) | dict(required_fixed_chrome=requirement))

    def test_mandatory_portable_batch(self):
        settings = ui("gear", command="app.settings.open", target="app") | dict(
            component="settings_button", kind="icon_button", icons=["settings"],
            visible_text=[], accessible_name="Settings")
        light = ui("switch", command="app.theme.toggle", target="app") | dict(
            component="theme_toggle", kind="switch", icons=["sun"], visible_text=[],
            accessible_name="Theme", theme="light", icon_inside=True, thumb_inside=True,
            thumb_side="left", settled=True)
        dark = light | dict(theme="dark", icons=["moon"], thumb_side="right")
        scope = dict(schema="adf/tzaim-fixed-ui-scope@1", subject="app", revision="sha",
                     roles={role: dict(applicable=True, basis="dispatch inventory") for role in FIXED_ROLES},
                     frames=[dict(id=mode, required=[
                         dict(command="app.settings.open", target="app"),
                         dict(command="app.theme.toggle", target="app", theme=mode)])
                         for mode in ("light", "dark")])
        def evidence(*frames):
            return doc(*frames) | dict(subject="app", revision="sha")
        good = evidence(frame("light", settings, light), frame("dark", settings, dark))
        def check(expected, document=good, plan=scope):
            result = evaluate_batch(document, plan)
            self.assertEqual(result["verdict"], expected, result)
        for language in ("rust", "javascript", "python"):
            check("PASS", good | dict(adapter=language))
        check("UNKNOWN", plan=scope | dict(roles={"app.settings.open": scope["roles"]["app.settings.open"]}))
        check("UNKNOWN", plan=scope | dict(frames=scope["frames"][:1]))
        check("UNKNOWN", good | dict(revision="stale"))
        check("UNKNOWN", evidence(frame("light", settings, light)))
        check("UNKNOWN", evidence())
        check("FAIL", evidence(frame("light", settings), frame("dark", settings, dark)))
        check("FAIL", evidence(frame("light", settings, light),
                               frame("dark", settings, dark | dict(icons=["sun"]))))
        check("FAIL", evidence(frame("light", settings, light), frame("dark", settings, light)))
        check("UNKNOWN", evidence(frame("light", settings, light),
                                  frame("dark", settings, dark | dict(settled=False))))
        check("FAIL", evidence(frame("light", settings | dict(visible_text=["Settings"]), light)))
        check("FAIL", evidence(frame("light", settings, light) | dict(required_fixed_chrome=[]),
                               frame("dark", settings)))
        absent = scope | dict(roles={role: dict(applicable=False, basis="no such dispatch")
                                    for role in FIXED_ROLES},
                              frames=[dict(id="main", required=[])])
        check("PASS", evidence(frame("main", ui("other"))), absent)
        check("UNKNOWN", evidence(frame("main", complete=False)), absent)
        check("FAIL", evidence(frame("main", settings)), absent)
        check("UNKNOWN", evidence(frame("main")), absent | dict(frames=[]))
        check("UNKNOWN", plan=scope | dict(frames=[dict(id="main", required=[])]))
        with tempfile.TemporaryDirectory() as tmp:
            plan = Path(tmp) / "scope.json"
            observed = Path(tmp) / "frames.json"
            plan.write_text(json.dumps(scope), encoding="utf-8")
            for payload, expected in [(good, (0, "PASS")),
                                      (evidence(frame("light", settings)), (2, "FAIL")),
                                      (evidence(), (3, "UNKNOWN"))]:
                observed.write_text(json.dumps(payload), encoding="utf-8")
                result = subprocess.run([sys.executable, str(Path(__file__).with_name("action_ownership.py")),
                                         str(observed), "--scope", str(plan)],
                                        capture_output=True, text=True, timeout=10)
                self.assertEqual((result.returncode, json.loads(result.stdout)["verdict"]), expected)

    def test_fixed_ui_handoff_preserves_other_parent_obligations(self):
        sys.path.insert(0, str(Path(__file__).resolve().parents[3] / 'tools/verify'))
        from evidence_json import contract_hash
        revision = 'a'*40
        scope = dict(schema='adf/tzaim-fixed-ui-scope@1', subject='app', revision=revision,
                     roles={role:dict(applicable=False,basis='fixture no dispatch') for role in FIXED_ROLES},
                     frames=[dict(id='main', required=[])])
        observed = doc(frame('main', ui('play'))) | dict(subject='app',revision=revision)
        gate = 'inherited.ui.fixed-affordance'
        mission = dict(schema='adf/mission-gate@1',revision=revision,scope='fixture',
                       policy_complete=True,scope_complete=True,
                       facts=dict.fromkeys(('ui_change','rust_effect','capability_change',
                                            'external_impact','preservation_claim'),'no'),
                       required=[],evidence=[])
        def proof(name):
            return dict(gate=name,revision=revision,scope='fixture',verdict='PASS',source='fixture')
        def check(document=observed, plan=scope, **changes):
            return mission_with_fixed_ui(mission,document,plan,**(
                dict(approved_scope_sha256=contract_hash(scope),owner_source='owner batch') | changes))
        self.assertEqual(check()['fixed_ui']['verdict'],'PASS')
        self.assertFalse(check()['mission']['close_allowed'])
        mission['evidence'].append(proof('inherited.ui'))
        self.assertFalse(check()['mission']['close_allowed'])
        mission['evidence'].append(proof('inherited.ui.design'))
        self.assertTrue(check()['mission']['close_allowed'])
        mission['evidence'].append(proof(gate))
        self.assertEqual(check(observed | {'frames':[]})['mission']['verdict'],'UNKNOWN')
        self.assertEqual(check(observed | {'revision':'b'*40})['mission']['verdict'],'UNKNOWN')
        self.assertEqual(check(approved_scope_sha256='b'*64)['mission']['verdict'],'UNKNOWN')
        bad = doc(frame('main',ui('play'),ui('other'))) | dict(subject='app',revision=revision)
        self.assertEqual(check(bad)['mission']['verdict'],'FAIL')

    def test_cli_verdicts_and_strict_json(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'frames.json'
            for raw, expected in [(json.dumps(doc(frame('ok', ui('one')))), (0, 'PASS')),
                                  (json.dumps(doc(frame('bad', ui('one'), ui('two')))), (2, 'FAIL')),
                                  (json.dumps(doc(frame('bad', complete=False))), (3, 'UNKNOWN')),
                                  ('{"schema":"adf/tzaim-action-observation@1","frames":[],"frames":[{"id":"ok","complete":true,"actions":[]}]}', (3, 'UNKNOWN'))]:
                path.write_text(raw, encoding='utf-8')
                result = subprocess.run([sys.executable, str(Path(__file__).with_name('action_ownership.py')), str(path)],
                                        capture_output=True, text=True, timeout=10)
                self.assertEqual((result.returncode, json.loads(result.stdout)['verdict']), expected)


if __name__ == '__main__':
    unittest.main()
