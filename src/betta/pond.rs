use crate::render::{FRAME_WIDTH_PIXELS, KoiFrame};

/// Composite independent circular swimming frames in separate pond lanes.
/// Each supplied frame already owns its course, growth, palette and behavior.
/// The frame argument is retained for compatibility; no second orbit is added.
pub fn compose_pond(betta: &KoiFrame, koi: &KoiFrame, _frame: u32) -> KoiFrame {
    let mut pixels = vec![[0; 4]; (FRAME_WIDTH_PIXELS * FRAME_WIDTH_PIXELS) as usize];
    paste(&mut pixels, betta, [128., 64.], false);
    paste(&mut pixels, koi, [128., 192.], true);
    KoiFrame::from_rgba_pixels(pixels)
}

fn paste(destination: &mut [[u8; 4]], frame: &KoiFrame, center: [f64; 2], mirror: bool) {
    let side = FRAME_WIDTH_PIXELS as usize;
    // 112 native pixels wide; each full frame occupies its own 112-pixel lane.
    for y in 0..112_usize {
        for x in 0..112_usize {
            let source_x = if mirror { 111 - x } else { x } * side / 112;
            let source_y = y * side / 112;
            let source = (source_y * side + source_x) * 4;
            let pixel = &frame.as_rgba_bytes()[source..source + 4];
            let dx = center[0].round() as i32 + x as i32 - 56;
            let dy = center[1].round() as i32 + y as i32 - 56;
            if pixel[3] == 255 && (0..side as i32).contains(&dx) && (0..side as i32).contains(&dy) {
                destination[dy as usize * side + dx as usize].copy_from_slice(pixel);
            }
        }
    }
}
