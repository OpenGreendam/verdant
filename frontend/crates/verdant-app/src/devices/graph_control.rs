//! Typed interactive points & shared canvas frame for built-in device curves.

#[cfg(test)]
#[path = "graph_control_tests.rs"]
mod tests;

use super::*;
use std::cell::Cell;
use gpui::{App, Entity, EntityId, WeakEntity};

use crate::editor::ActiveInteraction;
use crate::ui::gesture_surface::{Input as SurfaceInput, surface};
use crate::ui::graph_point::{
    GraphAxis, GraphPointEvent, GraphPointProjection, GraphPointProps,
    graph_point,
};
use crate::ui::UiAuthority;

#[derive(Clone)]
struct PointTarget {
    editor: WeakEntity<Editor>,
    target: Target,
    scope: DeviceScope,
    point: Handle,
    basis: Option<DeviceBasis>,
    plot: Rc<Cell<Plot>>,
    surface: crate::host_pointer::SurfaceToken,
    menu: Option<HandleMenu>,
    index: usize,
}

impl PointTarget {
    fn authority(&self) -> UiAuthority {
        match &self.basis {
            Some(basis) => UiAuthority::new(
                basis.project.clone(),
                basis.generation,
                format!(
                    "{}:{:?}:{:?}:{:?}",
                    basis.revision, self.point.control, self.point.x, self.point.y
                ),
            ),
            None => UiAuthority::default(),
        }
    }

    fn current(&self, ed: &Editor, cx: &App) -> bool {
        if self
            .editor
            .upgrade()
            .is_none_or(|editor| crate::ui::gesture_surface::has_contact(editor.entity_id(), cx))
        {
            return false;
        }
        self.surface.is_live()
            && self.scope.allows(&self.target.track, ed)
            && self.basis.is_some()
            && self.target.basis(ed) == self.basis
            && device_input_available(ed)
            && ed.interaction.device_drag().is_none_or(|drag| self.owns(drag))
    }

    fn owns(&self, drag: &DeviceDrag) -> bool {
        drag.key == self.target.key
            && drag.track == self.target.track
            && drag.slot == self.target.slot
            && drag.scope == self.scope
            && drag.control == self.point.control
            && drag.surface.same(&self.surface)
            && Some(&drag.basis) == self.basis.as_ref()
    }

    fn clear_preview(&self, ed: &mut Editor, cx: &mut gpui::Context<Editor>) {
        if ed.interaction.device_drag().is_some_and(|drag| self.owns(drag)) {
            let _ = ed.interaction.take_device_drag();
            cx.notify();
        }
    }

    fn values(&self, x: f64, y: f64) -> Option<Vec<(String, f64)>> {
        if !x.is_finite() || !y.is_finite() || !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y)
        {
            return None;
        }
        let params = &self.basis.as_ref()?.params;
        let mut values = Vec::new();
        for (coordinate, axis) in [(x, &self.point.x), (y, &self.point.y)] {
            if let Some((id, axis)) = axis {
                let desc = param(params, id)?;
                values.push((id.clone(), bounded_graph_value(desc, *axis, coordinate)));
            }
        }
        values.extend(self.point.also.iter().cloned());
        values.iter().all(|(_, value)| value.is_finite()).then_some(values)
    }
}

#[derive(Clone)]
pub(super) struct Retirement {
    window: gpui::AnyWindowHandle,
    contact: Option<std::rc::Weak<crate::ui::knob::Contact>>,
}

impl Retirement {
    pub(super) fn window(&self) -> gpui::AnyWindowHandle {
        self.window
    }

    pub(super) fn cancel(&self, _cx: &mut App) {
        let Some(contact) = self.contact.as_ref().and_then(std::rc::Weak::upgrade) else {
            return;
        };
        if let Some(lease) = contact.lease.borrow().as_ref().and_then(std::rc::Weak::upgrade) {
            lease.cancel_detached();
        }
        contact.input.set(None);
    }
}

fn active_drag_editor(target: &PointTarget, _cx: &App) -> Option<EntityId> {
    target.editor.upgrade().map(|e| e.entity_id())
}

#[derive(IntoElement)]
struct Point {
    target: PointTarget,
    theme: Theme,
}

