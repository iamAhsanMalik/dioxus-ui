OtpInput renders segmented one-time passcode slots backed by a single `autocomplete="one-time-code"` input with auto-advance, Backspace, and multi-digit paste support.

> Built on the headless `dioxus_primitives::OtpInput` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add otp_input`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::OtpInput;
use dioxus_components::otp_input::OtpPattern;
```

## Component Structure

```rust
OtpInput::Root {
    length: 6,
    OtpInput::Group {
        OtpInput::Slot { index: 0 }
        OtpInput::Slot { index: 1 }
        OtpInput::Slot { index: 2 }
    }
    OtpInput::Separator {}
    OtpInput::Group {
        OtpInput::Slot { index: 3 }
        OtpInput::Slot { index: 4 }
        OtpInput::Slot { index: 5 }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `OtpInput::Root` | `dioxus_primitives::OtpInput::RootProps` | `OtpInput::Root` sub-component. |
| `OtpInput::Group` | `dioxus_primitives::OtpInput::GroupProps` | `OtpInput::Group` sub-component. |
| `OtpInput::Slot` | `dioxus_primitives::OtpInput::SlotProps` | `OtpInput::Slot` sub-component. |
| `OtpInput::Separator` | `dioxus_primitives::OtpInput::SeparatorProps` | `OtpInput::Separator` sub-component. |

## Props & API Reference

### `OtpInput::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `length` | `usize` | `6` | Total number of character slots (for example `6`). |
| `value` | `ReadSignal<Option<String>>` | `default` | Controlled OTP value. |
| `default_value` | `String` | `default` | Initial OTP value when uncontrolled. |
| `on_value_change` | `Callback<String>` | `default` | Callback fired whenever the sanitized OTP string changes. |
| `on_complete` | `Callback<String>` | `default` | Callback fired when the input reaches `length` characters. |
| `pattern` | `OtpPattern` | `default` | Allowed character class. Defaults to `OtpPattern::Numeric`. |
| `masked` | `ReadSignal<bool>` | `default` | Mask entered characters like a password field. |
| `disabled` | `ReadSignal<bool>` | `default` | Disable the input. |
| `aria_label` | `String` | `"One-time verification code"` | Accessible label for the underlying input element. |

### `OtpInput::Slot`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `usize` | `required` | Zero-based index of this character slot. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `OtpPattern` | `Numeric`, `Alphanumeric`, `Any` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-active` | Present on the active navigation link, step, or item. |
| `data-complete` | State or structural hook `data-complete` applied by the primitive. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-filled` | State or structural hook `data-filled` applied by the primitive. |
| `data-focused` | State or structural hook `data-focused` applied by the primitive. |
| `data-index` | State or structural hook `data-index` applied by the primitive. |
| `data-otp-group` | State or structural hook `data-otp-group` applied by the primitive. |
| `data-otp-root` | State or structural hook `data-otp-root` applied by the primitive. |
| `data-otp-separator` | State or structural hook `data-otp-separator` applied by the primitive. |
| `data-otp-slot` | State or structural hook `data-otp-slot` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="group"`, `role="separator"`
- **ARIA Attributes:** `aria-hidden`, `aria-label`

| Key | Action |
| :--- | :--- |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |
| `Home` | Jumps focus to the first item or minimum bound. |
| `End` | Jumps focus to the last item or maximum bound. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::OtpInput`.
