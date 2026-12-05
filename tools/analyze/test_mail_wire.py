from email.message import EmailMessage
from email import policy
from hashlib import sha256
import unittest
from mail_wire import observe_mail


class MailWireTests(unittest.TestCase):
    def make(self, attachment=b'original', bcc=False):
        msg = EmailMessage(policy=policy.SMTP)
        msg['From'] = 'Sender <sender@example.test>'
        msg['To'] = 'recipient@example.test'
        msg['Subject'] = 'Synthetic 확인'
        if bcc:
            msg['Bcc'] = 'hidden@example.test'
        msg.set_content('Plain body')
        msg.add_alternative('<p>HTML body</p>', subtype='html')
        msg.add_attachment(attachment, maintype='application', subtype='octet-stream', filename='sample.bin')
        return msg.as_bytes()

    def test_serialized_alternatives_and_attachment(self):
        raw = self.make()
        r = observe_mail(raw)
        self.assertEqual(r['wire_sha256'], sha256(raw).hexdigest())
        self.assertEqual(r['headers']['Subject'], 'Synthetic 확인')
        self.assertEqual(r['headers']['To'], ['recipient@example.test'])
        self.assertEqual([p['content_type'] for p in r['parts']], ['text/plain','text/html','application/octet-stream'])
        self.assertEqual(r['parts'][-1]['filename'], 'sample.bin')
        self.assertEqual(r['parts'][-1]['sha256'], sha256(b'original').hexdigest())
        changed = observe_mail(self.make(b'changed!'))
        self.assertEqual(r['parts'][-1]['size'], changed['parts'][-1]['size'])
        self.assertNotEqual(r['parts'][-1]['sha256'], changed['parts'][-1]['sha256'])

    def test_bcc_header_is_not_envelope(self):
        r = observe_mail(self.make(bcc=True))
        self.assertTrue(r['bcc_header_present'])
        self.assertEqual(r['headers']['Bcc'], ['hidden@example.test'])
        raw = self.make()
        self.assertFalse(observe_mail(raw)['bcc_header_present'])
        self.assertNotIn('envelope_recipients', observe_mail(raw))

    def test_reject_duplicate_and_unsupported(self):
        with self.assertRaises(ValueError):
            observe_mail(b'To: a@example.test\r\nTo: b@example.test\r\n\r\nhello')
        with self.assertRaises(ValueError):
            observe_mail(b'Content-Type: message/rfc822\r\n\r\nFrom: a@example.test\r\n\r\nhello')
        with self.assertRaises(ValueError):
            observe_mail(b'Content-Transfer-Encoding: base64\r\n\r\n!!!!')

    def test_transfer_encoding_decodes_same_bytes(self):
        a = observe_mail(b'Content-Type: text/plain\r\n\r\nhello')
        b = observe_mail(b'Content-Type: text/plain\r\nContent-Transfer-Encoding: base64\r\n\r\naGVsbG8=')
        self.assertNotEqual(a['wire_sha256'], b['wire_sha256'])
        self.assertEqual(a['parts'], b['parts'])


if __name__ == '__main__':
    unittest.main()
