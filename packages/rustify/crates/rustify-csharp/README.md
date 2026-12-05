# Rustify C# native vertical slice (experimental)

A conservative Rust-owned C# frontend for **newly authored safe sample sources**.
This module is deliberately isolated from the actively evolving TS/JS engine.

## Proposed verification (NOT executed in this environment)

```sh
cargo test --locked -p rustify-csharp
cargo fmt --all -- --check
cargo clippy --locked -p rustify-csharp --all-targets -- -D warnings
cargo run --locked -p rustify-csharp --bin rustify-csharp -- analyze crates/rustify-csharp/fixtures/PureGuards.cs --json
cargo run --locked -p rustify-csharp --bin rustify-csharp -- translate crates/rustify-csharp/fixtures/PureGuards.cs /tmp/rustify-pure-guards.rs --json
rustc --edition 2024 --crate-type lib -D warnings /tmp/rustify-pure-guards.rs -o /tmp/librustify_pure_guards.rlib
```

Do not run the repo self-hosted CI/runner without owner permission. This branch has no PR.

## Current scope

- `tree-sitter-c-sharp` AST, file-scoped/regular namespace, `public static class`,
  `public static` methods with `int`/`float`/`double`/`bool` primitive parameters/returns.
- Local variables with a known initializer, typed arithmetic/compare/Boolean operators,
  if/else and returns, strict C#-like `int` wrapping add/sub/multiply (unchecked baseline).
- `float.IsNaN(f32)` is lowered to a **real Rust helper**; helper body and references are present
  in the typed universal IR, and generated native helper uses `f32::is_nan`.
- Single-file lowerer and emitter, JSON report, fail-closed native output,
  no source execution, no engine runtime, no behavior-equivalence claim.
- Only simple selected syntax; no overloads, stateful classes, Unity, nullable, `checked`,
  integer division, exceptions, delegates, reflection, async, C# runtime dependencies.

## Caveats

- **Implementation review only**: `cargo`, `rustc`, Clippy and local runner were *not run* here.
- Original C# vs Rust differential oracle is not connected: `verified_against_original=false`.
- Source provenance and license checks are required before attempting third-party or
  decompiled C# from downstream consumer. Do not copy proprietary code to shared fixtures.
- No guarantee of C# parity outside authored pure subset. Rust static checking alone is not parity.
- No changes to the main Rustify CLI, root CI workflow, or self-hosted runner.

See [`docs/C_SHARP_TO_RUST_ROADMAP.md`](../../docs/C_SHARP_TO_RUST_ROADMAP.md).

The `tests/generated_native.rs` integration test is designed to compile generated
Rust and execute authored boundary values when a Rust toolchain is available.
It was **not run** in the current environment and is not a C# runtime parity oracle.

## C4 control-flow draft (2026-11-20, unverified)

The source-only follow-up adds bounded `while` + primitive `=` assignments, C# lexical-scope isolation for branches/braces, distinct method-local IR symbols, generated Rust `mut` only for changed bindings, and an authored `LoopCounters.cs` fixture. No `for`, `foreach`, compound assignment, property mutation, async, arbitrary call targets, or C# runtime parity is claimed. These changes are not compiler-verified and do not affect the shared TS/JS generator.

## C4 bounded for-loop draft (source only, not compiler-verified)

A C# `for (int i = 0; i < n; i = i + 1)` now lowers through the common `StatementKind::For` IR. The Rust emitter creates a private lexical scope with `let mut i`, tests before each iteration, runs the body, and evaluates the update last. Unsupported multi-initializer/update forms, implicit condition, `i++` / `+=`, `break/continue` and escaping the loop variable are blockers, not silent rewrites. This is not a proof of original C# behavior.

## C3 typed static calls (unverified implementation)

A two-pass **same-class static method** signature collector now records exact primitive signatures before method bodies lower. Unqualified `Method(arg)` calls (including forward references and nested calls) emit native Rust references to the same resolved universal `SymbolId` when **arity and every argument type match**. Calls to other classes, namespaces, overloaded functions, missing symbols, direct recursion, named/default/ref/out parameters and dynamic dispatch explicitly fail. This is source-only code, not tested or behaviorally proven.


## C5 readonly value types (source-only draft; no compiler or parity evidence)

Separate API `analyze_value_source(path, csharp_text)` and CLI:
`rustify-csharp values-analyze <file.cs> [--json]` /
`rustify-csharp values-translate <file.cs> <new.rs> [--json]`.

Supported *only*: public readonly non-generic C# structs with public readonly primitive (`int`, `float`, `double`, `bool`) fields, no constructors, and pure public instance methods consisting of **a single expression return**. Reads `X` or `this.X`, typed by-value primitive parameters, float arithmetic, comparisons and Boolean short-circuit operations. Emits `#[derive(Clone, Copy, Default)]` native Rust value types with mapped snake_case fields and `&self` methods. No CLR dependency.

**Deliberate limitations:** This uses a separately typed C# value-type declaration model with `rustify-core::ir::Expression/Statement`, because universal Project IR v1 has no class/struct declarations yet. This is **not** an integrated whole-project emitter. Classes/reference identity, user constructors, mutable fields, string, property/getter, generic, interface, virtual dispatch, field layout/interop, overloaded methods, C# checked arithmetic, external calls, static members, Unity APIs, serialization compatibility remain unsupported. Unknown declarations block all output.

