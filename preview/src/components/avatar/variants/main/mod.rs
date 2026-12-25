use dioxus::prelude::*;
use dioxus_components::Avatar;
use dioxus_components::avatar::{AvatarImageSize, AvatarShape, ImageAvatar};

// Keep this request pending so the example uses the real avatar loading state.
const LOADING_AVATAR_SRC: &str = "https://httpbin.org/delay/3600";

#[component]
pub fn Demo() -> Element {
    let mut avatar_state = use_signal(|| "Waiting for image events...".to_string());

    rsx! {
        div { class: "flex w-full max-w-xl flex-col items-center gap-5",
            div { class: "grid w-full grid-cols-2 gap-3 sm:grid-cols-5",
                div { class: "flex flex-col items-center justify-between gap-2.5 rounded-lg border border-border bg-surface-subtle p-3",
                    ImageAvatar {
                        size: AvatarImageSize::Small,
                        src: "https://avatars.githubusercontent.com/u/66571940?s=96&v=4",
                        alt: "User avatar",
                        on_state_change: move |state| {
                            avatar_state.set(format!("Basic avatar: {state:?}"));
                        },
                        aria_label: "Basic avatar",
                        "EA"
                    }
                    span { class: "text-[11px] font-medium text-foreground-muted", "Basic" }
                }
                div { class: "flex flex-col items-center justify-between gap-2.5 rounded-lg border border-border bg-surface-subtle p-3",
                    ImageAvatar {
                        size: AvatarImageSize::Small,
                        shape: AvatarShape::Rounded,
                        src: "https://avatars.githubusercontent.com/u/66571940?s=96&v=4",
                        alt: "User avatar",
                        on_state_change: move |state| {
                            avatar_state.set(format!("Rounded avatar: {state:?}"));
                        },
                        aria_label: "Basic avatar",
                        "EA"
                    }
                    span { class: "text-[11px] font-medium text-foreground-muted", "Rounded" }
                }
                div { class: "flex flex-col items-center justify-between gap-2.5 rounded-lg border border-border bg-surface-subtle p-3",
                    Avatar::Root {
                        size: AvatarImageSize::Small,
                        aria_label: "Loading avatar",
                        Avatar::Image { src: LOADING_AVATAR_SRC, alt: "" }
                    }
                    span { class: "text-[11px] font-medium text-foreground-muted", "Loading" }
                }
                div { class: "flex flex-col items-center justify-between gap-2.5 rounded-lg border border-border bg-surface-subtle p-3",
                    ImageAvatar {
                        size: AvatarImageSize::Medium,
                        src: "https://invalid-url.example/image.jpg",
                        alt: "Invalid image",
                        on_state_change: move |state| {
                            avatar_state.set(format!("Error avatar: {state:?}"));
                        },
                        aria_label: "Error avatar",
                        "JK"
                    }
                    span { class: "text-[11px] font-medium text-foreground-muted", "Fallback" }
                }
                div { class: "col-span-2 flex flex-col items-center justify-between gap-2.5 rounded-lg border border-border bg-surface-subtle p-3 sm:col-span-1",
                    ImageAvatar {
                        size: AvatarImageSize::Large,
                        src: asset!("/assets/dioxus-logo.png").to_string(),
                        alt: "Large avatar",
                        on_state_change: move |state| {
                            avatar_state.set(format!("Large avatar: {state:?}"));
                        },
                        aria_label: "Large avatar",
                        "DX"
                    }
                    span { class: "text-[11px] font-medium text-foreground-muted", "Large" }
                }
            }
            p { class: "m-0 h-5 truncate font-mono text-xs text-foreground-muted",
                "{avatar_state()}"
            }
        }
    }
}
