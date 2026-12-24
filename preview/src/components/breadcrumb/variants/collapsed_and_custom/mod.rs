use dioxus::prelude::*;
use dioxus_components::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator, BreadcrumbSize, BreadcrumbVariant,
};

#[component]
fn FolderGlyph() -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2Z" }
        }
    }
}

#[component]
fn HomeGlyph() -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" }
            polyline { points: "9 22 9 12 15 12 15 22" }
        }
    }
}

#[component]
pub fn Demo() -> Element {
    let mut expanded = use_signal(|| false);
    let mut selected_variant = use_signal(|| BreadcrumbVariant::Default);
    let mut selected_size = use_signal(|| BreadcrumbSize::Md);
    let mut last_action = use_signal(|| "Click a breadcrumb segment or ellipsis".to_string());

    let variant_label = match selected_variant() {
        BreadcrumbVariant::Default => "Default",
        BreadcrumbVariant::Pill => "Pill",
        BreadcrumbVariant::Solid => "Solid",
    };
    let size_label = match selected_size() {
        BreadcrumbSize::Sm => "Sm",
        BreadcrumbSize::Md => "Md",
        BreadcrumbSize::Lg => "Lg",
    };

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-5 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Collapsed Trails & Custom Styles" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Variants, sizes, expandable ellipsis, custom separators, icons, truncation, and scrollable overflow."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-xs text-foreground-muted",
                    "{variant_label} · {size_label}"
                }
            }

            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-wrap: wrap; gap: 0.375rem; align-items: center;",
                    span { class: "text-xs text-foreground-muted", "Variant:" }
                    for (label, v) in [
                        ("Default", BreadcrumbVariant::Default),
                        ("Pill", BreadcrumbVariant::Pill),
                        ("Solid", BreadcrumbVariant::Solid),
                    ] {
                        button {
                            r#type: "button",
                            style: if selected_variant() == v {
                                "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--dx-accent); background: var(--dx-accent); color: #fff; font-size: 0.75rem; font-weight: 600; cursor: pointer;"
                            } else {
                                "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: transparent; color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;"
                            },
                            onclick: move |_| selected_variant.set(v),
                            "{label}"
                        }
                    }
                }
                div { style: "display: flex; flex-wrap: wrap; gap: 0.375rem; align-items: center;",
                    span { class: "text-xs text-foreground-muted", "Size:" }
                    for (label, s) in [
                        ("Sm", BreadcrumbSize::Sm),
                        ("Md", BreadcrumbSize::Md),
                        ("Lg", BreadcrumbSize::Lg),
                    ] {
                        button {
                            r#type: "button",
                            style: if selected_size() == s {
                                "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--dx-accent); background: var(--dx-accent); color: #fff; font-size: 0.75rem; font-weight: 600; cursor: pointer;"
                            } else {
                                "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: transparent; color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;"
                            },
                            onclick: move |_| selected_size.set(s),
                            "{label}"
                        }
                    }
                }
            }

            div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-4",
                div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                    span { class: "text-xs font-medium text-foreground-muted",
                        "Interactive Expandable Ellipsis"
                    }
                    if expanded() {
                        button {
                            r#type: "button",
                            style: "font-size: 0.75rem; text-decoration: underline; background: transparent; border: none; color: var(--dx-accent); cursor: pointer;",
                            onclick: move |_| {
                                expanded.set(false);
                                last_action.set("Collapsed middle segments".to_string());
                            },
                            "Collapse"
                        }
                    }
                }
                Breadcrumb {
                    aria_label: "Expandable project breadcrumb",
                    variant: selected_variant(),
                    size: selected_size(),
                    BreadcrumbList {
                        BreadcrumbItem {
                            BreadcrumbLink {
                                href: "#workspace",
                                icon: rsx! { HomeGlyph {} },
                                onclick: move |e: MouseEvent| {
                                    e.prevent_default();
                                    last_action.set("Navigated to Workspace".to_string());
                                },
                                "Workspace"
                            }
                        }
                        BreadcrumbSeparator { "›" }
                        if expanded() {
                            BreadcrumbItem {
                                BreadcrumbLink {
                                    href: "#packages",
                                    icon: rsx! { FolderGlyph {} },
                                    onclick: move |e: MouseEvent| {
                                        e.prevent_default();
                                        last_action.set("Navigated to packages".to_string());
                                    },
                                    "packages"
                                }
                            }
                            BreadcrumbSeparator { "›" }
                            BreadcrumbItem {
                                BreadcrumbLink {
                                    href: "#ui",
                                    onclick: move |e: MouseEvent| {
                                        e.prevent_default();
                                        last_action.set("Navigated to components".to_string());
                                    },
                                    "components"
                                }
                            }
                        } else {
                            BreadcrumbItem {
                                BreadcrumbEllipsis {
                                    label: "Show 2 hidden folders",
                                    on_click: move |_| {
                                        expanded.set(true);
                                        last_action.set("Expanded ellipsis (2 folders revealed)".to_string());
                                    },
                                    "•••"
                                }
                            }
                        }
                        BreadcrumbSeparator { "›" }
                        BreadcrumbItem {
                            BreadcrumbLink {
                                href: "#breadcrumb",
                                onclick: move |e: MouseEvent| {
                                    e.prevent_default();
                                    last_action.set("Navigated to breadcrumb".to_string());
                                },
                                "breadcrumb"
                            }
                        }
                        BreadcrumbSeparator { "›" }
                        BreadcrumbItem {
                            BreadcrumbPage { icon: rsx! { FolderGlyph {} }, "mod.rs" }
                        }
                    }
                }
            }

            div { class: "flex flex-col gap-3 rounded-lg border border-border bg-surface-subtle p-4",
                span { class: "text-xs font-medium text-foreground-muted",
                    "Custom Separators, Truncation & Scrollable Trail"
                }
                Breadcrumb {
                    aria_label: "Pill breadcrumb with arrow separator",
                    variant: BreadcrumbVariant::Pill,
                    size: BreadcrumbSize::Sm,
                    BreadcrumbList {
                        BreadcrumbItem { BreadcrumbLink { href: "#docs", "Docs" } }
                        BreadcrumbSeparator { "→" }
                        BreadcrumbItem {
                            BreadcrumbLink {
                                href: "#guide",
                                max_width: "9rem".to_string(),
                                "Getting Started with Dioxus Components"
                            }
                        }
                        BreadcrumbSeparator { "→" }
                        BreadcrumbItem {
                            BreadcrumbPage {
                                max_width: "8rem".to_string(),
                                "Breadcrumb API Reference"
                            }
                        }
                    }
                }
                div { style: "max-width: 19rem; border: 1px dashed var(--primary-color-6); border-radius: 0.5rem; padding: 0.5rem;",
                    Breadcrumb {
                        aria_label: "Scrollable breadcrumb",
                        variant: BreadcrumbVariant::Solid,
                        size: BreadcrumbSize::Sm,
                        scrollable: true,
                        BreadcrumbList {
                            BreadcrumbItem { BreadcrumbLink { href: "#root", "Organization" } }
                            BreadcrumbSeparator { "·" }
                            BreadcrumbItem { BreadcrumbLink { href: "#team", "Design Systems" } }
                            BreadcrumbSeparator { "·" }
                            BreadcrumbItem { BreadcrumbLink { href: "#q4", "Q4 Roadmap" } }
                            BreadcrumbSeparator { "·" }
                            BreadcrumbItem { BreadcrumbPage { "Release Notes" } }
                        }
                    }
                }
            }

            div { class: "flex items-center justify-between border-t border-border pt-3 text-xs text-foreground-muted",
                span { "Last interaction" }
                span { class: "font-mono text-foreground", "{last_action()}" }
            }
        }
    }
}
