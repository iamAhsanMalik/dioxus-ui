use dioxus::prelude::*;
use dioxus_components::{Card, Dock, Fieldset, Item, Marker, ToggleGroup, Toolbar};

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn toggle_group_renders_group_role_and_aria_label() {
    let html = render_ssr(|| {
        rsx! {
            ToggleGroup::Root {
                aria_label: Some("Text formatting".to_string()),
                ToggleGroup::Item { index: 0usize, "Bold" }
            }
        }
    });
    assert!(html.contains(r#"role="group""#), "html: {html}");
    assert!(
        html.contains(r#"aria-label="Text formatting""#),
        "html: {html}"
    );
}

#[test]
fn toolbar_group_renders_group_role() {
    let html = render_ssr(|| {
        rsx! {
            Toolbar::Root {
                Toolbar::Group {
                    Toolbar::Button { index: 0usize, "Bold" }
                }
            }
        }
    });
    assert!(html.contains(r#"role="group""#), "html: {html}");
}

#[test]
fn fieldset_without_legend_omits_dangling_aria_labelledby() {
    let html = render_ssr(|| {
        rsx! {
            Fieldset::Root {
                div { "No legend here" }
            }
        }
    });
    assert!(!html.contains("aria-labelledby="), "html: {html}");
}

#[test]
fn marker_non_interactive_handles_aria_label_and_role_cleanly() {
    let plain_html = render_ssr(|| {
        rsx! {
            Marker::Root { interactive: false, "1" }
        }
    });
    assert!(plain_html.contains("<span"), "html: {plain_html}");
    assert!(!plain_html.contains("aria-label="), "html: {plain_html}");

    let labelled_html = render_ssr(|| {
        rsx! {
            Marker::Root {
                interactive: false,
                aria_label: Some("Citation 1".to_string()),
                "1"
            }
        }
    });
    assert!(
        labelled_html.contains(r#"role="img""#),
        "html: {labelled_html}"
    );
    assert!(
        labelled_html.contains(r#"aria-label="Citation 1""#),
        "html: {labelled_html}"
    );
}

#[test]
fn card_title_and_description_use_semantic_elements() {
    let html = render_ssr(|| {
        rsx! {
            Card::Root {
                Card::Header {
                    Card::Title { "Billing" }
                    Card::Description { "Manage your plan" }
                }
            }
        }
    });
    assert!(html.contains("<h3"), "html: {html}");
    assert!(html.contains("<p"), "html: {html}");
}

#[test]
fn dock_tabs_render_roving_tabindex_and_aria_controls() {
    let html = render_ssr(|| {
        rsx! {
            Dock::Root {
                Dock::Pane {
                    id: "editor".to_string(),
                    default_tab: "main".to_string(),
                    Dock::Header {
                        Dock::TabList {
                            Dock::Tab { id: "main".to_string(), "main.rs" }
                            Dock::Tab { id: "notes".to_string(), "notes.md" }
                        }
                    }
                    Dock::Panel { tab_id: "main".to_string(), "Code" }
                    Dock::Panel { tab_id: "notes".to_string(), "Notes" }
                }
            }
        }
    });
    assert!(html.contains(r#"tabindex="0""#), "html: {html}");
    assert!(html.contains(r#"tabindex="-1""#), "html: {html}");
    assert!(
        html.contains(r#"aria-controls="dx-dock-panel-editor-main""#),
        "html: {html}"
    );
    assert!(
        html.contains(r#"aria-labelledby="dx-dock-tab-editor-main""#),
        "html: {html}"
    );
}

#[test]
fn item_supports_listitem_in_group_and_disabled_state() {
    let html = render_ssr(|| {
        rsx! {
            Item::Group {
                Item::Root { "Static row" }
                Item::Root {
                    disabled: true,
                    onclick: move |_| {},
                    "Disabled action"
                }
            }
        }
    });
    assert!(html.contains(r#"role="listitem""#), "html: {html}");
    assert!(html.contains(r#"aria-disabled="true""#), "html: {html}");
    assert!(!html.contains(r#"tabindex="0""#), "html: {html}");
}
