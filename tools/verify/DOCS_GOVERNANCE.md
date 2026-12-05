# verify.docs-governance — read-only documentation integrity audit

Use this candidate when a repository requests deterministic checks of mapped
documentation roles, local Markdown links, history entries, ADR indexes and
statuses, TEST-ID references, possible orphan documents, or explicitly selected
module documentation carriers. It is not a semantic truth checker, task tracker,
release gate, or permission to create documentation.

```sh
python3 tools/verify/docs_governance/audit_docs.py --root <repository> --scope artifacts
python3 tools/verify/docs_governance/audit_docs.py --root <repository> --scope modules --module src/inventory
```

Scopes are `spine`, `context`, `adr`, `artifacts`, `modules`, and `full`.
`modules` requires at least one repository-relative `--module`; `full` may also
take modules. Optional `.governance/docs-map.json` values select existing
canonical sources by logical role. They must be nonempty repository-relative
paths contained by the audited root. Default filenames are fallbacks, not a
required project layout.

Exit `0` means the implemented deterministic checks found no mechanical
failure; warnings and semantic review remain unresolved. Exit `1` means at
least one mechanically provable integrity failure. Exit `2` means invalid CLI
input. The tool reads files and bounded Git observations but does not mutate the
target. A pass does not prove prose accuracy, instruction loading, module
responsibility, business meaning, task completion, or release approval.

Source: ECC `skills/docs-governance` at
`4adeee6732a12d1540f49a4d50a38ce8c97f9a53`, including its artifact-role
contract and three bundled Python scripts. The preserved scripts retain their
source behavior and standard-library implementation; the filename is normalized
from `audit-docs.py` to `audit_docs.py`. MIT license and attribution are retained
in [ecc-MIT.txt](licenses/ecc-MIT.txt). The source router itself is not copied:
ADF's existing documentation-reconcile, project-entry, regression, mission and
verification owners already cover routing and authority.

Reproduce scoped positive, negative and boundary tests:

```sh
python3 -m unittest discover -s tools/verify -p 'test_docs_governance*.py' -v
```

The autonomous candidate tests cover mapped shared module carriers, contained source-relative
links, a broken link, mapping traversal, opaque/external and colon-shaped link
boundaries, and invalid module invocation. Independent boundary tests add
deletion-zone resurrection, valid and missing ADR successors, TEST-ID absence,
orphan warnings, invalid UTF-8 and external Markdown symlinks. Other branches
remain unverified. Git history warnings are not proof of append-only history;
use on an authorized trusted repository, not as a security sandbox.

## Optional documented long-option comparison

[command_profiles.py](docs_governance/command_profiles.py) compares explicitly selected, resolved literal long-option invocations against a narrow static Python argparse profile. It reads source text with AST, not imports or CLI execution. Only one direct `argparse.ArgumentParser` in `main()` with top-level literal declarations and a direct `parse_args()` is supported. Aliases, dynamic declarations, conditional/nested parser uses, custom parser constructors and unsupported shapes remain UNCHECKED. `compare(calls, profiles)` accepts stable call occurrence IDs mapped to (command ID, explicit long options) and profiles mapped to (CHECKED/UNCHECKED/MISSING, frozenset of options). Missing command evidence is distinct from an unobserved command; absent profile is UNKNOWN. Caller establishes actual command resolution, source identity, parser semantics and complete selected option extraction. A supported exact long-option name is not proof of argument values, required positionals, combinations or runtime behavior. Static inspection is not a sandbox or exhaustive parser proof. No implicit scan of prose/shell, no execution, no global gate. Source: [Gstack skill-bin-drift](https://github.com/garrytan/gstack/blob/44df37961bdad86e9e4cacf5c99b3c391f69266e/scripts/skill-bin-drift.ts). Wider Bash/TS/JS and rendered-template extraction remains outside the implemented subset. Reproduce the scoped literal ADF documentation examples and unsupported cases with `python3 -m unittest discover -s tools/verify -p test_command_profiles.py -v`.
