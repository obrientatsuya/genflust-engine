## Summary

<!-- What changes, and why. Link the issue: Closes #NNN. -->

## Type of change

- [ ] Bug fix
- [ ] Feature
- [ ] Documentation
- [ ] Refactor (no behavior change)
- [ ] Chore / CI / release

## How it was verified

<!-- Commands you ran and their result. A new behavior needs a test that failed first. -->

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo xtask arch-check
cargo xtask token-budget
```

## Checklist

- [ ] Linked issue or rationale above.
- [ ] Test added or updated (for behavior changes: failing test first).
- [ ] Public contracts, schemas and `llms.txt`/docs updated when they changed
      (`docs/versoes.md` gets a migration note for breaking pre-1.0 changes).
- [ ] `docs/estado.md` updated only when the handoff state changed.
- [ ] No secrets, no generated artifacts (`out/`, `target/`) and no local-only files.
