use dioxus::prelude::*;
use dioxus_components::description_list::{
    DescriptionDetails, DescriptionItem, DescriptionList, DescriptionTerm,
};

#[component]
pub fn Demo() -> Element {
    let mut columns = use_signal(|| 2usize);
    let mut bordered = use_signal(|| true);

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-5 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Layouts, Columns & Dense Grid" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Interactive columns (1, 2, 3), bordered toggle, unbordered stack, and dense telemetry metadata."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-xs text-foreground-muted",
                    "cols={columns()} · bordered={bordered()}"
                }
            }

            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; gap: 0.375rem; align-items: center;",
                    span { class: "text-xs text-foreground-muted", "Columns:" }
                    for col in [1usize, 2, 3] {
                        button {
                            r#type: "button",
                            style: if columns() == col {
                                "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--dx-accent); background: var(--dx-accent); color: #fff; font-size: 0.75rem; font-weight: 600; cursor: pointer;"
                            } else {
                                "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: transparent; color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;"
                            },
                            onclick: move |_| columns.set(col),
                            "{col}"
                        }
                    }
                }
                button {
                    r#type: "button",
                    style: "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-2); color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;",
                    onclick: move |_| bordered.toggle(),
                    if bordered() { "bordered: true" } else { "bordered: false" }
                }
            }

            div { class: "rounded-lg border border-border bg-surface-subtle p-4",
                DescriptionList {
                    columns: columns(),
                    bordered: bordered(),
                    DescriptionItem {
                        DescriptionTerm { "Service" }
                        DescriptionDetails { "edge-gateway-ap-southeast" }
                    }
                    DescriptionItem {
                        DescriptionTerm { "Version" }
                        DescriptionDetails { "v2.14.0" }
                    }
                    DescriptionItem {
                        DescriptionTerm { "Runtime" }
                        DescriptionDetails { "Rust 1.84 · WASM" }
                    }
                    DescriptionItem {
                        DescriptionTerm { "Uptime" }
                        DescriptionDetails { "99.98% (30d)" }
                    }
                    DescriptionItem {
                        DescriptionTerm { "Region" }
                        DescriptionDetails { "Kuala Lumpur (kul1)" }
                    }
                    DescriptionItem {
                        DescriptionTerm { "TLS" }
                        DescriptionDetails { "TLS 1.3 · Strict" }
                    }
                }
            }

            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
                div { class: "rounded-lg border border-border bg-surface-subtle p-4",
                    div { class: "mb-2 text-xs font-semibold text-foreground", "1-Column Unbordered" }
                    DescriptionList {
                        columns: 1,
                        bordered: false,
                        DescriptionItem {
                            DescriptionTerm { "Maintainer" }
                            DescriptionDetails { "Platform UI Team" }
                        }
                        DescriptionItem {
                            DescriptionTerm { "License" }
                            DescriptionDetails { "MIT / Apache-2.0" }
                        }
                        DescriptionItem {
                            DescriptionTerm { "Accessibility" }
                            DescriptionDetails { "Semantic <dl> / <dt> / <dd>" }
                        }
                    }
                }
                div { class: "rounded-lg border border-border bg-surface-subtle p-3",
                    div { class: "mb-2 text-xs font-semibold text-foreground", "Dense 3-Column Metrics" }
                    DescriptionList {
                        columns: 3,
                        bordered: true,
                        style: "font-size: 0.75rem;",
                        DescriptionItem {
                            style: "padding: 0.45rem 0.5rem;",
                            DescriptionTerm { style: "font-size: 0.65rem;", "P50" }
                            DescriptionDetails { style: "font-family: monospace; font-weight: 600;", "14ms" }
                        }
                        DescriptionItem {
                            style: "padding: 0.45rem 0.5rem;",
                            DescriptionTerm { style: "font-size: 0.65rem;", "P95" }
                            DescriptionDetails { style: "font-family: monospace; font-weight: 600;", "38ms" }
                        }
                        DescriptionItem {
                            style: "padding: 0.45rem 0.5rem;",
                            DescriptionTerm { style: "font-size: 0.65rem;", "P99" }
                            DescriptionDetails { style: "font-family: monospace; font-weight: 600;", "82ms" }
                        }
                        DescriptionItem {
                            style: "padding: 0.45rem 0.5rem;",
                            DescriptionTerm { style: "font-size: 0.65rem;", "RPS" }
                            DescriptionDetails { style: "font-family: monospace; font-weight: 600;", "4.2k" }
                        }
                        DescriptionItem {
                            style: "padding: 0.45rem 0.5rem;",
                            DescriptionTerm { style: "font-size: 0.65rem;", "Errors" }
                            DescriptionDetails { style: "font-family: monospace; font-weight: 600;", "0.02%" }
                        }
                        DescriptionItem {
                            style: "padding: 0.45rem 0.5rem;",
                            DescriptionTerm { style: "font-size: 0.65rem;", "Nodes" }
                            DescriptionDetails { style: "font-family: monospace; font-weight: 600;", "12" }
                        }
                    }
                }
            }
        }
    }
}
