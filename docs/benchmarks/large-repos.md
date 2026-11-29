# Large repositories

The [Large repositories workflow](../../.github/workflows/large-repos.yml) clones each repository on a GitHub-hosted Ubuntu 24.04 runner, never on a user's computer, then times Grafit's interface with the real file list and the Rust backend with the app's own code. It runs weekly and on changes to the benchmark; the full report with backend timings is in each run's job summary.

Interface timings, 29 November 2026 ([run](https://github.com/ZeroDaylight0/github-GUI/actions/runs/46229079514)):

| Repository | Clone | Tracked files | Open | Flat sorted list | 20 scroll jumps | Search | Rows in the DOM | JS heap |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Linux kernel | `--filter=blob:none --single-branch` | 97 387 | 633 ms | 164 ms | 112 ms | 23 ms | 25 | 28 MB |
| nixpkgs (monorepo) | `--filter=blob:none --single-branch` | 56 086 | 699 ms | 94 ms | 189 ms | 24 ms | 25 | 32 MB |
| Chromium | `--filter=blob:none --depth 20000` | still running in the first run; see the workflow | | | | | | |

Only the rows in view are rendered, so memory and the DOM stay the same size whatever the repository.
