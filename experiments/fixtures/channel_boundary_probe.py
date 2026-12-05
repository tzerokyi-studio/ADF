import unittest


def admit(event, policy):
    target = event['target']
    rule = policy.get(target)
    if not rule or not rule['read']:
        return False, False
    participate = event['addressed'] and rule['participate']
    return participate, participate and rule['send']


def deliver(event, policy, destination, final_text, emit):
    _, send = admit(event, policy)
    if not send or destination != event['target']:
        return False
    if 'INTERNAL_ONLY' in final_text and not policy[destination]['internal']:
        return False
    emit(destination, final_text)
    return True


class ChannelBoundaryProbe(unittest.TestCase):
    def test_distinct_permissions_and_final_payload(self):
        target = ('platform', 'workspace', 'channel-1')
        other = ('platform', 'workspace', 'channel-2')
        policy = {target: dict(read=True, participate=True, send=True, internal=False)}
        event = dict(target=target, addressed=False)
        sent = []
        emit = lambda dest, text: sent.append((dest, text))
        self.assertFalse(deliver(event, policy, target, 'answer', emit))
        event['addressed'] = True
        policy[target]['send'] = False
        self.assertEqual(admit(event, policy), (True, False))
        self.assertFalse(deliver(event, policy, target, 'answer', emit))
        policy[target]['send'] = True
        self.assertFalse(deliver(event, policy, other, 'answer', emit))
        self.assertFalse(deliver(event, policy, target, 'error INTERNAL_ONLY', emit))
        self.assertEqual(sent, [])
        self.assertTrue(deliver(event, policy, target, 'answer', emit))
        self.assertEqual(sent, [(target, 'answer')])


if __name__ == '__main__':
    unittest.main(verbosity=2)
