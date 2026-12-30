//! Crops of a captured BGRA window picture.

use crate::geometry::BgraView;
use gh_core::frame::{FrameBuf, PixelFormat, RectI32};

/// Copies `rect` of `src` into `dst` as BGR or opaque BGRA, reusing its buffer. Returns `false` and
/// leaves `dst` alone when the rectangle is empty or not fully inside the picture.
pub fn crop_into(src: &BgraView<'_>, rect: RectI32, format: PixelFormat, dst: &mut FrameBuf) -> bool {
    let (Ok(x), Ok(y), Ok(w), Ok(h)) = (
        usize::try_from(rect.x),
        usize::try_from(rect.y),
        usize::try_from(rect.width),
        usize::try_from(rect.height),
    ) else {
        return false;
    };
    if w == 0
        || h == 0
        || format == PixelFormat::Gray8
        || x + w > src.width
        || y + h > src.height
        || src.stride < src.width * 4
        || src.data.len() < (y + h - 1) * src.stride + (x + w) * 4
    {
        return false;
    }
    let ch = format.channels();
    dst.data.clear();
    dst.data.reserve(w * h * ch);
    for row in y..y + h {
        let line = &src.data[row * src.stride + x * 4..][..w * 4];
        for px in line.as_chunks::<4>().0 {
            let opaque = [px[0], px[1], px[2], 255];
            dst.data.extend_from_slice(&opaque[..ch]);
        }
    }
    dst.width = w as u32;
    dst.height = h as u32;
    dst.stride = w * ch;
    dst.format = format;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4x3 picture whose rows are padded to 20 bytes; pixel (x, y) is [x, y, 9, 0].
    fn padded() -> Vec<u8> {
        let mut data = Vec::new();
        for y in 0..3u8 {
            for x in 0..4u8 {
                data.extend_from_slice(&[x, y, 9, 0]);
            }
            data.extend_from_slice(&[0xEE; 4]);
        }
        data
    }

    fn rect(x: i32, y: i32, width: i32, height: i32) -> RectI32 {
        RectI32 { x, y, width, height }
    }

    #[test]
    fn crops_padded_rows_in_both_formats() {
        let data = padded();
        let src = BgraView { data: &data, width: 4, height: 3, stride: 20 };
        let mut dst = FrameBuf::new_zeroed(0, 0, PixelFormat::Bgr8);
        assert!(crop_into(&src, rect(1, 1, 2, 2), PixelFormat::Bgr8, &mut dst));
        assert_eq!((dst.width, dst.height, dst.stride), (2, 2, 6));
        assert_eq!(dst.data, [1, 1, 9, 2, 1, 9, 1, 2, 9, 2, 2, 9]);

        assert!(crop_into(&src, rect(3, 0, 1, 2), PixelFormat::Bgra8, &mut dst));
        assert_eq!((dst.width, dst.height, dst.stride, dst.format), (1, 2, 4, PixelFormat::Bgra8));
        assert_eq!(dst.data, [3, 0, 9, 255, 3, 1, 9, 255]);
    }

    #[test]
    fn refuses_crops_outside_the_picture_and_keeps_the_target() {
        let data = padded();
        let src = BgraView { data: &data, width: 4, height: 3, stride: 20 };
        let mut dst = FrameBuf::new_zeroed(1, 1, PixelFormat::Bgr8);
        let before = dst.data.clone();
        for r in [
            rect(-1, 0, 2, 2),
            rect(3, 0, 2, 1),
            rect(0, 2, 1, 2),
            rect(0, 0, 0, 1),
            rect(0, 0, 1, -1),
            rect(i32::MAX, 0, 1, 1),
        ] {
            assert!(!crop_into(&src, r, PixelFormat::Bgr8, &mut dst), "{r:?}");
            assert_eq!(dst.data, before);
        }
        let short = BgraView { data: &data[..30], width: 4, height: 3, stride: 20 };
        assert!(!crop_into(&short, rect(0, 0, 4, 3), PixelFormat::Bgr8, &mut dst));
    }
}
