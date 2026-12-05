"""Single-provider loss feasibility using an existing maximum-flow provider."""


def assess(demand, capacity, eligible):
    """Integer divisible units, pooled carrier capacity, explicit lane eligibility.

    No correlated failures, per-lane carrier limits, costs or dispatch.
    All inputs must be independently established for the same horizon.
    """
    def name(x):
        return isinstance(x, str) and bool(x)

    def quantities(x):
        return isinstance(x, dict) and bool(x) and len(x) <= 64 and all(
            name(k) and type(v) is int and 0 <= v <= 10**12 for k, v in x.items())

    unknown = {'verdict': 'UNKNOWN', 'scenarios': []}
    if (not quantities(demand) or not quantities(capacity)
            or not isinstance(eligible, dict) or eligible.keys() != demand.keys()
            or not sum(demand.values())):
        return unknown
    for options in eligible.values():
        if (not isinstance(options, (list, tuple)) or not all(name(x) for x in options)
                or len(set(options)) != len(options) or not set(options) <= capacity.keys()):
            return unknown
    try:
        import networkx as nx
    except ImportError:
        return unknown
    total = sum(demand.values())
    scenarios = []
    for lost in [None, *sorted(capacity)]:
        graph = nx.DiGraph()
        source, sink = ('source',), ('sink',)
        graph.add_nodes_from([source, sink])
        for lane, units in sorted(demand.items()):
            graph.add_edge(source, ('lane', lane), capacity=units)
            for carrier in sorted(eligible[lane]):
                if carrier != lost:
                    graph.add_edge(('lane', lane), ('carrier', carrier), capacity=units)
        for carrier, units in sorted(capacity.items()):
            if carrier != lost:
                graph.add_edge(('carrier', carrier), sink, capacity=units)
        value, flow = nx.maximum_flow(graph, source, sink)
        assignment = {lane: {c: flow[('lane', lane)].get(('carrier', c), 0)
                             for c in sorted(eligible[lane]) if c != lost}
                      for lane in sorted(demand)}
        scenarios.append({'lost': lost, 'unserved': total - value, 'assignment': assignment})
    return {'verdict': 'FAIL' if any(s['unserved'] for s in scenarios) else 'PASS',
            'scenarios': scenarios, 'provider': nx.__version__}
