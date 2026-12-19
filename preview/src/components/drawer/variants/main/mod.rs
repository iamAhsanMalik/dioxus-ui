use dioxus::prelude::*;
use dioxus_components::drawer::{
    Drawer, DrawerBackdrop, DrawerClose, DrawerContent, DrawerDescription, DrawerHandle,
    DrawerSide, DrawerTitle, DrawerTrigger,
};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-6 text-center",
            p { class: "m-0 max-w-xs text-sm text-foreground-subtle",
                "Slide-over drawer with smooth backdrop fade, directional motion, focus trap, and Escape dismissal."
            }
            Drawer {
                side: DrawerSide::Right,
                DrawerTrigger { class: "inline-flex items-center gap-2 rounded-lg border border-border bg-surface px-4 py-2 text-sm font-medium text-foreground transition-colors hover:bg-surface-hover",
                    "Open Drawer"
                }
                DrawerBackdrop {}
                DrawerContent {
                    DrawerHandle {}
                    div { class: "flex flex-col gap-1",
                        DrawerTitle { "Workspace Settings" }
                        DrawerDescription { "Configure notifications and display preferences." }
                    }
                    div { class: "my-2 flex flex-col gap-2.5",
                        div { class: "flex items-center justify-between rounded-lg border border-border bg-surface p-3",
                            div { class: "flex flex-col gap-0.5",
                                span { class: "text-sm font-medium text-foreground", "Release alerts" }
                                span { class: "text-xs text-foreground-subtle", "Notify on CI and Pages deploys" }
                            }
                            span { class: "rounded-full bg-surface-elevated px-2 py-0.5 text-xs font-medium text-foreground-muted",
                                "Enabled"
                            }
                        }
                        div { class: "flex items-center justify-between rounded-lg border border-border bg-surface p-3",
                            div { class: "flex flex-col gap-0.5",
                                span { class: "text-sm font-medium text-foreground", "Reduced motion" }
                                span { class: "text-xs text-foreground-subtle", "Follow system animation preference" }
                            }
                            span { class: "rounded-full bg-surface-elevated px-2 py-0.5 text-xs font-medium text-foreground-muted",
                                "Auto"
                            }
                        }
                        div { class: "flex items-center justify-between rounded-lg border border-border bg-surface p-3",
                            div { class: "flex flex-col gap-0.5",
                                span { class: "text-sm font-medium text-foreground", "Keyboard shortcuts" }
                                span { class: "text-xs text-foreground-subtle", "Press ⌘K anywhere to search" }
                            }
                            span { class: "rounded-full bg-surface-elevated px-2 py-0.5 text-xs font-medium text-foreground-muted",
                                "Active"
                            }
                        }
                    }
                    DrawerClose { "Close Drawer" }
                }
            }
        }
    }
}