impl RenderOnce for Point {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.target.scope = DeviceScope::for_window(window);
        let editor = self.target.editor.upgrade();
        if let Some(editor) = editor.as_ref() {
            self.target.basis = self.target.target.basis(editor.read(cx));
        }
        let disabled = editor
            .as_ref()
            .is_none_or(|editor| !self.target.current(editor.read(cx), cx));
        let params = self
            .target
            .basis
            .as_ref()
            .map(|basis| basis.params.as_slice())
            .unwrap_or(&[]);
        let axis_props = |value: &Option<(String, Axis)>, fallback: f64| {
            value
                .as_ref()
                .and_then(|(id, axis)| {
                    param(params, id).map(|desc| {
                        (
                            axis.norm(desc.value),
                            axis.norm(desc.min).min(axis.norm(desc.max)),
                            axis.norm(desc.min).max(axis.norm(desc.max)),
                            desc.name.clone(),
                        )
                    })
                })
                .unwrap_or((fallback, 0.0, 1.0, String::new()))
        };
        let x = axis_props(&self.target.point.x, self.target.point.at.0);
        let y = axis_props(&self.target.point.y, self.target.point.at.1);
        let name = if matches!(self.target.point.control, Control::Band(_)) {
            format!("频段 {}", self.target.point.label)
        } else if !self.target.point.label.is_empty() {
            self.target.point.label.clone()
        } else {
            [x.3.as_str(), y.3.as_str()]
                .into_iter()
                .filter(|name| !name.is_empty())
                .collect::<Vec<_>>()
                .join(" / ")
        };
        let plot = self.target.plot.get();
        let props = GraphPointProps {
            x: x.0,
            y: y.0,
            min_x: x.1,
            max_x: x.2,
            min_y: y.1,
            max_y: y.2,
            has_x: self.target.point.x.is_some(),
            has_y: self.target.point.y.is_some(),
            label: name.into(),
            x_label: x.3.into(),
            y_label: y.3.into(),
            travel_x: plot.inner_w().max(1.0),
            travel_y: plot.inner_h().max(1.0),
            disabled,
            authority: self.target.authority(),
        };

        let key_id = SharedString::from(format!(
            "ui-graph-{:?}-{}-{:?}",
            active_drag_editor(&self.target, cx),
            self.target.target.key.0,
            self.target.point.control
        ));
        let guard_target = self.target.clone();
        let guard = move |cx: &App| {
            guard_target.editor.upgrade().is_some_and(|entity| {
                let ed = entity.read(cx);
                guard_target.current(ed, cx)
                    && may_begin_device_input(ed)
                    && !crate::ui::gesture_surface::has_contact(entity.entity_id(), cx)
            })
        };
        let th = self.theme;
        let draw = move |proj: &GraphPointProjection| {
            div()
                .size_full()
                .rounded_full()
                .when(proj.focus_visible, |el| {
                    el.border_2().border_color(th.accent)
                })
                .into_any_element()
        };

