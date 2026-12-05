import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


TOOL = Path(__file__).with_name("docs_governance") / "audit_docs.py"


class DocsGovernanceTests(unittest.TestCase):
    def run_audit(self, root: Path, *arguments: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, str(TOOL), "--root", str(root), *arguments],
            text=True,
            capture_output=True,
            check=False,
        )

    @staticmethod
    def write(root: Path, relative: str, content: str = "# fixture\n") -> None:
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")

    def test_artifact_links_pass_then_fail(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.write(root, "README.md", "[guide](docs/guide.md)\n")
            self.write(root, "docs/guide.md")
            passed = self.run_audit(root, "--scope", "artifacts")
            self.assertEqual(passed.returncode, 0, passed.stdout + passed.stderr)
            self.write(root, "README.md", "[missing](docs/missing.md)\n")
            failed = self.run_audit(root, "--scope", "artifacts")
            self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
            self.assertIn("Broken Markdown link", failed.stdout)

    def test_markdown_boundaries_do_not_hide_colon_shaped_local_path(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.write(root, "docs/space name.md")
            self.write(
                root,
                "README.md",
                "`[code](missing.md)`\n\n```md\n[fenced](missing.md)\n```\n"
                "[mail](mailto:test@example.test) [encoded](docs/space%20name.md)\n",
            )
            passed = self.run_audit(root, "--scope", "artifacts")
            self.assertEqual(passed.returncode, 0, passed.stdout + passed.stderr)
            self.write(root, "README.md", "[local](docs:guide.md)\n")
            failed = self.run_audit(root, "--scope", "artifacts")
            self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)

    def test_role_map_rejects_escape(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.write(root, ".governance/docs-map.json", '{"context": "../outside.md"}\n')
            result = self.run_audit(root, "--scope", "context")
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn("escapes the project root", result.stdout)

    def test_mapped_shared_sources_compose_with_module_link_check(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.write(root, "src/inventory/.keep", "")
            self.write(
                root,
                ".governance/docs-map.json",
                '{"agents": "policy/AGENTS.md", "context": "domain/CONTEXT.md"}\n',
            )
            self.write(root, "policy/AGENTS.md", "[terms](../domain/CONTEXT.md)\n")
            self.write(root, "domain/CONTEXT.md")
            result = self.run_audit(
                root, "--scope", "modules", "--module", "src/inventory"
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("Selected module: 'src/inventory'", result.stdout)
            self.assertIn("Shared agents candidate", result.stdout)
            self.assertIn("All local Markdown links resolve", result.stdout)

    def test_modules_scope_requires_explicit_boundary(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            result = self.run_audit(Path(directory), "--scope", "modules")
            self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
            self.assertIn("requires at least one --module", result.stderr)


if __name__ == "__main__":
    unittest.main()
