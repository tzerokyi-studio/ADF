# Capability index (experimental)

[Canonical registration Quark](capabilities.json). The manifest points to domain-owned shards. Use exact IDs or domain selection; the derived locator is machine-only. Full views are explicit audit operations. Edit the owning shard; after an authorized change run `python3 tools/analyze/capability_lookup.py --refresh-index` to regenerate navigation. Never edit the locator by hand.

`python3 tools/analyze/capability_lookup.py --browse` → `--browse --domain <choice>` → `--browse --domain <choice> --role <choice>` → `--id <choice>`.

Exact ID → owner entry. Roles are effects, not stages. Selection is not authority, admission or behavior proof.

## 水 Water — Explore

`python3 tools/analyze/capability_lookup.py --role Explore`

## 金 Metal — Analyze

`python3 tools/analyze/capability_lookup.py --role Analyze`

## 火 Fire — Transform

`python3 tools/analyze/capability_lookup.py --role Transform`

## 土 Earth — Verify

`python3 tools/analyze/capability_lookup.py --role Verify`

## Combined roles

`python3 tools/analyze/capability_lookup.py --markdown` — combined-role section.

## 木 Wood — Branch Presets

`python3 tools/analyze/capability_lookup.py --role Preset`

All entries remain candidates. Proof, implementation, authority and semantic applicability stay at their owners.
