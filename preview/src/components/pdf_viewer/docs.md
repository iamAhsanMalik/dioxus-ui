Responsive PDF document viewer shell with toolbar, page navigation, zoom, rotation, print/download actions, and collapsible thumbnail sidebar.

> Built on the headless `dioxus_primitives::PdfViewer` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add pdf_viewer`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::pdf_viewer::{
    PdfViewer, PdfFitMode, PdfViewMode, PdfViewerContext,
};
```

## Component Structure

```rust
PdfViewer {
    src: asset!("/assets/wcag-reference.pdf").to_string(),
    title: "WCAG-2.2-Reference.pdf".to_string(),
    total_pages: 4,
    default_page: 1,
    height: "520px".to_string(),
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `PdfViewer` | `Inline props` | Styled PDF viewer wrapping `dioxus_primitives::PdfViewer::Root`, toolbar, page sidebar, and viewport iframe. |

## Props & API Reference

### `PdfViewer`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `src` | `String` | required | URL of the PDF document to display (sanitized via `sanitize_pdf_url`). |
| `title` | `String` | `"Document.pdf".to_string()` | Document title shown in the toolbar, viewport `title`, and download filename. |
| `total_pages` | `usize` | `1` | Total page count for pagination bounds and sidebar thumbnails (capped at 50 thumbnails in the sidebar). |
| `default_page` | `usize` | `1` | Initial 1-based page number. |
| `height` | `String` | `"520px".to_string()` | CSS height applied to the viewer body container. |
| `attributes` | `Vec<Attribute>` | `[]` | Forwarded HTML `GlobalAttributes` merged onto the root element. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `PdfFitMode` | `FitWidth`, `FitPage`, `ActualSize` |
| `PdfViewMode` | `SinglePage`, `Continuous`, `TwoPageSpread` |

## Styling & Data Attributes

| Attribute | Description |
| :--- | :--- |
| `data-slot` | Structural slot hooks (`pdf-toolbar`, `pdf-page-jump`, `pdf-print`, `pdf-download`). |
| `data-active` | Present as `"true"` / `"false"` on sidebar page thumbnail buttons. |
| `data-fit-mode` | Active fit mode hook applied by the primitive. |
| `data-rotation` | Current rotation angle hook applied by the primitive. |
| `data-sidebar-open` | Sidebar visibility hook applied by the primitive. |
| `data-view-mode` | Active view mode hook applied by the primitive. |

## Accessibility

- **ARIA Roles:** `role="region"`, `role="alert"` (from primitive)
- **ARIA Attributes:** `aria-label` (including `"Jump to page"`, `"Print PDF"`, `"Download PDF"`, `"Pages"`), `aria-pressed` (on toggle triggers).
- Uses native `<button>`, `<input type="number">`, and `<a>` elements operable via `Tab`, `Enter`, and `Space`.
