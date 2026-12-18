TreeView renders hierarchical WAI-ARIA `tree` and `treeitem` nodes with expand/collapse and keyboard navigation.

## Component Structure

```rust
TreeView {
    default_expanded: vec!["src".to_string()],
    TreeViewItem {
        value: "src".to_string(),
        TreeViewTrigger {
            TreeViewIndicator {}
            "src"
        }
        TreeViewContent {
            TreeViewItem {
                value: "src/main.rs".to_string(),
                TreeViewTrigger { "main.rs" }
            }
        }
    }
}
```
