---
# Unique Prompt Flags

Prompt flags are unique and must never have aliases.

## Guidelines
 
- Assign a single canonical name to every prompt flag (for example, choose either `--oneline` or `--prompt`, never both).
- Never define aliases or secondary flag names in specifications, documentation, or CLI parser definitions (for example, do not use `alias`, `aliases`, `visible_alias`, or `visible_aliases` attributes in `clap`).
- Keep flag names consistent and unique across specs, architecture docs, README examples, and implementation code.
- Allow flags to have shortened forms, e.g. `--all` and `-a`, `--date` and `-d`.

## Validation Checklist

1. Confirm every prompt flag has exactly one canonical name.
2. [ ] Confirm no alias attributes (`alias`, `aliases`, `visible_alias`, `visible_aliases`) or alternate spellings are defined for prompt flags.
3. Confirm specifications, README examples, and parser definitions all reference the same single flag name.
