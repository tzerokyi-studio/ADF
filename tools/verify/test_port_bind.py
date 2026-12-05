import itertools
import socket
import unittest
from port_bind import assess


class BindTests(unittest.TestCase):
    def test_wildcard_collision(self):
        self.assertEqual(assess([['a','tcp','0.0.0.0',1455], ['b','tcp','127.0.0.1',1455]], complete=True),
                         {'status': 'FAIL', 'conflicts': [['a','b']]})

    def test_separate_dimensions(self):
        self.assertEqual(assess([['a','tcp','127.0.0.1',1455], ['b','udp','127.0.0.1',1455],
                                 ['c','tcp','127.0.0.2',1455], ['d','tcp','0.0.0.0',1456]], complete=True)['status'], 'PASS')

    def test_unknown(self):
        for row in (['a','tcp','::',1], ['a','tcp','127.0.0.1',0], ['a','sctp','127.0.0.1',1],
                    ['a','tcp','224.0.0.1',1], ['a','tcp','127.0.0.1',True]):
            self.assertEqual(assess([row], complete=True)['status'], 'UNKNOWN')
        self.assertEqual(assess([], complete=False)['status'], 'UNKNOWN')
        row = ['a','tcp','127.0.0.1',1]
        self.assertEqual(assess([row,row], complete=True)['status'], 'UNKNOWN')

    def test_finite_oracle(self):
        addresses = {'0.0.0.0': {1,2}, '127.0.0.1': {1}, '127.0.0.2': {2}}
        options = list(itertools.product(('tcp','udp'), addresses, (1455,1456)))
        for a,b in itertools.product(options, repeat=2):
            want = a[0] == b[0] and a[2] == b[2] and bool(addresses[a[1]] & addresses[b[1]])
            self.assertEqual(assess([['a',*a],['b',*b]], complete=True)['status'] == 'FAIL', want)

    def test_real_socket_bind(self):
        for first, second in [('0.0.0.0','127.0.0.1'), ('127.0.0.1','0.0.0.0'),
                              ('127.0.0.1','127.0.0.1'), ('127.0.0.1','127.0.0.2')]:
            with socket.socket() as a, socket.socket() as b:
                a.bind((first,0))
                a.listen(1)
                port = a.getsockname()[1]
                result = assess([['a','tcp',first,port],['b','tcp',second,port]], complete=True)
                try:
                    b.bind((second,port))
                except OSError as exc:
                    import errno
                    self.assertEqual(exc.errno, errno.EADDRINUSE)
                    self.assertEqual(result['status'], 'FAIL')
                else:
                    self.assertEqual(result['status'], 'PASS')


if __name__ == '__main__':
    unittest.main()
