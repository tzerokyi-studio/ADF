# html-tailwind — domain effect candidates

| Key | Value |
| --- | --- |
| In | Actual installed toolkit/version/target + authorized subject |
| Shared | [Declarative](declarative.md), [web effects](react.md), [UI/SSR effects](vue.md), [Tzaim contract](../CONTRACT.md) |
| Entry | Compatible installed API; optional dependencies only when authorized |
| Out | Actual artifact/observation/error; runtime proof separate |

## layer-order

| Key | Value |
| --- | --- |
| In | layer role + actual stacking context |
| API | z-* or approved custom property, fixed/sticky only when needed; negative z-index decoration only in intended isolated context |
| Boundary | T03/T11/T12; measure actual overlap, input and focus; no universal z-50 |
| Out | layer geometry |

## text-flow

| Key | Value |
| --- | --- |
| In | text role + measured width |
| API | typography plugin prose only if selected; leading/text scale owner tokens; text-balance for bounded headings; wrap-anywhere with min-w-0 for long tokens; truncate/line-clamp only with access to full value; flex-wrap gaps for tag collections |
| Example | [tailwind-layout-examples](../quarks/tailwind-layout-examples.json) |
| Boundary | T02/T06/T12; no clipped critical content or compulsory line height |
| Out | readable text |

## focus-style

| Key | Value |
| --- | --- |
| In | actual focus and action state |
| API | focus-visible:ring or equivalent, focus:ring when appropriate; disabled:* opacity/cursor plus actual disabled semantics; accessible contrast and unoccluded focus |
| Boundary | T04/T05/T17; do not remove outline without equivalent; no hover-only access |
| Out | visible state |

## hit-geometry

| Key | Value |
| --- | --- |
| In | control role + target environment |
| API | px/py/h/min-h/min-w, size-* for square geometry; preserve visual icon vs hitbox; SVG width/height where needed |
| Boundary | T05/T05a; approved fixed glyphs and actual hit geometry; no blanket source size |
| Out | target bounds |

## surface-style

| Key | Value |
| --- | --- |
| In | surface role + existing geometry and material |
| API | semantic bg/text opacity, radius/shadow tokens, spacing; hover shadow only if meaningful interaction and owner permits; negative margin only intended overlap |
| Boundary | T02/T05/T06/T15; no forced cards or decoration; actual contrast and layout |
| Out | surface |

## utility-build

| Key | Value |
| --- | --- |
| In | installed major + actual class consumers |
| API | v4 @source for non-detected paths, @utility for custom utility; map dynamic variants to complete literal tokens; v3 content config and default JIT; verify generated CSS |
| Data | [tailwind-compiler-versions](../quarks/tailwind-compiler-versions.json) |
| Boundary | include necessary sources only; no invented class string assembly or compulsory @apply; version-specific compiler |
| Out | compiled utilities |

## gradient-style

| Key | Value |
| --- | --- |
| In | approved color roles and direction |
| API | v4 bg-linear-to-* / version-appropriate gradient utility, from/via/to tokens; arbitrary value only where owner lacks correct token |
| Boundary | T02/T06/T15; contrast and actual paint, no decorative mandate |
| Out | gradient |

## dependent-style

| Key | Value |
| --- | --- |
| In | actual parent/sibling state |
| API | group-hover/group-focus-within/peer-checked or applicable state selector; keep DOM semantic state and keyboard equivalence |
| Boundary | no CSS-only deception or hover-only command |
| Out | dependent style |

