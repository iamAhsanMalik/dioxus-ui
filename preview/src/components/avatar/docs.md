The Avatar components display a user's profile picture or fallback initials. Use the composable `Avatar`, `AvatarImage`, and `AvatarFallback` primitives when you need full control, or `ImageAvatar` for the common image-with-fallback case.

> Built on the headless `dioxus_primitives::Avatar` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add avatar`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Avatar;
use dioxus_components::avatar::{ImageAvatar, AvatarImageSize, AvatarShape, AvatarState};
```

## Component Structure

```rust
Avatar::Root {
    aria_label: "Jane Doe",
    Avatar::Image {
        src: "https://example.com/avatar.png",
        alt: "Jane Doe",
    }
    Avatar::Fallback { "JD" }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Avatar::Root` | `AvatarProps` | `Avatar::Root` sub-component. |
| `Avatar::Image` | `AvatarImageProps` | `Avatar::Image` sub-component. |
| `Avatar::Fallback` | `AvatarFallbackProps` | `Avatar::Fallback` sub-component. |
| `ImageAvatar` | `ImageAvatarProps` | `ImageAvatar` sub-component. |

## Props & API Reference

### `Avatar::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `on_load` | `Option<EventHandler<()>>` | `default` | Callback when image loads successfully. |
| `on_error` | `Option<EventHandler<()>>` | `default` | Callback when image fails to load. |
| `on_state_change` | `Option<EventHandler<AvatarState>>` | `default` | Callback when the avatar state changes. |
| `size` | `AvatarImageSize` | `default` | — |
| `shape` | `AvatarShape` | `default` | — |

### `Avatar::Image`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `default` | — |
| `src` | `String` | `required` | — |
| `alt` | `String` | `default` | — |

### `ImageAvatar`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `src` | `String` | `required` | The image source URL. |
| `alt` | `String` | `default` | The image alt text. |
| `on_load` | `Option<EventHandler<()>>` | `default` | Callback when image loads successfully. |
| `on_error` | `Option<EventHandler<()>>` | `default` | Callback when image fails to load. |
| `on_state_change` | `Option<EventHandler<AvatarState>>` | `default` | Callback when the avatar state changes. |
| `size` | `AvatarImageSize` | `default` | — |
| `shape` | `AvatarShape` | `default` | — |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `AvatarImageSize` | `Small`, `Medium`, `Large` |
| `AvatarShape` | `Circle`, `Rounded` |
| `AvatarState` | `Loading`, `Loaded`, `Error`, `Empty` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="img"`
- **ARIA Attributes:** `aria-label`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Avatar`.
