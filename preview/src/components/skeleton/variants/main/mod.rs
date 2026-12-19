use dioxus::prelude::*;
use dioxus_components::skeleton::*;

#[component]
pub fn Demo() -> Element {
    let mut loaded = use_signal(|| false);

    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Loading Placeholders" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Match final content geometry to prevent layout shift."
                    }
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground transition-colors hover:bg-surface-hover",
                    onclick: move |_| loaded.toggle(),
                    if loaded() {
                        "Show skeleton"
                    } else {
                        "Preview loaded"
                    }
                }
            }
            div { class: "flex flex-col gap-5",
                if loaded() {
                    div { class: "flex items-center gap-3.5",
                        div { class: "flex h-12 w-12 shrink-0 items-center justify-center rounded-full border border-border bg-surface-subtle text-sm font-semibold text-foreground",
                            "AM"
                        }
                        div { class: "flex flex-col gap-0.5",
                            span { class: "text-sm font-semibold text-foreground", "Ahsan Malik" }
                            span { class: "text-xs text-foreground-muted", "Maintainer · Dioxus Ui" }
                        }
                    }
                    div { class: "flex flex-col gap-2.5",
                        div { class: "flex h-32 w-full items-end rounded-lg border border-border bg-surface-subtle p-3.5",
                            span { class: "rounded-md border border-border bg-surface px-2 py-0.5 text-xs font-medium text-foreground",
                                "Release Notes · v0.8"
                            }
                        }
                        div { class: "flex flex-col gap-0.5",
                            span { class: "text-sm font-semibold text-foreground",
                                "Tailwind v4 theme tokens"
                            }
                            span { class: "text-xs text-foreground-muted",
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
        div { class: "flex items-center gap-3.5",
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
