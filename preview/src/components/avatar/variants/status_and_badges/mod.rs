use dioxus::prelude::*;
use dioxus_components::avatar::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.25rem; align-items: flex-start;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 1rem;",
                Avatar { size: AvatarImageSize::Medium, status: Some(AvatarStatus::Online), status_pulse: true, ring: true,
                    AvatarFallback { name: Some("Ahsan Malik".to_string()), auto_color: true, "AM" }
                }
                Avatar { size: AvatarImageSize::Medium, shape: AvatarShape::Rounded, status: Some(AvatarStatus::Busy),
                    AvatarFallback { name: Some("Sara Khan".to_string()), auto_color: true, "SK" }
                }
                Avatar { size: AvatarImageSize::Medium, shape: AvatarShape::Square, status: Some(AvatarStatus::Away),
                    AvatarFallback { name: Some("Zain Ali".to_string()), auto_color: true, "ZA" }
                }
                Avatar {
                    size: AvatarImageSize::Large,
                    ring_gradient: true,
                    badge: Some(rsx! { AvatarBadge { variant: AvatarBadgeVariant::Primary, "PRO" } }),
                    AvatarFallback { name: Some("Dioxus Team".to_string()), auto_color: true, "DX" }
                }
            }
        }
    }
}
