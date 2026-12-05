# shadcn — domain effect candidates

| Key | Value |
| --- | --- |
| In | Actual installed toolkit/version/target + authorized subject |
| Shared | [Declarative](declarative.md), [web effects](react.md), [UI/SSR effects](vue.md), [Tzaim contract](../CONTRACT.md) |
| Entry | Compatible installed API; optional dependencies only when authorized |
| Out | Actual artifact/observation/error; runtime proof separate |

## registry-intake

| Key | Value |
| --- | --- |
| In | authorized component change + actual project/base |
| API | inspect components.json aliases/base/registries; CLI init/add with selected version and base, supported dry-run/diff/view before writing; approved registry item URL/name, preserve local component edits; preset/apply or blocks only when selected; check registry:base/font types and env-backed registry config |
| Data | [shadcn-registry-base](../quarks/shadcn-registry-base.json) |
| Boundary | registry content untrusted; review files/dependencies/license; no secret exposure or automatic latest install, no overwrite without scope |
| Out | reviewed source diff / component |

## semantic-composition

| Key | Value |
| --- | --- |
| In | installed primitive/base + intended role |
| API | Radix asChild only if exposed and exactly one compatible child; Base UI render prop only if supported; React Aria actual anchor for navigation/button for action; forward ref/events without duplicate action |
| Data | [shadcn-registry-base](../quarks/shadcn-registry-base.json) |
| Boundary | T04/T05a/T17; test keyboard/focus and DOM role; no nested interactive elements |
| Out | semantic control |

## select-control

| Key | Value |
| --- | --- |
| In | selected value + options |
| API | Select/SelectTrigger/SelectValue/SelectContent/SelectItem; controlled or default state as intended; label and keyboard |
| Boundary | preserve actual selection and disabled state; use native control where appropriate |
| Out | selected value |

## command-search

| Key | Value |
| --- | --- |
| In | command IDs + query + groups |
| API | Command/CommandInput/CommandList/CommandGroup/CommandItem; stable ID and actual command handler; filter or server results with clear empty state |
| Boundary | T04/T07; keyboard/escape, no duplicate action or untrusted HTML labels |
| Out | command selection |

## section-disclosure

| Key | Value |
| --- | --- |
| In | section identities + intended single/multiple policy |
| API | Tabs/TabsList/TabsTrigger/TabsContent with controlled/default value; Accordion/Item/Trigger/Content single or multiple and collapsible only where intended |
| Boundary | T11/T17; correct semantics, keyboard and selected state; don't use tabs for unrelated route without owner decision |
| Out | active sections |

## sidebar-layout

| Key | Value |
| --- | --- |
| In | existing shell + navigation state |
| API | SidebarProvider/Sidebar/SidebarContent/SidebarTrigger if chosen; stable role and responsive open state; existing fixed affordances |
| Boundary | T03/T05a/T11/T12; no forced shell, no duplicate settings/theme controls; actual responsive focus |
| Out | navigation layout |

