Attachment displays uploaded or queued files with previews, metadata, progress bars, and removal actions.

> Built on the headless `dioxus_primitives::Attachment` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add attachment`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Attachment;
use dioxus_components::attachment::AttachmentStatus;
```

## Component Structure

```rust
Attachment::List {
    Attachment::Item {
        status: AttachmentStatus::Ready,
        Attachment::Name { "report.pdf" }
        Attachment::Meta { "1.2 MB" }
        Attachment::Remove {}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Attachment::List` | `dioxus_primitives::Attachment::ListProps` | `Attachment::List` sub-component. |
| `Attachment::Item` | `dioxus_primitives::Attachment::ItemProps` | `Attachment::Item` sub-component. |
| `Attachment::Preview` | `dioxus_primitives::Attachment::PreviewProps` | `Attachment::Preview` sub-component. |
| `Attachment::Name` | `dioxus_primitives::Attachment::NameProps` | `Attachment::Name` sub-component. |
| `Attachment::Meta` | `dioxus_primitives::Attachment::MetaProps` | `Attachment::Meta` sub-component. |
| `Attachment::Progress` | `dioxus_primitives::Attachment::ProgressProps` | `Attachment::Progress` sub-component. |
| `Attachment::Remove` | `dioxus_primitives::Attachment::RemoveProps` | `Attachment::Remove` sub-component. |

## Props & API Reference

### `Attachment::List`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Attachments"` | Accessible label for the attachment list. |

### `Attachment::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `status` | `ReadSignal<AttachmentStatus>` | `default` | Upload/processing status. Defaults to `AttachmentStatus::Ready`. |

### `Attachment::Progress`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<f64>` | `required` | Upload progress percentage (`0.0..=100.0`). |
| `aria_label` | `String` | `"Upload progress"` | Accessible label for the progress bar. |

### `Attachment::Remove`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the remove button is disabled. |
| `aria_label` | `String` | `"Remove attachment"` | Accessible label for removing this attachment. |
| `on_remove` | `Callback<()>` | `default` | Callback invoked when the remove button is clicked. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `AttachmentStatus` | `Pending`, `Uploading`, `Ready`, `Error` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-attachment-item` | State or structural hook `data-attachment-item` applied by the primitive. |
| `data-attachment-list` | State or structural hook `data-attachment-list` applied by the primitive. |
| `data-attachment-meta` | State or structural hook `data-attachment-meta` applied by the primitive. |
| `data-attachment-name` | State or structural hook `data-attachment-name` applied by the primitive. |
| `data-attachment-preview` | State or structural hook `data-attachment-preview` applied by the primitive. |
| `data-attachment-progress` | State or structural hook `data-attachment-progress` applied by the primitive. |
| `data-attachment-progress-bar` | State or structural hook `data-attachment-progress-bar` applied by the primitive. |
| `data-attachment-remove` | State or structural hook `data-attachment-remove` applied by the primitive. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-status` | Delivery, upload, or media load status (`loading`, `loaded`, `error`, `sent`). |
| `data-uploading` | State or structural hook `data-uploading` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="list"`, `role="listitem"`, `role="progressbar"`
- **ARIA Attributes:** `aria-label`, `aria-valuemax`, `aria-valuemin`, `aria-valuenow`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Attachment`.