        let event_target = self.target.clone();
        let expected_auth = props.authority.clone();
        let win_handle = window.window_handle();
        let on_event = move |event: GraphPointEvent, window: &mut Window, cx: &mut App| {
            let target = &event_target;
            match event {
                GraphPointEvent::Selected { authority } if authority == expected_auth => {
                    let _ = target.editor.update(cx, |ed, cx| {
                        if !target.current(ed, cx) {
                            target.clear_preview(ed, cx);
                            return;
                        }
                        if let Control::Band(index) = target.point.control {
                            select_band(ed, target.target.key, index);
                        }
                        let initial = target
                            .values(target.point.at.0, target.point.at.1)
                            .unwrap_or_default();
                        if let Some(basis) = target.basis.clone() {
                            ed.interaction = ActiveInteraction::DeviceDrag(DeviceDrag {
                                track: target.target.track.clone(),
                                slot: target.target.slot,
                                key: target.target.key,
                                control: target.point.control.clone(),
                                phase: GesturePhase::Armed,
                                surface: target.surface.clone(),
                                basis,
                                scope: target.scope,
                                preview: initial,
                                source: Some(Retirement {
                                    window: win_handle,
                                    contact: ed
                                        .active_control_contact()
                                        .map(|c| std::rc::Rc::downgrade(&c)),
                                }),
                            });
                        }
                        cx.notify();
                    });
                }
                GraphPointEvent::ValuePreview { x, y, authority } if authority == expected_auth => {
                    let Some(values) = target.values(x, y) else {
                        return;
                    };
                    let _ = target.editor.update(cx, |ed, cx| {
                        if !target.current(ed, cx) {
                            target.clear_preview(ed, cx);
                            return;
                        }
                        if let Some(drag) = ed
                            .interaction
                            .device_drag_mut()
                            .filter(|drag| target.owns(drag))
                        {
                            drag.phase = GesturePhase::Dragging;
                            drag.preview = values;
                            cx.notify();
                        }
                    });
                }
                GraphPointEvent::ValueCommit {
                    x,
                    y,
                    reset,
                    authority,
                } if authority == expected_auth => {
                    let values = if reset {
                        Some(target.point.defaults.clone())
                    } else {
                        target.values(x, y)
                    };
                    let Some(values) = values else {
                        return;
                    };
                    let _ = target.editor.update(cx, |ed, cx| {
                        if !target.current(ed, cx) {
                            target.clear_preview(ed, cx);
                            return;
                        }
                        let _ = ed.interaction.take_device_drag();
                        if let Control::Band(index) = target.point.control {
                            select_band(ed, target.target.key, index);
                        }
                        write_if_current(ed, &target.target, values, cx);
                        cx.notify();
                    });
                }
                GraphPointEvent::InteractionCancel { authority } if authority == expected_auth => {
                    let _ = target.editor.update(cx, |ed, cx| target.clear_preview(ed, cx));
                }
                GraphPointEvent::ContextMenu { authority } if authority == expected_auth => {
                    let Some(menu) = target.menu.clone() else {
                        return;
                    };
                    let pos = window.mouse_position();
                    let _ = target.editor.update(cx, |ed, cx| {
                        if target.current(ed, cx) {
                            if let Control::Band(index) = target.point.control {
                                select_band(ed, target.target.key, index);
                            }
                            let items = menu(ed, target.index);
                            ed.show_menu(pos, items, window, cx);
                        }
                    });
                }
                GraphPointEvent::ExactEntry { axis, authority } if authority == expected_auth => {
                    let spec_axis = match axis {
                        GraphAxis::X => &target.point.x,
                        GraphAxis::Y => &target.point.y,
                    };
                    if let Some((id, _)) = spec_axis
                        && let Some(editor) = target.editor.upgrade()
                        && target.current(editor.read(cx), cx)
                        && let Some(desc) = target
                            .basis
                            .as_ref()
                            .and_then(|basis| param(&basis.params, id))
                            .cloned()
                    {
                        if let Control::Band(index) = target.point.control {
                            editor.update(cx, |ed, cx| {
                                select_band(ed, target.target.key, index);
                                cx.notify();
                            });
                        }
                        open_parameter_value(
                            &editor,
                            target.target.track.clone(),
                            target.target.slot,
                            target.target.key,
                            desc,
                            cx,
                        );
                    }
                }
                _ => {}
            }
        };

