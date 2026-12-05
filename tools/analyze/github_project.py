"""Pure next-request projection for a scoped GitHub Projects item listing."""
from copy import deepcopy


def next_item_page(request, response, seen_cursors=()):
    """Return next request or None on explicit terminal page; no network I/O.

    Caller binds response to the actual authorized request and project.
    Cursor continuity does not establish a stable live population.
    """
    if not isinstance(request, dict) or not isinstance(response, dict):
        raise ValueError('request and response objects required')
    allowed = {'method', 'owner', 'owner_type', 'project_number', 'query',
               'fields', 'field_names', 'perPage', 'after'}
    if (set(request) - allowed or request.get('method') != 'list_project_items'
            or not isinstance(request.get('owner'), str) or not request['owner'].strip()
            or type(request.get('project_number')) is not int or request['project_number'] < 1
            or request.get('owner_type', 'user') not in ('user', 'org')):
        raise ValueError('exact forward project item request required')
    if ('fields' in request and 'field_names' in request
            or any(not isinstance(request[k], list) or
                   not all(isinstance(v, str) and v.strip() for v in request[k])
                   or len(set(request[k])) != len(request[k])
                   for k in ('fields', 'field_names') if k in request)):
        raise ValueError('choose one valid field projection')
    if ('perPage' in request and (type(request['perPage']) is not int
                                  or not 1 <= request['perPage'] <= 50)
            or 'query' in request and not isinstance(request['query'], str)):
        raise ValueError('invalid page scope')
    cursor = request.get('after')
    if ('after' in request and (not isinstance(cursor, str) or not cursor)
            or not isinstance(seen_cursors, (tuple, list))
            or any(not isinstance(v, str) or not v for v in seen_cursors)
            or len(set(seen_cursors)) != len(seen_cursors)
            or cursor in seen_cursors):
        raise ValueError('invalid cursor history')
    response = project_payload(response, 'list_project_items', 'items')
    info = response.get('pageInfo')
    if (not isinstance(response.get('items'), list) or not isinstance(info, dict)
            or type(info.get('hasNextPage')) is not bool):
        raise ValueError('missing actual page or terminal marker')
    if not info['hasNextPage']:
        return None
    nxt = info.get('nextCursor')
    if not isinstance(nxt, str) or not nxt or nxt == cursor or nxt in seen_cursors:
        raise ValueError('missing or repeated continuation')
    return dict(deepcopy(request), after=nxt)


def project_payload(response, method, key):
    """Accept the source's legacy JSON payload or its typed method envelope."""
    if not isinstance(response, dict):
        raise ValueError('response object required')
    if 'method' not in response:
        return response
    if response['method'] != method or not isinstance(response.get(key), dict):
        raise ValueError('wrong or missing typed method payload')
    return response[key]


def reconcile_item_batch(node_ids, response):
    """Classify an observed update_project_items result, not actual field readback.

    Caller binds the exact project/field/value/request and authentic provider
    response. Only pre-resolved, unique node IDs are supported; uncertain
    or failed results need observation before any retry. No write or retry.
    """
    if (not isinstance(node_ids, (list, tuple)) or not 1 <= len(node_ids) <= 50
            or any(not isinstance(v, str) or not v.strip() for v in node_ids)
            or len(set(node_ids)) != len(node_ids)):
        raise ValueError('explicit unique resolved item node IDs required')
    if response is None:
        return dict(succeeded=[], failed=[], unknown=list(node_ids), complete=False)
    payload = project_payload(response, 'update_project_items', 'batch')
    statuses = ('succeeded', 'failed', 'unknown')
    results = payload.get('results')
    if (not isinstance(results, list) or len(results) != len(node_ids)
            or type(payload.get('total')) is not int or payload['total'] != len(node_ids)
            or any(type(payload.get(k)) is not int or payload[k] < 0 for k in statuses)):
        raise ValueError('incomplete or invalid batch receipt')
    by_index = {}
    for row in results:
        if not isinstance(row, dict):
            raise ValueError('invalid item receipt')
        index, status = row.get('index'), row.get('status')
        if (type(index) is not int or not 0 <= index < len(node_ids)
                or index in by_index or status not in statuses):
            raise ValueError('invalid item index or status')
        identity = node_ids[index]
        if row.get('ref') != {'node_id': identity}:
            raise ValueError('receipt does not echo approved item')
        if status == 'succeeded':
            if (not isinstance(row.get('item'), dict)
                    or row['item'].get('node_id') != identity or row.get('error') is not None):
                raise ValueError('success identity mismatch')
        elif row.get('item') is not None:
            raise ValueError('ambiguous failed or unknown receipt')
        by_index[index] = status
    groups = {k: [identity for i, identity in enumerate(node_ids)
                  if by_index[i] == k] for k in statuses}
    if any(len(groups[k]) != payload[k] for k in statuses):
        raise ValueError('batch counts disagree with individual outcomes')
    return dict(groups, complete=not groups['failed'] and not groups['unknown'])