The authored `Metric2.cs` fixture and future native-only compilation/test harness do **not** prove C# behavior parity. Tests and compilation have not been executed; local self-hosted CI remains untouched.


## C6 multi-source native modules + explicit source manifest (unverified)

Pure API `analyze_workspace_sources(root, &[CsharpSourceUnit { path, content }])`:
- Parse each bounded `.cs` file read-only; inventory C# namespace-qualified type declarations and explicit cross-file `Type.Method` call references
- Independent, fully supported static-method files **or** readonly-value files emit one native Rust `.rs` with per-file `pub mod cs_<relative_path>`
- All source paths sorted before emission; rejects duplicate paths/module names, partial/duplicate type identity, syntax errors, mixed unsupported declarations, source >1 MiB, >256 files, total >32 MiB
- If a cross-file call is detected, report its source/target and **refuse generation** until a binder exists; no fake C# method shims or automatic import substitution

Separate CLI `rustify-csharp workspace-analyze <manifest.json> [--json]` or
`rustify-csharp workspace-translate <manifest.json> <new-file.rs> [--json]`.
The manifest is **not** a .NET `.csproj` or `.sln`; it is an explicit JSON list of relative source paths. This does not evaluate MSBuild, NuGet, assembly references, compile symbols or Unity metadata.

This C6 slice is authored code with future targeted/native-only tests, **not compiler-verified**, and **not original C# behavior-verified**. Self-hosted runner/CI remain unused.


## C5.1 bounded explicit readonly-struct constructors (draft)

Adds `public Position2(float x, float y) { this.X = x; this.Y = y; }` for fully primitive readonly fields. The parser proves **each field assigned once, each parameter used, exact equal types**, and no other source statements. Emits native `pub fn new(x: f32, y: f32) -> Self` with all fields initialized. Other constructors, derived values, default/overloaded/partial assignments, field/property side effects and generated name collisions remain blocked. The prior C5 section documented the initial no-constructor subset; this is a narrowly expanded follow-up, not a claim of general C# constructor support. Still not compiled or source-behavior verified.


## C6.1 exact qualified cross-file static binding (source-only, NOT VERIFIED)

The previous C6 section described the unlinked baseline. This incremental pass replaces its unconditional cross-file call blocker **only for**:
- Two-pass public static signature index keyed by full C# namespace/class/method name; duplicate and overloaded methods blocked
- Explicit same-namespace `Class.Method(typed_args)` invocations, including forward/nested calls, with exact primitive parameter types and arity
- Workspace-wide common IR structural validation of all source-defined `SymbolId` targets before cross-module emission
- Native Rust `super::cs_path_module::method(...)` emitted from actual resolved target symbols
- Source dependency edges with `linked: true` only when the public static declaration and native module are present
- Acyclic file-level calls only; cycles, instance calls, aliases, external APIs, CLR/Unity execution and mis-typed calls remain blocked

The standalone `workspace-analyze` / `workspace-translate` CLI is unchanged. `fixtures/linked-workspace.json` selects owned `SharedMath.cs` and `Bridge.cs`. The emitted workspace report schema is now `rustify/csharp-workspace@2` because dependency edges gained the `linked` flag. Single-file APIs and independent multi-file emission retain their previous behavior.

**Caution:** syntax rules, IR shape, Rust output, tests and CLI have **not** been compiled/executed; the workspace-wide IR gate is **authored code**, not a successful verification run. With cross-file calls, duplicate local synthetic `float.IsNaN` definitions may still trigger a conservative blocker; deduplication requires an explicit separate pass.

See [C# class reference design](../../docs/C_SHARP_REFERENCE_CLASS_RFC.md) for the next C5 ownership/identity track.


## C5.2 CLR class reference inventory (source-only; no class emission)

New read-only `analyze_reference_classes(path, source)` and standalone
`rustify-csharp class-analyze <file.cs> [--json]` accept one C# file.
They collect namespace-qualified class identity, fields, declared types,
readonly/static modifiers, constructor/method signatures, inheritance, generic
flags, potential mutation/call AST hints, and thread/reflection/Unity lexical
hints. They explicitly classify reference identity and null-capable handles,
and set `ownership_policy: "reference_identity_unresolved"`, `native_ready: false`,
`verified_against_original: false`.

**Do not mistake the inventory for generated C# classes.** Shared aliases,
CLR GC, `ReferenceEquals`, nullable flow, thread synchronization, virtual
dispatch and `Rc/Arc/Box` policy selection are **unimplemented**.
Source-only class fixtures and tests have been written but not run.
Read the [reference class RFC](../../docs/C_SHARP_REFERENCE_CLASS_RFC.md).

The ordinary static-function and readonly-struct output APIs are unaffected.
 
## C5.3 source-located reference risk evidence (unverified)

`class-analyze` now emits schema `rustify/csharp-reference-inventory@2`
with each class's `reference_evidence[]` containing a source span and the
explicit level `syntax_only_unresolved`. The inventory records assignments,
returns, null, object creations, equality operators, `ReferenceEquals` call
candidates, monitor locks, async/captures, by-ref/conditional access,
static fields and nested type boundaries. Equality of primitives and ordinary
local assignment can look identical at this AST stage: **none of these records
proves reference identity, aliasing, type resolution, or safe ownership**.
Nested class bodies are not attributed to the outer class. No `Rc`/`Arc`/
`Box` decision or native class emission exists, and `native_ready` remains
false. Source-only tests were authored but not run. No runner, CI or main changes.
 
## C5.4 multi-source CLR class declaration/type graph (source-only, unverified)

`rustify-csharp class-graph <manifest.json> [--json]` and the pure
`analyze_reference_workspace_sources(root, &[CsharpSourceUnit])` API
inventory explicit, sorted C# sources (same bounded path/size contract as
the workspace analyzer). Report schema: `rustify/csharp-class-graph@1`.
The graph records namespace-qualified class declaration identities and
source-located type edges for fields, constructor/method parameters,
method returns, properties and base declarations. Only exact in-scope
class types or primitive built-in values are resolved; unresolved names,
imports/aliases, nullable/array/generic forms and external CLR types are
reported **without guessed native replacements**. Duplicate/partial/nested
types and unclassified declaration kinds produce blockers. Source graph
cycles are allowed as inventory facts; they are **not** safe ownership cycles.

