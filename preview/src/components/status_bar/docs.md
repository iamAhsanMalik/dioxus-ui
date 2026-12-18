StatusBar provides an IDE/desktop-style bottom bar with `Start`, `Center`, and `End` aligned sections.

## Component Structure

```rust
StatusBar {
    StatusBarSection {
        align: StatusSectionAlign::Start,
        StatusBarItem { "main" }
    }
    StatusBarSeparator {}
    StatusBarSection {
        align: StatusSectionAlign::End,
        StatusBarItem { "UTF-8" }
    }
}
```
