"""Read-only conservative eviction proposal for an existing cache provider."""
def plan_eviction(entries, *, target_bytes, complete):
    """Return a proposal for an independently observed stable inventory.

    Rows: (identity, local_bytes, last_use, recoverable, protected).
    recoverable=True requires current provider-confirmed recovery capability.
    protected=False requires current owner evidence of no protection/use.
    None is unknown and never eligible. No actual mutation or disk claim.
    """
    if type(target_bytes) is not int or target_bytes < 0 or type(complete) is not bool:
        raise ValueError('explicit nonnegative target and completeness required')
    if not isinstance(entries,(list,tuple)) or len(entries)>100000:
        raise ValueError('bounded inventory required')
    seen = set()
    candidates = []
    held = []
    total = 0
    for row in entries:
        if not isinstance(row,(list,tuple)) or len(row)!=5:
            raise ValueError('invalid entry')
        key,size,last,recoverable,protected = row
        if (type(key) is not str or not key or '\0' in key or len(key)>4096 or key in seen
                or type(size) is not int or size<0 or type(last) is not int or last<0
                or (recoverable is not None and type(recoverable) is not bool)
                or (protected is not None and type(protected) is not bool)):
            raise ValueError('invalid or duplicate cache entry')
        seen.add(key)
        total += size
        if size and recoverable is True and protected is False:
            candidates.append((last,key,size))
        elif size:
            held.append(key)
    if not complete:
        return dict(state='UNKNOWN', victims=[], observed_bytes=total,
                    projected_bytes=None, protected=sorted(held))
    left=total
    victims=[]
    for _,key,size in sorted(candidates):
        if left <= target_bytes:
            break
        victims.append(key)
        left -= size
    return dict(state='TARGET' if left<=target_bytes else 'SHORTFALL',
                victims=victims, observed_bytes=total, projected_bytes=left,
                protected=sorted(held))


def retention_window(observed_bytes, *, start_above, target_bytes, active, complete):
    """One read-only hysteresis decision on the same explicitly scoped bytes.

    Caller owns actual maintenance lifecycle, inventory and capacity policy.
    No deletion, polling, hard capacity enforcement or inferred activity.
    """
    if (any(type(x) is not int or x < 0 for x in
            (observed_bytes,start_above,target_bytes))
            or target_bytes >= start_above
            or type(active) is not bool or type(complete) is not bool):
        raise ValueError('explicit ordered retention thresholds required')
    if not complete:
        return 'UNKNOWN'
    if active:
        return 'CONTINUE' if observed_bytes > target_bytes else 'COMPLETE'
    return 'START' if observed_bytes > start_above else 'IDLE'


def plan_retention_window(entries, *, start_above, target_bytes, active, complete):
    """Compose the same conservative victim planner with the pressure decision."""
    proposal=plan_eviction(entries,target_bytes=target_bytes,complete=complete)
    decision=retention_window(proposal['observed_bytes'],start_above=start_above,
                              target_bytes=target_bytes,active=active,complete=complete)
    if decision in ('IDLE','COMPLETE'):
        proposal.update(state='NO_ACTION',victims=[],projected_bytes=proposal['observed_bytes'])
    return dict(window=decision,**proposal)
