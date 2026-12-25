use dioxus::prelude::*;
use dioxus_components::avatar::{AvatarImageSize, AvatarShape, ImageAvatar};
use dioxus_components::Avatar;

// Keep this request pending so the example uses the real avatar loading state.
const LOADING_AVATAR_SRC: &str = "https://httpbin.org/delay/3600";

#[component]
pub fn Demo() -> Element {
    let mut avatar_state = use_signal(|| "Waiting for image events...".to_string());
    let mut shape = use_signal(|| AvatarShape::Circle);

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 36rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Avatar States & Sizes" }
                    span { class: "text-xs text-foreground-subtle",
                        "Loaded, rounded, pending, error fallback, and large local asset."
                    }
                }
                div { style: "display: inline-flex; gap: 0.3rem;",
                    button {
                        r#type: "button",
                        style: pill_style(shape() == AvatarShape::Circle),
                        onclick: move |_| shape.set(AvatarShape::Circle),
                        "Circle"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(shape() == AvatarShape::Rounded),
                        onclick: move |_| shape.set(AvatarShape::Rounded),
                        "Rounded"
                    }
                }
            }

            // Preserves all Playwright avatar.spec.ts contracts:
            // - img[alt="User avatar"] first src = github avatar
            // - aria-label="Error avatar" -> "JK" + data-state="error"
            // - aria-label="Large avatar" -> data-state="loaded"
            div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(5.5rem, 1fr)); gap: 0.65rem;",
                div { class: "flex flex-col items-center justify-between gap-2.5 rounded-lg border border-border bg-surface-subtle p-3",
                    ImageAvatar {
                        size: AvatarImageSize::Small,
                        shape: shape(),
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
                        shape: shape(),
                        aria_label: "Loading avatar",
                        Avatar::Image { src: LOADING_AVATAR_SRC, alt: "" }
                    }
                    span { class: "text-[11px] font-medium text-foreground-muted", "Loading" }
                }
                div { class: "flex flex-col items-center justify-between gap-2.5 rounded-lg border border-border bg-surface-subtle p-3",
                    ImageAvatar {
                        size: AvatarImageSize::Medium,
                        shape: shape(),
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
                div { class: "flex flex-col items-center justify-between gap-2.5 rounded-lg border border-border bg-surface-subtle p-3",
                    ImageAvatar {
                        size: AvatarImageSize::Large,
                        shape: shape(),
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

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-xs text-foreground-subtle", "Last Lifecycle Event" }
                p { class: "m-0 truncate font-mono text-xs text-foreground-muted",
                    "{avatar_state()}"
                }
            }
        }
    }
}
