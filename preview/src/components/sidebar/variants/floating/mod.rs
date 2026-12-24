use dioxus_components::Sidebar;
use dioxus_components::DropdownMenu;
use dioxus_components::Collapsible;
use crate::components::avatar::{ImageAvatar, AvatarImageSize};
use crate::components::button::{Button, ButtonVariant};

use crate::components::separator::Separator;
use crate::components::sidebar::{SidebarCollapsible, SidebarMenuButtonSize, SidebarSide, SidebarVariant};
use crate::components::skeleton::Skeleton;
use dioxus_icons::lucide::{ChevronRight, Circle};
use dioxus::prelude::*;

#[css_module("/src/components/sidebar/variants/demo.css")]
struct DemoStyles;

use dioxus_components::sidebar::Styles;

#[derive(Clone, PartialEq)]
struct Team {
    name: &'static str,
    plan: &'static str,
}

#[derive(Clone, PartialEq)]
struct NavMainItem {
    title: &'static str,
    url: &'static str,
    is_active: bool,
    items: &'static [SubItem],
}

#[derive(Clone, PartialEq)]
struct SubItem {
    title: &'static str,
    url: &'static str,
}

#[derive(Clone, PartialEq)]
struct Project {
    name: &'static str,
    url: &'static str,
}

const TEAMS: &[Team] = &[
    Team {
        name: "Acme Inc",
        plan: "Enterprise",
    },
    Team {
        name: "Acme Corp.",
        plan: "Startup",
    },
    Team {
        name: "Evil Corp.",
        plan: "Free",
    },
];

const NAV_MAIN: &[NavMainItem] = &[
    NavMainItem {
        title: "Playground",
        url: "#",
        is_active: true,
        items: &[
            SubItem {
                title: "History",
                url: "#",
            },
            SubItem {
                title: "Starred",
                url: "#",
            },
            SubItem {
                title: "Settings",
                url: "#",
            },
        ],
    },
    NavMainItem {
        title: "Models",
        url: "#",
        is_active: false,
        items: &[
            SubItem {
                title: "Genesis",
                url: "#",
            },
            SubItem {
                title: "Explorer",
                url: "#",
            },
            SubItem {
                title: "Quantum",
                url: "#",
            },
        ],
    },
    NavMainItem {
        title: "Documentation",
        url: "#",
        is_active: false,
        items: &[
            SubItem {
                title: "Introduction",
                url: "#",
            },
            SubItem {
                title: "Get Started",
                url: "#",
            },
            SubItem {
                title: "Tutorials",
                url: "#",
            },
            SubItem {
                title: "Changelog",
                url: "#",
            },
        ],
    },
    NavMainItem {
        title: "Settings",
        url: "#",
        is_active: false,
        items: &[
            SubItem {
                title: "General",
                url: "#",
            },
            SubItem {
                title: "Team",
                url: "#",
            },
            SubItem {
                title: "Billing",
                url: "#",
            },
            SubItem {
                title: "Limits",
                url: "#",
            },
        ],
    },
];

const PROJECTS: &[Project] = &[
    Project {
        name: "Design Engineering",
        url: "#",
    },
    Project {
        name: "Sales & Marketing",
        url: "#",
    },
    Project {
        name: "Travel",
        url: "#",
    },
];

#[component]
pub fn Demo() -> Element {
    let side = use_signal(|| SidebarSide::Left);
    let collapsible = use_signal(|| SidebarCollapsible::Offcanvas);
    let last_action = use_signal(|| "None".to_string());

    rsx! {
        Sidebar::Provider {
            Sidebar::Root {
                variant: SidebarVariant::Floating,
                collapsible: collapsible(),
                side: side(),
                Sidebar::Header {
                    TeamSwitcher { teams: TEAMS, last_action }
                }
                Sidebar::Content {
                    NavMain { items: NAV_MAIN }
                    NavProjects { projects: PROJECTS, last_action }
                }
                Sidebar::Footer { NavUser { last_action } }
                Sidebar::Rail {}
            }
            Sidebar::Inset {
                header { style: "display:flex; align-items:center; justify-content:space-between; height:3.5rem; flex-shrink:0; padding:0 1rem; border-bottom:1px solid var(--dx-sidebar-border); background:var(--primary-color-1);",
                    div { style: "display: flex; align-items: center; gap: 0.75rem;",
                        Sidebar::Trigger {}
                        Separator { height: "1rem", horizontal: false }
                        span { "Sidebar Setting" }
                    }
                }
                div { style: "display:flex; flex:1; flex-direction:column; gap:1.5rem; padding:1.5rem; min-height:0; overflow-y:auto; overflow-x:hidden;",
                    DemoSettingControls { side, collapsible, last_action }
                    Skeleton { style: "height: 10rem; width: 100%; flex-shrink:0;" }
                    Skeleton { style: "height: 20rem; width: 100%; flex-shrink:0;" }
                }
            }
        }
    }
}

