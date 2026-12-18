Drawers slide in from any screen edge with backdrop dismissal, Escape-to-close, and modal focus trapping.

## Component Structure

```rust
Drawer {
    DrawerTrigger { "Open Drawer" }
    DrawerBackdrop {}
    DrawerContent {
        DrawerHandle {}
        DrawerTitle { "Filters" }
        DrawerDescription { "Adjust view settings." }
        DrawerClose { "Close" }
    }
}
```
