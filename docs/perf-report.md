# Performance report — AMD Ryzen 5 5600GT / Windows 11 (local, release)

hardware: AMD Ryzen 5 5600GT / Windows 11 (local, release) · profile: release · tier: release

| Metric | Observed | Target | Status |
|---|---:|---:|---|
| Binary size (release) | 5.00 MB | <= 5 MB | ok |
| Boot (`engine check`, median of 5) | 21.83 ms | <= 100 ms | ok |
| Idle RSS (`engine run` headless) | 6.05 MB | <= 30 MB | ok |
| Headless fps baseline | 12000 | 95% floor = 11400 | declared |
| Sample policy | warmup 60 + sample 300 ×2, profile release | — | declared |
release binary: `target/release/engine.exe` · boot/RSS binary: `target/release/engine.exe`
