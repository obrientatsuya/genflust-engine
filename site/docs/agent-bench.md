# Agent experience benchmark

Deterministic, reproducible CLI tasks evaluated by `cargo xtask agent-bench`.
Each attempt records command calls and estimated tokens (bytes/4) on real TOON/JSON output.

| Task | Format | Attempts | Calls | Tokens | Final ok |
|---|---|---:|---:|---:|---|
| diagnose-missing-art | toon | 1 | 3 | 123 | yes |
| ↳ attempt-1 | toon | 1 | 3 | 123 | yes |
| fix-failing-test | toon | 2 | 2 | 36 | yes |
| ↳ attempt-1 | toon | 1 | 1 | 33 | no |
| ↳ attempt-2 | toon | 1 | 1 | 3 | yes |
| inspect-state | toon | 1 | 3 | 303 | yes |
| ↳ attempt-1 | toon | 1 | 3 | 303 | yes |
| diagnose-missing-art | json | 1 | 3 | 153 | yes |
| ↳ attempt-1 | json | 1 | 3 | 153 | yes |
| fix-failing-test | json | 2 | 2 | 39 | yes |
| ↳ attempt-1 | json | 1 | 1 | 36 | no |
| ↳ attempt-2 | json | 1 | 1 | 3 | yes |
| inspect-state | json | 1 | 3 | 532 | yes |
| ↳ attempt-1 | json | 1 | 3 | 532 | yes |

Totals: TOON 8 calls / 4 attempts / 462 tokens vs JSON 8 calls / 4 attempts / 724 tokens (TOON/JSON token ratio 0.64).

Run: `cargo xtask agent-bench --out docs/agent-bench.md`.
