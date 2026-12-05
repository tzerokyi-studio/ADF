"""Disposable HTTP boundary fixture; no external service or schema generator."""
import http.client
import json
import subprocess
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from jsonschema import Draft202012Validator


ID = '9007199254740993'
BASE = {'type': 'object', 'required': ['id', 'status', 'reason'],
        'properties': {'id': {'type': 'string'},
                       'status': {'enum': ['pending', 'paid']},
                       'reason': {'type': ['string', 'null']}}}
V2 = {**BASE, 'properties': {**BASE['properties'],
                           'status': {'enum': ['pending', 'paid', 'refunded']},
                           'note': {'type': 'string'}}}
CLOSED = {**BASE, 'additionalProperties': False}
ERROR = {'type': 'object', 'required': ['error'],
         'properties': {'error': {'type': 'object', 'required': ['code'],
                                  'properties': {'code': {'const': 'not_found'}}}}}


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        item = {'id': ID, 'status': 'paid', 'reason': None}
        status = 200
        if self.path == '/numeric':
            item['id'] = int(ID)
        elif self.path == '/missing':
            del item['reason']
        elif self.path == '/additive':
            item['note'] = 'new'
        elif self.path == '/enum':
            item['status'] = 'refunded'
        elif self.path in ('/error', '/wrong-status'):
            item = {'error': {'code': 'not_found'}}
            status = 404 if self.path == '/error' else 200
        elif self.path == '/empty':
            item = []
        raw = json.dumps(item).encode()
        self.send_response(status)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)


class ContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        for schema in (BASE, V2, CLOSED, ERROR):
            Draft202012Validator.check_schema(schema)
        cls.server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()
        cls.server.server_close()
        cls.thread.join(timeout=5)

    def read(self, path):
        conn = http.client.HTTPConnection('127.0.0.1', self.server.server_port, timeout=5)
        try:
            conn.request('GET', path)
            res = conn.getresponse()
            return res.status, res.read()
        finally:
            conn.close()

    def valid(self, path, schema):
        status, raw = self.read(path)
        self.assertEqual(status, 200)
        return Draft202012Validator(schema).is_valid(json.loads(raw))

    def test_nullable_is_not_optional(self):
        self.assertTrue(self.valid('/ok', BASE))
        self.assertFalse(self.valid('/missing', BASE))

    def test_directional_compatibility_is_not_schema_validity(self):
        self.assertTrue(self.valid('/additive', BASE))
        self.assertFalse(self.valid('/additive', CLOSED))
        self.assertTrue(self.valid('/enum', V2))
        self.assertFalse(self.valid('/enum', BASE))
        self.assertTrue(self.valid('/ok', V2))

    def test_actual_js_parse_loses_numeric_identity(self):
        for path, expected, valid in [('/ok', ID, True), ('/numeric', '9007199254740992', False)]:
            status, raw = self.read(path)
            self.assertEqual(status, 200)
            self.assertEqual(Draft202012Validator(BASE).is_valid(json.loads(raw)), valid)
            result = subprocess.check_output(['node', '-e',
                "process.stdout.write(String(JSON.parse(require('fs').readFileSync(0,'utf8')).id))"],
                input=raw, timeout=5).decode()
            self.assertEqual(result, expected)

    def test_status_selects_response_contract(self):
        schemas = {200: BASE, 404: ERROR}
        for path, expected in [('/ok', True), ('/error', True), ('/wrong-status', False), ('/empty', False)]:
            status, raw = self.read(path)
            self.assertEqual(Draft202012Validator(schemas[status]).is_valid(json.loads(raw)), expected)


if __name__ == '__main__':
    unittest.main()
