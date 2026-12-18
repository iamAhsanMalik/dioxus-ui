ThemeProvider manages Light, Dark, and System theme modes with `data-theme` synchronization and typed `web_sys` storage persistence.

## Component Structure

```rust
ThemeProvider {
    default_mode: ThemeMode::Light,
    ThemeToggle { "Toggle theme" }
}
```
