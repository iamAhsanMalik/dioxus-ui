Deterministic SVG QR code generator with error correction, dot/rounded module shapes, expiry timer, status overlays, barcode, and masked secret key support.

> Built on the headless `dioxus_primitives::QrCode` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add qr_code`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::qr_code::{
    QrCode, QrCodeFrame, QrCodeOverlay, QrCodeStatusOverlay, QrCodeTimer,
    QrCodeCaption, QrCodeActions, QrCodeBarcode, QrCodeSecretKey,
    QrCodeVariant, QrCodeSize, QrErrorCorrection, QrShape, QrStatus,
    QrTimerStyle, QrPayload, QrMatrix, encode_qr_matrix, encode_code128_bars,
    render_qr_svg, render_code128_svg,
};
```

## Component Structure

```rust
QrCode {
    value: QrPayload::wifi("Adoreka-5G", "secret123", "WPA"),
    variant: QrCodeVariant::Card,
    size: QrCodeSize::Md,
    level: QrErrorCorrection::High,
    shape: QrShape::Dots,
    status: QrStatus::Active,
    expires_in_secs: Some(60),
    QrCodeFrame {}
    QrCodeOverlay { "DX" }
    QrCodeStatusOverlay { refresh_label: "Regenerate" }
    QrCodeTimer {}
    QrCodeCaption { "Pair remote controller" }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `QrCode` | `Inline props` | Root QR code container. When `children` is omitted, renders `QrCodeFrame`, `QrCodeStatusOverlay`, and `QrCodeTimer`. |
| `QrCodeFrame` | `Primitive::FrameProps` | Renders the SVG QR matrix. |
| `QrCodeOverlay` | `Primitive::OverlayProps` | Center overlay slot (e.g. logo or initials). |
| `QrCodeStatusOverlay` | `Primitive::StatusOverlayProps` | Overlay rendered for non-active statuses (e.g. expired/locked/loading). |
| `QrCodeTimer` | `Primitive::TimerProps` | Countdown timer display (`Inline`, `FloatingBadge`, or `Ring`). |
| `QrCodeCaption` | `Primitive::CaptionProps` | Caption slot rendered beneath the QR code. |
| `QrCodeActions` | `Primitive::ActionsProps` | Action button container. |
| `QrCodeBarcode` | `Primitive::BarcodeProps` | Code-128 linear barcode renderer. |
| `QrCodeSecretKey` | `Primitive::SecretKeyProps` | Masked/revealable setup secret display. |

## Props & API Reference

### `QrCode`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<String>` | required | Payload string encoded into the QR matrix. |
| `variant` | `QrCodeVariant` | `QrCodeVariant::Default` | Visual surface variant (`Default`, `Card`, `Bordered`, `Minimal`). |
| `size` | `QrCodeSize` | `QrCodeSize::Md` | Size preset (`Sm` = 128px, `Md` = 192px, `Lg` = 256px). |
| `level` | `ReadSignal<QrErrorCorrection>` | `QrErrorCorrection::Medium` | Error correction level (~7%, ~15%, ~25%, ~30%). |
| `shape` | `ReadSignal<QrShape>` | `QrShape::Square` | Module geometry (`Square`, `Rounded`, `Dots`). |
| `status` | `ReadSignal<QrStatus>` | `QrStatus::Active` | Lifecycle state (`Active`, `Loading`, `Expired`, `Scanned`, `Locked`). |
| `expires_in_secs` | `ReadSignal<Option<u32>>` | `None` | Remaining seconds until expiration. |
| `on_refresh` | `Callback<()>` | `default` | Called when the refresh action is triggered. |
| `on_expire` | `Callback<()>` | `default` | Called when the countdown expires. |
| `on_unlock` | `Callback<String>` | `default` | Called when a passcode is submitted in `Locked` state. |
| `total_secs` | `u32` | `60` | Reactive total countdown duration used for ring progress calculation. |
| `quiet_zone` | `ReadSignal<u32>` | `4` | Margin in modules around the QR matrix. |
| `fg_color` | `ReadSignal<String>` | `"#0f172a"` | Foreground module color. |
| `bg_color` | `ReadSignal<String>` | `"#ffffff"` | Background color. |
| `aria_label` | `String` | `"QR code".to_string()` | Accessible label for the QR code. |
| `attributes` | `Vec<Attribute>` | `[]` | Forwarded HTML `GlobalAttributes`. |
| `children` | `Option<Element>` | `None` | Optional custom composition; defaults to `QrCodeFrame`, `QrCodeStatusOverlay`, and `QrCodeTimer`. |

