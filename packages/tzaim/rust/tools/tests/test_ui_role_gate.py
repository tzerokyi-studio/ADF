import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("ui_role_gate", Path(__file__).parents[1] / "ui_role_gate.py")
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)

class GateTests(unittest.TestCase):
    def test_suggest_fixed_api_is_read_only_and_scoped(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "panel.rs"
            source = 'ui.button("설정");\nui.button("Theme");\nui.button("Save");\n'
            file.write_text(source, encoding="utf-8")
            report = gate.scan(root, ["panel.rs"])
            hints = gate.suggest(report)
            self.assertEqual({h["id"] for h in hints}, {"UI040", "UI041"})
            self.assertEqual(len(hints), 2)
            self.assertTrue(all(h["kind"] == "REVIEW_REQUIRED" and h["bind"]
                                for h in hints))
            self.assertTrue(any("settings_button" in h["api"] for h in hints))
            self.assertTrue(any("theme_toggle" in h["api"] for h in hints))
            output = root / "report.json"
            args = ["--root", str(root), "--targets", "panel.rs",
                    "--report", str(output)]
            self.assertEqual(gate.main(args), 2)
            self.assertNotIn("suggestions", json.loads(output.read_text()))
            self.assertEqual(gate.main(args + ["--suggest"]), 2)
            self.assertEqual(json.loads(output.read_text())["suggestions"], hints)
            self.assertEqual(file.read_text(encoding="utf-8"), source)

    def test_suggest_rail_family_and_compact_output(self):
        import contextlib
        import io
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "panel.rs"
            source = ('ui.add(egui::ProgressBar::new(0.5));\n'
                      'ui.add(egui::Slider::new(&mut value, 0..=100));\n'
                      'painter.rect_filled(track, 2.0, color);\n'
                      'ui.button("Save");\n')
            file.write_text(source, encoding="utf-8")
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = gate.main(["--root", str(root), "--targets", "panel.rs", "--suggest"])
            self.assertEqual(code, 2)
            self.assertEqual(out.getvalue().splitlines(), [
                "HARD_CONTRACT_VIOLATION",
                "panel.rs:1 → tzaim_ui::components::progress::bar",
                "panel.rs:2 → tzaim_ui::components::value_slider::show",
                "panel.rs:3 → T12: resolve progress / slider / rail paint owner",
                "panel.rs:4 → REVIEW UI001: shared text/icon action",
                "panel.rs:2 → REVIEW UI023: shared numeric field or slider",
            ])
            self.assertEqual(file.read_text(encoding="utf-8"), source)

    def test_inventory_and_ratchet(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "panel.rs"
            file.write_text('// ui.button("ignored")\n/* nested /* ui.button("ignored") */ */\nui.small_button("×");\n', encoding="utf-8")
            report = gate.scan(root, ["panel.rs"])
            self.assertEqual({f["id"] for f in report["findings"]}, {"UI001", "UI007"})
            base = gate.snapshot(report)
            self.assertFalse(gate.compare(report, base))
            file.write_text('ui.small_button("×");\nui.button("another");\n', encoding="utf-8")
            self.assertEqual(sum(gate.compare(gate.scan(root, ["panel.rs"]), base).values()), 1)
            file.write_text('shared::action(ui);\n', encoding="utf-8")
            self.assertFalse(gate.compare(gate.scan(root, ["panel.rs"]), base))
    def test_shared_comparator_and_strict_baseline(self):
        import counted_regression as shared
        self.assertIs(gate.compare, shared.compare_migration)
        self.assertIs(gate.debt, shared.debt)
        self.assertIs(gate.snapshot, shared.snapshot)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "panel.rs").write_text('ui.small_button("×");\n', encoding="utf-8")
            report = gate.scan(root, ["panel.rs"])
            base = gate.snapshot(report)
            self.assertFalse(shared.compare(report, base))
            row = dict(report["findings"][0], severity="hard")
            report["findings"].append(row)
            self.assertFalse(gate.compare(report, base))
            self.assertEqual(sum(shared.compare(report, base).values()), 1)
            self.assertEqual(sum(gate.finding_counts(report)[1].values()), 1)
            invalid = root / "baseline.json"
            invalid.write_text(json.dumps(base)[:-1] + ', "debt": []}', encoding="utf-8")
            self.assertEqual(gate.main(["--root", str(root), "--targets", "panel.rs",
                                        "--baseline", str(invalid)]), 3)

    def test_floating_elevation(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "panel.rs"
            file.write_text("visuals.window_shadow = egui::epaint::Shadow::NONE;\nvisuals.popup_shadow = elevation::shadow(theme, role);\n", encoding="utf-8")
            report = gate.scan(root, ["panel.rs"])
            self.assertEqual({f["id"] for f in report["findings"]}, {"UI029"})

    def test_policy_mismatch_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "a.rs").write_text("fn a() {}", encoding="utf-8")
            report = gate.scan(root, ["a.rs"])
            base = gate.snapshot(report)
            base["policy_sha256"] = "bad"
            with self.assertRaises(ValueError):
                gate.compare(report, base)
    def test_spacing_and_inset_rules(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "panel.rs"
            file.write_text(
                "ui.add_space(7.0);\n"
                "let _ = egui::Margin::symmetric(9, 7);\n"
                "ui.spacing_mut().item_spacing.x = 2.0;\n"
                "let _ = Stroke::new(1.0, ink());\n"
                "ui.visuals_mut().widgets.inactive.bg_fill = ink();\n"
                "let _ = Color32::from_black_alpha(12);\n"
                "ui.add_space(tzaim_ui::tokens::space::SM);\n"
                "ui.add_space(0.0);\n", encoding="utf-8")
            report = gate.scan(root, ["panel.rs"])
            self.assertEqual({f["id"] for f in report["findings"]},
                             {"UI014", "UI015", "UI016", "UI017", "UI018", "UI019"})
            self.assertEqual(sum(gate.debt(report).values()), 2)
            self.assertTrue(all(f["source"] for f in report["findings"]))
            base = gate.snapshot(report)
            file.write_text("ui.add_space(tzaim_ui::tokens::space::SM);\n", encoding="utf-8")
            self.assertFalse(gate.compare(gate.scan(root, ["panel.rs"]), base))

    def test_baseline_root_blocks_new_literal_without_rewriting_baseline(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp) / "base"
            head = Path(tmp) / "head"
            base.mkdir()
            head.mkdir()
            (base / "panel.rs").write_text("ui.add_space(7.0);\n", encoding="utf-8")
            (head / "panel.rs").write_text("ui.add_space(9.0);\n", encoding="utf-8")
            args = ["--root", str(head), "--targets", "panel.rs", "--baseline-root", str(base)]
            self.assertEqual(gate.main(args), 2)
            (head / "panel.rs").write_text("ui.add_space(tzaim_ui::tokens::space::SM);\n", encoding="utf-8")
            self.assertEqual(gate.main(args), 0)

    def test_owner_sites_are_exact_counted_and_visible(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "panel.rs"
            file.write_text("ui.add_space(7.0);\n", encoding="utf-8")
            report = gate.scan(root, ["panel.rs"])
            owner = root / "owners.json"
            owner.write_text(json.dumps({"schema": "rustify/ui-role-owners@1", "sites": [
                {"file": "panel.rs", "id": "UI014", "source": "ui.add_space(7.0);",
                 "count": 1, "reason": "fixture owner"}
            ]}), encoding="utf-8")
            gate.classify_owner_sites(report, owner)
            self.assertFalse(gate.debt(report))
            self.assertEqual(report["classified_owner_sites"], 1)
            self.assertEqual(len(report["findings"]), 1)
            file.write_text("ui.add_space(7.0);\nui.add_space(7.0);\n", encoding="utf-8")
            with self.assertRaises(ValueError):
                gate.classify_owner_sites(gate.scan(root, ["panel.rs"]), owner)
            file.write_text("ui.add_space(8.0);\n", encoding="utf-8")
            with self.assertRaises(ValueError):
                gate.classify_owner_sites(gate.scan(root, ["panel.rs"]), owner)

    def test_zero_debt_rejects_existing_bypass_and_accepts_shared_owner(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "panel.rs"
            args = ["--root", str(root), "--targets", "panel.rs", "--zero-debt"]
            file.write_text("ui.button(\"legacy\");\n", encoding="utf-8")
            self.assertEqual(gate.main(args), 2)
            file.write_text("shared::action(ui);\n", encoding="utf-8")
            self.assertEqual(gate.main(args), 0)

    def test_shared_view_preserves_glyph_findings_and_fingerprints(self):
        from rust_source_view import without_comments
        self.assertIs(gate.source_without_comments, without_comments)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            src = root / "panel.rs"
            src.write_text('/* ignored */\nui.small_button("×");\n', encoding="utf-8")
            before = gate.scan(root, ["panel.rs"])
            src.write_text('/* different comment */\nui.small_button("×");\n', encoding="utf-8")
            after = gate.scan(root, ["panel.rs"])
            self.assertEqual(before, after)
            self.assertEqual({f["id"] for f in after["findings"]}, {"UI001", "UI007"})

    def test_comment_scanner(self):
        self.assertIn('r#"http://hello"#', gate.source_without_comments('r#"http://hello"# // comment'))
        self.assertNotIn("ignored", gate.source_without_comments("/* /* ignored */ */"))
        with self.assertRaises(ValueError):
            gate.source_without_comments("/* unterminated")

    def test_content_first_title_and_file_copy(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            panel = root / "panel.rs"
            panel.write_text(
                'widgets::page_title(ui, label);\n'
                'ui.label(RichText::new(label).size(text::DISPLAY));\n'
                '(Self::En, Hint) => "Enter a path or drop a local file here.",\n'
                '(Self::Ko, Hint) => "로컬 파일을 끌어 놓으세요.",\n'
                'ui.label("Please click the button.");\n'
                '(Self::Ko, Status) => "검증 실패",\n'
                'file_target(ui, label);\n',
                encoding="utf-8")
            report = gate.scan(root, ["panel.rs"])
            self.assertEqual(sum(gate.debt(report).values()), 4)
            self.assertTrue(any(f["id"] == "UI028" for f in report["findings"]))
            panel.write_text('ui.label("파일");\nfile_target(ui, label);\n',
                             encoding="utf-8")
            self.assertFalse(gate.debt(gate.scan(root, ["panel.rs"])))


    def test_disclosure_motion_requires_review_not_automatic_rejection(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            panel = root / "panel.rs"
            panel.write_text("if self.sidebar_open { paint_panel(ui); }\n", encoding="utf-8")
            report = gate.scan(root, ["panel.rs"])
            self.assertTrue(any(f["id"] == "UI034" for f in report["findings"]))
            self.assertFalse(gate.debt(report))
            panel.write_text("slide.update(open, now, animate);\n", encoding="utf-8")
            self.assertFalse(any(f["id"] == "UI034" for f in gate.scan(root, ["panel.rs"])["findings"]))

    def test_branch_rules_preserve_ids_and_hard_rail_is_never_grandfathered(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            panel = root / "panel.rs"
            panel.write_text("egui::ProgressBar::new(0.5);\n", encoding="utf-8")
            report = gate.scan(root, ["panel.rs"])
            self.assertTrue(any(f["id"] == "UI039" and f["severity"] == "hard"
                                for f in report["findings"]))
            args = ["--root", str(root), "--targets", "panel.rs"]
            self.assertEqual(gate.main(args), 2)
            self.assertEqual(gate.main(args + ["--baseline-root", str(root)]), 2)
            owner = root / "owners.json"
            finding = next(f for f in report["findings"] if f["id"] == "UI039")
            owner.write_text(json.dumps({"schema": "rustify/ui-role-owners@1", "sites": [{
                "file": "panel.rs", "id": "UI039", "source": finding["source"],
                "count": 1, "reason": "fixture"}]}), encoding="utf-8")
            with self.assertRaises(ValueError):
                gate.classify_owner_sites(report, owner)
            panel.write_text("progress::bar(ui, p, h, track, fill, label);\n",
                             encoding="utf-8")
            self.assertEqual(gate.main(args), 0)

    def test_branch_review_and_navigation_rules_are_distinct(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            panel = root / "panel.rs"
            panel.write_text('egui::SidePanel::left("navigation");\n'
                             'yaw += delta;\n'
                             'egui::Sense::drag();\n'
                             'egui::ScrollArea::vertical();\n',
                             encoding="utf-8")
            report = gate.scan(root, ["panel.rs"])
            hits = {f["id"]: f["severity"] for f in report["findings"]}
            self.assertEqual(hits["UI030"], "migration")
            for key in ("UI035", "UI036", "UI037", "UI038"):
                self.assertEqual(hits[key], "review")



    def test_fixed_chrome_hard_rules_no_waiver(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            panel = root / "panel.rs"
            args = ["--root", str(root), "--targets", "panel.rs"]
            panel.write_text(
                'ui.menu_button(tr(ko, "설정 ▾", "Settings ▾"), |ui| settings(ui));\n'
                'flat::switch(ui, &mut dark, tr(ko, "다크 모드", "Dark mode"), theme);\n'
                'ui.checkbox(&mut dark, "Dark theme");\n'
                'ui.menu_button(\n    tr(ko, "설정", "Settings"), body);\n'
                'flat::switch(\n    ui, &mut self.dark,\n    tr(ko, "다크 모드", "Dark mode"), theme);\n'
                'ui.button(egui::RichText::new("Settings"));\n',
                encoding="utf-8",
            )
            report = gate.scan(root, ["panel.rs"])
            hard = [f for f in report["findings"] if f["severity"] == "hard"]
            self.assertEqual({f["id"] for f in hard}, {"UI040", "UI041"})
            self.assertEqual(gate.main(args), 2)
            self.assertEqual(gate.main(args + ["--baseline-root", str(root)]), 2)
            owner = root / "owners.json"
            finding = hard[0]
            owner.write_text(json.dumps({"schema": "rustify/ui-role-owners@1", "sites": [{
                "file": "panel.rs", "id": finding["id"], "source": finding["source"],
                "count": 1, "reason": "fixture waiver"}]}), encoding="utf-8")
            with self.assertRaises(ValueError):
                gate.classify_owner_sites(report, owner)
            panel.write_text(
                '// ui.menu_button("Settings", body);\n'
                'chrome_controls::settings_button(ui, "Settings");\n'
                'chrome_controls::theme_toggle(ui, &mut dark, "Dark mode");\n'
                'ui.label("Settings");\n'
                'ui.menu_button("File", |ui| { ui.label("Settings"); });\n'
                'flat::switch(ui, &mut enabled, "Enabled", theme);\n',
                encoding="utf-8",
            )
            self.assertEqual(gate.main(args), 0)


if __name__ == "__main__":
    unittest.main()
