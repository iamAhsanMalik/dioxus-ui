//! Column layout state (hidden columns, pinned columns, custom widths) and
//! typed `web_sys::Storage` persistence (zero `document::eval`, zero extra deps).

use std::collections::{HashMap, HashSet};

/// Serializable column layout persisted under `dx-grid:<persist_key>`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridLayout {
    /// Hidden column keys.
    pub hidden: Vec<String>,
    /// Pinned (sticky-left) column keys.
    pub pinned: Vec<String>,
    /// Custom column widths in pixels (`(column_key, width_px)`).
    pub widths: Vec<(String, f64)>,
}

impl GridLayout {
    /// Build a deterministic snapshot from live signal collections.
    pub fn from_maps(
        hidden: &HashSet<&'static str>,
        pinned: &HashSet<&'static str>,
        widths: &HashMap<&'static str, f64>,
    ) -> Self {
        let mut h: Vec<String> = hidden.iter().map(|k| (*k).to_string()).collect();
        h.sort();
        let mut p: Vec<String> = pinned.iter().map(|k| (*k).to_string()).collect();
        p.sort();
        let mut w: Vec<(String, f64)> =
            widths.iter().map(|(k, v)| ((*k).to_string(), *v)).collect();
        w.sort_by(|a, b| a.0.cmp(&b.0));
        Self {
            hidden: h,
            pinned: p,
            widths: w,
        }
    }

    /// Encode this layout into a compact, deterministic string format.
    pub fn encode(&self) -> String {
        let h = self.hidden.join(",");
        let p = self.pinned.join(",");
        let w = self
            .widths
            .iter()
            .map(|(k, v)| format!("{k}:{v:.1}"))
            .collect::<Vec<_>>()
            .join(",");
        format!("h={h};p={p};w={w}")
    }

    /// Decode a previously encoded layout string.
    pub fn decode(raw: &str) -> Self {
        let mut layout = Self::default();
        for part in raw.split(';') {
            if let Some(rest) = part.strip_prefix("h=") {
                layout.hidden = rest
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
            } else if let Some(rest) = part.strip_prefix("p=") {
                layout.pinned = rest
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
            } else if let Some(rest) = part.strip_prefix("w=") {
                layout.widths = rest
                    .split(',')
                    .filter_map(|item| {
                        let (k, v) = item.split_once(':')?;
                        let px = v.parse::<f64>().ok()?;
                        if k.is_empty() || !px.is_finite() || px <= 0.0 {
                            return None;
                        }
                        Some((k.to_string(), px))
                    })
                    .collect();
            }
        }
        layout
    }
}

/// Read persisted layout from `window.localStorage` on WASM.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub fn load_layout(key: &str) -> Option<GridLayout> {
    let raw = web_sys::window()?
        .local_storage()
        .ok()??
        .get_item(&format!("dx-grid:{key}"))
        .ok()??;
    Some(GridLayout::decode(&raw))
}

/// No-op layout loader on non-WASM targets.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub fn load_layout(_key: &str) -> Option<GridLayout> {
    None
}

/// Persist layout to `window.localStorage` on WASM.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub fn save_layout(key: &str, layout: &GridLayout) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(&format!("dx-grid:{key}"), &layout.encode());
    }
}

/// No-op layout saver on non-WASM targets.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub fn save_layout(_key: &str, _layout: &GridLayout) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_round_trips_through_encode_decode() {
        let layout = GridLayout {
            hidden: vec!["email".into(), "notes".into()],
            pinned: vec!["name".into()],
            widths: vec![("name".into(), 220.0), ("score".into(), 96.5)],
        };
        let encoded = layout.encode();
        let decoded = GridLayout::decode(&encoded);
        assert_eq!(decoded, layout);
    }
}
