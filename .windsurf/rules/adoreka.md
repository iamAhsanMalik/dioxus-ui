# Windsurf Rules (`dioxus-ui`)

Follow [`AGENTS.md`](../../AGENTS.md) as the single source of truth.

- Keep `primitives/` 100% headless (zero CSS) and `components/` strictly opt-in styled.
- Organize every component as an independent vertical slice with composite submodules and <= 350 lines per file (or `// ALLOW_LARGE_FILE: <reason>`).
- Zero `unsafe`, zero `.unwrap()`/`.expect()`/`panic!()`, zero `Box::leak`/`Vec::leak`, zero `document::eval`.
- Run `./scripts/pre-pr.sh` before every PR and use Conventional Commits.
