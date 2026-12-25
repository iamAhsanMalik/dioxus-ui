use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::skeleton::*;

#[component]
pub fn Demo() -> Element {
    let mut loaded = use_signal(|| false);

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4",
            div { class: "flex items-center justify-between gap-3",
                span { class: "text-sm font-medium text-foreground", "Loading Placeholders" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| loaded.toggle(),
                    if loaded() {
                        "Show skeleton"
                    } else {
                        "Preview loaded"
                    }
                }
            }
            div { class: "flex min-h-56 flex-col gap-5",
                if loaded() {
                    div { class: "flex h-12 items-center gap-3.5",
                        div { class: "flex h-12 w-12 shrink-0 items-center justify-center rounded-full border border-border bg-surface-subtle text-sm font-semibold text-foreground",
                            "AM"
                        }
                        div { class: "flex flex-col gap-1",
                            span { class: "text-sm font-semibold leading-4 text-foreground",
                                "Ahsan Malik"
                            }
                            span { class: "text-xs leading-3.5 text-foreground-muted",
                                "Maintainer · Dioxus Ui"
                            }
                        }
                    }
                    div { class: "flex flex-col gap-3",
                        div { class: "flex h-32 w-full items-end rounded-lg border border-border bg-surface-subtle p-3.5",
                            span { class: "rounded-md border border-border bg-surface px-2 py-0.5 text-xs font-medium text-foreground",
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
