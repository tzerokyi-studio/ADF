"""Check partition isolation under explicitly supplied must-link evidence."""


def assess(assignments, links, *, complete):
    """Assignments: (sample ID, partition ID); links: pairs of node IDs.

    Links assert that both ends must stay in the same partition. Intermediate
    nodes need not be assigned samples. Caller establishes lineage and scope.
    """
    unknown = {'verdict': 'UNKNOWN', 'conflicts': []}
    if (type(complete) is not bool or not isinstance(assignments, (list, tuple))
            or not assignments or not isinstance(links, (list, tuple))):
        return unknown
    def pair(row):
        return (isinstance(row, (list, tuple)) and len(row) == 2
                and all(type(x) is str and x for x in row))
    if not all(pair(r) for r in assignments) or not all(pair(r) for r in links):
        return unknown
    try:
        import networkx as nx
    except ImportError:
        return unknown
    graph = nx.Graph()
    graph.add_nodes_from(sample for sample, _ in assignments)
    graph.add_edges_from(links)
    by_sample = {}
    for sample, split in assignments:
        by_sample.setdefault(sample, set()).add(split)
    conflicts = []
    for nodes in nx.connected_components(graph):
        members = sorted((n, s) for n in nodes for s in by_sample.get(n, ()))
        if len({s for _, s in members}) > 1:
            conflicts.append(members)
    return {'verdict': 'FAIL' if conflicts else 'PASS' if complete else 'UNKNOWN',
            'conflicts': sorted(conflicts)}