#[component]
fn TeamSwitcher(teams: &'static [Team], mut last_action: Signal<String>) -> Element {
    let mut active_team = use_signal(|| 0usize);

    rsx! {
        Sidebar::Menu {
            Sidebar::MenuItem {
                DropdownMenu::Root { class: Styles::dx_sidebar_dropdown_menu,
                    DropdownMenu::Trigger { class: Styles::dx_sidebar_dropdown_menu_trigger,
                        as: move |attributes: Vec<Attribute>| rsx! {
                            Sidebar::MenuButton { class: DemoStyles::dx_sidebar_menu_disclosure_button, size: SidebarMenuButtonSize::Lg, attributes,
                                div { style: "display:flex; flex-shrink:0; align-items:center; justify-content:center; width:2rem; height:2rem; aspect-ratio:1; border-radius:0.5rem; background:var(--dx-sidebar-accent); color:var(--dx-sidebar-accent-foreground);",
                                    DemoIcon {}
                                }
                                div { class: DemoStyles::dx_sidebar_info_block,
                                    span { class: DemoStyles::dx_sidebar_info_title, {teams[active_team()].name} }
                                    span { class: DemoStyles::dx_sidebar_info_subtitle, {teams[active_team()].plan} }
                                }
                                ChevronIcon {}
                            }
                        },
                    }
                    DropdownMenu::Content { class: Styles::dx_sidebar_dropdown_menu_content,
                        div { style: "padding:0.5rem; font-size:0.75rem; opacity:0.7;",
                            "Teams"
                        }
                        for (idx , team) in teams.iter().enumerate() {
                            DropdownMenu::Item {
                                index: idx,
                                value: idx,
                                on_select: move |v: usize| active_team.set(v),
                                DemoIcon {}
                                {team.name}
                                span { style: "margin-left:auto; font-size:0.75rem; opacity:0.7;",
                                    "⌘{idx + 1}"
                                }
                            }
                        }
                        Separator { class: Styles::dx_sidebar_dropdown_separator, decorative: true }
                        DropdownMenu::Item {
                            index: teams.len(),
                            value: 999usize,
                            on_select: move |_: usize| last_action.set("Add team".to_string()),
                            DemoIcon {}
                            div { style: "opacity:0.7; font-weight:500;", "Add team" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NavMain(items: &'static [NavMainItem]) -> Element {
    rsx! {
        Sidebar::Group {
            Sidebar::GroupLabel { "Platform" }
            Sidebar::Menu {
                for item in items.iter() {
                    Collapsible::Root {
                        default_open: item.is_active,
                        as: move |attributes: Vec<Attribute>| rsx! {
                            Sidebar::MenuItem { key: "{item.title}", attributes,
                                Collapsible::Trigger { class: Styles::dx_sidebar_collapsible_trigger,
                                    as: move |attributes: Vec<Attribute>| rsx! {
                                        Sidebar::MenuButton {
                                            class: DemoStyles::dx_sidebar_menu_disclosure_button,
                                            tooltip: rsx! {
                                                {item.title}
                                            },
                                            attributes,
                                            DemoIcon {}
                                            span { {item.title} }
                                            ChevronIcon {}
                                        }
                                    },
                                }
                                Collapsible::Content {
                                    Sidebar::MenuSub {
                                        for sub_item in item.items {
                                            Sidebar::MenuSubItem { key: "{sub_item.title}",
                                                Sidebar::MenuSubButton {
                                                    as: move |attributes: Vec<Attribute>| rsx! {
                                                        a { href: sub_item.url, ..attributes,
                                                            span { {sub_item.title} }
                                                        }
                                                    },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}

#[component]
fn NavProjects(projects: &'static [Project], mut last_action: Signal<String>) -> Element {
    rsx! {
        Sidebar::Group { class: DemoStyles::dx_sidebar_hide_on_collapse,
            Sidebar::GroupLabel { "Projects" }
            Sidebar::Menu {
                for project in projects.iter() {
                    Sidebar::MenuItem { key: "{project.name}",
                        Sidebar::MenuButton {
                            as: move |attributes: Vec<Attribute>| rsx! {
                                a { href: project.url, ..attributes,
                                    DemoIcon {}
                                    span { {project.name} }
                                }
                            },
                        }
                        DropdownMenu::Root { class: Styles::dx_sidebar_dropdown_menu,
                            DropdownMenu::Trigger { class: Styles::dx_sidebar_dropdown_menu_trigger,
                                as: move |attributes: Vec<Attribute>| rsx! {
                                    Sidebar::MenuAction { show_on_hover: true, attributes,
                                        DemoIcon {}
                                        span { class: Styles::dx_sr_only, "More" }
                                    }
                                },
                            }
                            DropdownMenu::Content { class: Styles::dx_sidebar_dropdown_menu_content,
                                DropdownMenu::Item {
                                    index: 0usize,
                                    value: "view".to_string(),
                                    on_select: move |action: String| last_action.set(action),
                                    DemoIcon {}
                                    span { "View Project" }
                                }
                                DropdownMenu::Item {
                                    index: 1usize,
                                    value: "share".to_string(),
                                    on_select: move |action: String| last_action.set(action),
                                    DemoIcon {}
                                    span { "Share Project" }
                                }
                                Separator { class: Styles::dx_sidebar_dropdown_separator, decorative: true }
                                DropdownMenu::Item {
                                    index: 2usize,
                                    value: "delete".to_string(),
                                    on_select: move |action: String| last_action.set(action),
                                    DemoIcon {}
                                    span { "Delete Project" }
                                }
                            }
                        }
                    }
                }
                Sidebar::MenuItem {
                    Sidebar::MenuButton { style: "opacity:0.7; font-weight:500;",
                        DemoIcon {}
                        span { "More" }
                    }
                    Sidebar::MenuBadge { "+99" }
                }
            }
        }
    }
}

#[component]
fn NavUser(mut last_action: Signal<String>) -> Element {
    rsx! {
        Sidebar::Menu {
            Sidebar::MenuItem {
                DropdownMenu::Root { class: Styles::dx_sidebar_dropdown_menu,
                    DropdownMenu::Trigger { class: Styles::dx_sidebar_dropdown_menu_trigger,
                        as: move |attributes: Vec<Attribute>| rsx! {
                            Sidebar::MenuButton { class: DemoStyles::dx_sidebar_menu_disclosure_button, size: SidebarMenuButtonSize::Lg, attributes,
                                ImageAvatar {
                                    size: AvatarImageSize::Small,
                                    style: "border-radius:0.5rem;",
                                    src: asset!("/assets/dioxus-logo.png", ImageAssetOptions::new().with_avif()).to_string(),
                                    alt: "dioxus avatar",
                                    "DX"
                                }
                                div { class: DemoStyles::dx_sidebar_info_block,
                                    span { class: DemoStyles::dx_sidebar_info_title, "Dioxus" }
                                    span { class: DemoStyles::dx_sidebar_info_subtitle, "m@example.com" }
                                }
                                ChevronIcon {}
                            }
                        },
                    }
                    DropdownMenu::Content { class: Styles::dx_sidebar_dropdown_menu_content,
                        div { style: "display:flex; align-items:center; gap:0.5rem; padding:0.375rem 0.25rem; text-align:left; font-size:0.875rem;",
                            ImageAvatar {
                                size: AvatarImageSize::Small,
                                style: "border-radius:0.5rem;",
                                src: asset!("/assets/dioxus-logo.png", ImageAssetOptions::new().with_avif()).to_string(),
                                alt: "dioxus avatar",
                                "DX"
                            }
                            div { class: DemoStyles::dx_sidebar_info_block,
                                span { class: DemoStyles::dx_sidebar_info_title, "Dioxus" }
                                span { class: DemoStyles::dx_sidebar_info_subtitle, "m@example.com" }
                            }
                        }
                        Separator { class: Styles::dx_sidebar_dropdown_separator, decorative: true }
                        DropdownMenu::Item {
                            index: 0usize,
                            value: "upgrade".to_string(),
                            on_select: move |action: String| last_action.set(action),
                            DemoIcon {}
                            "Upgrade to Pro"
                        }
                        Separator { class: Styles::dx_sidebar_dropdown_separator, decorative: true }
                        DropdownMenu::Item {
                            index: 1usize,
                            value: "account".to_string(),
                            on_select: move |action: String| last_action.set(action),
                            DemoIcon {}
                            "Account"
                        }
                        DropdownMenu::Item {
                            index: 2usize,
                            value: "billing".to_string(),
                            on_select: move |action: String| last_action.set(action),
                            DemoIcon {}
                            "Billing"
                        }
                        DropdownMenu::Item {
                            index: 3usize,
                            value: "notifications".to_string(),
                            on_select: move |action: String| last_action.set(action),
                            DemoIcon {}
                            "Notifications"
                        }
                        Separator { class: Styles::dx_sidebar_dropdown_separator, decorative: true }
                        DropdownMenu::Item {
                            index: 4usize,
                            value: "logout".to_string(),
                            on_select: move |action: String| last_action.set(action),
                            DemoIcon {}
                            "Log out"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DemoSettingControls(
    side: Signal<SidebarSide>,
    collapsible: Signal<SidebarCollapsible>,
    last_action: Signal<String>,
) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem; padding: 0.75rem; border: 1px solid var(--dx-sidebar-border); border-radius: 0.75rem; background: var(--primary-color-2);",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; flex-wrap: wrap;",
                span { style: "font-size: 0.75rem; font-weight: 600; color: var(--secondary-color-4);",
                    "Side"
                }
                div { style: "display: inline-flex; gap: 0.5rem;",
                    Button {
                        variant: if side() == SidebarSide::Left { ButtonVariant::Primary } else { ButtonVariant::Outline },
                        onclick: move |_| side.set(SidebarSide::Left),
                        style: "padding: 0.4rem 0.6rem; font-size: 0.75rem;",
                        "Left"
                    }
                    Button {
                        variant: if side() == SidebarSide::Right { ButtonVariant::Primary } else { ButtonVariant::Outline },
                        onclick: move |_| side.set(SidebarSide::Right),
                        style: "padding: 0.4rem 0.6rem; font-size: 0.75rem;",
                        "Right"
                    }
                }
            }
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; flex-wrap: wrap;",
                span { style: "font-size: 0.75rem; font-weight: 600; color: var(--secondary-color-4);",
                    "Collapse"
                }
                div { style: "display: inline-flex; gap: 0.5rem; flex-wrap: wrap;",
                    Button {
                        variant: if collapsible() == SidebarCollapsible::Offcanvas { ButtonVariant::Primary } else { ButtonVariant::Outline },
                        onclick: move |_| collapsible.set(SidebarCollapsible::Offcanvas),
                        style: "padding: 0.4rem 0.6rem; font-size: 0.75rem;",
                        "Offcanvas"
                    }
                    Button {
                        variant: if collapsible() == SidebarCollapsible::Icon { ButtonVariant::Primary } else { ButtonVariant::Outline },
                        onclick: move |_| collapsible.set(SidebarCollapsible::Icon),
                        style: "padding: 0.4rem 0.6rem; font-size: 0.75rem;",
                        "Icon"
                    }
                    Button {
                        variant: if collapsible() == SidebarCollapsible::None { ButtonVariant::Primary } else { ButtonVariant::Outline },
                        onclick: move |_| collapsible.set(SidebarCollapsible::None),
                        style: "padding: 0.4rem 0.6rem; font-size: 0.75rem;",
                        "None"
                    }
                }
            }
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; flex-wrap: wrap;",
                span { style: "font-size: 0.75rem; font-weight: 600; color: var(--secondary-color-4);",
                    "Last Action"
                }
                span { style: "font-size: 0.75rem; color: var(--secondary-color-4);",
                    "{last_action()}"
                }
            }
        }
    }
}

#[component]
fn DemoIcon() -> Element {
    rsx! {
        Circle {
            class: DemoStyles::dx_sidebar_icon,
            size: "24px",
        }
    }
}

#[component]
fn ChevronIcon() -> Element {
    rsx! {
        ChevronRight {
            class: format!("{} {}", DemoStyles::dx_sidebar_icon, DemoStyles::dx_sidebar_chevron),
            size: "24px",
        }
    }
}
