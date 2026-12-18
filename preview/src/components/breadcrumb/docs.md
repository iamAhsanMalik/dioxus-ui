Breadcrumbs show the current page hierarchy inside a `<nav aria-label="Breadcrumb">` landmark.

## Component Structure

```rust
Breadcrumb {
    BreadcrumbList {
        BreadcrumbItem { BreadcrumbLink { href: "/", "Home" } }
        BreadcrumbSeparator {}
        BreadcrumbItem { BreadcrumbPage { "Components" } }
    }
}
```
