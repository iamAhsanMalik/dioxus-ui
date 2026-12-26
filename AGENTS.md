# AI Agent & Engineering Standards (`dioxus-ui`)

This file is the **single canonical source of truth** for every human contributor and AI coding agent (Claude Code, Cursor, GitHub Copilot, Gemini CLI, Windsurf, Codex, OpenCode, Zed) working on `dioxus-ui` (the upstream UI pillar backing `adoreka-headless` and opt-in `adoreka-components` in `adoreka-kit`).

## 1. Headless-First & Vertical-Slice Architecture

1. **Strict Headless vs. Styled Separation:**
   - `primitives/` is **100% headless** — pure behavior, keyboard navigation, ARIA attributes, focus management, and state machines with **zero CSS and zero design-system opinions**.
   - `components/` is the **opt-in styled layer** — wraps `primitives/` with clean layered CSS (`@layer`) and design tokens.
   - Never import CSS or styled wrappers inside `primitives/`.
2. **Vertical-Slice & Composite Component Segregation:**
   - Every UI component MUST live in its own vertical-slice directory (e.g. `primitives/src/<component>/` and `components/src/<component>/`).
   - Split complex composite components (`Root`, `Trigger`, `Content`, `Header`, `Footer`, `Item`, `Context`) into dedicated submodules instead of dumping everything into one giant file.
   - **Zero Cross-Slice Private Coupling:** A component slice may import only shared utilities/hooks — never private internals of a sibling component.
3. **350-Line File Cap:**
   - Keep every new or refactored `.rs` file **≤ 350 lines**.
   - If a file genuinely requires more lines (e.g., complex ARIA/keyboard state machine), add `// ALLOW_LARGE_FILE: <specific technical reason>` within the first 10 lines; otherwise split into composite submodules.

## 2. Non-Negotiable Rust & CSS Standards

1. **Zero `unsafe`:** Never introduce `unsafe` blocks.
2. **Zero Panics & Zero Leaks in Production Code:** Never use `.unwrap()`, `.expect()`, `panic!()`, `todo!()`, `unimplemented!()`, `Box::leak`, or `Vec::leak` in component/render paths (unit tests only).
3. **Zero `document::eval`:** Prefer typed `web-sys` APIs gated behind `#[cfg(target_arch = "wasm32")]`.
4. **Stylelint & CSS Isolation:** Keep `.stylelintrc.json` green and never leak component styles into the `dx-docs-kit` documentation shell.
5. **Clippy Suppression Policy:** Every `#[allow(clippy::...)]` MUST have a single-line `//` rationale immediately above it.

## 3. Headless vs. Styled Preview Demos (`preview/`)

- Every component documentation page should clearly demonstrate both **Headless** behavior (`primitives/`) and **Styled** presentation (`components/`) so consumers can evaluate opt-in styling cleanly (Base UI style).

## 4. Mandatory Pre-PR Gate & Commit Hygiene

- Run `./scripts/pre-pr.sh` before pushing or opening any PR (or install the git hook once via `git config core.hooksPath .githooks`).
- Use Conventional Commits (`feat(primitives): ...`, `fix(components): ...`, `chore(ci): ...`) and scope each PR to a single component slice or concern.
