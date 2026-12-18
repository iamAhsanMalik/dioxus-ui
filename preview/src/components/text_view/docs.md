TextView parses Markdown blocks in pure Rust without `innerHTML`, rendering semantic headings, lists, blockquotes, and copyable code blocks.

## Component Structure

```rust
TextView {
    source: "# Guide

- Fast
- Headless".to_string(),
}
```