This is a **declaration graph only**: not a call graph, alias/escape proof,
CLR assembly binder, GC design, `Rc`/`Arc`/ `Box` selector or native class
emitter. `native_ready`, `native_compiler_checked` and
`verified_against_original` all remain false. Tests are authored but
not executed. Existing TS/JS, static C# emitter and readonly value output
are unchanged; main/runner/CI untouched.

Resolution safety follow-up: class names in any `using`-bearing source
(including apparently qualified names) stay unresolved until alias binding
exists. Duplicate namespace-qualified identities are excluded from resolved
targets; generic class declarations are separately blocked instead of
collapsing all arities into one symbol.

## C5.5 bounded local handle-flow inventory (source-only draft)

New `analyze_reference_aliases(root, sources)` and standalone
`rustify-csharp class-alias <manifest.json> [--json]`.
Uses the C5.4 class declaration graph, then conservatively tracks explicit
class-typed method parameters, single-variable local initialization, plain
local assignments and direct return values in **straight-line methods**.
A zero-argument `new T()` receives a symbolic allocation-site provenance;
`T b = a` retains the same symbolic handle, and `b = null` invalidates
that slot's handle. Returning a handle is reported as a possible escape.
Every event carries its source span and `nullability`.

The analyzer rejects unknown/overloaded source binding, `using` scopes,
inheritance, field/property writes, casts, non-trivial constructors,
calls, control flow and local shadowing rather than emitting a guessed model.
Source-location provenance does **not** establish object lifetime, distinct
parameter identities, class alias exclusivity, CLR garbage collection or
native ownership. `analysis_complete` only means this narrow straight-line
inventory had no blockers: `native_ready`,
`verified_against_original` and `native_compiler_checked` stay false.
No CI, runner or original program execution in this draft.
 
C5.5 safety refinement: static classes are never treated as instance
handles; generic, virtual, async, unsafe and attributed methods refuse this
straight-line contract. Missing non-void returns and statements after a
return block the scan. Constructor execution and initializer effects are
**not modeled**, even when a `new` site gets a fresh syntactic token.

Parser shape correction: tree-sitter-c-sharp 0.23.5 represents
`T local = expression` with the expression directly beneath
`variable_declarator`, not an `equals_value_clause`. Both the C5.3
initializer risk inventory and C5.5 local flow scanner now follow that
grammar. This remains unexecuted source-only code.


## C5.6 CLR identity/null observations (source-only, unverified)

`rustify-csharp class-identity <manifest.json> [--json]` and
`analyze_reference_identity(root, sources)` expose schema
`rustify/csharp-reference-identity@1` on top of C5.5's bounded
straight-line local handle tracker (now alias schema
`rustify/csharp-class-alias@2`).

