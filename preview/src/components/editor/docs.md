Editor provides a code editing surface with a live line-number gutter, fold toggles, Tab indentation, and status readout.

## Component Structure

```rust
Editor {
    default_value: "fn main() {
    println!("hi");
}".to_string(),
    language: "rust".to_string(),
    EditorToolbar { "main.rs" }
    EditorBody {
        EditorGutter {}
        EditorInput {}
    }
    EditorStatus {}
}
```
