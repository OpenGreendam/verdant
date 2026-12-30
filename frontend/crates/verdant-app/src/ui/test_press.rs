//! Finds the mounted controls by name, for tests that press them where they are drawn.

use std::{collections::HashMap, rc::Rc};

use gpui::{App, Bounds, ElementId, Pixels, Role, SharedString, Window, WindowId};

pub(crate) type Focus = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a control says about itself.
#[derive(Clone)]
pub(crate) struct Facts {
    pub label: SharedString,
    pub role: Role,
    pub selected: Option<bool>,
    pub disabled: bool,
}

struct Mounted {
    facts: Facts,
    bounds: Bounds<Pixels>,
    focus: Option<Focus>,
}

#[derive(Default)]
struct Registry(HashMap<(WindowId, ElementId), Mounted>);

impl gpui::Global for Registry {}

pub(crate) fn register(id: &ElementId, facts: Facts, focus: Option<Focus>, window: &Window, cx: &mut App) {
    let key = (window.window_handle().window_id(), id.clone());
    let mounted = &mut cx.default_global::<Registry>().0;
    let bounds = mounted.get(&key).map(|control| control.bounds).unwrap_or_default();
    mounted.insert(key, Mounted { facts, bounds, focus });
}

pub(crate) fn place(window: WindowId, id: &ElementId, bounds: Bounds<Pixels>, cx: &mut App) {
    if let Some(control) = cx.default_global::<Registry>().0.get_mut(&(window, id.clone())) {
        control.bounds = bounds;
    }
}

fn mounted<'a>(window: &Window, cx: &'a App, named: impl Fn(&str) -> bool) -> impl Iterator<Item = &'a Mounted> {
    let window = window.window_handle().window_id();
    cx.try_global::<Registry>()
        .into_iter()
        .flat_map(|registry| &registry.0)
        .filter(move |((id, _), control)| *id == window && named(&control.facts.label))
        .map(|(_, control)| control)
}

pub(crate) fn bounds(window: &Window, label: &str, cx: &App) -> Option<Bounds<Pixels>> {
    mounted(window, cx, |name| name == label).next().map(|control| control.bounds)
}

pub(crate) fn all_bounds(window: &Window, label: &str, cx: &App) -> Vec<Bounds<Pixels>> {
    mounted(window, cx, |name| name == label).map(|control| control.bounds).collect()
}

pub(crate) fn bounds_containing(window: &Window, part: &str, cx: &App) -> Option<Bounds<Pixels>> {
    mounted(window, cx, |name| name.contains(part)).next().map(|control| control.bounds)
}

pub(crate) fn facts(window: &Window, label: &str, cx: &App) -> Option<Facts> {
    mounted(window, cx, |name| name == label).next().map(|control| control.facts.clone())
}

pub(crate) fn focus(window: &mut Window, label: &str, cx: &mut App) -> bool {
    let focus = mounted(window, cx, |name| name == label).find_map(|control| control.focus.clone());
    if let Some(focus) = &focus {
        focus(window, cx);
    }
    focus.is_some()
}
