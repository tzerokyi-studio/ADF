"""Scoped, offline forecast selection and periodic replenishment composition."""
import math
from planning import nonnegative, safety_stock, order_up_to


def _forecast(history, horizon, window, model):
    rate = (history[-1] if model == 'last' else
            math.fsum(history[-window:]) / window)
    return nonnegative(rate * horizon)


def _score(history, start, end, horizon, window, model):
    errors, actuals = [], []
    for origin in range(start, end, horizon):
        actual = math.fsum(history[origin:origin + horizon])
        errors.append(_forecast(history[:origin], horizon, window, model) - actual)
        actuals.append(actual)
    total = math.fsum(actuals)
    absolute = math.fsum(map(abs, errors))
    return {'absolute_error': absolute, 'signed_error': math.fsum(errors),
            'wape': absolute / total if total else None,
            'periods': len(actuals)}


def replenishment_trial(demand, *, window, validation_end, lead, review,
                        z, sd, on_hand, on_order, outstanding, pack):
    """Choose last-observation or trailing mean on validation; audit on holdout.

    Demand is complete uncensored period demand, not sales with stockouts.
    Caller establishes stationary independent safety-stock assumptions, disjoint
    outstanding commitments and reliable incoming stock. No order is placed.
    Both evaluation slices must comprise whole nonoverlapping protection periods.
    """
    if any(type(x) is not int or x < 0 for x in
           (window, validation_end, lead, review)):
        raise ValueError('expected nonnegative integer periods')
    demand = tuple(map(nonnegative, demand))
    horizon = lead + review
    if (not window or not horizon or not window < validation_end < len(demand)
            or (validation_end - window) % horizon
            or (len(demand) - validation_end) % horizon):
        raise ValueError('need full validation and holdout periods after warmup')
    buffer = safety_stock(z, sd, lead, review)
    order_up_to(on_hand, on_order, outstanding, 0, pack)
    models = ('last', 'mean')
    validation = {m: _score(demand, window, validation_end, horizon, window, m)
                  for m in models}
    holdout = {m: _score(demand, validation_end, len(demand), horizon, window, m)
               for m in models}
    selected = (min(models, key=lambda m: validation[m]['wape'])
                if validation['last']['wape'] is not None else None)
    result = {'validation': validation, 'holdout': holdout, 'selected': selected,
              'candidate': None, 'reason': None}
    if selected is None or holdout['last']['wape'] is None:
        result['reason'] = 'undefined_wape'
        return result
    if holdout[selected]['absolute_error'] > holdout['last']['absolute_error']:
        result['reason'] = 'holdout_regression'
        return result
    predicted = _forecast(demand, horizon, window, selected)
    target = nonnegative(predicted + buffer)
    result['candidate'] = {'forecast': predicted, 'safety_stock': buffer,
                           'target': target, 'quantity': order_up_to(
                               on_hand, on_order, outstanding, target, pack)}
    return result
