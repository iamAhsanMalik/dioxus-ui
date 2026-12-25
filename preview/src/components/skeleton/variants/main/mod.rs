use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::skeleton::*;

#[component]
pub fn Demo() -> Element {
    let mut loaded = use_signal(|| false);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Loading Placeholders" }
                    span { class: "text-xs text-foreground-subtle",
                        "Zero-CLS skeleton matching final layout dimensions."
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| loaded.toggle(),
                    if loaded() { "Show skeleton" } else { "Preview loaded" }
                }
            }

            // Fixed min-height stage (zero CLS between skeleton and loaded state)
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "min-height: 15.5rem; display: flex; flex-direction: column; gap: 1.1rem;",
                if loaded() {
                    div { class: "flex h-12 items-center justify-between gap-3",
                        div { class: "flex items-center gap-3",
                            div {
                                class: "flex h-12 w-12 shrink-0 items-center justify-center rounded-full text-sm font-bold text-white",
                                style: "background: #4f46e5;",
                                "AM"
                            }
                            div { class: "flex flex-col gap-0.5",
                                span { class: "text-sm font-semibold leading-4 text-foreground",
                                    "Ahsan Malik"
                                }
                                span { class: "text-xs leading-3.5 text-foreground-muted",
                                    "Maintainer · Dioxus Ui"
                                }
                            }
                        }
                        span {
                            style: "padding: 0.15rem 0.5rem; border-radius: 9999px; background: rgba(16,185,129,0.16); color: #10b981; font-size: 0.68rem; font-weight: 600;",
                            "Verified"
                        }
                    }
                    div { class: "flex flex-col gap-2.5",
                        div {
                            class: "flex h-32 w-full items-end rounded-lg border border-border bg-surface p-3.5",
                            style: "background: linear-gradient(135deg, rgba(79,70,229,0.16), rgba(16,185,129,0.12));",
                            span { class: "rounded-md border border-border bg-surface px-2.5 py-0.5 text-xs font-semibold text-foreground",
                                "Release Notes · v0.8"
                            }
                        }
                        div { class: "flex flex-col gap-1",
                            span { class: "text-sm font-semibold leading-4 text-foreground",
                                "Tailwind v4 theme tokens"
                            }
                            span { class: "text-xs leading-3.5 text-foreground-muted",
                                "Drop-in semantic colors synced with light and dark mode."
                            }
                        }
                    }
                } else {
                    SkeletonInfoDemo {}
                    SkeletonCardDemo {}
                }
            }
        }
    }
}

#[component]
fn SkeletonInfoDemo() -> Element {
    rsx! {
        div { class: "flex h-12 items-center gap-3.5",
            Skeleton { style: "width: 3rem; height: 3rem; border-radius: 50%;" }
            div { class: "flex flex-col gap-2",
                Skeleton { style: "width: 11.625rem; height: 1rem;" }
                Skeleton { style: "width: 8.5rem; height: 0.875rem;" }
            }
        }
    }
}

#[component]
fn SkeletonCardDemo() -> Element {
    rsx! {
        div { class: "flex flex-col gap-3",
            Skeleton { style: "width: 100%; height: 8rem; border-radius: 0.5rem;" }
            div { class: "flex flex-col gap-2",
                Skeleton { style: "width: 75%; height: 1rem;" }
                Skeleton { style: "width: 55%; height: 0.875rem;" }
            }
        }
    }
}
