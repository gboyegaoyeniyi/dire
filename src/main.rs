use std::{io::Result};

use minifb::{Key, Window, WindowOptions};

const FIRE_HEIGHT: usize = 48;
const FIRE_WIDTH: usize = 64;
const WINDOW_SCALE_FACTOR: usize = 10;

const WINDOW_HEIGHT: usize = FIRE_HEIGHT * WINDOW_SCALE_FACTOR;
const WINDOW_WIDTH: usize = FIRE_WIDTH * WINDOW_SCALE_FACTOR;

const FIRE_SPECTRUM: [u32; 37] = [
    0x070707, 0x1F0707, 0x2F0F07, 0x470F07, 0x571707, 0x671F07, 0x771F07, 0x8F2707, 0x9F2F07,
    0xAF3F07, 0xBF4707, 0xC74707, 0xDF4F07, 0xDF5707, 0xDF5707, 0xD75F07, 0xD75F07, 0xD7670F,
    0xCF6F0F, 0xCF770F, 0xCF7F0F, 0xCF8717, 0xC78717, 0xC78F17, 0xC7971F, 0xBF9F1F, 0xBF9F1F,
    0xBFA727, 0xBFA727, 0xBFAF2F, 0xB7AF2F, 0xB7B72F, 0xB7B737, 0xCFCF6F, 0xDFDF9F, 0xEFEFC7,
    0xFFFFFF,
];

fn main() -> Result<()> {
    let mut window = Window::new(
        "DOOM of FIRE - ESC to Escape",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| panic!("{}", e));

    window.set_target_fps(60);

    let mut framebuffer: Vec<u32> = vec![0; FIRE_WIDTH * FIRE_HEIGHT];
    let mut pixel_buffer: Vec<i32> = vec![0; FIRE_WIDTH * FIRE_HEIGHT];

    let fuel_row_start = (FIRE_HEIGHT - 1) * FIRE_WIDTH + 0;

    pixel_buffer[fuel_row_start..fuel_row_start + FIRE_WIDTH].fill(36);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        for i in 0..FIRE_HEIGHT - 1 {
            let row_start = i * FIRE_WIDTH;
            let next_row_start = (i + 1) * FIRE_WIDTH;

            for j in 0..FIRE_WIDTH {
                let x_offset: i32 = rand::random_range(-1..=1);
                let col = (j as isize + x_offset as isize).clamp(0, (FIRE_WIDTH - 1) as isize) as usize;
                let pixel = pixel_buffer[next_row_start + col];
                let decay = rand::random_range(0..=2);
                pixel_buffer[row_start + j] = (pixel - decay).max(0);
            }
        }

        for (i, &pixel) in pixel_buffer.iter().enumerate() {
            framebuffer[i] = FIRE_SPECTRUM[pixel as usize];
        }
        window
            .update_with_buffer(&framebuffer, FIRE_WIDTH, FIRE_HEIGHT)
            .unwrap();
    }

    Ok(())
}
