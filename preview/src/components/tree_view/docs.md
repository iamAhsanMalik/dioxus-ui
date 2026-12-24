TreeView renders hierarchical WAI-ARIA `tree` and `treeitem` nodes with expand/collapse and keyboard navigation.

> Built on the headless `dioxus_primitives::TreeView` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add tree_view`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::TreeView;
```

## Component Structure

```rust
TreeView::Root {
    default_expanded: vec!["src".to_string()],
    TreeView::Item {
        value: "src".to_string(),
        TreeView::Trigger {
            TreeView::Indicator {}
            "src"
        }
        TreeView::Content {
            TreeView::Item {
                value: "src/main.rs".to_string(),
                TreeView::Trigger { "main.rs" }
            }
        }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `TreeView::Root` | `dioxus_primitives::TreeView::RootProps` | `TreeView::Root` sub-component. |
| `TreeView::Item` | `dioxus_primitives::TreeView::ItemProps` | `TreeView::Item` sub-component. |
| `TreeView::Trigger` | `dioxus_primitives::TreeView::TriggerProps` | `TreeView::Trigger` sub-component. |
| `TreeView::Content` | `dioxus_primitives::TreeView::ContentProps` | `TreeView::Content` sub-component. |
| `TreeView::Indicator` | `dioxus_primitives::TreeView::IndicatorProps` | `TreeView::Indicator` sub-component. |

## Props & API Reference

### `TreeView::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Tree"` | Accessible label for the `role="tree"` container. |
| `expanded` | `ReadSignal<Option<Vec<String>>>` | `default` | Controlled list of expanded node values. |
| `default_expanded` | `Vec<String>` | `default` | Initial expanded node values when uncontrolled. |
| `on_expanded_change` | `Callback<Vec<String>>` | `default` | Callback invoked when the expanded set changes. |
| `selected` | `ReadSignal<Option<Vec<String>>>` | `default` | Controlled list of selected node values. |
| `default_selected` | `Vec<String>` | `default` | Initial selected node values when uncontrolled. |
| `on_selected_change` | `Callback<Vec<String>>` | `default` | Callback invoked when the selection changes. |
| `multi_select` | `ReadSignal<bool>` | `default` | Allow selecting multiple tree items simultaneously. |

### `TreeView::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `String` | `required` | Unique identifier for this node within the tree. |
| `disabled` | `bool` | `default` | Disable selection and expansion on this node. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-expanded` | Present when a tree node or disclosure is expanded. |
| `data-level` | State or structural hook `data-level` applied by the primitive. |
| `data-selected` | Present when the item, tab, option, or row is selected. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |
| `data-tree-content` | State or structural hook `data-tree-content` applied by the primitive. |
| `data-tree-indicator` | State or structural hook `data-tree-indicator` applied by the primitive. |
| `data-tree-item` | State or structural hook `data-tree-item` applied by the primitive. |
| `data-tree-root` | State or structural hook `data-tree-root` applied by the primitive. |
| `data-tree-trigger` | State or structural hook `data-tree-trigger` applied by the primitive. |
| `data-value` | State or structural hook `data-value` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="group"`, `role="tree"`, `role="treeitem"`
- **ARIA Attributes:** `aria-disabled`, `aria-expanded`, `aria-hidden`, `aria-label`, `aria-level`, `aria-multiselectable`, `aria-selected`

| Key | Action |
| :--- | :--- |
| `Enter` | Activates the focused control, selects the highlighted item, or commits inline edits. |
| `Space` | Toggles checkboxes/switches, activates buttons, or opens triggers. |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::TreeView`.
