import http.client
import json
from http.server import BaseHTTPRequestHandler, HTTPServer
import subprocess
import sys
import tempfile
from pathlib import Path
import unittest


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path not in ('/health', '/ready'):
            self.send_error(404)
            return
        ready = self.server.ready_file.exists()
        status = 200 if self.path == '/health' or ready else 503
        body = json.dumps({'instance': self.server.instance}).encode()
        self.send_response(status)
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


def serve(port, instance, ready_file):
    server = HTTPServer(('127.0.0.1', port), Handler)
    server.instance = instance
    server.ready_file = Path(ready_file)
    print(server.server_port, flush=True)
    server.serve_forever()


class RuntimeIdentityProbe(unittest.TestCase):
    def start(self, port, instance, ready_file):
        proc = subprocess.Popen([sys.executable, __file__, '--serve', str(port),
                                 instance, str(ready_file)], stdout=subprocess.PIPE,
                                text=True)
        self.addCleanup(proc.stdout.close)
        self.addCleanup(self.stop, proc)
        return proc, int(proc.stdout.readline())

    @staticmethod
    def stop(proc):
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=5)

    def get(self, port, path):
        conn = http.client.HTTPConnection('127.0.0.1', port, timeout=3)
        try:
            conn.request('GET', path)
            response = conn.getresponse()
            return response.status, json.loads(response.read())['instance']
        finally:
            conn.close()

    def test_replacement_is_not_ready_merely_because_alive(self):
        with tempfile.TemporaryDirectory() as tmp:
            ready = Path(tmp) / 'ready'
            ready.touch()
            old, port = self.start(0, 'old', ready)
            self.assertEqual(self.get(port, '/ready'), (200, 'old'))
            self.stop(old)
            ready.unlink()
            new, same_port = self.start(port, 'new', ready)
            self.assertEqual(same_port, port)
            self.assertEqual(self.get(port, '/health'), (200, 'new'))
            self.assertEqual(self.get(port, '/ready'), (503, 'new'))
            ready.touch()
            self.assertEqual(self.get(port, '/ready'), (200, 'new'))
            self.stop(new)


if __name__ == '__main__':
    if len(sys.argv) > 1 and sys.argv[1] == '--serve':
        serve(int(sys.argv[2]), sys.argv[3], sys.argv[4])
    else:
        unittest.main(verbosity=2)
