# Service readiness proof (木) — experimental composition candidate

**Trigger:** a service must demonstrate the distinction between process liveness, readiness for a specified workload and actual admission during startup, dependency loss/recovery or draining. Not a deployment controller, mandatory HTTP health scheme or authorization to disrupt live dependencies.

| Role | Existing connection |
| --- | --- |
| 水/金 | Use execution-path and actual provider observations to establish service/version identity, required dependency capabilities, relevant workload and admission boundary. A process response or trivial dependency query alone need not prove workload readiness. Establish expected lifecycle transitions and permitted fault injection before execution. |
| 火/土 | Use [verification-provider-proof](verification-provider-proof.md) and [verifier-sensitivity](verifier-sensitivity.md) to exercise the real scoped route and observable workload, including representative startup, unavailable/incompatible dependency, recovery and drain conditions where required. Observe actual accepted/refused work separately from health responses. |
| 土/木 | Compare observed transition and admission evidence with the adopted service contract; preserve UNKNOWN for unobserved routes or transitions. Restore owned test dependencies and verify teardown. For actual deployment/traffic advancement use the existing rollout owner and authorization; in-flight completion or cancellation needs its own evidence. |

Do not force dependency checks into liveness if the owner's restart contract does not require them. No new atom, orchestrator, probe schema, timeout defaults or production mutation grant. Direct smoke checks or ordinary harness work bypass this composition.

[Local fixture](../experiments/fixtures/ecc_readiness_probe.py) demonstrates actual loopback HTTP and SQLite responses: SELECT 1 succeeds before the required schema is available; readiness and admission recover after schema creation and refuse during dependency loss/drain while liveness remains successful. This is a sequential synthetic service, not Kubernetes or Docker behavior, load-balancer removal, in-flight draining, concurrent races or a real production readiness guarantee.
