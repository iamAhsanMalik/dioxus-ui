Diff computes pure-Rust line-level diffs and toggles seamlessly between Unified and Split views.

## Component Structure

```rust
Diff {
    original,
    modified,
    DiffHeader {
        DiffTitle { "main.rs" }
        DiffStats {}
        DiffModeToggle {}
    }
    DiffBody {}
}
```
