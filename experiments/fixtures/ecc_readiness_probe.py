"""Synthetic HTTP service: liveness, readiness and work admission differ."""
import http.client
import sqlite3
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        state = self.server.state
        if self.path == '/live':
            status = 200
        elif self.path in ('/ready', '/work'):
            try:
                state['db'].execute('SELECT value FROM required_schema').fetchone()
                status = 200 if not state['draining'] else 503
            except sqlite3.Error:
                status = 503
            if self.path == '/work' and status == 200:
                state['accepted'] += 1
        else:
            status = 404
        self.send_response(status)
        self.send_header('Content-Length', '0')
        self.end_headers()


class ReadinessTests(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(':memory:', check_same_thread=False)
        self.addCleanup(self.db.close)
        self.server = HTTPServer(('127.0.0.1', 0), Handler)
        self.server.state = {'db': self.db, 'draining': False, 'accepted': 0}
        self.thread = threading.Thread(target=self.server.serve_forever, kwargs={'poll_interval': 0.01})
        self.thread.start()
        self.addCleanup(self.stop)

    def stop(self):
        self.server.shutdown()
        self.thread.join()
        self.server.server_close()

    def request(self, path):
        conn = http.client.HTTPConnection(*self.server.server_address, timeout=2)
        try:
            conn.request('GET', path)
            response = conn.getresponse()
            response.read()
            return response.status
        finally:
            conn.close()

    def prepare(self):
        self.db.execute('CREATE TABLE required_schema(value TEXT)')
        self.db.execute("INSERT INTO required_schema VALUES ('ready')")
        self.db.commit()

    def observe(self):
        return tuple(self.request(path) for path in ('/live', '/ready', '/work'))

    def test_live_before_schema_ready(self):
        self.assertEqual(self.db.execute('SELECT 1').fetchone(), (1,))
        self.assertEqual(self.observe(), (200, 503, 503))
        self.assertEqual(self.server.state['accepted'], 0)
        self.prepare()
        self.assertEqual(self.observe(), (200, 200, 200))
        self.assertEqual(self.server.state['accepted'], 1)

    def test_dependency_loss_and_recovery(self):
        self.prepare()
        self.assertEqual(self.observe(), (200, 200, 200))
        self.db.execute('DROP TABLE required_schema')
        self.db.commit()
        self.assertEqual(self.observe(), (200, 503, 503))
        self.prepare()
        self.assertEqual(self.observe(), (200, 200, 200))
        self.assertEqual(self.server.state['accepted'], 2)

    def test_drain_refuses_new_work(self):
        self.prepare()
        self.assertEqual(self.observe(), (200, 200, 200))
        self.server.state['draining'] = True
        self.assertEqual(self.observe(), (200, 503, 503))
        self.assertEqual(self.server.state['accepted'], 1)


if __name__ == '__main__':
    unittest.main()
