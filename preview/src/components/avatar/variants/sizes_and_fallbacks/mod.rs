use dioxus::prelude::*;
use dioxus_components::avatar::{
    Avatar, AvatarBadge, AvatarBadgePosition, AvatarBadgeVariant, AvatarFallback, AvatarGroup,
    AvatarGroupSpacing, AvatarImage, AvatarImageSize, AvatarProfile, AvatarShape, AvatarStatus,
    ImageAvatar,
};

const BROKEN_AVATAR_URL: &str = "https://invalid-host.example/avatar.jpg";

#[component]
pub fn Demo() -> Element {
    let mut spacing = use_signal(|| AvatarGroupSpacing::Normal);
    let mut last_event = use_signal(|| "Click an editable avatar or overflow pill".to_string());

    let spacing_label = match spacing() {
        AvatarGroupSpacing::Tight => "Tight",
        AvatarGroupSpacing::Normal => "Normal",
        AvatarGroupSpacing::Loose => "Loose",
    };

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-5 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Sizes, Shapes, Status & Groups" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "All 6 AvatarImageSize presets, shapes, statuses, rings, auto_color initials, badges, groups, and profiles."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-xs text-foreground-muted",
                    "6 sizes"
                }
            }

            div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-4",
                span { class: "text-xs font-medium text-foreground-muted", "Size Scale (Xs → Xxl)" }
                div { style: "display: flex; flex-wrap: wrap; align-items: flex-end; gap: 0.875rem;",
                    for (label, size, name) in [
                        ("Xs", AvatarImageSize::Xs, "Amina Noor"),
                        ("Small", AvatarImageSize::Small, "Budi Hartono"),
                        ("Medium", AvatarImageSize::Medium, "Chitra Devi"),
                        ("Large", AvatarImageSize::Large, "Daniel Tan"),
                        ("Xl", AvatarImageSize::Xl, "Eka Putri"),
                        ("Xxl", AvatarImageSize::Xxl, "Farid Malik"),
                    ] {
                        div { style: "display: flex; flex-direction: column; align-items: center; gap: 0.375rem;",
                            Avatar { size,
                                AvatarFallback { name: name.to_string(), auto_color: true }
                            }
                            span { style: "font-family: monospace; font-size: 0.65rem;", class: "text-foreground-muted", "{label}" }
                        }
                    }
                }
            }

            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
                div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-4",
                    span { class: "text-xs font-medium text-foreground-muted", "Shapes & Rings" }
                    div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.75rem;",
                        Avatar { size: AvatarImageSize::Medium, shape: AvatarShape::Circle, ring: true,
                            AvatarFallback { name: "Circle Ring".to_string(), auto_color: true }
                        }
                        Avatar { size: AvatarImageSize::Medium, shape: AvatarShape::Rounded, ring_gradient: true,
                            AvatarFallback { name: "Gradient Ring".to_string(), auto_color: true }
                        }
                        Avatar {
                            size: AvatarImageSize::Medium,
                            shape: AvatarShape::Square,
                            ring: true,
                            ring_color: "#10b981".to_string(),
                            AvatarFallback { name: "Square".to_string(), auto_color: true }
                        }
                        Avatar {
                            size: AvatarImageSize::Medium,
                            editable: true,
                            edit_label: "Upload profile photo".to_string(),
                            onclick: move |_| last_event.set("Editable avatar clicked".to_string()),
                            AvatarFallback { name: "Edit Me".to_string(), auto_color: true }
                        }
                    }
                }
                div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-4",
                    span { class: "text-xs font-medium text-foreground-muted", "Status Indicators & Pulse" }
                    div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.75rem;",
                        for (status, pulse, pos, name) in [
                            (AvatarStatus::Online, true, AvatarBadgePosition::BottomRight, "Online"),
                            (AvatarStatus::Away, false, AvatarBadgePosition::TopRight, "Away"),
                            (AvatarStatus::Busy, false, AvatarBadgePosition::BottomLeft, "Busy"),
                            (AvatarStatus::Dnd, false, AvatarBadgePosition::TopLeft, "Dnd"),
                            (AvatarStatus::Offline, false, AvatarBadgePosition::BottomRight, "Offline"),
                        ] {
                            Avatar {
                                size: AvatarImageSize::Medium,
                                status,
                                status_pulse: pulse,
                                status_position: pos,
                                AvatarFallback { name: name.to_string(), auto_color: true }
                            }
                        }
                    }
                }
            }

            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
                div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-4",
                    span { class: "text-xs font-medium text-foreground-muted", "Image Fallback & Badges" }
                    div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 1rem;",
                        ImageAvatar {
                            size: AvatarImageSize::Large,
                            src: BROKEN_AVATAR_URL,
                            alt: "Fallback example",
                            on_state_change: move |state| {
                                last_event.set(format!("Fallback avatar state: {state:?}"));
                            },
                            "FB"
                        }
                        Avatar {
                            size: AvatarImageSize::Large,
                            badge: rsx! { AvatarBadge { variant: AvatarBadgeVariant::Success, "PRO" } },
                            AvatarImage {
                                src: asset!("/assets/dioxus-logo.png").to_string(),
                                alt: "Dioxus logo",
                            }
                            AvatarFallback { "DX" }
                        }
                        Avatar {
                            size: AvatarImageSize::Large,
                            badge_position: AvatarBadgePosition::TopRight,
                            badge: rsx! { AvatarBadge { variant: AvatarBadgeVariant::Destructive, "9+" } },
                            AvatarFallback { name: "Nadia".to_string(), auto_color: true }
                        }
                    }
                }
                div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-4",
                    div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                        span { class: "text-xs font-medium text-foreground-muted",
                            "AvatarGroup ({spacing_label})"
                        }
                        div { style: "display: flex; gap: 0.25rem;",
                            for (label, sp) in [
                                ("Tight", AvatarGroupSpacing::Tight),
                                ("Normal", AvatarGroupSpacing::Normal),
                                ("Loose", AvatarGroupSpacing::Loose),
                            ] {
                                button {
                                    r#type: "button",
                                    style: if spacing() == sp {
                                        "padding: 0.125rem 0.45rem; border-radius: 0.375rem; border: 1px solid var(--dx-accent); background: var(--dx-accent); color: #fff; font-size: 0.65rem; font-weight: 600; cursor: pointer;"
                                    } else {
                                        "padding: 0.125rem 0.45rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: transparent; color: var(--secondary-color-4); font-size: 0.65rem; cursor: pointer;"
                                    },
                                    onclick: move |_| spacing.set(sp),
                                    "{label}"
                                }
                            }
                        }
                    }
                    AvatarGroup {
                        spacing: spacing(),
                        expand_on_hover: true,
                        overflow_count: 5usize,
                        on_overflow_click: move |_| {
                            last_event.set("AvatarGroup +5 overflow clicked".to_string());
                        },
                        Avatar { size: AvatarImageSize::Medium, ring: true, AvatarFallback { name: "Alice".to_string(), auto_color: true } }
                        Avatar { size: AvatarImageSize::Medium, ring: true, AvatarFallback { name: "Bob".to_string(), auto_color: true } }
                        Avatar { size: AvatarImageSize::Medium, ring: true, AvatarFallback { name: "Mei Ling".to_string(), auto_color: true } }
                        Avatar { size: AvatarImageSize::Medium, ring: true, AvatarFallback { name: "Ravi".to_string(), auto_color: true } }
                    }
                }
            }

            div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-4",
                span { class: "text-xs font-medium text-foreground-muted", "AvatarProfile Composite" }
                AvatarProfile {
                    avatar: rsx! {
                        Avatar { size: AvatarImageSize::Medium, status: AvatarStatus::Online, status_pulse: true,
                            AvatarFallback { name: "Muhammad Ahsan".to_string(), auto_color: true }
                        }
                    },
                    title: "Muhammad Ahsan".to_string(),
                    subtitle: Some("Staff Frontend Engineer · Kuala Lumpur".to_string()),
                    badge: Some(rsx! { AvatarBadge { variant: AvatarBadgeVariant::Primary, "Core" } }),
                    trailing: Some(rsx! { span { class: "font-mono text-xs text-foreground-muted", "@ahsan" } }),
                    interactive: true,
                    onclick: move |_| last_event.set("AvatarProfile clicked".to_string()),
                }
            }

            div { class: "flex items-center justify-between border-t border-border pt-3 text-xs text-foreground-muted",
                span { "Last interaction" }
                span { class: "font-mono text-foreground", "{last_event()}" }
            }
        }
    }
}
