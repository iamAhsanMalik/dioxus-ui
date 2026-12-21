A pure-Rust SVG QR code and barcode generator supporting error-correction levels, custom module shapes, status overlays, and timed TOTP refresh states.

## Import

```rust
use dioxus::prelude::*;
use dioxus_components::QrCode;
```

## Features

- Zero external JS dependencies — generates crisp vector SVG matrices natively
- Configurable error-correction level (`L`, `M`, `Q`, `H`) and module shapes (`Square`, `Dots`, `Rounded`)
- Built-in expiry countdown and locked/expired status overlays for 2FA and device pairing