        graph_point(key_id, props, guard, draw, on_event)
            .editor(self.target.editor.clone())
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn graph(
    editor: Entity<Editor>,
    target: Target,
    params: Vec<ParamDesc>,
    name: &str,
    label: &str,
    th: Theme,
    painter: Painter,
    handles: Vec<Handle>,
    menu: Option<HandleMenu>,
    double: Option<DoubleClick>,
) -> gpui::Stateful<gpui::Div> {
    let name = name.to_string();
    let label = label.to_string();
    let draw_editor = editor.clone();
    let source_key = format!("device-graph-{}-{name}", target.key.0);
    div()
        .id(SharedString::from(format!("{name}-{}", target.slot)))
        .rounded(gpui::rems(10.0 / 16.0))
        .bg(th.view)
        .border_1()
        .border_color(th.shade)
        .overflow_hidden()
        .child(surface(
            editor,
            source_key,
            label,
            0.0,
            move |input| {
                Frame {
                    editor: draw_editor.clone(),
                    target: target.clone(),
                    params: params.clone(),
                    name: name.clone(),
                    theme: th,
                    painter: painter.clone(),
                    handles: handles.clone(),
                    menu: menu.clone(),
                    double: double.clone(),
                    input,
                }
                .into_any_element()
            },
            |_, _, _| {},
        ))
}

#[derive(IntoElement)]
struct Frame {
    editor: Entity<Editor>,
    target: Target,
    params: Vec<ParamDesc>,
    name: String,
    theme: Theme,
    painter: Painter,
    handles: Vec<Handle>,
    menu: Option<HandleMenu>,
    double: Option<DoubleClick>,
    input: SurfaceInput,
}

impl RenderOnce for Frame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let weak = self.editor.downgrade();
        let surface_key = SharedString::from(format!(
            "device-graph-{:?}-{:?}-{}-{}-{}",
            self.editor.entity_id(),
            self.target.track,
            self.target.slot,
            self.target.key.0,
            self.name
        ));
        let surface = crate::host_pointer::track_surface(surface_key.clone(), window, cx, move |surface, cx| {
            let _ = weak.update(cx, |ed, cx| {
                if ed
                    .interaction
                    .device_drag()
                    .is_some_and(|drag| drag.surface.same(&surface))
                {
                    ed.cancel_device_drag(cx);
                }
            });
        });
        let plot_key = gpui::SharedString::from(format!("graph-plot-{surface_key}"));
        let plot_entity = window.use_keyed_state(plot_key, cx, |_, _| {
            Rc::new(Cell::new(Plot {
                o: gpui::point(px(0.0), px(0.0)),
                w: 1.0,
                h: 1.0,
            }))
        });
        let plot = plot_entity.read(cx).clone();
        let input_basis = self.target.basis(self.editor.read(cx));
        let points: Vec<_> = self
            .handles
            .iter()
            .enumerate()
            .map(|(index, handle)| {
                let target = PointTarget {
                    editor: self.editor.downgrade(),
                    target: self.target.clone(),
                    scope: DeviceScope::for_window(window),
                    point: handle.clone(),
                    basis: None,
                    plot: plot.clone(),
                    surface: surface.clone(),
                    menu: self.menu.clone(),
                    index,
                };
                div()
                    .absolute()
                    .left(gpui::relative(handle.at.0 as f32))
                    .top(gpui::relative((1.0 - handle.at.1) as f32))
                    .ml(px((GRAPH_PAD * (1.0 - 2.0 * handle.at.0) - 13.0) as f32))
                    .mt(px((GRAPH_PAD * (2.0 * handle.at.1 - 1.0) - 13.0) as f32))
                    .size(px(26.0))
                    .child(Point {
                        target,
                        theme: self.theme,
                    })
            })
            .collect();
        div()
            .relative()
            .size_full()
            .child(paint_surface(
                self.editor,
                self.target,
                self.params,
                self.theme,
                self.painter,
                self.handles,
                self.double,
                self.input,
                plot,
                input_basis,
                surface,
            ))
            .children(points)
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_surface(
    editor: Entity<Editor>,
    target: Target,
    params: Vec<ParamDesc>,
    th: Theme,
    painter: Painter,
    handles: Vec<Handle>,
    double: Option<DoubleClick>,
    input: SurfaceInput,
    plot_cell: Rc<Cell<Plot>>,
    basis: Option<DeviceBasis>,
    surface: crate::host_pointer::SurfaceToken,
) -> impl IntoElement {
    let key = target.key;
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, cx| {
            let plot = Plot {
                o: bounds.origin,
                w: f64::from(bounds.size.width),
                h: f64::from(bounds.size.height),
            };
            plot_cell.set(plot);
            let mut texts = Texts::new();
            painter(window, plot, &params, &mut texts);
            let points: Rc<Vec<(f64, f64)>> = Rc::new(
                handles
                    .iter()
                    .map(|h| (plot.x(h.at.0), plot.y(h.at.1)))
                    .collect(),
            );
            let mouse = window.mouse_position();
            let near_points = points.clone();
            let near = move |pos: gpui::Point<Pixels>| -> Option<usize> {
                let points = &near_points;
                let (x, y) = (f64::from(pos.x - plot.o.x), f64::from(pos.y - plot.o.y));
                points
                    .iter()
                    .enumerate()
                    .map(|(i, &(hx, hy))| (i, (hx - x).hypot(hy - y)))
                    .filter(|(_, d)| *d <= 13.0)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(i, _)| i)
            };
            let hovered = bounds.contains(&mouse).then(|| near(mouse)).flatten();
            let dragging = editor
                .read(cx)
                .interaction
                .device_drag()
                .filter(|d| d.key == key)
                .map(|d| d.control.clone());
            for (i, (h, &(x, y))) in handles.iter().zip(points.iter()).enumerate() {
                let active = dragging.as_ref() == Some(&h.control);
                let r = if active {
                    9.0
                } else if hovered == Some(i) || h.selected {
                    8.0
                } else {
                    6.5
                };
                if active || hovered == Some(i) {
                    let halo = r + 6.0;
                    window.paint_quad(quad(
                        b(x - halo, y - halo, halo * 2.0, halo * 2.0, plot.o),
                        px(halo as f32),
                        with_alpha(h.color, 0.22),
                        px(0.0),
                        h.color,
                        gpui::BorderStyle::Solid,
                    ));
                }
                if h.selected {
                    window.paint_quad(quad(
                        b(x - r - 2.0, y - r - 2.0, (r + 2.0) * 2.0, (r + 2.0) * 2.0, plot.o),
                        px((r + 2.0) as f32),
                        gpui::rgb(0xffffff),
                        px(0.0),
                        gpui::rgb(0xffffff),
                        gpui::BorderStyle::Solid,
                    ));
                }
                if h.hollow {
                    window.paint_quad(quad(
                        b(x - r, y - r, r * 2.0, r * 2.0, plot.o),
                        px(r as f32),
                        th.view,
                        px(2.0),
                        with_alpha(h.color, 0.8),
                        gpui::BorderStyle::Solid,
                    ));
                } else {
                    window.paint_quad(quad(
                        b(x - r, y - r, r * 2.0, r * 2.0, plot.o),
                        px(r as f32),
                        h.color,
                        px(0.0),
                        h.color,
                        gpui::BorderStyle::Solid,
                    ));
                }
                if !h.label.is_empty() {
                    let ink = if h.hollow {
                        th.text_secondary
                    } else {
                        gpui::rgb(0x000000)
                    };
                    texts.push((
                        h.label.clone(),
                        p(x - 3.2 * h.label.chars().count() as f64, y - 7.5, plot.o),
                        10.0,
                        ink,
                    ));
                }
            }
            let text_scale = f32::from(window.rem_size()) / 16.0;
            for text in &mut texts {
                text.2 *= text_scale;
            }
            flush_texts(window, cx, bounds, texts);
            if hovered.is_some() || dragging.is_some() {
                window.set_cursor_style(gpui::CursorStyle::PointingHand, &hitbox);
            }

            let hb = hitbox.clone();
            let near_move = near.clone();
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, _| {
                if phase.bubble() && hb.is_hovered(window).then(|| near_move(ev.position)).flatten() != hovered {
                    window.refresh();
                }
            });
            let editor = editor.clone();
            let target = target.clone();
            let input = input.clone();
            let double = double.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if !phase.bubble()
                    || event.button != MouseButton::Left
                    || !hitbox.is_hovered(window)
                    || near(event.position).is_some()
                {
                    return;
                }
                let Some(double) = double.as_ref() else {
                    return;
                };
                let Some(basis) = basis.as_ref() else {
                    return;
                };
                let available = {
                    let ed = editor.read(cx);
                    surface.is_live()
                        && DeviceScope::for_window(window).allows(&target.track, ed)
                        && may_begin_device_input(ed)
                        && target.basis(ed).as_ref() == Some(basis)
                };
                if !available || !input.double_activate(event.click_count, window, cx) {
                    return;
                }
                let (x, y) = (
                    f64::from(event.position.x - plot.o.x),
                    f64::from(event.position.y - plot.o.y),
                );
                let normalized = (
                    ((x - GRAPH_PAD) / plot.inner_w()).clamp(0.0, 1.0),
                    ((plot.h - GRAPH_PAD - y) / plot.inner_h()).clamp(0.0, 1.0),
                );
                editor.update(cx, |ed, cx| {
                    if !surface.is_live()
                        || !DeviceScope::for_window(window).allows(&target.track, ed)
                        || !may_begin_device_input(ed)
                        || target.basis(ed).as_ref() != Some(basis)
                    {
                        return;
                    }
                    if let Some((writes, selected)) = double(normalized) {
                        if let Some(index) = selected {
                            select_band(ed, target.key, index);
                        }
                        write_if_current(ed, &target, writes, cx);
                    } else {
                        ed.notice("所有频段都已在使用；右键频段可关闭它");
                        cx.notify();
                    }
                });
                cx.stop_propagation();
            });
        },
    )
    .size_full()
}
