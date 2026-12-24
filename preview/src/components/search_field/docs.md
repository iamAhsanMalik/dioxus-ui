Accessible compound search input with leading/trailing search icon, optional scope selector or scope combobox, clear button, loading spinner, shortcut badge, and filterable dropdown results.

> Built on the headless `dioxus_primitives::SearchField` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add search_field`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::search_field::{
    SearchField, SearchFieldControl, SearchFieldScope, SearchFieldScopeCombobox,
    SearchFieldShortcut, SearchFieldInput, SearchFieldClear, SearchFieldSpinner,
    SearchFieldDropdown, SearchFieldGroup, SearchFieldGroupLabel, SearchFieldOption,
    SearchFieldEmpty, SearchFieldVariant, SearchFieldSize,
    FilterPosition, IconPosition, ScopeStyle,
};
```

## Component Structure

```rust
SearchField {
    variant: SearchFieldVariant::Filled,
    size: SearchFieldSize::Lg,
    default_value: "dune".to_string(),
    SearchFieldControl {
        icon_position: IconPosition::Right,
        SearchFieldInput { placeholder: "Search media..." }
        SearchFieldScopeCombobox {
            position: FilterPosition::Right,
            scopes: vec!["All".into(), "Movies".into(), "Audio".into()],
        }
        SearchFieldSpinner {}
        SearchFieldClear {}
    }
    SearchFieldDropdown {
        SearchFieldGroup {
            SearchFieldGroupLabel { "Library" }
            SearchFieldOption { value: "Dune Part Two.mkv".to_string(), "Dune Part Two.mkv" }
        }
        SearchFieldEmpty { "No results found." }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `SearchField` | `Inline props` | Root search field container managing value, open, scope, loading, and keyboard state. |
| `SearchFieldControl` | `Inline props` | Input wrapper rendering the optional search icon on the left or right. |
| `SearchFieldScope` | `Inline props` | Native `<select>` scope filter. |
| `SearchFieldScopeCombobox` | `Primitive::ScopeComboboxProps` | Styled searchable combobox scope filter. |
| `SearchFieldShortcut` | `Primitive::ShortcutProps` | `<kbd>` keyboard shortcut hint badge. |
| `SearchFieldInput` | `Primitive::InputProps` | Text `<input>` element. |
| `SearchFieldClear` | `Primitive::ClearProps` | Clear button (defaults to Lucide `X` icon when `children` is `None`). |
| `SearchFieldSpinner` | `Primitive::SpinnerProps` | Loading spinner slot. |
| `SearchFieldDropdown` | `Primitive::DropdownProps` | Popup listbox container. |
| `SearchFieldGroup` | `Primitive::GroupProps` | Option group wrapper. |
| `SearchFieldGroupLabel` | `Primitive::GroupLabelProps` | Heading label for a `SearchFieldGroup`. |
| `SearchFieldOption` | `Primitive::OptionProps` | Selectable result option. |
| `SearchFieldEmpty` | `Primitive::EmptyProps` | Empty-state fallback rendered when no options match. |

## Props & API Reference

### `SearchField`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `variant` | `SearchFieldVariant` | `SearchFieldVariant::Default` | Visual variant (`Default`, `Outline`, `Filled`, `Ghost`). |
| `size` | `SearchFieldSize` | `SearchFieldSize::Md` | Size preset (`Sm`, `Md`, `Lg`). |
| `id` | `ReadSignal<Option<String>>` | `None` | Optional root element ID. |
| `value` | `ReadSignal<Option<String>>` | `None` | Controlled search query value. |
| `default_value` | `String` | `""` | Initial uncontrolled query value. |
| `on_value_change` | `Callback<String>` | `default` | Called when the input value changes. |
| `open` | `ReadSignal<Option<bool>>` | `None` | Controlled dropdown open state. |
| `default_open` | `bool` | `false` | Initial uncontrolled open state. |
| `on_open_change` | `Callback<bool>` | `default` | Called when dropdown open state changes. |
| `scope` | `ReadSignal<Option<Option<String>>>` | `None` | Controlled active scope value. |
| `default_scope` | `Option<String>` | `None` | Initial uncontrolled scope value. |
| `on_scope_change` | `Callback<Option<String>>` | `default` | Called when the selected scope changes. |
| `loading` | `ReadSignal<bool>` | `false` | Displays loading state and `aria-busy`. |
| `disabled` | `ReadSignal<bool>` | `false` | Disables the search field. |
| `open_on_focus` | `bool` | `true` | Opens the dropdown when the input receives focus. |
| `auto_filter` | `bool` | `true` | Automatically filters options against the query. |
| `shortcut_key` | `Option<&'static str>` | `None` | Optional keyboard shortcut key. |
| `on_submit` | `Callback<String>` | `default` | Called when submitting the query. |
| `on_select` | `Callback<String>` | `default` | Called when selecting an option. |
| `on_clear` | `Callback<()>` | `default` | Called when clearing the input. |
| `attributes` | `Vec<Attribute>` | `[]` | Forwarded HTML `GlobalAttributes`. |
| `children` | `Element` | required | Nested `SearchField*` parts. |

### `SearchFieldControl` & `SearchFieldScope`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `show_icon` (`Control`) | `bool` | `true` | Toggles the built-in Lucide `Search` icon. |
| `icon_position` (`Control`) | `IconPosition` | `IconPosition::Left` | Position of the built-in search icon (`Left`, `Right`, `None`). |
| `scopes` (`Scope`) | `Vec<String>` | required | Scope options rendered inside `<select>`. |
| `position` (`Scope`) | `FilterPosition` | `FilterPosition::Left` | Placement relative to the input (`Left`, `Right`). |
| `aria_label` (`Scope`) | `String` | `"Search scope".to_string()` | Accessible label for the scope selector. |

### `SearchFieldInput` & `SearchFieldOption`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `placeholder` (`Input`) | `String` | `"Search...".to_string()` | Input placeholder text. |
| `value` (`Option`) | `String` | required | Value emitted on selection. |
| `keywords` (`Option`) | `Option<String>` | `None` | Optional extra search keywords for matching. |
| `disabled` (`Option`) | `bool` | `false` | Disables this option. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `SearchFieldVariant` | `Default` (default), `Outline`, `Filled`, `Ghost` |
| `SearchFieldSize` | `Sm`, `Md` (default), `Lg` |
| `FilterPosition` | `Left` (default), `Right` |
| `IconPosition` | `Left` (default), `Right`, `None` |
| `ScopeStyle` | `Attached` (default), `Seamless`, `Pill` |

## Styling & Data Attributes

| Attribute | Description |
| :--- | :--- |
| `data-variant` | Visual variant (`default`, `outline`, `filled`, `ghost`). |
| `data-size` | Size preset (`sm`, `md`, `lg`). |
| `data-icon-position` | Icon position (`left`, `right`, `none`). |
| `data-filter-position` | Scope filter placement (`left`, `right`). |
| `data-state` | Open/closed dropdown state (`open`, `closed`). |
| `data-disabled` | Present when disabled. |
| `data-loading` | Present when loading. |

## Accessibility

- **ARIA Roles:** `role="combobox"`, `role="listbox"`, `role="option"`, `role="group"`
- **ARIA Attributes:** `aria-expanded`, `aria-controls`, `aria-activedescendant`, `aria-busy`, `aria-label`
- Supports `ArrowDown` / `ArrowUp` option navigation, `Enter` to select/submit, and `Escape` to close or clear.
