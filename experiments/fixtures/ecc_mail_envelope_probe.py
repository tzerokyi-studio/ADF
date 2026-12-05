"""Synthetic loopback SMTP envelope versus wire-header counterexamples."""
import email.policy
import smtplib
import socketserver
import threading
import unittest
from email.message import EmailMessage
from email.parser import BytesParser


class Sink(socketserver.StreamRequestHandler):
    def handle(self):
        self.wfile.write(b'220 localhost fixture\r\n')
        sender, recipients = None, []
        while line := self.rfile.readline(65537):
            command = line.decode('ascii').rstrip('\r\n')
            upper = command.upper()
            if upper.startswith(('EHLO ', 'HELO ')):
                response = b'250 localhost\r\n'
            elif upper.startswith('MAIL FROM:'):
                sender, recipients = command[10:], []
                response = b'250 OK\r\n'
            elif upper.startswith('RCPT TO:'):
                recipient = command[8:]
                if recipient == '<reject@example.invalid>':
                    response = b'550 rejected by fixture\r\n'
                else:
                    recipients.append(recipient)
                    response = b'250 OK\r\n'
            elif upper == 'DATA':
                self.wfile.write(b'354 end with dot\r\n')
                parts = []
                while True:
                    part = self.rfile.readline(65537)
                    if not part:
                        return
                    if part == b'.\r\n':
                        break
                    parts.append(part[1:] if part.startswith(b'..') else part)
                self.server.accepted.append((sender, tuple(recipients), b''.join(parts)))
                response = b'250 queued by fixture\r\n'
            elif upper == 'QUIT':
                self.wfile.write(b'221 bye\r\n')
                return
            else:
                response = b'500 unsupported fixture command\r\n'
            self.wfile.write(response)


class EnvelopeTests(unittest.TestCase):
    def setUp(self):
        self.server = socketserver.TCPServer(('127.0.0.1', 0), Sink)
        self.server.accepted = []
        thread = threading.Thread(target=self.server.serve_forever, kwargs={'poll_interval': 0.01}, daemon=True)
        thread.start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(thread.join, 2)
        self.addCleanup(self.server.shutdown)

    def message(self):
        msg = EmailMessage(policy=email.policy.SMTP)
        msg['From'] = 'sender@example.invalid'
        msg['To'] = 'visible@example.invalid'
        msg['Subject'] = 'Synthetic fixture'
        msg.set_content('No external delivery.')
        return msg

    def send(self, msg, **kwargs):
        with smtplib.SMTP('127.0.0.1', self.server.server_address[1], timeout=2) as client:
            refused = client.send_message(msg, **kwargs)
        self.assertEqual(len(self.server.accepted), 1)
        sender, recipients, raw = self.server.accepted[0]
        return refused, sender, recipients, BytesParser(policy=email.policy.default).parsebytes(raw)

    def test_bcc_removed_from_wire_not_envelope(self):
        msg = self.message()
        msg['Bcc'] = 'blind@example.invalid'
        refused, sender, recipients, wire = self.send(msg)
        self.assertEqual(refused, {})
        self.assertEqual(sender, '<sender@example.invalid>')
        self.assertEqual(set(recipients), {'<visible@example.invalid>', '<blind@example.invalid>'})
        self.assertIsNone(wire['Bcc'])

    def test_explicit_envelope_can_differ_from_headers(self):
        refused, sender, recipients, wire = self.send(self.message(), from_addr='other@example.invalid', to_addrs=['different@example.invalid'])
        self.assertEqual(refused, {})
        self.assertEqual(sender, '<other@example.invalid>')
        self.assertEqual(recipients, ('<different@example.invalid>',))
        self.assertEqual(str(wire['From']), 'sender@example.invalid')
        self.assertEqual(str(wire['To']), 'visible@example.invalid')

    def test_partial_recipient_refusal_is_not_total_failure(self):
        refused, _, recipients, wire = self.send(self.message(), to_addrs=['visible@example.invalid', 'reject@example.invalid'])
        self.assertEqual(set(refused), {'reject@example.invalid'})
        self.assertEqual(refused['reject@example.invalid'][0], 550)
        self.assertEqual(recipients, ('<visible@example.invalid>',))
        self.assertEqual(str(wire['To']), 'visible@example.invalid')


if __name__ == '__main__':
    unittest.main()
