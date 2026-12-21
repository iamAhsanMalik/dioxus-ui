//! Headless `Dock` workspace primitive (`Root`, `Split`, `Pane`, `Header`, `TabList`,
//! `Tab`, `CloseButton`, `ZoomButton`, `Panel`) with layout serialization and typed
//! `web_sys::Storage` persistence (zero `document::eval`).

use std::rc::Rc;

use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

/// Split axis orientation for [`Split`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DockOrientation {
    /// Side-by-side panes.
    #[default]
    Horizontal,
    /// Stacked top-to-bottom panes.
    Vertical,
}

impl DockOrientation {
    /// Return the lowercase `data-orientation` value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Serializable workspace state for a [`Root`] dock tree.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DockLayoutState {
    /// Active tab id per pane id (`(pane_id, tab_id)`).
    pub active_tabs: Vec<(String, String)>,
    /// Closed tab ids.
    pub closed_tabs: Vec<String>,
    /// Currently zoomed pane id, if any.
    pub zoomed_pane: Option<String>,
    /// Split ratio overrides per split id (`0.1..=0.9`).
    pub split_ratios: Vec<(String, f64)>,
}

/// Encode a [`DockLayoutState`] into a compact line-delimited string.
pub fn encode_layout(state: &DockLayoutState) -> String {
    let mut lines = Vec::new();
    for (pane, tab) in &state.active_tabs {
        lines.push(format!("A:{pane}={tab}"));
    }
    for tab in &state.closed_tabs {
        lines.push(format!("C:{tab}"));
    }
    if let Some(zoom) = &state.zoomed_pane {
        lines.push(format!("Z:{zoom}"));
    }
    for (split, ratio) in &state.split_ratios {
        lines.push(format!("R:{split}={ratio:.4}"));
    }
    lines.join("\n")
}

/// Decode a [`DockLayoutState`] produced by [`encode_layout`].
pub fn decode_layout(raw: &str) -> DockLayoutState {
    let mut state = DockLayoutState::default();
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("A:") {
            if let Some((pane, tab)) = rest.split_once('=') {
                if !pane.is_empty() && !tab.is_empty() {
                    state.active_tabs.push((pane.to_string(), tab.to_string()));
                }
            }
        } else if let Some(tab) = line.strip_prefix("C:") {
            if !tab.is_empty() {
                state.closed_tabs.push(tab.to_string());
            }
        } else if let Some(zoom) = line.strip_prefix("Z:") {
            if !zoom.is_empty() {
                state.zoomed_pane = Some(zoom.to_string());
            }
        } else if let Some(rest) = line.strip_prefix("R:") {
            if let Some((split, val)) = rest.split_once('=') {
                if let Ok(ratio) = val.parse::<f64>() {
                    if ratio.is_finite() {
                        state
                            .split_ratios
                            .push((split.to_string(), ratio.clamp(0.1, 0.9)));
                    }
                }
            }
        }
    }
    state
}

#[cfg(target_arch = "wasm32")]
fn persist_layout_storage(key: &str, state: &DockLayoutState) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item(key, &encode_layout(state));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn persist_layout_storage(_key: &str, _state: &DockLayoutState) {}

#[cfg(target_arch = "wasm32")]
fn load_layout_storage(key: &str) -> Option<DockLayoutState> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok().flatten()?;
    let raw = storage.get_item(key).ok().flatten()?;
    Some(decode_layout(&raw))
}

#[cfg(not(target_arch = "wasm32"))]
fn load_layout_storage(_key: &str) -> Option<DockLayoutState> {
    None
}

#[derive(Clone, Copy)]
struct DockContext {
    state: Signal<DockLayoutState>,
    storage_key: Signal<Option<String>>,
    on_layout_change: Option<Callback<DockLayoutState>>,
}

impl DockContext {
    fn emit_update(&self, next: DockLayoutState) {
        if let Some(key) = (self.storage_key)().as_deref() {
            persist_layout_storage(key, &next);
        }
        if let Some(cb) = self.on_layout_change {
            cb.call(next);
        }
    }

