"""Actual CPU PyTorch reduction counterexamples; no model training workload claim."""
import unittest
import torch
import torch.nn.functional as F


class ReductionTests(unittest.TestCase):
    def test_unequal_batch_mean(self):
        pred = torch.tensor([0., 0., 0., 4.], dtype=torch.float64)
        target = torch.zeros_like(pred)
        batches = [(pred[:3], target[:3]), (pred[3:], target[3:])]
        means = [F.mse_loss(p, y).item() for p, y in batches]
        self.assertEqual(sum(means) / len(means), 8.)
        self.assertEqual(F.mse_loss(pred, target).item(), 4.)
        self.assertEqual(sum(F.mse_loss(p, y, reduction='sum').item() for p, y in batches) / pred.numel(), 4.)

    def test_masked_weighted_denominator(self):
        logits = torch.tensor([[2., 0.], [0., 1.], [1., 0.], [0., 0.]], dtype=torch.float64)
        labels = torch.tensor([0, 1, -100, 1])
        weights = torch.tensor([1., 3.], dtype=torch.float64)
        parts = [(logits[:3], labels[:3]), (logits[3:], labels[3:])]
        direct = F.cross_entropy(logits, labels, weight=weights)
        summed = sum(F.cross_entropy(x, y, weight=weights, reduction='sum') for x, y in parts)
        denominator = weights[labels[labels != -100]].sum()
        self.assertEqual(denominator.item(), 7.)
        self.assertAlmostEqual((summed / denominator).item(), direct.item(), places=12)
        self.assertNotAlmostEqual((summed / labels.numel()).item(), direct.item(), places=6)
        self.assertNotAlmostEqual((summed / (labels != -100).sum()).item(), direct.item(), places=6)

    def test_all_ignored_batch(self):
        logits = torch.zeros((2, 2), dtype=torch.float64)
        labels = torch.tensor([-100, -100])
        self.assertTrue(torch.isnan(F.cross_entropy(logits, labels)).item())
        self.assertEqual(F.cross_entropy(logits, labels, reduction='sum').item(), 0.)
        self.assertEqual((labels != -100).sum().item(), 0)

    def test_unequal_microbatch_gradient(self):
        data = torch.tensor([1., 2., 3., 4.], dtype=torch.float64)
        target = torch.zeros_like(data)
        def gradient(mode):
            w = torch.tensor(1., dtype=torch.float64, requires_grad=True)
            if mode == 'full':
                F.mse_loss(w * data, target).backward()
            else:
                for x, y in ((data[:3], target[:3]), (data[3:], target[3:])):
                    if mode == 'naive':
                        loss = F.mse_loss(w * x, y) / 2
                    else:
                        loss = F.mse_loss(w * x, y, reduction='sum') / data.numel()
                    loss.backward()
            return w.grad.item()
        self.assertEqual(gradient('full'), 15.)
        self.assertAlmostEqual(gradient('naive'), 62. / 3., places=12)
        self.assertEqual(gradient('weighted'), gradient('full'))


if __name__ == '__main__':
    torch.set_num_threads(1)
    print('PyTorch', torch.__version__, 'CPU')
    unittest.main()
