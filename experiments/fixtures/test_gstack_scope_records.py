"""Scoped provider-independent Gstack extraction/ownership witnesses.

Actual stdlib XML parser, filesystem resolution and SQLite conditional mutation.
Synthetic bounded data; no real browser, hook, credentials or model calls.
"""
import sqlite3
import tempfile
import unittest
from pathlib import Path
from xml.etree import ElementTree as ET

from keyed_rows import compare_keyed_rows
from evidence_json import unique_object


class ScopeAndRecords(unittest.TestCase):
    def test_record_local_fields_and_missing_population(self):
        source = ET.fromstring("""<items>
          <item id="1"><title>First &amp; second</title><score>9</score><comments>4</comments></item>
          <item id="2"><title>Job</title></item>
          <item id="3"><title>Discuss</title><score>3</score><comments>0</comments></item>
          <item id="4"><score>11</score></item>
        </items>""")
        inventory = [(node.attrib['id'],) for node in source.findall('item')]
        records = []
        for node in source.findall('item'):
            title = node.findtext('title')
            if title is None:
                continue
            fields = [node.findtext(name) for name in ('score', 'comments')]
            records.append((node.attrib['id'], title,
                            *(int(value) if value is not None else None for value in fields)))
        expected = [('1', 'First & second', 9, 4), ('2', 'Job', None, None),
                    ('3', 'Discuss', 3, 0)]
        self.assertEqual(records, expected)
        coverage = compare_keyed_rows([(key, 'item') for key, in inventory],
                                      [(row[0], 'item') for row in records])
        self.assertEqual(coverage['missing'], ['4'])
        contaminated = [*records]
        contaminated[1] = ('2', 'Job', 3, 0)
        self.assertEqual(compare_keyed_rows(expected, contaminated)['changed'], ['2'])
        with self.assertRaises(ValueError):
            compare_keyed_rows(expected, records + records[:1])

    def test_physical_path_and_lexical_prefix_do_not_match(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            allowed = root / 'src'
            outside = root / 'src-old'
            allowed.mkdir()
            outside.mkdir()
            (allowed / 'redirect').symlink_to(outside, target_is_directory=True)
            candidate = allowed / 'redirect' / 'new.txt'
            self.assertTrue(candidate.is_relative_to(allowed))
            self.assertFalse(candidate.resolve().is_relative_to(allowed.resolve()))
            self.assertTrue(str(outside).startswith(str(allowed)))
            self.assertFalse(outside.is_relative_to(allowed))
            self.assertTrue((allowed / 'new.txt').resolve().is_relative_to(allowed.resolve()))
            target = outside / 'shared'
            target.write_bytes(b'unchanged')
            alias = allowed / 'alias'
            import os
            os.link(target, alias)
            self.assertTrue(alias.resolve().is_relative_to(allowed))
            self.assertTrue(alias.samefile(target))
            self.assertEqual(target.read_bytes(), b'unchanged')

    def test_owner_checked_release_preserves_replacement_even_same_path(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / 'state.db'
            with sqlite3.connect(db) as a, sqlite3.connect(db) as b:
                a.execute('CREATE TABLE boundary (id INTEGER PRIMARY KEY, path TEXT, owner TEXT)')
                a.execute("INSERT INTO boundary VALUES (1, '/fixture/src', 'user')")
                a.commit()
                self.assertEqual(a.execute("INSERT OR IGNORE INTO boundary VALUES "
                                           "(1, '/fixture/other', 'worker')").rowcount, 0)
                self.assertEqual(a.execute("DELETE FROM boundary WHERE id=1 AND owner='worker'").rowcount, 0)
                a.commit()
                self.assertEqual(b.execute('SELECT owner FROM boundary').fetchone()[0], 'user')
                b.execute("UPDATE boundary SET owner='new-user' WHERE id=1")
                b.commit()
                self.assertEqual(a.execute("DELETE FROM boundary WHERE id=1 AND owner='user'").rowcount, 0)
                a.commit()
                self.assertEqual(b.execute('SELECT path,owner FROM boundary').fetchone(),
                                 ('/fixture/src','new-user'))
                self.assertEqual(b.execute("DELETE FROM boundary WHERE id=1 AND owner='new-user'").rowcount, 1)
                b.commit()
                self.assertEqual(a.execute('SELECT count(*) FROM boundary').fetchone()[0], 0)

    def test_hook_payload_requires_structural_parser(self):
        import json
        payload = json.dumps({'tool_name':'Write','tool_input':{'file_path':'quote" and \\ slash'}})
        result = json.loads(payload, object_pairs_hook=unique_object)
        self.assertEqual(result['tool_input']['file_path'], 'quote" and \\ slash')
        with self.assertRaises(ValueError):
            json.loads('{"tool_input":{"file_path":"one","file_path":"two"}}',
                       object_pairs_hook=unique_object)
        with self.assertRaises(ValueError):
            json.loads('{"tool_input":', object_pairs_hook=unique_object)


    def test_debug_release_flag_does_not_remove_unguarded_linked_code(self):
        import subprocess
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            main = root / 'main.c'
            bridge = root / 'bridge.c'
            main.write_text('int main(void) { return 0; }\n')
            def build(source, name, debug=False):
                bridge.write_text(source)
                target = root / name
                command = ['cc', '-O2', '-o', str(target), str(main), str(bridge)]
                if debug:
                    command.append('-DDEBUG')
                subprocess.run(command, capture_output=True, check=True, timeout=20)
                return subprocess.run(['nm', '-g', '--defined-only', str(target)],
                                      capture_output=True, check=True, text=True,
                                      timeout=10).stdout.splitlines()
            unguarded = 'int debug_bridge(void) { return 7; }\n'
            guarded = '#ifdef DEBUG\n' + unguarded + '#endif\n'
            has_bridge = lambda lines: any(line.split()[-1:] == ['debug_bridge'] for line in lines)
            self.assertTrue(has_bridge(build(unguarded, 'unsafe-release')))
            self.assertTrue(has_bridge(build(guarded, 'debug', debug=True)))
            self.assertFalse(has_bridge(build(guarded, 'guarded-release')))


if __name__ == '__main__':
    unittest.main()
