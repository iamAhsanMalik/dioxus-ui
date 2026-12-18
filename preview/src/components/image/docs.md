Image tracks `onload` and `onerror` states natively and swaps between loading, loaded, and fallback slots.

## Component Structure

```rust
Image {
    ImageImg { src: "/photo.png", alt: "Preview" }
    ImageLoading { "Loading..." }
    ImageFallback { "Image unavailable" }
}
```
