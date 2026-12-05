import ast
import copy
import json
import re
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from capability_lookup import ROOT, lookup, read_catalog, read_kernel_entries, render, render_index, resolve_effect


class CapabilityLookupTests(unittest.TestCase):
    def test_derived_navigation_has_no_drift(self):
        from capability_lookup import derive_navigation, catalog_record
        manifest, locator = derive_navigation()
        self.assertEqual(manifest, catalog_record(ROOT))
        self.assertEqual(locator, json.loads((ROOT / manifest['locator']).read_text()))

    def test_domain_catalog_lazy_reads_and_full_parity(self):
        from unittest.mock import patch
        import capability_lookup as owner
        expected = read_catalog()
        with patch.object(owner, 'load', wraps=owner.load) as reader:
            catalog, refs = owner.open_catalog()
            self.assertEqual(owner.browse(catalog), owner.browse(expected))
            self.assertEqual(owner.browse(catalog, domain='ui-javafx'),
                             owner.browse(expected, domain='ui-javafx'))
            self.assertEqual([call.args[0].name for call in reader.call_args_list],
                             ['capabilities.json'])
            self.assertEqual(owner.browse(catalog, domain='ui-javafx', role='Transform'),
                             owner.browse(expected, domain='ui-javafx', role='Transform'))
            self.assertEqual([call.args[0].name for call in reader.call_args_list],
                             ['capabilities.json', 'ui-javafx.json'])
            self.assertEqual(owner.lookup(catalog, identity='observe.git-delta'),
                             owner.lookup(expected, identity='observe.git-delta'))
            self.assertEqual([call.args[0].name for call in reader.call_args_list],
                             ['capabilities.json', 'ui-javafx.json', 'locator.json', 'git-github.json'])
            self.assertEqual(owner.lookup(catalog, intent='resume'),
                             owner.lookup(expected, intent='resume'))
            self.assertEqual(refs, owner.read_kernel_entries())
            self.assertEqual(catalog.audit(), expected)
            self.assertEqual(list(catalog.audit()), list(expected))

    def test_actual_inventory_and_generated_view(self):
        catalog = read_catalog()
        self.assertGreaterEqual(len(catalog), 115)
        index = (ROOT / 'CAPABILITIES.md').read_text()
        self.assertEqual(render_index(), index)
        full = render(catalog)
        self.assertLess(len(index.encode()), len(full.encode()))
        rows = [line.split(' | ')[0][2:] for line in full.splitlines()
                if line.startswith('| ') and line.split(' | ')[0][2:] in catalog]
        self.assertEqual(len(rows), len(catalog))
        self.assertEqual(set(rows), set(catalog))
        run = subprocess.run([sys.executable, str(ROOT/'tools/analyze/capability_lookup.py'),
                              '--markdown'],capture_output=True,text=True,check=True)
        self.assertEqual(run.stdout, full)
        self.assertEqual(lookup(catalog, identity='verify.mission-obligations')[0]['quarks'],
                         ['tools/verify/inherited_obligations.json'])
        self.assertEqual(lookup(catalog, identity='preset.skill-taster')[0]['quarks'],
                         ['experiments/source-intake.json', 'presets/skill-taster.json',
                          'presets/skill-taster-route.json'])

    def test_tzaim_domain_recipe_coverage(self):
        from capability_lookup import browse, route_contract
        catalog = read_catalog()
        root = ROOT / 'packages/tzaim/design'
        index = json.loads((root / 'stack-references.json').read_text())
        proof = json.loads((ROOT / 'tools/analyze/fixtures/tzaim-stack-coverage.json').read_text())
        self.assertEqual(proof['source_revision'], index['source']['revision'])
        self.assertRegex(proof['historical_receipt_revision'], r'^[0-9a-f]{40}$')
        ledger = json.loads((ROOT / 'experiments/source-intake.json').read_text())
        source = next(row for row in ledger['sources']
                      if row['id'] == 'github.com/nextlevelbuilder/ui-ux-pro-max-skill')
        self.assertEqual(source['revision'], proof['source_revision'])
        expected = {'pyside6-qss': 68, 'avalonia': 56, 'wpf': 56, 'javafx': 75,
                    'winui': 59, 'uwp': 55, 'uno': 59,
                    'flutter': 52, 'swiftui': 50, 'jetpack-compose': 52,
                    'react': 66, 'react-native': 51, 'nextjs': 60,
                    'vue': 49, 'nuxtjs': 67, 'nuxt-ui': 83,
                    'angular': 50, 'svelte': 55, 'astro': 53,
                    'html-tailwind': 59, 'shadcn': 68, 'laravel': 50, 'threejs': 53}
        self.assertEqual(set(proof['stacks']), set(expected))
        domains = {}
        visited = set()
        for stack in index['stacks']:
            name = stack['id']
            if name not in expected:
                continue
            with self.subTest(stack=name):
                visited.add(name)
                self.assertEqual(stack['reviewed_rows'], expected[name])
                self.assertIn(stack['source_path'], source['covered'])
                domain = stack['domain']
                if name in {'winui', 'uwp', 'uno'}:
                    self.assertEqual(domain, 'ui-winxaml')
                elif name in {'flutter', 'swiftui', 'jetpack-compose'}:
                    self.assertEqual(domain, 'ui-declarative')
                elif name in {'react', 'react-native', 'nextjs'}:
                    self.assertEqual(domain, 'ui-react')
                elif name in {'vue', 'nuxtjs', 'nuxt-ui'}:
                    self.assertEqual(domain, 'ui-vue')
                else:
                    self.assertEqual(domain, 'ui-' + name)
                recorded = proof['stacks'][name]
                self.assertTrue(set(recorded) <= {'groups', 'compositions'})
                observed = []
                members = set()
                for rows, effects in recorded['groups']:
                    self.assertTrue(rows and effects)
                    observed.extend(rows)
                    for identity in effects:
                        entry = catalog[identity]
                        if domain in {'ui-declarative', 'ui-react', 'ui-vue'} and identity == 'tzaim.design-contract':
                            continue
                        path, anchor = entry['entry']['target'].split('#', 1)
                        self.assertRegex((ROOT / path).read_text(),
                                         r'(?m)^## ' + re.escape(anchor) + r'$')
                        self.assertEqual(entry['entry']['label'], 'atom candidate')
                        if domain == 'ui-winxaml' and identity.startswith('wpf.'):
                            self.assertEqual(entry['domain'], 'ui-wpf')
                            continue
                        if domain == 'ui-react' and identity.startswith('declarative.'):
                            self.assertEqual(entry['domain'], 'ui-declarative')
                            continue
                        if domain == 'ui-vue' and identity.startswith(('declarative.', 'react.')):
                            self.assertIn(entry['domain'], {'ui-declarative', 'ui-react'})
                            continue
                        if domain in {'ui-angular', 'ui-svelte', 'ui-astro'}:
                            if identity.startswith(('declarative.', 'react.', 'vue.')):
                                self.assertIn(entry['domain'], {'ui-declarative', 'ui-react', 'ui-vue'})
                                continue
                            if domain in {'ui-svelte', 'ui-astro'} and identity == 'angular.style-scope':
                                self.assertEqual(entry['domain'], 'ui-angular')
                                continue
                        if domain in {'ui-html-tailwind', 'ui-shadcn', 'ui-laravel', 'ui-threejs'}:
                            if identity.startswith(('declarative.', 'react.', 'vue.')):
                                self.assertIn(entry['domain'], {'ui-declarative', 'ui-react', 'ui-vue'})
                                continue
                            if domain == 'ui-laravel' and identity == 'html-tailwind.utility-build':
                                self.assertEqual(entry['domain'], 'ui-html-tailwind')
                                continue
                        self.assertEqual(entry['domain'], domain)
                        members.add(identity)
                self.assertEqual(sorted(observed), list(range(1, expected[name] + 1)))
                for composition in recorded.get('compositions', []):
                    identity = composition['id']
                    self.assertNotIn(identity, members)
                    self.assertEqual(catalog[identity]['domain'], domain)
                    if 'members' in composition:
                        self.assertTrue(set(composition['members']) <= members)
                        self.assertEqual(catalog[identity]['entry']['label'], 'molecule candidate')
                    else:
                        _, rules, _ = route_contract(identity, catalog=catalog)
                        self.assertEqual(catalog[identity]['route'], composition['route'])
                        self.assertTrue({x for rule in rules for x in rule['select']} <=
                                        {k for k, e in catalog.items() if e['domain'] == domain})
                    members.add(identity)
                domains.setdefault(domain, set()).update(members)
        self.assertEqual(visited, set(expected))
        for domain, members in domains.items():
            choices = browse(catalog, domain=domain)['choices']
            registered = {e['id'] for role in choices
                          for e in browse(catalog, domain=domain, role=role['role'])['choices']}
            self.assertEqual(members, registered)
            for identity in members:
                path, anchor = catalog[identity]['entry']['target'].split('#', 1)
                self.assertRegex((ROOT / path).read_text(), r'(?m)^## ' + re.escape(anchor) + r'$')
        self.assertEqual(sum(expected.values()), 1346)
        self.assertEqual({s['id'] for s in index['stacks']}, set(expected))
        self.assertNotIn('winxaml.async-io', catalog)
        self.assertNotIn('winxaml.property-notify', catalog)

    def test_tzaim_supplemental_effect_coverage(self):
        catalog = read_catalog()
        proof = json.loads((ROOT / 'tools/analyze/fixtures/tzaim-stack-coverage.json').read_text())
        expected = {'app-interface': 32, 'react-performance': 44}
        self.assertEqual(set(proof['supplements']), set(expected))
        new = set()
        for name, count in expected.items():
            rows = []
            for numbers, identities in proof['supplements'][name]:
                rows.extend(numbers)
                for identity in identities:
                    entry = catalog[identity]
                    if identity == 'tzaim.design-contract':
                        continue
                    path, anchor = entry['entry']['target'].split('#', 1)
                    self.assertRegex((ROOT / path).read_text(),
                                     r'(?m)^## ' + re.escape(anchor) + r'$')
                    if entry['domain'] == 'ui-web-performance':
                        new.add(identity)
            self.assertEqual(sorted(rows), list(range(1, count + 1)))
        self.assertEqual(new, {key for key, value in catalog.items()
                               if value['domain'] == 'ui-web-performance'})

    def test_tzaim_resource_preview(self):
        from packages.tzaim.design.resource_preview import render
        colors = {'background': '#FFFFFF', 'foreground': '#000000',
                  'primary': '#123456', 'on-primary': '#FFFFFF80'}
        html = render('<script>unsafe</script>', colors, {'body': 'Noto Sans KR'},
                      lang='ko', direction='ltr')
        self.assertIn('lang="ko" dir="ltr"', html)
        self.assertNotIn('<script>', html)
        self.assertIn('&lt;script&gt;', html)
        self.assertIn('21.00:1 nominal / PASS', html)
        self.assertIn('UNKNOWN (missing or alpha value)', html)
        self.assertNotIn('https://', html)
        self.assertIn('--font-body:', html)
        self.assertIn('dir="rtl"', render('Test', colors, lang='ar', direction='rtl'))
        with self.assertRaises(ValueError):
            render('Test', {'background': '#FFFFFF'}, lang='ko', direction='ltr')
        with self.assertRaises(ValueError):
            render('Test', dict(colors, primary='red;display:none'),
                   lang='ko', direction='ltr')

    def test_scoped_text_rank_and_token_export(self):
        from tools.analyze.text_rank import rank
        from packages.tzaim.design.resource_lookup import ranked_discover
        from packages.tzaim.design.token_export import export
        corpus = {'a': 'dashboard data data', 'b': 'dashboard music', 'c': 'other'}
        result = rank(corpus, 'data', min_coverage=1)
        self.assertEqual(result['matches'][0]['key'], 'a')
        self.assertEqual(result['coverage'], 1)
        self.assertEqual(rank(corpus, 'unmatched', min_coverage=1)['status'], 'UNKNOWN')
        self.assertEqual(rank(corpus, 'data unknown', min_coverage=1)['matches'], [])
        self.assertEqual(rank({'a': 'x', 'b': 'x'}, 'x', min_coverage=1,
                              min_margin=.01)['status'], 'UNKNOWN')
        self.assertEqual(rank({'b': 'x', 'a': 'x'}, 'x', min_coverage=1,
                              limit=1)['matches'][0]['key'], 'a')
        self.assertEqual(rank({}, 'x', min_coverage=1)['status'], 'UNKNOWN')
        self.assertEqual(rank({'a': '한글'}, '한글', min_coverage=1)['status'], 'MATCHED')
        fonts = ranked_discover('font', 'Noto Sans KR', min_coverage=1, limit=3)
        self.assertIn('Noto Sans KR', [x['key'] for x in fonts['matches']])
        colors = {'primary': '#2563EB', 'on-primary': '#FFFFFF80'}
        out = export(colors, {'body': 'Noto Sans KR'}, {'md': '12px'})
        self.assertEqual(out['tokens']['semantic']['color']['primary']['$value'],
                         '{color.primary}')
        self.assertIn('--color-on-primary: #FFFFFF80;', out['css'])
        self.assertIn('--font-body: "Noto Sans KR";', out['css'])
        self.assertIn('--space-md: 12px;', out['css'])
        self.assertEqual(json.loads(out['json']), out['tokens'])
        self.assertNotIn('space', export(colors)['tokens'])
        self.assertEqual(colors['primary'], '#2563EB')
        for value in ('12pt', '12', '0; color:red'):
            with self.assertRaises(ValueError):
                export(colors, spacing={'md': value})
        with self.assertRaises(ValueError):
            export(colors, fonts={'body': 'a; color:red'})

    def test_tzaim_explicit_palette_derivation(self):
        from packages.tzaim.design.palette_derive import derive
        from fractions import Fraction
        root = ROOT / 'packages/tzaim/design/quarks'
        example = json.loads((root / 'dark-surface-example.json').read_text())
        palettes = json.loads((root / 'palette-references.json').read_text())['records']
        source = palettes['SaaS (General)']
        before = dict(source)
        out = derive(source, example['surfaces'], fallback_ring=example['fallback_ring'])
        self.assertEqual(source, before)
        self.assertEqual(out['palette']['primary'], source['primary'])
        self.assertEqual(out['palette']['background'], '#0F172A')
        self.assertEqual(out['palette']['ring'], '#2563EB')
        self.assertEqual(out['checks']['background/foreground']['verdict'], 'PASS')
        self.assertNotIn('primary', out['changed_roles'])
        alpha = dict(source, on_primary='#FFFFFF80')
        self.assertEqual(derive(alpha, example['surfaces'])['checks']
                         ['primary/on_primary']['verdict'], 'UNKNOWN')
        flat = dict(source, primary='#0F172A', accent='#0F172A', ring='#0F172A')
        missing = derive(flat, example['surfaces'], ring_threshold=Fraction(21))
        self.assertNotIn('ring', missing['palette'])
        self.assertEqual(missing['checks']['ring/background']['verdict'], 'UNKNOWN')
        with self.assertRaises(ValueError):
            derive(source, {'background': '#000000'})

    def test_tzaim_product_style_reference(self):
        root = ROOT / 'packages/tzaim/design'
        product = json.loads((root / 'product-references.json').read_text())
        members = [row for facet in product['facets'] for row in facet['products']]
        self.assertEqual(len(members), 194)
        self.assertEqual(len({row['name'] for row in members}), 194)
        self.assertEqual(sorted(row['row'] for row in members), list(range(1, 195)))
        actions = set()
        keys = set()
        for row in members:
            self.assertNotIn('must_have', row)
            if 'scope_candidates' in row:
                keys.add('must_have')
                actions.update(row['scope_candidates'])
            for key, values in row.get('conditions', {}).items():
                keys.add(key)
                actions.update(values)
        self.assertEqual(len(actions), 329)
        self.assertEqual(len(keys), 36)
        styles = json.loads((root / 'style-references.json').read_text())['styles']
        self.assertEqual(len(styles), 89)
        self.assertEqual(sum('source_example' in x for x in styles.values()), 80)
        landing = json.loads((root / 'quarks/landing-references.json').read_text())['records']
        for value in styles.values():
            if value['status'] == 'deprecated':
                self.assertNotIn('source_example', value)
                target = landing if value['replacement_domain'] == 'landing' else styles
                self.assertIn(value['replacement_id'], target)

    def test_tzaim_resource_lookup(self):
        root = ROOT / 'packages/tzaim/design'
        script = root / 'resource_lookup.py'
        def call(*args, code=0):
            run = subprocess.run([sys.executable, str(script), *args],
                                 capture_output=True, text=True)
            self.assertEqual(run.returncode, code, run.stderr)
            return json.loads(run.stdout)
        expected = {'palette': 194, 'type-pairing': 74, 'font': 1934,
                    'icon': 1512, 'icon-style': 4, 'landing': 34}
        for kind, count in expected.items():
            data = json.loads((root / 'quarks' / (kind + '-references.json')).read_text())
            self.assertEqual(len(data['records']), count)
        palette = call('palette', '--key', 'SaaS (General)')
        self.assertEqual(palette['record']['primary'], '#2563EB')
        font = call('font', '--key', 'Noto Sans KR')
        self.assertIn('korean', font['record']['subsets'])
        self.assertIn(font['record']['license'], {'OFL', 'APACHE2', 'UFL'})
        self.assertEqual(call('font', '--key', 'Google Sans', code=3)['status'], 'UNKNOWN')
        self.assertEqual(call('icon', '--key', 'magnifying-glass')['record']['component'],
                         'MagnifyingGlass')
        self.assertEqual(call('style', '--key', 'minimalism-and-swiss-style')['status'], 'FOUND')
        result = call('font', '--query', 'korean', '--limit', '2')
        self.assertLessEqual(len(result['keys']), 2)
        self.assertNotIn('records', result)
        self.assertEqual(len([v for v in json.loads(
            (root / 'quarks/icon-references.json').read_text())['records'].values()
                              if 'curated' in v]), 100)
        self.assertEqual(call('palette', '--key', '../tokens.json', code=3)['status'], 'UNKNOWN')
        landing = call('landing', '--key', 'interactive-3d-configurator')
        self.assertIn('2D/spec fallback', landing['record']['scope'])
        self.assertEqual(call('landing', '--key', 'unknown-pattern', code=3)['status'], 'UNKNOWN')
        product = call('product', '--key', 'SaaS (General)')
        self.assertEqual(product['record']['facet']['id'], 'content-and-discovery')
        self.assertEqual(product['record']['conditions']['if_ux_focused'][0],
                         {'action': 'style:minimalism-and-swiss-style',
                          'disposition': 'optional_or_restrict'})
        self.assertNotIn('source_action_disposition', product['reference'])
        self.assertEqual(call('product', '--key', 'unknown', code=3)['status'], 'UNKNOWN')
        style = call('style', '--key', 'glassmorphism')
        self.assertIn('blur(15px)', style['record']['source_example']['technique'])
        old = call('style', '--key', 'hero-centric-design')
        self.assertEqual(old['record']['replacement_domain'], 'landing')
        self.assertNotIn('hero-centric-design',
                         call('style', '--query', 'hero-centric-design')['keys'])

    def test_tzaim_quark_consumption_boundaries(self):
        catalog = read_catalog()
        root = ROOT / 'packages/tzaim/design'
        data = json.loads((root / 'stack-references.json').read_text())
        for stack in data['stacks']:
            self.assertFalse({'groups', 'domain_data', 'compositions', 'audit',
                              'reference_values'} & set(stack))
        self.assertFalse(list((root / 'intake/stacks').glob('*.json')))
        referenced = {path for entry in catalog.values()
                      for path in entry.get('quarks', [])}
        self.assertNotIn('packages/tzaim/design/stack-references.json', referenced)
        self.assertNotIn('tools/analyze/fixtures/tzaim-stack-coverage.json', referenced)
        for path in (root / 'quarks').glob('*.json'):
            ref = path.relative_to(ROOT).as_posix()
            self.assertIn(ref, referenced)
            self.assertIsInstance(json.loads(path.read_text()), dict)
        control = catalog['winxaml.role-control']['quarks']
        self.assertEqual(len(control), 1)
        mapping = json.loads((ROOT / control[0]).read_text())
        self.assertEqual(mapping['numeric']['winui']['control'], 'NumberBox')
        self.assertNotIn('uwp', mapping['numeric'])
        examples = catalog['declarative.lazy-collection']['quarks']
        example = 'packages/tzaim/design/quarks/declarative-lazy-list-examples.json'
        self.assertIn(example, examples)
        data = json.loads((ROOT / example).read_text())
        self.assertIn('ListView.builder', data['flutter']['snippet'])
        self.assertIn('LazyColumn', data['jetpack-compose']['snippet'])
        self.assertNotIn('groups', data)

    def test_explicit_lifecycle_routes_and_role_filter(self):
        catalog = read_catalog()
        for intent, identity in (
            ('distill', 'preset.skill-taster'), ('compose-reusable', 'preset.cooker'),
            ('critique', 'preset.critic'),
            ('retire', 'preset.disher'), ('inspect-compliance', 'preset.skill-compliance'),
            ('resume', 'preset.context-handoff'), ('discover-structure', 'preset.project-entry'),
        ):
            self.assertEqual([r['id'] for r in lookup(catalog, intent=intent)], [identity])
        self.assertEqual(lookup(catalog, identity='missing'), [])
        self.assertTrue(all('Analyze' in r['roles'] for r in lookup(catalog, role='Analyze')))
        self.assertIn('verify.mission-obligations',
                      [r['id'] for r in lookup(catalog, role='Verify', query='inherited closure')])

    def test_observed_phenomenon_lookup(self):
        catalog = read_catalog()
        for query, role, identity in (
            ('cache invalidation', 'Preset', 'preset.cache-invalidation-proof'),
            ('ELF function body', 'Explore', 'rustify.native-elf-symbols'),
            ('native correspondence', 'Analyze', 'rustify.native-body-correspondence'),
        ):
            with self.subTest(query=query):
                self.assertEqual([r['id'] for r in lookup(catalog, role=role, query=query)], [identity])
        self.assertEqual(lookup(catalog, query='stale refill', role='Transform'), [])
        self.assertEqual(lookup(catalog, query='unrelated unknown phenomenon'), [])

    def test_structural_navigation_choices(self):
        from capability_lookup import browse
        catalog = read_catalog()
        domains = browse(catalog)
        self.assertEqual(domains['level'], 'domain')
        self.assertEqual(sum(r['count'] for r in domains['choices']), len(catalog))
        visited = set()
        for domain in domains['choices']:
            key = domain['domain']
            roles = browse(catalog, domain=key)['choices']
            for role in roles:
                choices = browse(catalog, domain=key, role=role['role'])['choices']
                self.assertEqual(len(choices), role['count'])
                for choice in choices:
                    row = catalog[choice['id']]
                    self.assertEqual(row['domain'], key)
                    self.assertIn(role['role'], row['roles'])
                    visited.add(choice['id'])
        self.assertEqual(visited, set(catalog))
        for domain, role, identity in (
            ('git-github', 'Verify', 'verify.github-job'),
            ('cache-storage', 'Preset', 'preset.cache-invalidation-proof'),
            ('rust-binary', 'Analyze', 'rustify.native-body-correspondence'),
            ('data-pipelines', 'Preset', 'preset.queue-delivery-proof'),
        ):
            self.assertIn(identity, [r['id'] for r in browse(
                catalog, domain=domain, role=role)['choices']])
        self.assertEqual(browse(catalog, domain='missing')['choices'], [])
        self.assertEqual(browse(catalog, domain='cache-storage', role='Verify')['choices'], [])
        self.assertIn('git-github', [r['domain'] for r in browse(
            catalog, role='Verify')['choices']])
        script = Path(__file__).with_name('capability_lookup.py')
        for args, expected in (
            (['--browse'], domains),
            (['--browse', '--domain', 'git-github'], browse(catalog, domain='git-github')),
            (['--browse', '--domain', 'git-github', '--role', 'Verify'],
             browse(catalog, domain='git-github', role='Verify')),
        ):
            run = subprocess.run([sys.executable, str(script), *args],
                                 capture_output=True, text=True, check=True)
            self.assertEqual(json.loads(run.stdout), expected)

    def test_invalid_duplicate_or_missing_owner_fails_closed(self):
        row = dict(id='analyze.owner', roles=['Analyze'], effect='test',
                   entry=dict(label='owner', target='owner.md'))
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'owner.md').write_text('owner')
            path = root / 'capabilities.json'
            def write(rows):
                path.write_text(json.dumps(dict(schema='adf/capabilities@1', entries=rows)))
            write([row])
            self.assertEqual(list(read_catalog(root)), ['analyze.owner'])
            for changes in (dict(entry=dict(label='bad', target='../owner.md')),
                            dict(entry=dict(label='bad', target='https://example.com')),
                            dict(quarks=['missing.json']), dict(roles=['Analyze','Analyze'])):
                invalid = copy.deepcopy(row) | changes
                write([invalid])
                with self.assertRaises(ValueError):
                    read_catalog(root)
            write([row, row])
            with self.assertRaises(ValueError):
                read_catalog(root)

    def test_cli_returns_only_requested_row(self):
        script = Path(__file__).with_name('capability_lookup.py')
        for args, expected in ((['--id','preset.context-handoff'],0), (['--id','missing'],3)):
            run = subprocess.run([sys.executable, str(script), *args], capture_output=True, text=True)
            self.assertEqual(run.returncode, expected)
            rows = json.loads(run.stdout)['entries']
            self.assertEqual(len(rows), int(expected == 0))

    def test_actual_adapter_symbols_and_cli_prefixes(self):
        catalog = read_catalog()
        bound = {key: row['adapters'] for key, row in catalog.items() if row.get('adapters')}
        self.assertGreaterEqual(len(bound), 114)
        for key, adapters in bound.items():
            for adapter in adapters:
                with self.subTest(capability=key, adapter=adapter):
                    source = (ROOT / adapter['path']).read_text()
                    if adapter['language'] == 'python':
                        tree = ast.parse(source)
                        parts = adapter['symbol'].split('.')
                        body = tree.body
                        for name in parts[:-1]:
                            matches = [n for n in body if isinstance(n, ast.ClassDef) and n.name == name]
                            self.assertEqual(len(matches), 1)
                            body = matches[0].body
                        names = {node.name for node in body
                                 if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))}
                        self.assertIn(parts[-1], names)
                        if adapter['mode'] == 'cli':
                            self.assertIn(adapter['argv'], (['python3', adapter['path']],
                                ['python3', '-m', adapter['path'][:-3].replace('/', '.')]))
                    elif adapter['language'] == 'rust':
                        self.assertRegex(source, r'(?m)^pub fn ' + re.escape(adapter['symbol']) + r'\(')
                    else:
                        self.fail('new adapter language needs its own scoped validation')
                    if catalog[key]['roles'] == ['Preset']:
                        self.assertTrue(adapter['scope'])
        bartender = catalog['preset.intent-clarification']
        self.assertEqual([(a['path'], a['symbol']) for a in bartender['adapters']],
                         [('tools/analyze/structural_path.py', 'routes')])
        self.assertEqual(bartender['route'], 'presets/intent-clarification.json')

    def test_exact_cli_bundles_route_and_scoped_adapter(self):
        script = ROOT / 'tools/analyze/capability_lookup.py'
        def query(*args):
            run = subprocess.run([sys.executable,str(script),*args],capture_output=True,text=True)
            return run.returncode,json.loads(run.stdout)
        catalog = read_catalog()
        from capability_lookup import route_conditions
        rc, result = query('--intent','resume','--conditions')
        self.assertEqual(rc,0)
        self.assertEqual(result['entries'],[catalog['preset.context-handoff']])
        self.assertEqual(result['route'],route_conditions('preset.context-handoff'))
        rc, result = query('--id','preset.skill-taster:source-preflight')
        self.assertEqual(rc,0)
        self.assertEqual([a['symbol'] for a in result['entries'][0]['adapters']],
                         ['taster_preflight'])
        self.assertEqual(query('--id','preset.skill-taster:other')[0],3)
        self.assertEqual(query('--role','Preset','--conditions')[0],3)
        rc, result = query('--intent','distill','--conditions')
        self.assertEqual(rc,0)
        self.assertEqual(result['route']['select'],
                         {'owner_disposition_contested_or_critique_requested':['preset.critic'],
                          'intake_coverage_inspection_needed':['preset.skill-compliance'],
                          'intake_closeout_checkpoint_needed':['preset.context-handoff']})
        rc, result = query('--intent','critique','--conditions')
        self.assertEqual(rc,0)
        self.assertEqual(result['entries'],[catalog['preset.critic']])
        self.assertEqual(result['route'],route_conditions('preset.critic'))

    def test_entry_selects_existing_effect_in_one_lookup(self):
        from capability_lookup import route_conditions
        from structural_path import routes
        script = ROOT/'tools/analyze/capability_lookup.py'
        def run(*args):
            proc=subprocess.run([sys.executable,str(script),*args],
                                capture_output=True,text=True)
            return proc.returncode,json.loads(proc.stdout)
        owner='preset.context-handoff'
        conditions=route_conditions(owner)
        self.assertEqual(conditions['select']['same_snapshot_checks_needed'],
                         ['preset.resume-verification'])
        facts=dict.fromkeys(conditions['conditions'],'no')
        facts['same_snapshot_checks_needed']='yes'
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/'facts.json'
            def select(values):
                path.write_text(json.dumps(values))
                return run('--intent','resume','--facts',str(path))
            code,result=select(facts)
            self.assertEqual(code,0)
            self.assertEqual(result,{'owner':owner}|routes(owner,facts))
            self.assertEqual([row['id'] for row in result['candidates']],
                             ['preset.resume-verification'])
            self.assertNotIn('entries',result)
            code,result=select({})
            self.assertEqual(code,3)
            self.assertEqual(result['status'],'UNKNOWN')
            self.assertEqual(set(result['unresolved']),set(conditions['conditions']))
            code,result=select(dict.fromkeys(facts,'no'))
            self.assertEqual(code,0)
            self.assertEqual(result['status'],'DIRECT')
            self.assertEqual(result['candidates'],[])
            self.assertEqual(run('--id','preset.skill-taster','--facts',str(path))[0],3)
            self.assertEqual(run('--role','Preset','--facts',str(path))[0],3)

    def test_scoped_effect_exact_resolution(self):
        catalog = read_catalog()
        owner, adapter = resolve_effect(catalog, 'preset.skill-taster:source-preflight')
        self.assertEqual(owner['id'], 'preset.skill-taster')
        self.assertEqual(adapter['symbol'], 'taster_preflight')
        self.assertIsNone(resolve_effect(catalog, 'preset.skill-taster:unregistered'))
        self.assertIsNone(resolve_effect(catalog, 'preset.skill-taster')[1])
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'owner.md').write_text('owner')
            (root / 'owner.py').write_text('def f(): pass')
            a = dict(language='python', mode='callable', path='owner.py', symbol='f',
                     scope='specific effect', effect_id='preset.owner:read')
            row = dict(id='preset.owner', roles=['Preset'], effect='test',
                       entry=dict(label='owner',target='owner.md'),adapters=[a])
            def write():
                (root/'capabilities.json').write_text(json.dumps(
                    dict(schema='adf/capabilities@1',entries=[row])))
            write()
            self.assertIsNotNone(resolve_effect(read_catalog(root),'preset.owner:read'))
            a['effect_id'] = 'preset.other:read'
            write()
            with self.assertRaises(ValueError):
                read_catalog(root)

    def test_language_neutral_metadata_and_preset_boundary(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'owner.md').write_text('owner')
            (root / 'native.rs').write_text('pub fn run() {}')
            row = dict(id='preset.owner', roles=['Preset'], effect='test',
                       entry=dict(label='owner', target='owner.md'),
                       adapters=[dict(language='rust', mode='callable', path='native.rs',
                                      symbol='run', scope='selected effect')])
            path = root / 'capabilities.json'
            def write():
                path.write_text(json.dumps(dict(schema='adf/capabilities@1', entries=[row])))
            write()
            self.assertEqual(read_catalog(root)['preset.owner']['adapters'][0]['language'], 'rust')
            del row['adapters'][0]['scope']
            write()
            with self.assertRaises(ValueError):
                read_catalog(root)

    def test_existing_cli_from_canonical_binding(self):
        catalog = read_catalog()
        adapter = next(a for a in catalog['analyze.batch-plan']['adapters'] if a['mode'] == 'cli')
        record = dict(schema='adf/batch-plan@1', budget_ms=30, units=[
            dict(id='a', estimate_ms=10, depends_on=[], acceptance='observed',
                 reads=[], writes=[], footprint_complete=True)])
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'plan.json'
            path.write_text(json.dumps(record))
            run = subprocess.run([sys.executable, *adapter['argv'][1:], str(path)],
                                 cwd=ROOT, capture_output=True, text=True, check=True)
            self.assertEqual(json.loads(run.stdout)['decision'], 'SINGLE')
        self.assertEqual(catalog['preset.resume-verification']['adapters'][0]['symbol'],
                         'resume_verification')

    def test_domain_adapters_with_native_owner_inputs(self):
        for package, source in (
            ('media', """from animation import AnimationClock
from timebase import keep_plan
from retime import project_interval
from fractions import Fraction
clock = AnimationClock.from_durations(['1/10','1/5'])
assert clock.sample(3, 10) == (0, Fraction(0), 1)
plan = keep_plan('10', 100, 5, [[0,2],[3,5]])
assert project_interval(plan, 0, '1/2') == [(Fraction(0), Fraction(1,5), Fraction(0), Fraction(1,5)), (Fraction(3,10), Fraction(1,2), Fraction(1,5), Fraction(2,5))]
"""),
            ('presentation', """from deck import render
html = render([{'title':'<scope>','body':['owner effect']}])
assert '&lt;scope&gt;' in html and 'owner effect' in html
"""),
        ):
            run = subprocess.run([sys.executable, '-c', source], cwd=ROOT/'packages'/package,
                                 capture_output=True, text=True)
            self.assertEqual(run.returncode, 0, run.stderr)

    def test_kernel_entries_and_routes_are_explicit(self):
        from docs_governance.markdown_links import markdown_link_targets
        entries = read_kernel_entries()
        self.assertEqual(set(entries), set(["INTEGRATION.md#entry-and-resolution","MISSION.md#3-mission-fields","MISSION.md#state-progress-and-closure-p6","COMPOSITION.md#state-centered-composition-v06","capabilities.json","presets/project-entry.md","CAPABILITIES.md","MISSION.md#permission-lifecycle-p6","tools/verify/mission_gate.py","tools/verify/inherited_obligations.json","tools/analyze/structural_path.py","VERIFICATION.md#4-evidence-identity-and-reuse","VERIFICATION.md#verification-provider-selection-and-recovery","FEEDBACK.md#4-recovery-loop","presets/eureka.md","INTEGRATION.md#capability-admission-and-lifecycle-experimental","MISSION.md#specification-lifetime-and-return","FEEDBACK.md#5-resume-and-incremental-verification","presets/context-handoff.md","tools/verify/GITHUB_QUERY.md#mergeshot-molecule","ATOM.md#1-units","INTEGRATION.md#call-and-return","presets/cooker.md","presets/disher.md","presets/skill-compliance.md","presets/skill-taster.md","presets/critic.md","presets/intent-clarification.md"]))
        targets = set(markdown_link_targets((ROOT / 'ADF.md').read_text()))
        self.assertEqual(targets, set(entries))
        catalog = read_catalog()
        for row in catalog.values():
            if row.get('intent'):
                self.assertIn(row['entry']['target'], targets)
        for name in ["preset.project-entry","preset.context-handoff","preset.cooker","preset.disher","preset.skill-compliance"]:
            self.assertIn(catalog[name]['route'], catalog[name]['quarks'])
        self.assertEqual(catalog['preset.skill-taster']['route'],
                         'presets/skill-taster-route.json')
        self.assertIn(catalog['preset.skill-taster']['route'],
                      catalog['preset.skill-taster']['quarks'])


    def test_media_craft_atoms_and_conditional_handoff(self):
        from capability_lookup import route_conditions
        from structural_path import routes
        catalog = read_catalog()
        expected = {
            'media.sound.contact-start': 'contact_start',
            'media.sound.cue-ducks': 'cue_ducks',
            'media.sound.apply-ducks': 'apply_ducks',
            'media.sound.automate-bed': 'automate_bed',
            'media.caption.cue-check': 'check_cues',
            'media.render.comfy-graph-check': 'comfy_api_graph',
            'media.render.clip-metadata-check': 'exact_clip_metadata',
        }
        for key, symbol in expected.items():
            entry = lookup(catalog, identity=key)[0]
            self.assertEqual(entry['adapters'][0]['symbol'], symbol)
        for owner, condition, target in (
            ('preset.media-edit-proof', 'accepted_cue_bed_automation_needed', 'media.sound.automate-bed'),
            ('preset.animation-production', 'observed_comfy_api_graph_preflight_needed', 'media.render.comfy-graph-check'),
        ):
            conditions = route_conditions(owner, catalog=catalog)['conditions']
            facts = dict.fromkeys(conditions, 'no')
            self.assertEqual(routes(owner, facts, catalog=catalog)['status'], 'DIRECT')
            facts[condition] = 'yes'
            result = routes(owner, facts, catalog=catalog)
            self.assertEqual(result['status'], 'READY')
            self.assertEqual([e['id'] for e in result['candidates']], [target])
            facts[condition] = 'unknown'
            self.assertEqual(routes(owner, facts, catalog=catalog)['status'], 'UNKNOWN')
        for pattern in ('test_sound_edit.py', 'test_render_preflight.py'):
            run = subprocess.run([sys.executable, '-m', 'unittest', 'discover',
                                  '-s', 'packages/media', '-p', pattern, '-v'],
                                 cwd=ROOT, capture_output=True, text=True)
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            print(run.stderr)


if __name__ == '__main__':
    unittest.main()
