DescriptionList renders structured key-value pairs using semantic `<dl>`, `<dt>`, and `<dd>` elements.

## Component Structure

```rust
DescriptionList {
    columns: 2,
    bordered: true,
    DescriptionItem {
        DescriptionTerm { "Runtime" }
        DescriptionDetails { "Dioxus 0.8" }
    }
}
```
