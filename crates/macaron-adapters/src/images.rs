use image::{ImageError, ImageFormat, ImageReader, Limits};
use macaron_core::assets::{Gap, Images};
use std::io::Cursor;
pub struct Codec;
impl Images for Codec {
    fn check(&self, bytes: &[u8], mime: Option<&str>) -> Result<&'static str, Gap> {
        let format = image::guess_format(bytes).map_err(|_| Gap::Unsupported)?;
        if !matches!(
            format,
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP
        ) {
            return Err(Gap::Unsupported);
        }
        if mime.is_some_and(|m| !m.eq_ignore_ascii_case(format.to_mime_type())) {
            return Err(Gap::Corrupt);
        }
        let mut limits = Limits::default();
        limits.max_image_width = Some(4096);
        limits.max_image_height = Some(4096);
        limits.max_alloc = Some(64 * 1024 * 1024);
        let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
        reader.limits(limits);
        reader.decode().map_err(|e| match e {
            ImageError::Limits(_) => Gap::TooLarge,
            ImageError::Unsupported(_) => Gap::Unsupported,
            _ => Gap::Corrupt,
        })?;
        Ok(format.to_mime_type())
    }
    fn marker(&self) -> Result<Vec<u8>, Gap> {
        let mut png = image::GrayImage::from_pixel(52, 28, image::Luma([255]));
        for (i, rows) in [[5, 5, 7, 1, 1], [7, 5, 5, 5, 7], [5, 5, 7, 1, 1]]
            .iter()
            .enumerate()
        {
            for (y, row) in rows.iter().enumerate() {
                for x in 0..3 {
                    if row & (4 >> x) != 0 {
                        for dy in 0..4 {
                            for dx in 0..4 {
                                png.put_pixel(
                                    4 + i as u32 * 16 + x * 4 + dx,
                                    4 + y as u32 * 4 + dy,
                                    image::Luma([0]),
                                );
                            }
                        }
                    }
                }
            }
        }
        let mut buf = Cursor::new(Vec::new());
        png.write_to(&mut buf, image::ImageFormat::Png)
            .map_err(|_| Gap::Corrupt)?;
        Ok(buf.into_inner())
    }
}
