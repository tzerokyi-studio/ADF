"""Locate direct Python module declarations in supplied, trusted source."""
import ast

MAX_CHARS = 1_048_576


def observe(source):
    """Return (name, kind, start_line, end_line) rows in source order.

    Only direct module functions and classes, including private and repeated
    declarations. Not runtime exports, call resolution or a project scanner.
    """
    if not isinstance(source, str) or len(source) > MAX_CHARS:
        raise ValueError('unsupported source')
    try:
        tree = ast.parse(source)
    except (SyntaxError, ValueError, RecursionError) as exc:
        raise ValueError('unusable Python source') from exc
    kinds = {ast.FunctionDef: 'function', ast.AsyncFunctionDef: 'async-function',
             ast.ClassDef: 'class'}
    return [(node.name, kinds[type(node)], node.lineno, node.end_lineno)
            for node in tree.body if type(node) in kinds]
