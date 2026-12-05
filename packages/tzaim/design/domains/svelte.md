# Svelte — domain effect candidates

| Key | Value |
| --- | --- |
| In | Actual installed toolkit/version/target + authorized subject |
| Shared | [Declarative](declarative.md), [web effects](react.md), [hydration/guards](vue.md), [Tzaim contract](../CONTRACT.md) / [scoped CSS](angular.md#style-scope) |
| Entry | Installed supported API; optional dependency only when selected/authorized |
| Out | Actual artifact/observation/error; runtime proof separate |

## dom-action

| Key | Value |
| --- | --- |
| In | element + scoped behavior params |
| API | use:action={params}; legacy action return { update, destroy }; supported runes action/attachment cleanup with effect where appropriate |
| Boundary | only mounted DOM, exact listener cleanup; no global action leakage |
| Out | attached behavior |

## key-remount

| Key | Value |
| --- | --- |
| In | explicit reset identity + component |
| API | {#key id}...{/key}; remount only when reset intended; otherwise keyed each/retained owner |
| Boundary | old resource disposed; do not use to hide stale state; preserve focus if appropriate |
| Out | new instance |

