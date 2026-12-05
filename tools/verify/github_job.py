"""Convert trusted GitHub job observations to scoped gate evidence, without running CI."""
import base64
import hashlib
import re


def normalized_lines(log):
    return [re.sub(r'\x1b\[[0-9;]*m', '', re.sub(r'^\d{4}-\d\d-\d\dT\S+Z ', '', line))
            for line in log.splitlines()]


def format_exports(log, prefix, allowed_paths):
    """Recover exact UTF-8 Rustfmt output from a trusted scoped job; never write files.

    The caller binds the log to the approved run, workflow, step and source
    revision, reviews the resulting diff and commits under an expected-head lease.
    An export is not evidence that formatting or any later gate passed.
    """
    if not isinstance(log, str) or len(log.encode('utf-8')) > 32 * 1024 * 1024:
        raise ValueError('invalid or oversized formatter log')
    if not isinstance(prefix, str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}', prefix):
        raise ValueError('invalid formatter marker prefix')

    def valid_path(path):
        return (isinstance(path, str) and path.endswith('.rs')
                and not any(c in path for c in ('\\', ':'))
                and all(32 <= ord(c) != 127 for c in path)
                and all(part not in ('', '.', '..') for part in path.split('/')))

    if (not isinstance(allowed_paths, (list, tuple)) or not 0 < len(allowed_paths) <= 128
            or not all(valid_path(p) for p in allowed_paths)
            or len(set(allowed_paths)) != len(allowed_paths)):
        raise ValueError('explicit unique scoped Rust paths required')
    allowed = set(allowed_paths)
    begin, end = prefix + '_FORMAT_BEGIN:', prefix + '_FORMAT_END:'
    lines = normalized_lines(log)
    outputs, size, i = {}, 0, 0
    while i < len(lines):
        line = lines[i]
        if line.startswith(end):
            raise ValueError('unmatched formatter end marker')
        if not line.startswith(begin):
            i += 1
            continue
        path = line[len(begin):]
        if path not in allowed or path in outputs:
            raise ValueError('unexpected or duplicate formatter path')
        if i + 2 >= len(lines) or lines[i + 2] != end + path:
            raise ValueError('incomplete formatter export')
        payload = lines[i + 1]
        if len(payload) > 4 * ((1024 * 1024 + 2) // 3):
            raise ValueError('formatter payload exceeds file limit')
        try:
            raw = base64.b64decode(payload, validate=True)
            if base64.b64encode(raw).decode('ascii') != payload:
                raise ValueError('noncanonical base64')
            content = raw.decode('utf-8')
        except (ValueError, UnicodeError):
            raise ValueError('invalid formatter payload') from None
        size += len(raw)
        if len(raw) > 1024 * 1024 or size > 8 * 1024 * 1024:
            raise ValueError('formatter output exceeds byte limit')
        outputs[path] = content
        i += 3
    if not outputs:
        raise ValueError('no formatter exports observed')
    return outputs


def validate_contract(contract):
    if contract['schema'] != 'adf/github-job@1':
        raise ValueError('unsupported CI contract')
    for key in ('repository', 'workflow_path', 'event', 'job', 'checkout_step', 'verify_step',
                'scope', 'revision_prefix', 'pass_prefix', 'script_group_start'):
        if not isinstance(contract[key], str) or not contract[key].strip():
            raise ValueError('invalid CI contract: ' + key)
    for key, size in [('workflow_blob', 40), ('script_sha256', 64)]:
        if not re.fullmatch(r'[0-9a-f]{%d}' % size, contract[key]):
            raise ValueError('invalid CI contract: ' + key)
    if type(contract['workflow_id']) is not int or contract['workflow_id'] <= 0:
        raise ValueError('invalid workflow identifier')
    gates = contract['gates']
    if (not isinstance(gates, list) or not gates or
            not all(isinstance(g, str) and g.strip() for g in gates) or len(set(gates)) != len(gates)):
        raise ValueError('invalid CI gate coverage')
    rejected = contract['reject_markers']
    if not isinstance(rejected, list) or not all(isinstance(m, str) and m for m in rejected):
        raise ValueError('invalid rejected markers')
    if contract['revision_prefix'] == contract['pass_prefix']:
        raise ValueError('checkout and completion markers must differ')


def assess(contract, bundle, revision, scope):
    """Bundle must come from a trusted API reader; not a signed attestation."""
    validate_contract(contract)

    def unavailable(reason, status='unknown'):
        return {'status': status, 'reason': reason, 'evidence': []}

    try:
        run, jobs = bundle['run'], bundle['jobs']
        if (scope != contract['scope'] or not re.fullmatch(r'[0-9a-f]{40}', revision)
                or run['head_sha'] != revision or run['repository']['full_name'] != contract['repository']
                or run['head_repository']['full_name'] != contract['repository']
                or run['path'] != contract['workflow_path'] or run['workflow_id'] != contract['workflow_id']
                or run['event'] != contract['event']):
            return unavailable('target, scope or workflow mismatch')
        if bundle['workflow_blob'] != contract['workflow_blob']:
            return unavailable('workflow changed; approved contract needs review')
        if run['status'] != 'completed':
            return unavailable('run not completed')
        if run['conclusion'] != 'success':
            return unavailable('run did not succeed', 'failed' if run['conclusion'] == 'failure' else 'unknown')
        rows = jobs['jobs']
        if not isinstance(rows, list) or jobs['total_count'] != len(rows):
            return unavailable('incomplete jobs response')
        selected = [j for j in rows if j['name'] == contract['job']]
        if len(selected) != 1:
            return unavailable('required job absent or ambiguous')
        job = selected[0]
        if (job['head_sha'] != revision or job['run_id'] != run['id']
                or job['run_attempt'] != run['run_attempt'] or bundle['log_job_id'] != job['id']
                or job['status'] != 'completed' or job['conclusion'] != 'success'):
            return unavailable('job or log identity/status mismatch')
        if any(type(x) is not int or x <= 0 for x in (run['id'], run['run_attempt'], job['id'])):
            return unavailable('invalid run/job identifiers')
        for name in (contract['checkout_step'], contract['verify_step']):
            steps = [s for s in job['steps'] if s['name'] == name]
            if len(steps) != 1 or steps[0]['status'] != 'completed' or steps[0]['conclusion'] != 'success':
                return unavailable('required step not completed successfully')
        lines = normalized_lines(bundle['log'])
        starts = [i for i, line in enumerate(lines) if line == contract['script_group_start']]
        if len(starts) != 1:
            return unavailable('executed script header absent or ambiguous')
        start = starts[0]
        end = lines.index('##[endgroup]', start + 1)
        header = '\n'.join(lines[start:end + 1])
        if hashlib.sha256(header.encode()).hexdigest() != contract['script_sha256']:
            return unavailable('executed script differs from approved contract')
        output = lines[end + 1:]
        if any(m in output for m in contract['reject_markers']):
            return unavailable('non-verification lane')
        for prefix in (contract['revision_prefix'], contract['pass_prefix']):
            if [line for line in output if line.startswith(prefix)] != [prefix + revision]:
                return unavailable('missing or conflicting exact-revision marker')
        if output.index(contract['revision_prefix'] + revision) >= output.index(contract['pass_prefix'] + revision):
            return unavailable('completion marker precedes checkout marker')
    except (KeyError, TypeError, ValueError, AttributeError):
        return unavailable('malformed or incomplete CI observation')

    source = f"https://github.com/{contract['repository']}/actions/runs/{run['id']}/attempts/{run['run_attempt']}"
    return {'status': 'passed', 'reason': 'approved native lane completed at exact revision',
            'evidence': [dict(gate=g, revision=revision, scope=scope, verdict='PASS', source=source)
                         for g in contract['gates']]}
