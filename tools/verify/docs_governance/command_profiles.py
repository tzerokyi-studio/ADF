"""Static, narrow documentation-to-argparse long-option comparison.

Only literal top-level declarations in main() are supported. No imports,
execution, shell parsing or argument-value/positional validation.
"""
import ast
import re

LONG = re.compile(r'--[A-Za-z0-9][A-Za-z0-9_-]*\Z')


def argparse_profile(source):
    """Return checked literal long options or an unchecked profile."""
    unknown = ('UNCHECKED', frozenset())
    try:
        tree = ast.parse(source)
    except (SyntaxError, ValueError, TypeError, RecursionError):
        return unknown
    mains = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == 'main']
    if len(mains) != 1:
        return unknown
    main = mains[0]
    constructors = []
    for stmt in main.body:
        if not isinstance(stmt, ast.Assign) or len(stmt.targets) != 1:
            continue
        call = stmt.value
        if (isinstance(stmt.targets[0], ast.Name) and isinstance(call, ast.Call)
                and isinstance(call.func, ast.Attribute) and call.func.attr == 'ArgumentParser'
                and isinstance(call.func.value, ast.Name) and call.func.value.id == 'argparse'):
            constructors.append((stmt.targets[0].id, stmt, call))
    if len(constructors) != 1:
        return unknown
    name, constructor, call = constructors[0]
    if call.args or any(k.arg not in ('description', 'prog', 'epilog', 'formatter_class', 'allow_abbrev', 'add_help')
                        for k in call.keywords):
        return unknown
    help_values = [k.value for k in call.keywords if k.arg == 'add_help']
    if help_values and (not isinstance(help_values[0], ast.Constant) or type(help_values[0].value) is not bool):
        return unknown
    options = {'--help'} if not help_values or help_values[0].value else set()
    allowed = {constructor.targets[0]}
    parsed = 0
    started = False
    for stmt in main.body:
        if stmt is constructor:
            started = True
            continue
        expr = stmt.value if isinstance(stmt, (ast.Expr, ast.Assign)) else None
        if not (isinstance(expr, ast.Call) and isinstance(expr.func, ast.Attribute)
                and isinstance(expr.func.value, ast.Name) and expr.func.value.id == name):
            continue
        if not started:
            return unknown
        allowed.add(expr.func.value)
        if expr.func.attr == 'parse_args':
            if parsed or expr.args or expr.keywords:
                return unknown
            parsed += 1
        elif expr.func.attr == 'add_argument' and isinstance(stmt, ast.Expr) and not parsed:
            if not expr.args or any(not isinstance(a, ast.Constant) or not isinstance(a.value, str) for a in expr.args):
                return unknown
            if any(k.arg is None for k in expr.keywords):
                return unknown
            for arg in expr.args:
                if arg.value.startswith('--'):
                    if not LONG.fullmatch(arg.value):
                        return unknown
                    options.add(arg.value)
        else:
            return unknown
    if parsed != 1 or any(isinstance(n, ast.Name) and n.id == name and n not in allowed
                          for n in ast.walk(main)):
        return unknown
    return ('CHECKED', frozenset(options))


def compare(calls, profiles):
    """Calls map stable occurrence IDs to (command ID, explicit long options).

    Profiles map command IDs to (CHECKED|UNCHECKED|MISSING, frozenset).
    The caller establishes complete selection and exact command/source identity.
    """
    if not isinstance(calls, dict) or not calls or not isinstance(profiles, dict):
        raise ValueError('nonempty selected calls required')
    result = {}
    for key, row in calls.items():
        if (not isinstance(key, str) or not key.strip()
                or not isinstance(row, (list, tuple)) or len(row) != 2):
            raise ValueError('invalid call identity')
        cmd, flags = row
        if (not isinstance(cmd, str) or not cmd.strip() or not isinstance(flags, (list, tuple))
                or any(not isinstance(flag, str) or not LONG.fullmatch(flag) for flag in flags)):
            raise ValueError('invalid explicit call options')
        state, supported = profiles.get(cmd, ('UNCHECKED', frozenset()))
        if (state not in ('CHECKED', 'UNCHECKED', 'MISSING') or not isinstance(supported, frozenset)
                or any(not isinstance(flag, str) or not LONG.fullmatch(flag) for flag in supported)
                or (state != 'CHECKED' and supported)):
            raise ValueError('invalid command profile')
        missing = sorted(set(flags) - supported) if state == 'CHECKED' else []
        verdict = 'FAIL' if state == 'MISSING' or missing else 'PASS' if state == 'CHECKED' else 'UNKNOWN'
        result[key] = dict(verdict=verdict, command=cmd, profile=state, unknown_flags=missing)
    return result
