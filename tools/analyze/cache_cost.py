"""Exact normalized prompt-cache cost counterfactual; no provider calls."""
from fractions import Fraction


def amount(x):
    if type(x) not in (int, Fraction) or x < 0:
        raise ValueError('nonnegative exact integer or Fraction required')
    return Fraction(x)


def count(x):
    if type(x) is not int or x < 0:
        raise ValueError('nonnegative integer token count required')
    return x


def cache_cost(*, total_input, ordinary, written, read, output,
               storage_token_hours, input_rate, write_rate, read_rate,
               output_rate, storage_rate):
    """Rates in one currency per million applicable units."""
    total, plain, writes, reads, out = map(count, (total_input, ordinary, written, read, output))
    if total != plain + writes + reads:
        raise ValueError('input categories do not reconcile')
    hours = amount(storage_token_hours)
    ip, wp, rp, op, sp = map(amount, (input_rate, write_rate, read_rate, output_rate, storage_rate))
    output_cost = out * op / 1_000_000
    storage_cost = hours * sp / 1_000_000
    baseline = total * ip / 1_000_000 + output_cost
    actual = (plain * ip + writes * wp + reads * rp) / 1_000_000 + output_cost + storage_cost
    return dict(baseline=baseline, actual=actual, savings=baseline-actual,
                output_cost=output_cost, storage_cost=storage_cost,
                read_token_share=Fraction(reads, total) if total else None)
