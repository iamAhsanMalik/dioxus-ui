Command palettes provide instant keyboard-first search and action selection (`combobox` + `listbox`).

## Component Structure

```rust
Command {
    CommandInput { placeholder: "Type a command..." }
    CommandList {
        CommandEmpty { "No results found." }
        CommandGroup {
            CommandItem { value: "calendar".to_string(), "Calendar" }
        }
    }
}
```
