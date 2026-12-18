<div align="center">
  <h1>Dioxus UI</h1>
  <p><strong>Fast, accessible, Base UI–style compound components for Dioxus 0.8 — with zero <code>document::eval</code>.</strong></p>
</div>

---

**Dioxus UI** is a Rust-native UI component library for [Dioxus](https://dioxuslabs.com) built around two clean layers:

- **`dioxus-primitives`** — 40 headless, accessible compound component families using Rust-native PascalCase namespaces (`Select::Root`, `Dialog::Popup`, `Command::Input`, `NumberField::Increment`, `Resizable::Panel`, etc.) with **zero `document::eval`** (all browser DOM interactions use typed `web-sys` / `wasm-bindgen` RAII guards).
- **`dioxus-components`** — Thin styled wrappers built on `dioxus-primitives`. Use them directly as a Cargo crate or copy-paste individual components into your app via the component registry.
- **`preview`** — Interactive documentation and component gallery built with Dioxus UI itself, deployable as a static web site.

## API Style

Every component family is organized under a PascalCase Rust namespace with semantic parts:

```rust
use dioxus::prelude::*;
use dioxus_primitives::{Dialog, Field, Select};

#[component]
fn Example() -> Element {
    rsx! {
        Dialog::Root {
            Dialog::Trigger { "Edit profile" }
            Dialog::Backdrop {}
            Dialog::Popup {
                Dialog::Title { "Profile" }
                Dialog::Description { "Update your account settings." }
                Field::Root {
                    required: true,
                    Field::Label { "Role" }
                    Select::Root::<String> {
                        Select::Trigger {
                            Select::Value { placeholder: "Choose a role" }
                            Select::Icon { "▾" }
                        }
                        Select::Popup {
                            Select::Item::<String> { index: 0, value: "eng".into(), "Engineer" }
                            Select::Item::<String> { index: 1, value: "des".into(), "Designer" }
                        }
                    }
                }
                Dialog::Close { "Done" }
            }
        }
    }
}
```

## Component Families (40)

- **Overlays & Menus**: `AlertDialog`, `Command`, `ContextMenu`, `Dialog`, `HoverCard`, `Menu`, `Menubar`, `Navbar`, `Popover`, `Toast`, `Tooltip`
- **Forms & Inputs**: `Calendar`, `Checkbox`, `ColorPicker`, `Combobox`, `DatePicker`, `Field`, `Fieldset`, `Label`, `NumberField`, `RadioGroup`, `Select`, `Slider`, `Switch`, `TagGroup`, `Toggle`, `ToggleGroup`
- **Layout & Navigation**: `Accordion`, `AspectRatio`, `Collapsible`, `DragAndDropList`, `Resizable`, `ScrollArea`, `Separator`, `Tabs`, `Toolbar`, `VirtualList`
- **Display & Feedback**: `Avatar`, `Meter`, `Progress`

## Workspace Structure

- `primitives/` (`dioxus-primitives`): Headless, zero-eval compound primitives with WAI-ARIA roles, keyboard navigation, and `data-*` state attributes.
- `components/` (`dioxus-components`): Styled component layer and registry source (`components/src/components/<name>/`).
- `preview/`: Interactive docs & showcase app (builds to a static web site with `dx bundle --web`).
- `dioxus-attributes/`: Proc-macro helper for ergonomic `attributes!` merging.

## Development & Verification

```sh
# Format check
cargo fmt --all -- --check

# Host & WASM Clippy (zero warnings)
cargo clippy --workspace --exclude test-harness -- -D warnings
cargo clippy -p dioxus-primitives -p dioxus-components --target wasm32-unknown-unknown -- -D warnings

# Unit, SSR, and doc tests
cargo test --workspace --exclude test-harness

# Run the interactive docs site locally
dx serve -p preview --web
```

## Attribution & License

Derived from [DioxusLabs/dioxus-components](https://github.com/DioxusLabs/dioxus-components) and dual-licensed under [MIT](./LICENSE-MIT) and [Apache-2.0](./LICENSE-APACHE).
