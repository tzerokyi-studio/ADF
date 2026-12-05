"""Bounded dependency-path multiplicity over an already observed DAG."""
from graphlib import TopologicalSorter, CycleError


def count_paths(graph, start, goal, *, complete, excluded=(), limit=1000000):
    """Count edge-distinct paths, saturating above limit; no enumeration."""
    if type(complete) is not bool or type(limit) is not int or not 1<=limit<=10**12:
        raise ValueError('explicit completeness and bounded count required')
    if not isinstance(graph,dict) or len(graph)>10000:
        raise ValueError('bounded adjacency required')
    def name(x):
        return type(x) is str and 0<len(x)<=4096 and '\0' not in x
    if not name(start) or not name(goal) or not isinstance(excluded,(list,tuple)):
        raise ValueError('invalid endpoints or exclusions')
    if not all(name(x) for x in excluded):
        raise ValueError('invalid exclusion')
    if not complete:
        return dict(state='UNKNOWN',count=None)
    edges=0
    for node,links in graph.items():
        if not name(node) or not isinstance(links,(list,tuple)) or not all(name(x) for x in links):
            raise ValueError('invalid adjacency')
        edges+=len(links)
        if edges>100000:
            raise ValueError('edge budget')
        if any(x not in graph for x in links):
            return dict(state='UNKNOWN',count=None)
    if start not in graph or goal not in graph:
        return dict(state='UNKNOWN',count=None)
    try:
        order=TopologicalSorter(graph).static_order()
        counts={}
        omitted=set(excluded)
        for node in order:
            counts[node]=0 if node in omitted else 1 if node==goal else min(limit+1,sum(counts[x] for x in graph[node]))
    except CycleError:
        return dict(state='UNKNOWN',count=None)
    value=counts[start]
    return dict(state='ABOVE_LIMIT' if value>limit else 'EXACT',count=value if value<=limit else None,
                lower_bound=min(value,limit+1))


def _checked_order(graph, complete):
    if type(complete) is not bool or not isinstance(graph,dict) or len(graph)>10000:
        raise ValueError('bounded adjacency and coverage required')
    def name(x):
        return type(x) is str and 0<len(x)<=4096 and '\0' not in x
    edges=0
    for node,links in graph.items():
        if not name(node) or not isinstance(links,(list,tuple)) or not all(name(x) for x in links):
            raise ValueError('invalid adjacency')
        edges+=len(links)
        if edges>100000:
            raise ValueError('edge budget')
        if any(x not in graph for x in links):
            return None
    if not complete:
        return None
    try:
        return list(TopologicalSorter(graph).static_order())
    except CycleError:
        return None


def inherited_priorities(graph, requested, *, complete):
    """Propagate the maximum requested priority to all prerequisites."""
    order=_checked_order(graph,complete)
    if not isinstance(requested,dict) or any(
            k not in graph or type(v) is not int or not 0<=v<=10**12
            for k,v in requested.items()):
        raise ValueError('invalid priority observations')
    if order is None:
        return dict(state='UNKNOWN',priorities=None)
    priorities={k:requested.get(k,0) for k in graph}
    for node in reversed(order):
        for prerequisite in graph[node]:
            priorities[prerequisite]=max(priorities[prerequisite],priorities[node])
    return dict(state='OBSERVED',priorities=dict(sorted(priorities.items())))


def closure_cut(graph, roots, verified, *, complete):
    """Plan a reachable-object cut with independently verified complete closures.

    verified is a set of identities whose entire required descendant closure is
    already verified at the receiver, not merely present headers.
    """
    order=_checked_order(graph,complete)
    if not isinstance(roots,(list,tuple)) or not isinstance(verified,(list,tuple)):
        raise ValueError('explicit roots and verified closure identities required')
    if any(type(k) is not str or k not in graph for k in (*roots,*verified)):
        raise ValueError('unknown root or cut identity')
    if order is None:
        return dict(state='UNKNOWN',required=None,cuts=None)
    covered=set()
    stack=list(verified)
    while stack:
        node=stack.pop()
        if node in covered:
            continue
        covered.add(node)
        stack.extend(graph[node])
    visited=set()
    required=set()
    cuts=set()
    stack=list(roots)
    while stack:
        node=stack.pop()
        if node in visited:
            continue
        visited.add(node)
        if node in covered:
            cuts.add(node)
            continue
        required.add(node)
        stack.extend(graph[node])
    return dict(state='OBSERVED',required=[k for k in order if k in required],
                cuts=sorted(cuts))
