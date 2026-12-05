"""Opt-in real-browser reproduction of the pinned Addy signup fixture."""
import hashlib
import os
from pathlib import Path
import select
import shutil
import subprocess
import tempfile
import unittest
import urllib.error
import urllib.request

SOURCE = {'index.html': '29c88cfb280529c771c4c150b0b6edcb2488b891',
          'server.js': '53c271786155b7f29ad4e51e3b063c1471e8ad52'}
URL = 'http://127.0.0.1:4173'


def blob(data):
    return hashlib.sha1(f'blob {len(data)}\0'.encode() + data).hexdigest()


@unittest.skipUnless(os.environ.get('ADF_ADDY_BROWSER_FIXTURE'), 'pinned fixture not supplied')
class BrowserProof(unittest.TestCase):
    @unittest.skipUnless(os.environ.get('ADF_REAL_BROWSER') == '1', 'real browser requires an authorized environment')
    def test_original_and_bounded_client_repair(self):
        from playwright.sync_api import sync_playwright, expect
        source = Path(os.environ['ADF_ADDY_BROWSER_FIXTURE'])
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name, expected in SOURCE.items():
                data = (source / name).read_bytes()
                self.assertEqual(blob(data), expected)
                (root / name).write_bytes(data)
            server = subprocess.Popen(['node', 'server.js'], cwd=root,
                                      stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            try:
                ready, _, _ = select.select([server.stdout], [], [], 5)
                self.assertTrue(ready and 'listening on '+URL in server.stdout.readline())
                self.assertIsNone(server.poll())
                with sync_playwright() as p:
                    browser = p.chromium.launch(executable_path=os.environ.get('ADF_CHROMIUM') or shutil.which('chromium'),
                                                headless=True)
                    try:
                        def observe(repaired):
                            context = browser.new_context(service_workers='block')
                            context.route('**/*', lambda route: route.continue_() if route.request.url.startswith(URL+'/') else route.abort())
                            try:
                                page = context.new_page()
                                errors, console = [], []
                                page.on('pageerror', lambda err: errors.append(str(err)))
                                page.on('console', lambda msg: console.append((msg.type, msg.text)))
                                page.goto(URL, wait_until='load')
                                page.get_by_label('Email').fill('fixture@example.invalid')
                                with page.expect_response(lambda r: r.url == URL+'/api/signup') as received:
                                    page.get_by_role('button', name='Create account').click()
                                response = received.value
                                self.assertEqual(response.request.method, 'POST')
                                self.assertEqual(response.status, 500)
                                self.assertIn('text/html', response.headers['content-type'])
                                self.assertIn('database unavailable', response.text())
                                if repaired:
                                    expect(page.locator('#status')).to_have_text('Signup unavailable. Try again later.')
                                else:
                                    expect(page.locator('#status')).to_have_text('')
                                    if not errors:
                                        page.wait_for_event('pageerror', timeout=3000)
                                self.assertTrue(any(level == 'error' for level, _ in console), console)
                                if repaired:
                                    self.assertEqual(errors, [])
                                else:
                                    self.assertTrue(any('JSON' in e or 'Unexpected token' in e for e in errors), errors)
                                print('arm:', 'client-repair' if repaired else 'original',
                                      'HTTP:', response.status, 'status:', repr(page.locator('#status').inner_text()),
                                      'pageerrors:', len(errors))
                            finally:
                                context.close()
                        observe(False)
                        html = (root/'index.html').read_text()
                        needle = '        const result = await response.json();'
                        self.assertEqual(html.count(needle), 1)
                        html = html.replace(needle, "        if (!response.ok) {\n          document.querySelector('#status').textContent = 'Signup unavailable. Try again later.';\n          return;\n        }\n"+needle)
                        (root/'index.html').write_text(html)
                        observe(True)
                        self.assertEqual(blob((root/'server.js').read_bytes()), SOURCE['server.js'])
                    finally:
                        browser.close()
            finally:
                server.terminate()
                try:
                    server.communicate(timeout=5)
                except subprocess.TimeoutExpired:
                    server.kill()
                    server.communicate()


    def test_http_server_and_handler_simulation(self):
        source = Path(os.environ['ADF_ADDY_BROWSER_FIXTURE'])
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name, expected in SOURCE.items():
                data = (source / name).read_bytes()
                self.assertEqual(blob(data), expected)
                (root / name).write_bytes(data)
            server = subprocess.Popen(['node', 'server.js'], cwd=root,
                                      stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            try:
                ready, _, _ = select.select([server.stdout], [], [], 5)
                self.assertTrue(ready and 'listening on '+URL in server.stdout.readline())
                self.assertIsNone(server.poll())
                request = urllib.request.Request(URL+'/api/signup',
                    data=b'{"email":"fixture@example.invalid"}',
                    headers={'Content-Type':'application/json'}, method='POST')
                with self.assertRaises(urllib.error.HTTPError) as caught:
                    urllib.request.urlopen(request, timeout=5)
                with caught.exception as response:
                    self.assertEqual(response.code, 500)
                    self.assertEqual(response.headers.get_content_type(), 'text/html')
                    self.assertIn(b'database unavailable', response.read())
                driver = r"""
const fs = require('node:fs');
const vm = require('node:vm');
const assert = require('node:assert/strict');
const original = fs.readFileSync('index.html', 'utf8').split('<script>')[1].split('</script>')[0];
async function run(script, repaired) {
  let submit, requests = 0;
  const status = {textContent: ''};
  const nodes = {'#signup-form': {addEventListener: (type, fn) => {assert.equal(type, 'submit'); submit = fn;}},
                 '#email': {value: 'fixture@example.invalid'}, '#status': status};
  vm.runInNewContext(script, {document: {querySelector: key => nodes[key]},
    fetch: async (url, options) => {
      assert.equal(url, '/api/signup'); assert.equal(options.method, 'POST'); requests++;
      return new Response('<h1>database unavailable</h1>', {status:500,headers:{'content-type':'text/html'}});
    }}, {timeout: 1000});
  let error;
  try { await submit({preventDefault() {}}); } catch (e) { error = e; }
  assert.equal(requests, 1);
  if (repaired) { assert.equal(error, undefined); assert.equal(status.textContent, 'Signup unavailable. Try again later.'); }
  else { assert.equal(error.name, 'SyntaxError'); assert.equal(status.textContent, ''); }
  console.log(repaired ? 'simulated repair: visible error message' : 'simulated original: SyntaxError, empty status');
}
(async () => {
  await run(original, false);
  const needle = 'const result = await response.json();';
  assert.equal(original.split(needle).length, 2);
  await run(original.replace(needle, "if (!response.ok) { document.querySelector('#status').textContent = 'Signup unavailable. Try again later.'; return; } " + needle), true);
})().catch(e => {console.error(e); process.exitCode = 1;});
"""
                result = subprocess.run(['node', '-e', driver], cwd=root, capture_output=True, text=True, timeout=10)
                self.assertEqual(result.returncode, 0, result.stderr)
                print('actual HTTP: 500 text/html; '+result.stdout.strip())
                for name, expected in SOURCE.items():
                    self.assertEqual(blob((root/name).read_bytes()), expected)
            finally:
                server.terminate()
                try:
                    server.communicate(timeout=5)
                except subprocess.TimeoutExpired:
                    server.kill()
                    server.communicate()


if __name__ == '__main__':
    unittest.main(verbosity=2)