    fn active_tab_for(&self, pane_id: &str) -> Option<String> {
        (self.state)()
            .active_tabs
            .iter()
            .find(|(p, _)| p == pane_id)
            .map(|(_, t)| t.clone())
    }

    fn set_active_tab(&mut self, pane_id: &str, tab_id: &str) {
        let mut next = (self.state)();
        if let Some(entry) = next.active_tabs.iter_mut().find(|(p, _)| p == pane_id) {
            entry.1 = tab_id.to_string();
        } else {
            next.active_tabs
                .push((pane_id.to_string(), tab_id.to_string()));
        }
        self.state.set(next.clone());
        self.emit_update(next);
    }

    fn close_tab(
        &mut self,
        pane_id: &str,
        tab_id: &str,
        default_tab: &str,
        pane_tab_ids: &[String],
    ) {
        let mut next = (self.state)();
        if !next.closed_tabs.iter().any(|t| t == tab_id) {
            next.closed_tabs.push(tab_id.to_string());
        }
        let current_active = next
            .active_tabs
            .iter()
            .find(|(p, _)| p == pane_id)
            .map(|(_, t)| t.as_str())
            .unwrap_or(default_tab);
        let closed_is_active =
            current_active == tab_id || next.closed_tabs.iter().any(|t| t == current_active);
        if closed_is_active {
            if let Some(replacement) = pane_tab_ids
                .iter()
                .find(|id| !next.closed_tabs.iter().any(|c| c == *id))
            {
                if let Some(entry) = next.active_tabs.iter_mut().find(|(p, _)| p == pane_id) {
                    entry.1 = replacement.clone();
                } else {
                    next.active_tabs
                        .push((pane_id.to_string(), replacement.clone()));
                }
            } else {
                next.active_tabs.retain(|(p, _)| p != pane_id);
            }
        }
        self.state.set(next.clone());
        self.emit_update(next);
    }

    fn toggle_zoom(&mut self, pane_id: &str) {
        let mut next = (self.state)();
        if next.zoomed_pane.as_deref() == Some(pane_id) {
            next.zoomed_pane = None;
        } else {
            next.zoomed_pane = Some(pane_id.to_string());
        }
        self.state.set(next.clone());
        self.emit_update(next);
    }
}

#[derive(Clone)]
struct DockPaneContext {
    pane_id: String,
    default_tab: String,
    tab_refs: Signal<Vec<(String, Rc<MountedData>)>>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Initial workspace layout state.
    #[props(default)]
    pub default_layout: DockLayoutState,
    /// Optional `localStorage` key for automatic layout persistence on web targets.
    #[props(default)]
    pub storage_key: Option<String>,
    /// Callback invoked whenever active tabs, closed tabs, zoom, or split ratios change.
    #[props(default)]
    pub on_layout_change: Option<Callback<DockLayoutState>>,
    /// Accessible region label.
    #[props(default = "Workspace dock".to_string())]
    pub aria_label: String,
    /// Extra attributes merged onto the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Dock splits and panes.
    pub children: Element,
}

