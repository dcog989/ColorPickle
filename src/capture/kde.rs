use std::collections::HashMap;
use std::io::{PipeReader, Read};

use image::RgbaImage;
use zbus::{Connection, DynamicTuple, Fd, OwnedVariant, Proxy};

use crate::capture::x11;
use crate::capture::{
    CaptureError, CaptureResult, OutputInfo, PixelOrder, Point, compact_and_swizzle,
};

const SERVICE: &str = "org.kde.KWin.ScreenShot2";
const PATH: &str = "/org/kde/KWin/ScreenShot2";
const INTERFACE: &str = "org.kde.KWin.ScreenShot2";
const METHOD_SCREEN: &str = "CaptureScreen";
const METHOD_ACTIVE_SCREEN: &str = "CaptureActiveScreen";

const OPTION_NATIVE_RESOLUTION: &str = "native-resolution";
const KEY_WIDTH: &str = "width";
const KEY_HEIGHT: &str = "height";
const KEY_STRIDE: &str = "stride";
const KEY_FORMAT: &str = "format";
const KEY_SCREEN: &str = "screen";

const FORMAT_RGB32: u32 = 4;
const FORMAT_ARGB32: u32 = 5;
const FORMAT_ARGB32_PREMULTIPLIED: u32 = 6;
const FORMAT_RGBX8888: u32 = 16;
const FORMAT_RGBA8888: u32 = 17;
const FORMAT_RGBA8888_PREMULTIPLIED: u32 = 18;

pub fn capture(cursor: Option<Point>) -> CaptureResult<(RgbaImage, OutputInfo)> {
    let monitor = cursor.and_then(x11::monitor_bounds);
    zbus::block_on(capture_async(monitor.map(|bounds| bounds.output)))
}

async fn capture_async(monitor: Option<OutputInfo>) -> CaptureResult<(RgbaImage, OutputInfo)> {
    tracing::debug!("kwin: connecting to ScreenShot2");
    let connection = Connection::session().await?;
    let proxy = Proxy::new(&connection, SERVICE, PATH, INTERFACE).await?;

    // `CaptureActiveScreen` follows KWin's active output, which changes with the
    // focused window as well as the pointer. Name the monitor the pointer is on
    // instead: `CaptureArea` would need coordinates in KWin's logical layout,
    // while XWayland reports the physical one, so a scaled setup would capture
    // the wrong rectangle at the wrong size.
    if let Some(output) = &monitor
        && let Some(name) = &output.name
    {
        match request_screen(&proxy, name).await {
            Ok(image) => return Ok((image, output.clone())),
            Err(error) => {
                tracing::debug!(
                    ?error,
                    "kwin: CaptureScreen failed; trying the active screen"
                )
            }
        }
    }

    let (image, name) = request_active_screen(&proxy).await?;
    Ok((
        image,
        OutputInfo {
            name,
            ..OutputInfo::default()
        },
    ))
}

async fn request_screen(proxy: &Proxy<'_>, name: &str) -> CaptureResult<RgbaImage> {
    let (mut reader, writer) = std::io::pipe()?;
    let body = DynamicTuple((name.to_owned(), options(), Fd::from(&writer)));
    let reply: HashMap<String, OwnedVariant> = proxy.call(METHOD_SCREEN, &body).await?;
    drop(body);
    drop(writer);
    read_capture(&mut reader, &reply)
}

async fn request_active_screen(proxy: &Proxy<'_>) -> CaptureResult<(RgbaImage, Option<String>)> {
    let (mut reader, writer) = std::io::pipe()?;
    let body = DynamicTuple((options(), Fd::from(&writer)));
    let reply: HashMap<String, OwnedVariant> = proxy.call(METHOD_ACTIVE_SCREEN, &body).await?;
    drop(body);
    drop(writer);
    let name = get_string(&reply, KEY_SCREEN);
    Ok((read_capture(&mut reader, &reply)?, name))
}

fn options() -> HashMap<String, OwnedVariant> {
    let mut options: HashMap<String, OwnedVariant> = HashMap::new();
    options.insert(
        OPTION_NATIVE_RESOLUTION.to_owned(),
        OwnedVariant::from(true),
    );
    options
}

fn read_capture(
    reader: &mut PipeReader,
    reply: &HashMap<String, OwnedVariant>,
) -> CaptureResult<RgbaImage> {
    let width = get_u32(reply, KEY_WIDTH)?;
    let height = get_u32(reply, KEY_HEIGHT)?;
    let stride = get_u32(reply, KEY_STRIDE)?;
    let format = get_u32(reply, KEY_FORMAT)?;

    tracing::debug!(width, height, stride, format, "kwin: captured a frame");
    let byte_len = stride as usize * height as usize;
    tracing::debug!(byte_len, "kwin: reading pixels from pipe");
    let mut buffer = vec![0u8; byte_len];
    reader.read_exact(&mut buffer)?;
    tracing::debug!("kwin: pixel read complete");

    repack(buffer, width, height, stride, format)
}

fn get_u32(map: &HashMap<String, OwnedVariant>, key: &str) -> CaptureResult<u32> {
    map.get(key)
        .and_then(|value| value.downcast_ref::<u32>().ok())
        .ok_or_else(|| CaptureError::MalformedReply(key.to_owned()))
}

fn get_string(map: &HashMap<String, OwnedVariant>, key: &str) -> Option<String> {
    map.get(key).and_then(|value| value.downcast_ref().ok())
}

fn pixel_order(format: u32) -> CaptureResult<PixelOrder> {
    match format {
        FORMAT_RGBX8888 | FORMAT_RGBA8888 | FORMAT_RGBA8888_PREMULTIPLIED => Ok(PixelOrder::Rgba),
        FORMAT_RGB32 | FORMAT_ARGB32 | FORMAT_ARGB32_PREMULTIPLIED => Ok(PixelOrder::Bgra),
        other => Err(CaptureError::UnsupportedFormat(other)),
    }
}

fn repack(
    buffer: Vec<u8>,
    width: u32,
    height: u32,
    stride: u32,
    format: u32,
) -> CaptureResult<RgbaImage> {
    let order = pixel_order(format)?;
    compact_and_swizzle(buffer, width, height, stride as usize, order)
        .ok_or_else(|| CaptureError::MalformedReply("image size".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::repack;
    use image::Rgba;

    #[test]
    fn repacks_rgba_rows_with_stride_padding() {
        let buffer = vec![
            10, 20, 30, 255, 40, 50, 60, 255, 0, 0, 0, 0, // 2 px + 4 pad
        ];
        let image = repack(buffer, 2, 1, 12, 16).unwrap();
        assert_eq!(image.get_pixel(0, 0), &Rgba([10, 20, 30, 255]));
        assert_eq!(image.get_pixel(1, 0), &Rgba([40, 50, 60, 255]));
    }

    #[test]
    fn repacks_bgra_pixels() {
        let buffer = vec![30, 20, 10, 255];
        let image = repack(buffer, 1, 1, 4, 6).unwrap();
        assert_eq!(image.get_pixel(0, 0), &Rgba([10, 20, 30, 255]));
    }

    #[test]
    fn rejects_unknown_format() {
        assert!(repack(vec![0, 0, 0, 0], 1, 1, 4, 99).is_err());
    }
}
