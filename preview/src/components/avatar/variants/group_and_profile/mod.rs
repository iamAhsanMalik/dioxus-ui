use dioxus::prelude::*;
use dioxus_components::avatar::*;
use dioxus_components::badge::{Badge, BadgeSize, BadgeStyle, BadgeVariant};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.25rem; align-items: flex-start;",
            AvatarGroup { spacing: AvatarGroupSpacing::Normal, expand_on_hover: true, overflow_count: Some(4),
                Avatar { size: AvatarImageSize::Medium, ring: true, AvatarFallback { name: Some("Ahsan Malik".to_string()), auto_color: true, "AM" } }
                Avatar { size: AvatarImageSize::Medium, ring: true, AvatarFallback { name: Some("Nadia Noor".to_string()), auto_color: true, "NN" } }
                Avatar { size: AvatarImageSize::Medium, ring: true, AvatarFallback { name: Some("Bilal Shah".to_string()), auto_color: true, "BS" } }
            }
            AvatarProfile {
                avatar: rsx! {
                    Avatar { size: AvatarImageSize::Medium, status: Some(AvatarStatus::Online),
                        AvatarFallback { name: Some("Ahsan Malik".to_string()), auto_color: true, "AM" }
                    }
                },
                title: "Ahsan Malik".to_string(),
                subtitle: Some("Systems Architect · Selfima".to_string()),
                badge: Some(rsx! {
                    Badge { variant: BadgeVariant::Success, surface: BadgeStyle::Soft, size: BadgeSize::Sm, "Owner" }
                }),
            }
        }
    }
}