/// Root dock workspace provider.
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Dock;
///
/// fn app() -> Element {
///     rsx! {
///         Dock::Root {
///             Dock::Pane {
///                 id: "main".to_string(),
///                 default_tab: "code".to_string(),
///                 Dock::Header {
///                     Dock::TabList {
///                         Dock::Tab { id: "code".to_string(), "main.rs" }
///                     }
///                     Dock::ZoomButton { "Zoom" }
///                 }
///                 Dock::Panel { tab_id: "code".to_string(), "Editor content" }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let mut state = use_signal(move || props.default_layout.clone());
    let storage_key = use_signal(move || props.storage_key.clone());
    use_effect(move || {
        if let Some(key) = storage_key.read().as_deref() {
            if let Some(saved) = load_layout_storage(key) {
                state.set(saved);
            }
        }
    });

    let ctx = use_context_provider(move || DockContext {
        state,
        storage_key,
        on_layout_change: props.on_layout_change,
    });

    let zoomed = (ctx.state)().zoomed_pane.is_some();

    rsx! {
        div {
            role: "region",
            aria_label: "{props.aria_label}",
            "data-dock": "",
            "data-zoomed": zoomed.to_string(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Split`].
#[derive(Props, Clone, PartialEq)]
pub struct SplitProps {
    /// Unique split identifier.
    pub id: String,
    /// Split axis orientation.
    #[props(default)]
    pub orientation: DockOrientation,
    /// Default primary pane ratio (`0.1..=0.9`).
    #[props(default = 0.5)]
    pub default_ratio: f64,
    /// Extra attributes merged onto the split container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child panes or nested splits.
    pub children: Element,
}

/// Split container arranging panes horizontally or vertically.
#[component]
pub fn Split(props: SplitProps) -> Element {
    let ctx = use_context::<DockContext>();
    let ratio = (ctx.state)()
        .split_ratios
        .iter()
        .find(|(id, _)| id == &props.id)
        .map(|(_, r)| *r)
        .unwrap_or(props.default_ratio)
        .clamp(0.1, 0.9);

    let split_style = if props.orientation.as_str() == "vertical" {
        format!("grid-template-rows: {ratio:.4}fr {:.4}fr;", 1.0 - ratio)
    } else {
        format!("grid-template-columns: {ratio:.4}fr {:.4}fr;", 1.0 - ratio)
    };

    rsx! {
        div {
            "data-dock-split": "{props.id}",
            "data-orientation": props.orientation.as_str(),
            "data-ratio": "{ratio:.2}",
            style: "{split_style}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Pane`].
#[derive(Props, Clone, PartialEq)]
pub struct PaneProps {
    /// Unique pane identifier.
    pub id: String,
    /// Default active tab id within this pane.
    #[props(default)]
    pub default_tab: String,
    /// Extra attributes merged onto the pane container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Pane header and tab panels.
    pub children: Element,
}

/// Tabbed pane container that can be zoomed to fill the dock.
#[component]
pub fn Pane(props: PaneProps) -> Element {
    let ctx = use_context::<DockContext>();
    let pane_id = props.id.clone();
    let default_tab = props.default_tab.clone();
    let tab_refs = use_signal(Vec::new);

    use_context_provider(move || DockPaneContext {
        pane_id: pane_id.clone(),
        default_tab: default_tab.clone(),
        tab_refs,
    });

    let zoomed_pane = (ctx.state)().zoomed_pane;
    let is_zoomed = zoomed_pane.as_deref() == Some(props.id.as_str());
    let is_hidden = zoomed_pane.is_some() && !is_zoomed;

    rsx! {
        section {
            "data-dock-pane": "{props.id}",
            "data-zoomed": is_zoomed.to_string(),
            hidden: is_hidden,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Extra attributes merged onto the header element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tab list and pane action buttons.
    pub children: Element,
}

/// Header strip inside a [`Pane`].
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        div {
            "data-dock-header": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`TabList`].
#[derive(Props, Clone, PartialEq)]
pub struct TabListProps {
    /// Accessible label for the tab strip.
    #[props(default = "Pane tabs".to_string())]
    pub aria_label: String,
    /// Extra attributes merged onto the tab list.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// [`Tab`] items.
    pub children: Element,
}

/// Accessible `tablist` strip inside a pane [`Header`].
#[component]
pub fn TabList(props: TabListProps) -> Element {
    rsx! {
        div {
            role: "tablist",
            aria_label: "{props.aria_label}",
            "data-dock-tab-list": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Tab`].
#[derive(Props, Clone, PartialEq)]
pub struct TabProps {
    /// Unique tab identifier.
    pub id: String,
    /// Extra attributes merged onto the tab button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tab label content.
    pub children: Element,
}

/// Selectable tab button belonging to the enclosing [`Pane`].
#[component]
pub fn Tab(props: TabProps) -> Element {
    let mut ctx = use_context::<DockContext>();
    let mut pane = use_context::<DockPaneContext>();

    let closed_tabs = (ctx.state)().closed_tabs;
    let tab_id_drop = props.id.clone();
    let mut tab_refs_drop = pane.tab_refs;
    use_drop(move || {
        tab_refs_drop.write().retain(|(id, _)| id != &tab_id_drop);
    });

    if closed_tabs.iter().any(|t| t == &props.id) {
        return rsx! {};
    }

    let current = ctx
        .active_tab_for(&pane.pane_id)
        .filter(|t| !closed_tabs.iter().any(|c| c == t))
        .or_else(|| {
            if !closed_tabs.iter().any(|c| c == &pane.default_tab) {
                Some(pane.default_tab.clone())
            } else {
                None
            }
        })
        .or_else(|| {
            pane.tab_refs
                .read()
                .iter()
                .find(|(id, _)| !closed_tabs.iter().any(|c| c == id))
                .map(|(id, _)| id.clone())
        })
        .unwrap_or_default();
    let is_active = current == props.id;
    let pane_id = pane.pane_id.clone();
    let pane_id_key = pane.pane_id.clone();
    let tab_id = props.id.clone();
    let tab_id_mount = props.id.clone();
    let tab_id_key = props.id.clone();
    let dom_id = format!("dx-dock-tab-{}-{}", pane.pane_id, props.id);
    let panel_id = format!("dx-dock-panel-{}-{}", pane.pane_id, props.id);

    rsx! {
        button {
            id: "{dom_id}",
            r#type: "button",
            role: "tab",
            tabindex: if is_active { "0" } else { "-1" },
            aria_selected: is_active.to_string(),
            aria_controls: "{panel_id}",
            "data-dock-tab": "{props.id}",
            "data-state": if is_active { "active" } else { "inactive" },
            onmounted: move |evt| {
                let mut refs = pane.tab_refs.write();
                if let Some(entry) = refs.iter_mut().find(|(id, _)| id == &tab_id_mount) {
                    entry.1 = evt.data();
                } else {
                    refs.push((tab_id_mount.clone(), evt.data()));
                }
            },
            onclick: move |_| ctx.set_active_tab(&pane_id, &tab_id),
            onkeydown: move |evt| {
                let key = evt.key();
                if !matches!(
                    key,
                    Key::Named(
                        NamedKey::ArrowRight
                            | NamedKey::ArrowLeft
                            | NamedKey::Home
                            | NamedKey::End
                    )
                ) {
                    return;
                }
                let closed = (ctx.state)().closed_tabs;
                let open_tabs: Vec<(String, Rc<MountedData>)> = pane
                    .tab_refs
                    .read()
                    .iter()
                    .filter(|(id, _)| !closed.iter().any(|c| c == id))
                    .cloned()
                    .collect();
                if open_tabs.is_empty() {
                    return;
                }
                let Some(pos) = open_tabs.iter().position(|(id, _)| id == &tab_id_key) else {
                    return;
                };
                evt.prevent_default();
                let next_idx = match key {
                    Key::Named(NamedKey::ArrowRight) => (pos + 1) % open_tabs.len(),
                    Key::Named(NamedKey::ArrowLeft) => {
                        (pos + open_tabs.len() - 1) % open_tabs.len()
                    }
                    Key::Named(NamedKey::Home) => 0,
                    Key::Named(NamedKey::End) => open_tabs.len() - 1,
                    _ => return,
                };
                let (next_id, next_md) = open_tabs[next_idx].clone();
                ctx.set_active_tab(&pane_id_key, &next_id);
                spawn(async move {
                    let _ = next_md.set_focus(true).await;
                });
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`CloseButton`].
#[derive(Props, Clone, PartialEq)]
pub struct CloseButtonProps {
    /// Tab id to close.
    pub tab_id: String,
    /// Accessible label for the close button.
    #[props(default = "Close tab".to_string())]
    pub aria_label: String,
    /// Extra attributes merged onto the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional button content (defaults to `×`).
    #[props(default)]
    pub children: Element,
}

/// Button that closes a specific tab inside the enclosing [`Pane`].
#[component]
pub fn CloseButton(props: CloseButtonProps) -> Element {
    let mut ctx = use_context::<DockContext>();
    let pane = use_context::<DockPaneContext>();
    let pane_id = pane.pane_id.clone();
    let tab_id = props.tab_id.clone();

    if (ctx.state)().closed_tabs.iter().any(|t| t == &tab_id) {
        return rsx! {};
    }

    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-dock-close": "{props.tab_id}",
            onclick: move |_| {
                let pane_tab_ids: Vec<String> = pane
                    .tab_refs
                    .read()
                    .iter()
                    .map(|(id, _)| id.clone())
                    .collect();
                ctx.close_tab(&pane_id, &tab_id, &pane.default_tab, &pane_tab_ids);
            },
            ..props.attributes,
            if props.children == VNode::empty() {
                "×"
            } else {
                {props.children}
            }
        }
    }
}

/// Props for [`ZoomButton`].
#[derive(Props, Clone, PartialEq)]
pub struct ZoomButtonProps {
    /// Accessible label for the zoom toggle.
    #[props(default = "Toggle pane zoom".to_string())]
    pub aria_label: String,
    /// Extra attributes merged onto the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional label content.
    #[props(default)]
    pub children: Element,
}

/// Toggle button that zooms/restores the enclosing [`Pane`].
#[component]
pub fn ZoomButton(props: ZoomButtonProps) -> Element {
    let mut ctx = use_context::<DockContext>();
    let pane = use_context::<DockPaneContext>();
    let pane_id = pane.pane_id.clone();
    let is_zoomed = (ctx.state)().zoomed_pane.as_deref() == Some(pane_id.as_str());

    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            aria_pressed: is_zoomed.to_string(),
            "data-dock-zoom": "",
            "data-zoomed": is_zoomed.to_string(),
            onclick: move |_| ctx.toggle_zoom(&pane_id),
            ..props.attributes,
            if props.children == VNode::empty() {
                if is_zoomed { "Restore" } else { "Zoom" }
            } else {
                {props.children}
            }
        }
    }
}

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Tab id this panel corresponds to.
    pub tab_id: String,
    /// Extra attributes merged onto the panel container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Panel body content.
    pub children: Element,
}

/// Tab panel rendered when its matching [`Tab`] is active and open.
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let ctx = use_context::<DockContext>();
    let pane = use_context::<DockPaneContext>();

    let closed_tabs = (ctx.state)().closed_tabs;
    if closed_tabs.iter().any(|t| t == &props.tab_id) {
        return rsx! {};
    }

    let current = ctx
        .active_tab_for(&pane.pane_id)
        .filter(|t| !closed_tabs.iter().any(|c| c == t))
        .or_else(|| {
            if !closed_tabs.iter().any(|c| c == &pane.default_tab) {
                Some(pane.default_tab.clone())
            } else {
                None
            }
        })
        .or_else(|| {
            pane.tab_refs
                .read()
                .iter()
                .find(|(id, _)| !closed_tabs.iter().any(|c| c == id))
                .map(|(id, _)| id.clone())
        })
        .unwrap_or_default();
    let is_active = current == props.tab_id;
    let panel_id = format!("dx-dock-panel-{}-{}", pane.pane_id, props.tab_id);
    let tab_dom_id = format!("dx-dock-tab-{}-{}", pane.pane_id, props.tab_id);

    rsx! {
        div {
            id: "{panel_id}",
            role: "tabpanel",
            aria_labelledby: "{tab_dom_id}",
            "data-dock-panel": "{props.tab_id}",
            "data-state": if is_active { "active" } else { "inactive" },
            hidden: !is_active,
            ..props.attributes,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_layout_round_trips_cleanly() {
        let state = DockLayoutState {
            active_tabs: vec![
                ("left".into(), "files".into()),
                ("main".into(), "editor".into()),
            ],
            closed_tabs: vec!["welcome".into()],
            zoomed_pane: Some("main".into()),
            split_ratios: vec![("root".into(), 0.35)],
        };
        let encoded = encode_layout(&state);
        let decoded = decode_layout(&encoded);
        assert_eq!(decoded.active_tabs, state.active_tabs);
        assert_eq!(decoded.closed_tabs, state.closed_tabs);
        assert_eq!(decoded.zoomed_pane, state.zoomed_pane);
        assert_eq!(decoded.split_ratios.len(), 1);
        assert!((decoded.split_ratios[0].1 - 0.35).abs() < 1e-3);
    }
}
