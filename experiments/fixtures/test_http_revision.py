import http.client
import json
import sqlite3
import threading
import unittest
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, HTTPServer


class RevisionHandler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def reply(self, status, value, revision):
        body = json.dumps({'value': value}).encode()
        self.send_response(status)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(body)))
        self.send_header('ETag', f'"v{revision}"')
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        value, revision = self.server.db.execute('SELECT value, revision FROM state').fetchone()
        self.reply(200, value, revision)

    def do_PUT(self):
        body = self.rfile.read(int(self.headers['Content-Length']))
        wanted = json.loads(body)['value']
        tag = self.headers.get('If-Match')
        db = self.server.db
        with db:
            changed = db.execute('UPDATE state SET value=?, revision=revision+1 '
                                 "WHERE ? = '\"v' || revision || '\"'", (wanted, tag)).rowcount
            value, revision = db.execute('SELECT value, revision FROM state').fetchone()
        self.reply(200 if changed else 428 if tag is None else 412, value, revision)


class RevisionTests(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(':memory:', check_same_thread=False)
        self.addCleanup(self.db.close)
        self.db.executescript("CREATE TABLE state(value TEXT, revision INTEGER); INSERT INTO state VALUES('a',1);")
        self.server = HTTPServer(('127.0.0.1', 0), RevisionHandler)
        self.server.db = self.db
        self.thread = threading.Thread(target=self.server.serve_forever, kwargs={'poll_interval': .01})
        self.thread.start()
        self.addCleanup(self.stop)

    def stop(self):
        self.server.shutdown()
        self.thread.join()
        self.server.server_close()

    def request(self, method='GET', value=None, tag=None):
        conn = http.client.HTTPConnection(*self.server.server_address, timeout=2)
        try:
            headers = {} if tag is None else {'If-Match': tag}
            conn.request(method, '/', body=None if value is None else json.dumps({'value': value}), headers=headers)
            response = conn.getresponse()
            return response.status, response.getheader('ETag'), json.loads(response.read())['value']
        finally:
            conn.close()

    def test_current_tag_applies(self):
        _, tag, _ = self.request()
        self.assertEqual(self.request('PUT', 'b', tag), (200, '"v2"', 'b'))
        self.assertEqual(self.request(), (200, '"v2"', 'b'))

    def test_stale_write_does_not_change_state(self):
        _, tag, _ = self.request()
        self.request('PUT', 'b', tag)
        self.assertEqual(self.request('PUT', 'c', tag), (412, '"v2"', 'b'))
        self.assertEqual(self.request(), (200, '"v2"', 'b'))

    def test_return_to_same_content_does_not_reauthorize(self):
        _, old, original = self.request()
        _, newer, _ = self.request('PUT', 'b', old)
        _, current, restored = self.request('PUT', 'a', newer)
        self.assertEqual(sha256(original.encode()).digest(), sha256(restored.encode()).digest())
        self.assertNotEqual(old, current)
        self.assertEqual(self.request('PUT', 'c', old), (412, current, 'a'))
        self.assertEqual(self.request(), (200, current, 'a'))

    def test_missing_and_weak_tag_rejected(self):
        _, tag, _ = self.request()
        self.assertEqual(self.request('PUT', 'b'), (428, tag, 'a'))
        self.assertEqual(self.request('PUT', 'b', 'W/'+tag), (412, tag, 'a'))
        self.assertEqual(self.request(), (200, tag, 'a'))

    def test_repeated_old_request_reconciles_by_readback(self):
        _, tag, _ = self.request()
        self.assertEqual(self.request('PUT', 'b', tag), (200, '"v2"', 'b'))
        self.assertEqual(self.request('PUT', 'b', tag), (412, '"v2"', 'b'))
        self.assertEqual(self.request(), (200, '"v2"', 'b'))