### `QrCodeStatusOverlay`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `refresh_label` | `String` | `"Refresh QR".to_string()` | Label for the refresh trigger button. |
| `passcode_placeholder` | `String` | `"Enter passcode".to_string()` | Placeholder text for the passcode input when locked. |
| `unlock_label` | `String` | `"Unlock".to_string()` | Label for the unlock button when locked. |
| `attributes` | `Vec<Attribute>` | `[]` | Forwarded HTML `GlobalAttributes`. |
| `children` | `Option<Element>` | `None` | Optional custom overlay content. |

### `QrCodeTimer`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `style` | `QrTimerStyle` | `QrTimerStyle::Inline` | Display style (`Inline`, `FloatingBadge`, `Ring`). |
| `prefix` | `String` | `"Expires in".to_string()` | Text prefix before the remaining time. |
| `unit` | `String` | `"sec".to_string()` | Unit label for the countdown value. |
| `expired_label` | `String` | `"Expired".to_string()` | Label displayed once expired. |
| `label` | `Option<String>` | `None` | Optional custom label override. |
| `radius` | `Option<String>` | `None` | Optional custom radius override. |
| `children` | `Option<Element>` | `None` | Optional custom timer content. |
| `attributes` | `Vec<Attribute>` | `[]` | Forwarded HTML `GlobalAttributes`. |

### `QrCodeBarcode` & `QrCodeSecretKey`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` (`Barcode`) | `Option<ReadSignal<String>>` | `None` | Value to encode as Code-128 bars (defaults to root value when unset). |
| `height` (`Barcode`) | `u32` | `56` | Barcode height in pixels. |
| `show_value` (`Barcode`) | `bool` | `false` | Displays the raw text beneath the bars. |
| `aria_label` (`Barcode`) | `String` | `"Barcode".to_string()` | Accessible label for the barcode. |
| `secret` (`SecretKey`) | `String` | required | Secret string to display/reveal. |
| `default_masked` (`SecretKey`) | `bool` | `true` | Starts masked when `true`. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `QrCodeVariant` | `Default` (default), `Card`, `Bordered`, `Minimal` |
| `QrCodeSize` | `Sm` (128px), `Md` (192px, default), `Lg` (256px) |
| `QrErrorCorrection` | `Low`, `Medium` (default), `Quartile`, `High` |
| `QrShape` | `Square` (default), `Rounded`, `Dots` |
| `QrStatus` | `Active` (default), `Loading`, `Expired`, `Scanned`, `Locked` |
| `QrTimerStyle` | `Inline` (default), `FloatingBadge`, `Ring` |

## Styling & Data Attributes

| Attribute | Description |
| :--- | :--- |
| `data-variant` | Surface variant (`default`, `card`, `bordered`, `minimal`). |
| `data-size` | Size preset (`sm`, `md`, `lg`). |
| `data-status` | Lifecycle state (`active`, `loading`, `expired`, `scanned`, `locked`). |
| `data-level` | Error correction level hook. |
| `data-shape` | Module shape hook. |
| `data-expired` | Expiration state hook (`"true"` at `0s`). |
| `data-low` | Low-time warning hook (`"true"` when `1..=10s` remain). |
| `data-timer-style` | Timer style hook. |

## Accessibility

- **ARIA Roles:** `role="img"`, `role="status"`, `role="timer"`
- **ARIA Attributes:** `aria-label`, `aria-live`, `aria-hidden`
- Interactive refresh, unlock, and secret-key reveal buttons use native controls operable via keyboard.
