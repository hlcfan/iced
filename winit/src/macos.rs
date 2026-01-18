use crate::core::Point;
use winit::window::Window;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// Positions the traffic light buttons (close, minimize, zoom) with a given offset.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub fn position_traffic_lights(window: &Window, offset: Point) {
    use cocoa::appkit::{NSView, NSWindow, NSWindowButton};
    use cocoa::foundation::{NSPoint, NSRect};
    use cocoa::base::id;
    use objc::{msg_send, sel, sel_impl};

    let handle = window.window_handle().expect("Get window handle");
    let ns_window: id = match handle.as_raw() {
                RawWindowHandle::AppKit(handle) => unsafe {
                    let ns_view = handle.ns_view.as_ptr() as id;
                    msg_send![ns_view, window]
                },
                _ => return,
            };

    unsafe {
        let close = ns_window.standardWindowButton_(NSWindowButton::NSWindowCloseButton);
        let miniaturize = ns_window.standardWindowButton_(NSWindowButton::NSWindowMiniaturizeButton);
        let zoom = ns_window.standardWindowButton_(NSWindowButton::NSWindowZoomButton);

        let title_bar_container_view = close.superview().superview();

        let close_rect: NSRect = msg_send![close, frame];
        let button_height = close_rect.size.height;
        let title_bar_frame_height = button_height + offset.y as f64;

        let mut title_bar_rect = NSView::frame(title_bar_container_view);
        title_bar_rect.size.height = title_bar_frame_height;
        title_bar_rect.origin.y = NSView::frame(ns_window).size.height - title_bar_frame_height;
        let _: () = msg_send![title_bar_container_view, setFrame: title_bar_rect];

        let window_buttons = vec![close, miniaturize, zoom];
        let space_between = NSView::frame(miniaturize).origin.x - NSView::frame(close).origin.x;

        for (i, button) in window_buttons.into_iter().enumerate() {
            let mut rect: NSRect = NSView::frame(button);
            rect.origin.x = offset.x as f64 + (i as f64 * space_between);
            rect.origin.y = (title_bar_frame_height - rect.size.height) / 2.0 - NSView::frame(close.superview()).origin.y;
            button.setFrameOrigin(rect.origin);
        }

        // Fix content view frame if fullsize content view is enabled
        let style_mask: usize = msg_send![ns_window, styleMask];
        let full_size_content_view_mask = 1 << 15; // NSWindowStyleMaskFullSizeContentView

        if (style_mask & full_size_content_view_mask) != 0 {
            let content_view: id = ns_window.contentView();
            let window_frame = NSView::frame(ns_window);
            let new_content_frame = NSRect::new(NSPoint::new(0.0, 0.0), window_frame.size);
            let _: () = msg_send![content_view, setFrame: new_content_frame];
        }
    }
}
