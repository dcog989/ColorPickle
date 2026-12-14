use image::RgbaImage;
use x11rb::connection::Connection;
use x11rb::image::{Image, PixelLayout};
use x11rb::protocol::randr;
use x11rb::protocol::xproto::{self, Window};

use crate::capture::{CaptureError, CaptureResult, OutputInfo, Point};

const BYTES_PER_PIXEL: usize = 4;
const OPAQUE: u8 = 255;

pub fn pointer_position() -> Option<Point> {
    let (connection, screen) = x11rb::connect(None).ok()?;
    let root = connection.setup().roots.get(screen)?.root;
    let reply = xproto::query_pointer(&connection, root)
        .ok()?
        .reply()
        .ok()?;
    Some(Point {
        x: i32::from(reply.root_x),
        y: i32::from(reply.root_y),
    })
}

#[derive(Debug)]
pub struct MonitorBounds {
    pub rect: (i32, i32, u32, u32),
    pub desktop: (u32, u32),
    pub output: OutputInfo,
}

/// One active RandR monitor: its root-window rectangle and identity.
#[derive(Debug, Clone)]
pub struct Monitor {
    pub rect: (i32, i32, u32, u32),
    pub output: OutputInfo,
}

/// Every active monitor, or `None` when the server cannot be asked.
pub fn monitors() -> Option<Vec<Monitor>> {
    let (connection, screen_num) = x11rb::connect(None).ok()?;
    let screen = connection.setup().roots.get(screen_num)?;
    monitors_of(&connection, screen.root)
}

/// Monitor containing `point`, plus the whole-desktop size. Available on
/// Wayland through XWayland, whose layout mirrors the compositor's.
pub fn monitor_bounds(point: Point) -> Option<MonitorBounds> {
    let (connection, screen_num) = x11rb::connect(None).ok()?;
    let screen = connection.setup().roots.get(screen_num)?;
    let monitor = monitors_of(&connection, screen.root)?
        .into_iter()
        .find(|monitor| contains(monitor.rect, point))?;
    Some(MonitorBounds {
        rect: monitor.rect,
        desktop: (
            u32::from(screen.width_in_pixels),
            u32::from(screen.height_in_pixels),
        ),
        output: monitor.output,
    })
}

/// The monitor to capture: the one under `cursor`, else the only monitor there
/// is. `None` when several monitors exist and none contains the pointer.
fn select_monitor(monitors: &[Monitor], cursor: Option<Point>) -> Option<Monitor> {
    let found = cursor.and_then(|point| {
        monitors
            .iter()
            .find(|monitor| contains(monitor.rect, point))
    });
    match found {
        Some(monitor) => Some(monitor.clone()),
        None if monitors.len() == 1 => Some(monitors[0].clone()),
        None => None,
    }
}

fn contains(rect: (i32, i32, u32, u32), point: Point) -> bool {
    let (x, y, width, height) = rect;
    point.x >= x && point.x < x + width as i32 && point.y >= y && point.y < y + height as i32
}

pub fn capture(cursor: Option<Point>) -> CaptureResult<(RgbaImage, OutputInfo)> {
    let (connection, screen_num) = x11rb::connect(None)?;
    let screen = &connection.setup().roots[screen_num];
    let root = screen.root;
    let monitors = monitors_of(&connection, root);
    let monitor = match monitors.as_deref() {
        Some(monitors) => match select_monitor(monitors, cursor) {
            Some(monitor) => Some(monitor),
            None => return Err(CaptureError::UnknownMonitor),
        },
        // No layout to align with: a single-screen root is still the right frame.
        None => None,
    };
    let (x, y, width, height, output) = match monitor {
        // RandR reports the geometry as i16/u16, so widening it in `Monitor`
        // and narrowing it here is exact.
        Some(monitor) => (
            monitor.rect.0 as i16,
            monitor.rect.1 as i16,
            monitor.rect.2 as u16,
            monitor.rect.3 as u16,
            monitor.output,
        ),
        None => (
            0,
            0,
            screen.width_in_pixels,
            screen.height_in_pixels,
            OutputInfo::default(),
        ),
    };

    let (image, visual_id) = Image::get(&connection, root, x, y, width, height)?;
    let visual = screen
        .allowed_depths
        .iter()
        .flat_map(|depth| &depth.visuals)
        .find(|visual| visual.visual_id == visual_id)
        .ok_or(CaptureError::X11Visual(visual_id))?;
    let layout = PixelLayout::from_visual_type(*visual)?;

    let mut canvas = RgbaImage::new(u32::from(width), u32::from(height));
    let (pixels, _) = canvas.as_chunks_mut::<BYTES_PER_PIXEL>();
    for (row, pixel_y) in pixels.chunks_mut(usize::from(width)).zip(0..height) {
        for (pixel, pixel_x) in row.iter_mut().zip(0..width) {
            let (red, green, blue) = layout.decode(image.get_pixel(pixel_x, pixel_y));
            *pixel = [high_byte(red), high_byte(green), high_byte(blue), OPAQUE];
        }
    }

    Ok((canvas, output))
}

fn monitors_of(connection: &impl Connection, root: Window) -> Option<Vec<Monitor>> {
    let reply = randr::get_monitors(connection, root, true)
        .ok()?
        .reply()
        .ok()?;
    Some(
        reply
            .monitors
            .iter()
            .map(|monitor| Monitor {
                rect: (
                    i32::from(monitor.x),
                    i32::from(monitor.y),
                    u32::from(monitor.width),
                    u32::from(monitor.height),
                ),
                output: OutputInfo {
                    name: atom_name(connection, monitor.name),
                    position: Some((i32::from(monitor.x), i32::from(monitor.y))),
                },
            })
            .collect(),
    )
}

fn atom_name(connection: &impl Connection, atom: xproto::Atom) -> Option<String> {
    let reply = xproto::get_atom_name(connection, atom).ok()?.reply().ok()?;
    String::from_utf8(reply.name).ok()
}

fn high_byte(component: u16) -> u8 {
    (component >> 8) as u8
}
