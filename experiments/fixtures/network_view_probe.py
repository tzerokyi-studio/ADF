import http.client
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        allowed = self.client_address[0] == '127.0.0.1' and self.path == '/work'
        self.send_response(200 if allowed else 403)
        self.end_headers()
        self.wfile.write(b'allowed' if allowed else b'denied')

    def log_message(self, *_args):
        pass


class NetworkViewProbe(unittest.TestCase):
    def test_same_endpoint_different_client_and_action(self):
        with HTTPServer(('127.0.0.1', 0), Handler) as server:
            worker = threading.Thread(target=server.serve_forever)
            worker.start()
            try:
                for source, path, expected in (
                    ('127.0.0.1', '/work', 200),
                    ('127.0.0.2', '/work', 403),
                    ('127.0.0.1', '/admin', 403),
                ):
                    with self.subTest(source=source, path=path):
                        conn = http.client.HTTPConnection(
                            *server.server_address, timeout=2,
                            source_address=(source, 0),
                        )
                        try:
                            conn.connect()
                            self.assertIsNotNone(conn.sock)
                            conn.request('GET', path)
                            response = conn.getresponse()
                            self.assertEqual(response.status, expected)
                            response.read()
                        finally:
                            conn.close()
            finally:
                server.shutdown()
                worker.join()


if __name__ == '__main__':
    unittest.main(verbosity=2)
