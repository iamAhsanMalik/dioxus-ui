Follow all Rust, Dioxus 0.8, headless-first (`primitives/`) vs. opt-in styled (`components/`), vertical-slice modularity, and accessibility standards defined in `AGENTS.md` at the repository root.

Non-negotiables:
- Keep `primitives/` 100% headless (zero CSS/theme coupling); opt-in styling lives strictly in `components/`.
- Never use `unsafe`, `.unwrap()`, `.expect()`, `panic!()`, `Box::leak`, `Vec::leak`, or `document::eval` in production code.
- Keep new or refactored `.rs` files <= 350 lines (or add `// ALLOW_LARGE_FILE: <reason>` in the top 10 lines); split composite components into dedicated submodules.
- Run `./scripts/pre-pr.sh` before opening any pull request and use Conventional Commits.
