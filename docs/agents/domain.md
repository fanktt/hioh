# Domain Docs

## Before exploring, read these

- `CONTEXT.md` at the repo root.
- `docs/adr/` for ADRs touching the area being changed.

If these files do not exist, proceed silently. Create them lazily when domain terms or architectural decisions are resolved.

## File structure

Single-context repository:

```text
/
├── CONTEXT.md
├── docs/adr/
│   ├── 0001-example-decision.md
│   └── 0002-another-decision.md
└── src/
```

## Use the glossary's vocabulary

When naming domain concepts in issue titles, refactor proposals, hypotheses, or tests, use the terms defined in `CONTEXT.md`. If a needed concept is missing, reconsider the terminology or note the gap for domain modeling.

## Flag ADR conflicts

If work contradicts an existing ADR, surface it explicitly rather than silently overriding it.