Only two forms are understood: exact `object.ReferenceEquals(a, b)`
(the C# `object` keyword) and the non-overloadable constant pattern
`a is null`, as direct bool returns or explicit initialized bool
locals. Each observation has source span, handle provenance and a
`definitely_true`, `definitely_false` or `unknown` result.
Identical copied handles, two nulls, distinct lexical allocations,
and known non-null-vs-null produce narrow conditional outcomes.
**Independent parameters may still refer to the same CLR object or
both be null**: different parameter tokens never prove inequality.
`a == b` and `a != b` are always rejected here because C#
operators may be overloaded.

No conditional-branch refinement/merge, null-forgiving assumptions,
custom comparer, interface dispatch, escape lifetime proof,
GC/ownership selection or native class conversion. Analysis
completeness describes this tiny read-only syntax domain, not overall
C# behavior. No compiler or original-runtime verification was run.
Main, CI and local runners remain untouched.

## C5.7 bounded null-flow branches (source-only, unverified)

New `analyze_reference_null_flow(root, sources)` API and
`rustify-csharp class-null-flow <manifest.json> [--json]` CLI.
The report schema is `rustify/csharp-null-flow@1`.

Supports explicit brace-delimited `if (x is null)` /
`if (x is not null)` (and a parenthesized `!` around a null
pattern) with nested branches up to depth 8. Class-typed parameters
begin `maybe_null`; guards narrow only known local/parameter handles,
and copied handles with the same symbolic origin. At an if/else join:
both reachable paths must agree on non-null to preserve non-null;
otherwise the result conservatively becomes `maybe_null`. If one
branch returns, only the surviving branch contributes to the later
state. Local variables created in a branch never escape it.

Every recorded guard, assignment and join carries its source span,
path label, nullability and symbolic provenance. Explicit bool-local
`is null` observations reuse C5.6; observations after a guard also
recognize `nonnull_by_guard` as definitely not null.
**No operator-overloaded `==`, field/property guard, loop, try/catch,
lambda, exception path, async, inheritance, overload resolution or
native class emission.** Unreachable branches are still required
to fit the supported syntax, but do not affect a reachable join.
`analysis_complete` is only about this bounded AST analysis, not
behavior/GC/ownership verification. New tests authored, not run.

C5.7 lifetime hardening: `using`/`await using` and modifier-bearing
local declarations are rejected rather than modeled as plain references;
both-arm return and negated null guards have additional source tests.

## C5.8 reference escape/ownership-constraint inventory (unverified)

`analyze_reference_escape_constraints(root, sources)` and
`rustify-csharp class-escape <manifest.json> [--json]` report
`rustify/csharp-reference-escape@1`. Read-only multi-file source
inventory: class fields (including static roots), field initializers,
returns, writes to possible fields/containers, calls, lambdas/local
functions, by-ref arguments, async, monitor/disposal sites and
unclassified control flow. Records member, bounded source spelling,
source span and **source-only unresolved** evidence. A directly returned
class reference from a successfully traced C5.5 straight-line method
can carry **symbolic provenance** with
`straight_line_symbolic_trace`; no method that failed alias analysis
is upgraded to that evidence level.

Per-class `constraints[]` identifies lifetime/capture/call/GC/
mutability/alias issues to resolve before any native class emission.
`risk_sites_catalogued=true` only means bounded syntax scanning
completed. It is **not** a proof that all CLR effects or escape paths
were bound. `ownership_resolved`, `native_ready`,
`native_compiler_checked` and `verified_against_original` stay false.
This API never emits or chooses `Box`, `Rc`, `Arc`, shared pointers
or GC policy. Unsupported language constructs remain unresolved.
Tests authored only; no Cargo, .NET, local runner or CI execution.

Additional source hazards: constructor arguments and constructor
effects, event/delegate subscriptions, and exceptions are conservatively
inventoried. A lexical allocation site never proves the constructor
does not publish `this` or passed references into global state.

## C5.9 ownership candidate validation gate (source-only; **never approves emission**)

`assess_class_ownership_policies(root, sources, requests)` and
`rustify-csharp class-ownership <manifest.json> [--json]` create
`rustify/csharp-ownership-gate@1` reports for explicit source manifests.
The manifest may now contain `ownership_candidates` **only** when used
with `class-ownership`; old operations still reject candidates. Example:

```json
{
  "root": "review",
  "sources": ["Node.cs"],
  "ownership_candidates": [
    {"qualified_name": "Spec.Node", "candidate": "rc_ref_cell"}
  ]
}
```

Allowed candidate spellings are `box`, `rc_ref_cell`, `arc_mutex`,
and `external_gc`. They are review hypotheses, **never a converter
configuration or an instruction to emit Rust**. Duplicate/unknown
candidates and proposals for static-only classes are rejected.
Candidate order and source order do not change the report.

Each instance-class decision remains `blocked` and carries
source-located unmet requirements for CLR reference identity, GC,
nullable handles, alias exclusivity, missing compiler/runtime parity,
and missing native class emitter. The gate merges C5.8 escape-site
evidence with unresolved C5.4 type edges, static/field lifetimes, and
field-reference cycles. No escape-site evidence is **not** proof of
unique ownership. A static class is `not_applicable`; it is never
treated as an instance reference.

`review_complete=true` means only that the bounded inventory and
candidate matching worked; `ownership_resolved`, `native_ready`,
`native_compiler_checked`, and `verified_against_original` always
remain false. The CLI prints JSON diagnostics when requested, then
returns a non-zero exit code: there is no successful class ownership
gate or native class emitter to accidentally ship. Tests are authored
only; no Cargo/.NET tests, CI, self-hosted runners or main changes.

Input hardening: duplicate candidate requests never overwrite the first
proposal and always invalidate the review. Proposal JSON rejects unknown
fields, fake proof flags, and unrecognized candidate names. Acyclic field
graphs are **not** treated as ownership proofs.

## C5.10 class lowering semantic contract (source-only; NOT codegen)

`design_reference_class_contracts(root, sources, requests)` and
`rustify-csharp class-contract <manifest.json> [--json]` expose
`rustify/csharp-reference-class-contract@1`.

The contract gathers C5.4 exact/unbound declaration type sites,
C5.8 source-only escape hazards and C5.9 ownership requirements
without upgrading any evidence to a proof. Each **instance class**
gets 16 explicit unproven semantic obligations: CLR type identity,
allocation/constructor effects, nullable handles, aliases, shared
field/static state, inheritance/dispatch, expression effects,
return/capture lifetime, GC/cycles/finalizers, exceptions/disposal,
thread/async behavior, reflection/interop, ownership representation,
class emitter, native compiler checks and CLR differential parity.
Static classes instead receive six **static-only** unproven
obligations, without inventing an instance handle.

`type_sites[]` records the declared C# type, C5.4 resolution,
source span, and a **future intended** IR operation. The operation
names are *contract placeholders*, not existing universal-IR
constructors or emitted code. `escape_sites[]` retains C5.8
evidence level and exact source spans. `unmet_ownership_requirements[]`
holds C5.9 candidate checks. A class with zero methods/fields
**still has obligations**: an empty syntax-risk inventory cannot
prove unique ownership or CLR behavior.

The same bounded manifest as `class-ownership` is supported;
`ownership_candidates` is optional and must be typed. An empty
list adds no approval; unknown/duplicate/static-class proposals
fail closed. In the JSON output `contract_catalogued` means only
the source/contract inventory succeeded. Every obligation is
`unproven`, every instance-class disposition is `blocked`,
and all compiler/native/original-parity flags are false.
`class-contract` intentionally exits nonzero **even when its
JSON catalogue is complete**, and writes no Rust. New tests are
authored but not executed. JS/TS main, CI and self-hosted runner
remain untouched.

## C5.11 C# class declaration IR skeleton (unverified)

`build_reference_class_ir(root, sources, ownership_requests)` and
`rustify-csharp class-ir <manifest.json> [--json]` expose
`rustify/csharp-class-ir-skeleton@1`. This is a separate declaration
inventory, **not** the universal native Rust-lowering IR.

It records each class's source identity, static/instance kind, modifiers,
base type slots, fields, explicit constructors, overloaded methods and
properties. Every declared type slot is grounded to a C5.4 graph edge:
`declared_class`, `builtin_value`, or a named unresolved type.
The representation of declared classes remains
`reference_identity_unresolved` (not `Box/Rc/Arc`).

Field initializers, constructor initializers, methods and property
accessors store **opaque source spans** with `lowering=unlowered`;
they are never executable Rust. A missing declared constructor is
marked `implicit_default_semantics_unresolved`, never synthesized.
All C5.10 unproven contract domains remain linked to each class.
Unsupported declarations and graph/contract mismatches produce
explicit blockers, never silently skipped.

`declarations_catalogued` means syntax and graph matching succeeded,
not CLR parity. All readiness/verification flags remain false.
`class-ir` emits JSON diagnostics when requested but always exits
nonzero and writes no `.rs` file. No Cargo/.NET testing or CI/runner
execution was performed. Main and active JS/TS remain untouched.

Static-only classes have no implicit instance constructor; their IR marks it `not_applicable_static_class`.

Header hardening: primary constructors, generic/attributed class headers and attributed members are blocked until metadata, capture and initialization semantics are explicitly modeled.

## C5.12 source-linked class IR semantics (unverified)

The read-only `link_reference_class_ir_semantics(root, sources,
ownership_requests)` and `rustify-csharp class-semantics <manifest.json>
[--json]` expose `rustify/csharp-class-ir-semantics@1`.

Each C5.11 class IR declaration is retained unchanged and linked with
C5.5 straight-line handle traces, C5.6 identity/null observations,
C5.7 bounded branch-null refinements and C5.8 possible escapes.
**Method identity = source file + fully qualified owner + exact
source start/end span**, never a name-only match: overloads cannot
share evidence. Unmatched successful traces explicitly block linkage.

Each method retains both successful bounded traces when available,
plus a non-duplicated identity observation stream (prefer branch
flow when guards are present). Failed/unsupported methods remain in
the declaration with source-located diagnostics and unbound effects.
Constructors have separate **opaque** semantic records, because
C5.5/C5.7 do not analyze their effects. Class-wide escape evidence
also preserves field initializer/static lifetime hazards.

`source_evidence_linked` only means deterministic source evidence
linking completed, not that CLR behavior was proven or executable
Rust exists. `executable_semantics_resolved`, `native_ready`,
`native_compiler_checked`, and `verified_against_original`
are always false. The CLI reports JSON then exits nonzero. No
native emission, original-program checks, Cargo, CI, runner or
main changes; tests authored without execution.

## C5.13 symbolic CLR reference operation IR (NOT executable; unverified)

`catalogue_reference_operations(root, sources, ownership_requests)`
and `rustify-csharp class-ops <manifest.json> [--json]` expose
`rustify/csharp-reference-ops@1`.

C5.13 maps the **full-method** C5.5 alias traces and C5.7 bounded
null-flow traces, C5.6/C5.12 selected identity observations and
C5.8 potential escape sites to *typed, tagged, source-located*
`ClassReferenceOp` variants:

- `parameter_handle`, `copy_handle`, `new_handle_candidate`,
  `null_handle`, `return_handle`
- `null_flow_state` (guard true/false, join, local/assignment),
  `identity_predicate` (object.ReferenceEquals and `is null`)
- `potential_escape` for source-only calls, field writes, byref,
  closures, return/storage/lifetime hazards
- `unresolved_effect` for missing flow analyses, constructor
  execution, field initialization, property accessors and unknown
  trace events

An alias copy is **never a Rust move**, and a source `new` is
**not** a proven native heap allocation. C5.5 local handle events
are used when a straight-line trace exists; otherwise bounded
C5.7 branch events are used. Observations are taken once from
C5.12, preventing duplicate identity claims from the two passes.
Unsupported methods and constructors remain represented as opaque
effects rather than being dropped.

All methods are still matched by exact file/owner/span via C5.12.
Each method/constructor has its own operations; field/static/property
sites appear in a separate class-scope stream. An instance class
with no explicit constructor retains an unresolved implicit-default
constructor marker. Type declarations, unproven C5.10 domains and
C5.9 ownership gate remain intact.

`source_ops_catalogued=true` means **only** that the syntactic
operation inventory was assembled. `ownership_resolved`,
`executable_semantics_resolved`, `native_ready`,
`native_compiler_checked` and `verified_against_original`
are always false. The CLI reports JSON then exits nonzero and
never emits any Rust class. No formatting, Clippy, build, tests,
Cargo, original CLR execution or self-hosted runner in this phase;
C5.13 commits include `[skip ci]` on the C# research branch.

## C5.14 source-bound reference operation integrity gate (unverified)

`audit_reference_operations(root, sources, ownership_candidates)`
returns the normal read-only `rustify/csharp-reference-operation-gate@1`
report. The separate `validate_reference_operations_against_sources(
root, sources, ownership_candidates, candidate)` **replays C5.13
from the supplied original source** and compares a supplied typed
candidate report with the regenerated canonical declaration/operation
inventory. Neither function accepts independent proof metadata.

The gate checks each source-located class, method and constructor by
exact identity and byte span. It detects report/schema/root mismatch,
class duplication or omission, forged native/ownership/compiler/parity
flags, altered handle origins, removed potential escapes or unresolved
effects, changed method signatures, out-of-scope/invalid UTF-8 spans,
unsupported identity results, and incorrect branch/unknown-effect
tags. An unsupported method stays explicitly unresolved; constructors
and implicit default initialization cannot be reclassified as safe.

`source_integrity_valid=true` means only **the supplied symbolic
report equals the independently replayed, bounded source analysis**
and its structural invariants hold. It does **not** discharge C5.10
type/ownership/GC/exception/thread/CLR parity obligations. Every
class keeps its full unproven domain list and `disposition=blocked`.
`ownership_resolved`, `executable_semantics_resolved`,
`gate_passed`, `native_ready`, `verified_against_original`
and `native_compiler_checked` are unconditionally false.

`rustify-csharp class-op-gate <manifest.json> [--json]` uses the
same bounded manifest and optional typed ownership proposals,
produces audit JSON or a text summary, **always exits nonzero** and
writes no Rust. Regression tests are authored but not executed.
This research-only phase does not invoke fmt, Clippy, tests, CI or
the self-hosted runner.

The whole typed C5.13 report (including its blocker list and all top-level flags) must match source replay; per-class matches alone never suffice.

## C5.15 bounded source-only control-flow shapes (unverified)

`catalogue_reference_flow_shapes(root, sources, ownership_requests)`
and `rustify-csharp class-flow <manifest.json> [--json]` expose
`rustify/csharp-reference-flow-shape@1`.

After the C5.14 independent source replay gate succeeds, C5.15
builds a **syntactic routing graph**, not an executable Rust CFG:

- `entry`, `statement`, `guard`, `merge`, `return`, `exit`
  nodes linked with `start`, `next`, `true`, `false`,
  `return` and `fallthrough` edges for bounded braced `if/else`
  and straight-line statements
- `opaque_body` for methods whose C5.5/C5.7 reference flow was
  not fully traced; `unresolved` nodes for unexpected syntax
- stable operation indices pointing into the **original C5.13
  method operation vector**, never duplicate generated operations
- source spans for nodes and each event; guard-state nodes attach
  to the exact condition, join observations to the matching
  `if` source span, and parameter observations to the entry
- nested-brace depth 8 and statement budget 512; unsupported loops,
  switch, try/throw and unclassified control flow are blocked with
  explicit source diagnostics, never silently omitted

All class, constructor, property and field/init hazards are retained
unchanged inside each class's `operations` field. Method shape
categories are `straight_line_shape`, `null_branch_shape` and
`opaque_unresolved`. Even if `source_shapes_catalogued=true`,
opaque method bodies are **not** claimed to be executable. True/false
edges describe *source branch syntax*, not proof of reachability.
An early return bypasses a later source join; unclassified
post-return source statements produce blockers instead of disappearing.

`executable_flow_proven`, `ownership_resolved`, `native_ready`,
`native_compiler_checked`, `verified_against_original`
always remain false. The read-only CLI always exits nonzero and
never writes Rust. Formatting, Clippy, build, tests and runner/CI
remain intentionally deferred for C5.15.

C5.5 whole-if analysis blockers are anchored to the syntactic merge (or guard for terminal branches), rather than being dropped; merged arms receive explicit `merge` edges while empty branches preserve their true/false labels.

## C5.16 bounded reference state propagation (unverified)

`propagate_reference_states(root, sources, ownership_candidates)`
and `rustify-csharp class-flow-state <manifest.json> [--json]` expose
`rustify/csharp-reference-state-flow@1`.

C5.16 **reuses exact C5.13 symbolic operations, the C5.14 source
replay integrity gate and the bounded C5.15 source CFG**. For each
successfully source-traced method, a deterministic worklist tracks
per-slot symbolic `null`, `nonnull_at_new`,
`nonnull_by_guard`, `maybe_null` or `unknown` states.
Source-declared exact class parameter types seed `maybe_null`.
Straight-line copy, allocation candidate and null-assignment
operations update state; C5.7 `local`/`assignment` events update
branch-local states. Guard refinements propagate **only on their own
true or false outgoing edge**; an unreachable source branch omitted
by the bounded C5.7 analyzer is not treated as proven reachable.

When two paths reach the same merge, definite null is retained only
if both paths are null; definite non-null only if both are non-null.
Conflicting facts widen to `maybe_null`, missing slots widen to
`unknown`; conflicting symbolic origins are dropped instead of
inventing shared heap identity. Early `return` paths go directly
to `exit`, never into a later branch merge. `join` observations
from C5.7 are **checked**, not applied as instructions: incompatible
null-vs-nonnull claims produce blockers, and a weaker comparison
is marked `inconclusive`.

Output retains every C5.15 graph, class type, constructor,
potential escape and unproven obligation. Each CFG node and edge
gets an optional ordered symbolic-state snapshot; `None` means
no source-only evidence path. Opaque/untraced methods remain
unpropagated, not silently treated as safe. Loop, switch, exception,
reflection, field effects, class ownership, constructor execution
and CLR runtime reachability are still unsupported.

`source_states_catalogued` only means the bounded inventory was
assembled without structural blockers. It does **not** mean every
method was analyzed. `all_methods_symbolically_traced` is separate
and still **not** a runtime proof. Every `native_ready` flag,
`executable_flow_proven`, `ownership_resolved`,
`native_compiler_checked` and `verified_against_original`
remain false. The CLI always exits nonzero and writes no Rust.
Tests, build, rustfmt, Clippy and self-hosted CI are deferred.

## C5.17 branch-conditioned reference escapes and effects (unverified)

`catalogue_reference_effect_routes(root, sources, ownership_candidates)`
and `rustify-csharp class-effects <manifest.json> [--json]` expose
`rustify/csharp-reference-effect-routes@1`. This phase works only
from C5.13 source-located reference operations, C5.14 source replay,
C5.15 bounded CFG edges, and C5.16 symbolic state reachability.
No new CLR behavior is inferred by recognizing a call or field write.

Potential source sites include returns of reference handles, `new`
or constructor effects, field/property/array storage, static roots,
external calls and argument escapes, byref/closure/async hazards,
and explicit unresolved-analysis effects. Each site is anchored to
**one exact C5.13 operation index** and source CFG node. Sites from
untraced methods remain visible as `opaque_unresolved`, not silently
excluded. Constructor sites and class-scoped initializer/property/
implicit-constructor hazards are retained separately without
pretending constructor execution order was traced.

A bounded worklist propagates effect-site sets only over C5.16
`source_path_reached` edges. A merge unions `may` sites and
intersects the sites present on **all traced source paths**; early
returns contribute only to their exit path, never to sibling branch
join nodes. A source site on a branch omitted from bounded C5.16
evidence remains `not_traced_on_bounded_paths`, **not** proved
unreachable in the CLR. A method with an opaque trace gets no
runtime route summary; its risks are preserved in its sites.

`source_effects_catalogued` means a structural risk inventory was
assembled, and `all_methods_with_traced_paths` describes bounded
source-path coverage, not CLR safety. `effects_resolved`,
`escapes_proven_safe`, `ownership_resolved`, `native_ready`,
`native_compiler_checked`, and `verified_against_original`
are **always false**. Even empty effect sets never certify a pure
method. The CLI prints diagnostics/JSON and always exits nonzero.
Tests, fmt, Clippy, build, CI and the self-hosted runner are
intentionally not run in C5.17.

## C5.18 reference lifetime/ownership obligations (source-only, unverified)

`catalogue_reference_lifetime_constraints(root, sources, requests)`
and `rustify-csharp class-lifetime <manifest.json> [--json]` join
C5.17 potential effect routes to C5.9 candidate review and C5.10's
unchanged unproven semantic domains. Per-method, constructor and
class-scope obligations preserve exact source spans and original
operation indices. Call-return aliases, stored/retained references,
external arguments, byref and constructor effects remain potential
risks whether or not the bounded source path was traced.

Missing source effects NEVER imply a lifetime proof: even an empty
class retains an explicit mandatory CLR identity/GC/finalization
(or static-root) obligation. `source_effects_catalogued` and
`constraints_catalogued` record inventory assembly only;
`lifetimes_proven`, `ownership_resolved`, `native_ready`,
`verified_against_original` and `native_compiler_checked`
remain false. No policy is selected and no Rust class is emitted.

## C5.19 ownership candidate matrix (unverified)

`review_reference_policy_matrix(root, sources, ownership_candidates)`
and `rustify-csharp class-policy-matrix <manifest.json> [--json]`
compare four **blocked** proposals per instance class: `Box`,
`Rc<RefCell>`, `Arc<Mutex>`, and an external GC bridge.
No proposal is silently selected. A request only sets
`explicitly_requested=true` on that hypothesis. All retain
C5.18 source risks, C5.9 requirements and C5.10 semantic domains;
each model adds a distinct alias/cycle/thread/locking/GC concern.

CLR static-only classes have no instance ownership candidates.
`candidate_matrix_catalogued` is a source-review inventory flag,
not a safety result. `policy_selected`, `ownership_resolved`,
`native_ready` and compiler/CLR parity fields are always false.
No Rust codegen occurs; the CLI returns failure after diagnostics.

## C5.20 consolidated fail-closed class readiness preflight (unverified)

`audit_reference_class_readiness(root, sources, requests)` and
`rustify-csharp class-readiness <manifest.json> [--json]`
check C5.14 independently replayed source operations against the
C5.19 candidate matrix (which retains C5.18 lifetime constraints,
C5.17 potential effects and C5.10 semantic obligations).
Source identities, class spans and obligation domains must match;
missing or duplicated classes fail closed.

The machine-readable checklist explicitly distinguishes
`source_catalogued`, `source_mismatch`, `unproven` and
`implementation_missing`. Missing capabilities include the
native class runtime and emitter, CLR-equivalent ownership/GC,
Rust compiler validation, differential original CLR oracle and
exception/async parity. Source inventory consistency is NEVER
promoted to runtime approval: `readiness_gate_passed`,
`ownership_resolved`, `native_ready`, `class_runtime_implemented`,
`compiler_evidence_present`, `clr_parity_evidence_present`
and `verified_against_original` remain false. This diagnostic
CLI **always exits nonzero and never emits Rust**.

C5.18-C5.20 were authored on the C# research branch with
`[skip ci]`. Tests and fixtures were written but NOT run;
rustfmt/Clippy/build/self-hosted runner remain deferred.

## C5.22–C5.26 experimental class VM (not yet verified)

Branch: `feat/csharp-c5-22-25-executable-slice`. A restricted single
`sealed class` can now be lowered from source AST to a Rust-owned
object-ID/alias/field VM, simulated with explicit manifest JSON commands,
and rendered as a **non-production** Rust `Rc<RefCell>` class preview
with `class-preview`. The `class-simulate` action executes the *Rust
model*, never arbitrary source C#; `class-preview` only writes a new
`.rs` file. Reference-typed fields, cycles/GC/weak refs, inheritance,
generics, overloads, statics, reflection, events and async remain outside
the native-preview slice. C5.20 still denies production class emission.
Authored tests and fixtures exist but have **not been executed**; all
compiler/CLR parity flags remain false. See
[`docs/C5_22_26_CLASS_VM_IMPLEMENTATION.md`](../../docs/C5_22_26_CLASS_VM_IMPLEMENTATION.md).


## C5.27–C5.35 bounded differential source harness (authored only)

The feature branch adds `class-harness <manifest.json> <new-dir>`,
`class-parity <manifest.json> <clr.stdout> <native.stdout>`, and
`class-diff-preflight <manifest.json>`. The first writes a **new**
self-contained C# oracle source/project package and native Rust harness
source; the second compares *already supplied* recordings strictly and
reports three-way VM discrepancies; the third remains an always-denied
source/model readiness checklist. None runs or builds C# automatically;
`main` and the C5.20 deny gate are untouched. Matching outputs are not
trusted CLR-origin evidence or production class readiness. The three new
scenario fixtures cover null identity, wrapping int32 and an unsupported
null-deref case. No formatter, tests, Clippy, build, runner or CLR oracle
has been executed. See
[`docs/C5_27_35_CLASS_DIFFERENTIAL_HARNESS.md`](../../docs/C5_27_35_CLASS_DIFFERENTIAL_HARNESS.md).


## C5.36–C5.43 negative-path class probes (not verified)

`class-fault-witness <manifest.json> [--json]`:
validate a **VM-observed** final null field read, intentionally nonzero.
`class-fault-harness <manifest.json> <new-dir> [--json]`:
write source-only C# typed-catch and native Rust Option fault adapter.
`class-fault-parity <manifest.json> <clr.stdout> <native.stdout> [--json]`:
compare complete caller-provided negative-path recordings against VM
witness; does not execute original source or prove CLR provenance.
`class-fault-corpus <manifest.json> [--json]` and
`class-fault-corpus-write <manifest.json> <new-dir> [--json]`:
derive/read or explicitly save per-field future negative scenarios.
No GUI, CLR bridge, foreign runtime, auto-restore or background execution.
All tests/formatter/compilers/differential checks are deferred.
Docs: [C5.36–43 contract](../../docs/C5_36_43_CLASS_FAULT_DIFFERENTIAL.md).


### C5.44–C5.45 fault-parser hardening (unverified)

A source+complete-scenario checksum is now bound to the VM witness;
impossible null allocations, noncanonical object IDs and mismatched
witness checksums fail closed. No CLR/native compiler or behavior
test has run. [Details](../../docs/C5_44_45_FAULT_HARDENING.md).
