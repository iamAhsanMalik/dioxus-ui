Color picker used when the user needs to make a customized color selection.

> Built on the headless `dioxus_primitives::ColorPicker` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add color_picker`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::color_picker::{ColorPickerRoot, ColorPicker, ColorPickerTrigger, ColorPickerPopover, ColorPickerSelect};
```

## Component Structure

```rust
ColorPicker {
    // The currently selected color in the color picker.
    color,
    on_color_change: move |c: Hsv<encoding::Srgb, f64>| {
        // This callback is triggered when a color is selected in the popover.
        // The HSV parameter contains the selected color.
    },

    // Optional label on the trigger button.
    label: "Pick",
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `ColorPickerRoot` | `ColorPickerRootProps` | `ColorPickerRoot` sub-component. |
| `ColorPicker` | `ColorPickerProps` | `ColorPicker` sub-component. |
| `ColorPickerTrigger` | `ColorPickerTriggerProps` | `ColorPickerTrigger` sub-component. |
| `ColorPickerPopover` | `ColorPickerPopoverProps` | `ColorPickerPopover` sub-component. |
| `ColorPickerSelect` | `ColorPickerSelectProps` | `ColorPickerSelect` sub-component. |

## Props & API Reference

### `ColorPickerRoot`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `color` | `ReadSignal<Hsv<encoding::Srgb, f64>>` | `default` | The selected color |
| `on_color_change` | `Callback<Hsv<encoding::Srgb, f64>>` | `default` | Callback when color changes |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the color picker is disabled |
| `open` | `ReadSignal<Option<bool>>` | `None` | The controlled open state of the popover. |
| `default_open` | `bool` | `default` | The default open state when uncontrolled. |
| `on_open_change` | `Callback<bool>` | `default` | Callback fired when the open state changes. |

### `ColorPicker`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `color` | `ReadSignal<Hsv<encoding::Srgb, f64>>` | `default` | The selected color |
| `on_color_change` | `Callback<Hsv<encoding::Srgb, f64>>` | `default` | Callback when color changes |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the color picker is disabled |
| `label` | `Option<String>` | `default` | Optional label on the trigger button |
| `open` | `ReadSignal<Option<bool>>` | `None` | The controlled open state of the popover. |
| `default_open` | `bool` | `default` | The default open state when uncontrolled. |
| `on_open_change` | `Callback<bool>` | `default` | Callback fired when the open state changes. |

### `ColorPickerTrigger`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `label` | `Option<String>` | `default` | Optional label on the trigger button |

### `ColorField`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `label` | `Option<String>` | `default` | Optional label above the input field |
| `description` | `Option<String>` | `default` | Optional props for the text description element |

### `ColorSwatch`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `color` | `ReadSignal<Hsv<encoding::Srgb, f64>>` | `default` | The selected color |

### `ColorSlider`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `title` | `ReadSignal<String>` | `required` | — |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-dragging` | Present while a pointer or keyboard drag operation is active. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="group"`, `role="img"`
- **ARIA Attributes:** `aria-expanded`, `aria-label`, `aria-orientation`, `aria-roledescription`, `aria-valuetext`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::ColorPicker`.
