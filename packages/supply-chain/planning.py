"""Offline arithmetic for scoped inventory and single-resource scheduling."""
import math


def nonnegative(x):
    if type(x) not in (int, float) or not math.isfinite(x) or x < 0:
        raise ValueError('expected finite nonnegative number')
    return x


def safety_stock(z, sd, lead, review=0):
    """Fixed lead/review periods; independent stationary period demand."""
    z, sd, lead, review = map(nonnegative, (z, sd, lead, review))
    return nonnegative(z * sd * math.sqrt(lead + review))


def order_up_to(on_hand, on_order, outstanding, target, pack):
    """Outstanding is a disjoint aggregate of commitments and backorders."""
    on_hand, on_order, outstanding, target, pack = map(nonnegative, (on_hand, on_order, outstanding, target, pack))
    if type(pack) is not int or pack == 0:
        raise ValueError('pack must be a positive integer')
    return math.ceil(max(0, target - (on_hand + on_order - outstanding)) / pack) * pack


def schedule(sequence, jobs, setup, initial):
    """One continuous resource; ready jobs (family, duration, due minute)."""
    if len(sequence) != len(jobs) or set(sequence) != set(jobs):
        raise ValueError('jobs must appear exactly once')
    now = cost = 0
    finish = {}
    for job in sequence:
        family, duration, due = jobs[job]
        edge = (initial, family)
        if edge not in setup or setup[edge] is None:
            raise ValueError('missing or forbidden setup')
        delay = nonnegative(setup[edge])
        duration, due = map(nonnegative, (duration, due))
        if duration == 0:
            raise ValueError('zero duration')
        now = nonnegative(now + delay + duration)
        cost = nonnegative(cost + delay)
        if now > due:
            raise ValueError('due date missed')
        finish[job] = now
        initial = family
    return finish, cost


def improve_adjacent(sequence, jobs, setup, initial, frozen=0):
    """One bounded adjacent-swap pass over a feasible baseline."""
    if type(frozen) is not int or not 0 <= frozen <= len(sequence):
        raise ValueError('invalid frozen prefix')
    best = list(sequence)
    _, cost = schedule(best, jobs, setup, initial)
    for i in range(frozen, len(best) - 1):
        trial = best.copy()
        trial[i], trial[i + 1] = trial[i + 1], trial[i]
        try:
            _, candidate = schedule(trial, jobs, setup, initial)
        except ValueError:
            continue
        if candidate < cost:
            best, cost = trial, candidate
    return best, cost
