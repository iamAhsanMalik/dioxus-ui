Settings organizes application preferences into searchable sections and category navigation.

> Built on the headless `dioxus_primitives::Settings` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add settings`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Settings;
```

## Component Structure

```rust
Settings::Root {
    default_section: "general".to_string(),
    Settings::Search {}
    Settings::Sidebar {
        Settings::NavItem { id: "general".to_string(), "General" }
    }
    Settings::Content {
        Settings::Section { id: "general".to_string(), /* groups & items */ }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Settings::Root` | `SettingsPrimitive::RootProps` | `Settings::Root` sub-component. |
| `Settings::Search` | `SettingsPrimitive::SearchProps` | `Settings::Search` sub-component. |
| `Settings::Sidebar` | `SettingsPrimitive::SidebarProps` | `Settings::Sidebar` sub-component. |
| `Settings::NavItem` | `SettingsPrimitive::NavItemProps` | `Settings::NavItem` sub-component. |
| `Settings::Content` | `SettingsPrimitive::ContentProps` | `Settings::Content` sub-component. |
| `Settings::Section` | `SettingsPrimitive::SectionProps` | `Settings::Section` sub-component. |
| `Settings::Group` | `SettingsPrimitive::GroupProps` | `Settings::Group` sub-component. |
| `Settings::Item` | `SettingsPrimitive::ItemProps` | `Settings::Item` sub-component. |
| `Settings::ItemTitle` | `SettingsPrimitive::ItemTitleProps` | `Settings::ItemTitle` sub-component. |
| `Settings::ItemDescription` | `SettingsPrimitive::ItemDescriptionProps` | `Settings::ItemDescription` sub-component. |
| `Settings::ItemControl` | `SettingsPrimitive::ItemControlProps` | `Settings::ItemControl` sub-component. |

## Props & API Reference

### `Settings::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `active_section` | `ReadSignal<Option<String>>` | `default` | Controlled active section identifier. |
| `default_section` | `String` | `default` | Initial active section when uncontrolled. |
| `on_section_change` | `Callback<String>` | `default` | Callback invoked when the active section changes. |
| `aria_label` | `String` | `"Application settings"` | Accessible label for the settings workspace. |

### `Settings::Search`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `placeholder` | `String` | `"Filter settings..."` | Input placeholder text. |
| `aria_label` | `String` | `"Search settings"` | Accessible label for the search box. |

### `Settings::Sidebar`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Settings categories"` | Accessible label for the category navigation landmark. |

### `Settings::NavItem`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `String` | `required` | Section identifier activated when clicked. |

### `Settings::Section`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `String` | `required` | Unique identifier matching a `NavItem`'s `id`. |

### `Settings::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `keywords` | `String` | `default` | Searchable text/keywords matched case-insensitively against `Search`. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-active` | Present on the active navigation link, step, or item. |
| `data-active-section` | State or structural hook `data-active-section` applied by the primitive. |
| `data-section-id` | State or structural hook `data-section-id` applied by the primitive. |
| `data-settings-content` | State or structural hook `data-settings-content` applied by the primitive. |
| `data-settings-group` | State or structural hook `data-settings-group` applied by the primitive. |
| `data-settings-item` | State or structural hook `data-settings-item` applied by the primitive. |
| `data-settings-item-control` | State or structural hook `data-settings-item-control` applied by the primitive. |
| `data-settings-item-description` | State or structural hook `data-settings-item-description` applied by the primitive. |
| `data-settings-item-title` | State or structural hook `data-settings-item-title` applied by the primitive. |
| `data-settings-nav-item` | State or structural hook `data-settings-nav-item` applied by the primitive. |
| `data-settings-root` | State or structural hook `data-settings-root` applied by the primitive. |
| `data-settings-search` | State or structural hook `data-settings-search` applied by the primitive. |
| `data-settings-section` | State or structural hook `data-settings-section` applied by the primitive. |
| `data-settings-sidebar` | State or structural hook `data-settings-sidebar` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="group"`, `role="region"`
- **ARIA Attributes:** `aria-current`, `aria-label`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Settings`.
