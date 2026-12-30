//! Opening secondary windows. GPUI opens a window from a task, and dropping
//! that task cancels the request, so every window goes through here.

use gpui::{App, Entity, Render, WeakEntity, Window, WindowHandle, WindowOptions};

use crate::editor::Editor;

/// Opens a window and hands the result to `opened` once the window exists.
pub(crate) fn open<V: Render>(
    cx: &mut App,
    options: WindowOptions,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    opened: impl FnOnce(anyhow::Result<WindowHandle<V>>, &mut App) + 'static,
) {
    let window = cx.open_window(options, build);
    cx.spawn(async move |cx| {
        let result = window.await;
        cx.update(|cx| opened(result, cx));
    })
    .detach();
}

/// Opens a window that belongs to an editor. A failure becomes a notice there.
pub(crate) fn open_for<V: Render>(
    editor: WeakEntity<Editor>,
    name: &'static str,
    cx: &mut App,
    options: WindowOptions,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) {
    open(cx, options, build, move |result, cx| {
        if let Err(error) = result {
            let _ = editor.update(cx, |ed, cx| {
                ed.notice(format!("无法打开{name}：{error}"));
                cx.notify();
            });
        }
    });
}
