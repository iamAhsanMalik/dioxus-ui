Image tracks `onload` and `onerror` states natively and swaps between loading, loaded, and fallback slots.

> Built on the headless `dioxus_primitives::Image` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add image`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::image::{Image, ImageImg, ImageLoading, ImageFallback, ImageStatus};
```

## Component Structure

```rust
Image {
    ImageImg { src: "/photo.png", alt: "Preview" }
    ImageLoading { "Loading..." }
    ImageFallback { "Image unavailable" }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Image` | `ImagePrimitive::RootProps` | `Image` sub-component. |
| `ImageImg` | `ImagePrimitive::ImgProps` | `ImageImg` sub-component. |
| `ImageLoading` | `ImagePrimitive::LoadingProps` | `ImageLoading` sub-component. |
| `ImageFallback` | `ImagePrimitive::FallbackProps` | `ImageFallback` sub-component. |

## Props & API Reference

### `Image`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `on_status_change` | `Callback<ImageStatus>` | `default` | Optional callback fired when `ImageStatus` transitions. |

### `ImageImg`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `src` | `String` | `required` | Image source URL or asset string. |
| `alt` | `String` | `default` | Accessible alternative text. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `ImageStatus` | `Loading`, `Loaded`, `Error` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-image-fallback` | State or structural hook `data-image-fallback` applied by the primitive. |
| `data-image-img` | State or structural hook `data-image-img` applied by the primitive. |
| `data-image-loading` | State or structural hook `data-image-loading` applied by the primitive. |
| `data-image-root` | State or structural hook `data-image-root` applied by the primitive. |
| `data-status` | Delivery, upload, or media load status (`loading`, `loaded`, `error`, `sent`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="img"`
- **ARIA Attributes:** Standard accessible naming and focus attributes

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Image`.
