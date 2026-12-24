Editor provides a code editing surface with a live line-number gutter, fold toggles, Tab indentation, and status readout.

> Built on the headless `dioxus_primitives::Editor` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add editor`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Editor;
```

## Component Structure

```rust
Editor::Root {
    default_value: "fn main() {
    println!("hi");
}".to_string(),
    language: "rust".to_string(),
    Editor::Toolbar { "main.rs" }
    Editor::Body {
        Editor::Gutter {}
        Editor::Input {}
    }
    Editor::Status {}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Editor::Root` | `dioxus_primitives::Editor::RootProps` | `Editor::Root` sub-component. |
| `Editor::Toolbar` | `dioxus_primitives::Editor::ToolbarProps` | `Editor::Toolbar` sub-component. |
| `Editor::Body` | `dioxus_primitives::Editor::BodyProps` | `Editor::Body` sub-component. |
| `Editor::Gutter` | `dioxus_primitives::Editor::GutterProps` | `Editor::Gutter` sub-component. |
| `Editor::Input` | `dioxus_primitives::Editor::InputProps` | `Editor::Input` sub-component. |
| `Editor::Status` | `dioxus_primitives::Editor::StatusProps` | `Editor::Status` sub-component. |

## Props & API Reference

### `Editor::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<Option<String>>` | `default` | Controlled code text value. |
| `default_value` | `String` | `default` | Initial code text when uncontrolled. |
| `on_value_change` | `Callback<String>` | `default` | Callback invoked whenever the code text changes. |
| `language` | `ReadSignal<String>` | `"rust"` | Language identifier shown in `Status` and `data-language`. |
| `read_only` | `ReadSignal<bool>` | `default` | When `true`, editing is disabled. |
| `aria_label` | `String` | `"Code editor"` | Accessible label for the editor workspace. |

### `Editor::Input`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Code input"` | Accessible label for the code `<textarea>`. |
| `tab_size` | `usize` | `4` | Number of spaces inserted on `Tab`. Defaults to `4`. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-active` | Present on the active navigation link, step, or item. |
| `data-editor-body` | State or structural hook `data-editor-body` applied by the primitive. |
| `data-editor-fold` | State or structural hook `data-editor-fold` applied by the primitive. |
| `data-editor-gutter` | State or structural hook `data-editor-gutter` applied by the primitive. |
| `data-editor-input` | State or structural hook `data-editor-input` applied by the primitive. |
| `data-editor-line-number` | State or structural hook `data-editor-line-number` applied by the primitive. |
| `data-editor-root` | State or structural hook `data-editor-root` applied by the primitive. |
| `data-editor-status` | State or structural hook `data-editor-status` applied by the primitive. |
| `data-editor-toolbar` | State or structural hook `data-editor-toolbar` applied by the primitive. |
| `data-folded` | State or structural hook `data-folded` applied by the primitive. |
| `data-folded-count` | State or structural hook `data-folded-count` applied by the primitive. |
| `data-language` | State or structural hook `data-language` applied by the primitive. |
| `data-lines` | State or structural hook `data-lines` applied by the primitive. |
| `data-readonly` | Present when the control is read-only. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="region"`, `role="toolbar"`
- **ARIA Attributes:** `aria-expanded`, `aria-label`

| Key | Action |
| :--- | :--- |
| `Tab` | Moves focus sequentially between interactive elements or traps focus inside modals. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Editor`.
