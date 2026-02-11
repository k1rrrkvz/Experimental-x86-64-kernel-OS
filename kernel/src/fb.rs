use core::mem::MaybeUninit;

use crate::limine;

const GLYPH_W: usize = 5;
const GLYPH_H: usize = 7;
const CELL_W: usize = 6;
const CELL_H: usize = 8;

const DEFAULT_FG: u32 = 0x00e0e0e0;
const DEFAULT_BG: u32 = 0x00101010;

static mut CONSOLE: MaybeUninit<FramebufferConsole> = MaybeUninit::uninit();
static mut CONSOLE_READY: bool = false;
static mut INFO: MaybeUninit<FbInfo> = MaybeUninit::uninit();
static mut INFO_READY: bool = false;

#[derive(Clone, Copy)]
pub struct FbInfo {
    pub width: u64,
    pub height: u64,
    pub pitch: u64,
    pub bpp: u16,
    pub memory_model: u8,
    pub red_shift: u8,
    pub green_shift: u8,
    pub blue_shift: u8,
}

pub fn init() -> bool {
    let response = match limine::framebuffer_response() {
        Some(response) => response,
        None => return false,
    };

    if response.framebuffer_count == 0 {
        return false;
    }

    let fb = unsafe { &**response.framebuffers };
    if fb.address.is_null() || fb.width == 0 || fb.height == 0 || fb.pitch == 0 {
        return false;
    }

    if fb.bpp != 32 || fb.memory_model != 1 {
        return false;
    }

    let info = FbInfo {
        width: fb.width,
        height: fb.height,
        pitch: fb.pitch,
        bpp: fb.bpp,
        memory_model: fb.memory_model,
        red_shift: fb.red_mask_shift,
        green_shift: fb.green_mask_shift,
        blue_shift: fb.blue_mask_shift,
    };

    let mut console = FramebufferConsole {
        addr: fb.address,
        width: fb.width as usize,
        height: fb.height as usize,
        pitch: fb.pitch as usize,
        bpp: fb.bpp as usize,
        red_shift: fb.red_mask_shift as usize,
        green_shift: fb.green_mask_shift as usize,
        blue_shift: fb.blue_mask_shift as usize,
        cursor_x: 0,
        cursor_y: 0,
        fg: DEFAULT_FG,
        bg: DEFAULT_BG,
        cursor_on: false,
    };

    console.clear();

    unsafe {
        core::ptr::write(core::ptr::addr_of_mut!(CONSOLE), MaybeUninit::new(console));
        CONSOLE_READY = true;
        core::ptr::write(core::ptr::addr_of_mut!(INFO), MaybeUninit::new(info));
        INFO_READY = true;
    }

    true
}

pub fn write_byte(byte: u8) {
    unsafe {
        if CONSOLE_READY {
            let console = core::ptr::addr_of_mut!(CONSOLE) as *mut FramebufferConsole;
            (*console).put_byte(byte);
        }
    }
}

pub fn clear_screen() {
    unsafe {
        if CONSOLE_READY {
            let console = core::ptr::addr_of_mut!(CONSOLE) as *mut FramebufferConsole;
            (*console).clear();
        }
    }
}

pub fn info() -> Option<FbInfo> {
    unsafe {
        if INFO_READY {
            Some(core::ptr::read(INFO.as_ptr()))
        } else {
            None
        }
    }
}

pub fn is_ready() -> bool {
    unsafe { CONSOLE_READY }
}

struct FramebufferConsole {
    addr: *mut u8,
    width: usize,
    height: usize,
    pitch: usize,
    bpp: usize,
    red_shift: usize,
    green_shift: usize,
    blue_shift: usize,
    cursor_x: usize,
    cursor_y: usize,
    fg: u32,
    bg: u32,
    cursor_on: bool,
}

impl FramebufferConsole {
    fn clear(&mut self) {
        let bytes_per_pixel = self.bpp / 8;
        for y in 0..self.height {
            let row = unsafe { self.addr.add(y * self.pitch) };
            for x in 0..self.width {
                unsafe {
                    let pixel = row.add(x * bytes_per_pixel);
                    self.write_pixel_ptr(pixel, self.bg);
                }
            }
        }
        self.cursor_x = 0;
        self.cursor_y = 0;
        self.cursor_on = false;
        self.show_cursor();
    }

    fn put_byte(&mut self, byte: u8) {
        self.hide_cursor();
        match byte {
            b'\n' => self.new_line(),
            b'\r' => self.cursor_x = 0,
            b'\t' => {
                for _ in 0..4 {
                    self.put_byte(b' ');
                }
            }
            0x0c => self.clear(),
            byte => {
                self.draw_char(byte);
                self.cursor_x += CELL_W;
                if self.cursor_x + CELL_W >= self.width {
                    self.new_line();
                }
            }
        }
        self.show_cursor();
    }

    fn new_line(&mut self) {
        self.cursor_x = 0;
        self.cursor_y += CELL_H;
        if self.cursor_y + CELL_H >= self.height {
            self.scroll();
            self.cursor_y = self.height.saturating_sub(CELL_H);
        }
    }

    fn scroll(&mut self) {
        let bytes_per_pixel = self.bpp / 8;
        let row_bytes = self.width * bytes_per_pixel;
        let offset = CELL_H * self.pitch;

        for y in 0..(self.height - CELL_H) {
            let dst = unsafe { self.addr.add(y * self.pitch) };
            let src = unsafe { self.addr.add((y * self.pitch) + offset) };
            unsafe {
                core::ptr::copy(src, dst, row_bytes);
            }
        }

        for y in (self.height - CELL_H)..self.height {
            let row = unsafe { self.addr.add(y * self.pitch) };
            for x in 0..self.width {
                unsafe {
                    let pixel = row.add(x * bytes_per_pixel);
                    self.write_pixel_ptr(pixel, self.bg);
                }
            }
        }
    }

    fn show_cursor(&mut self) {
        let y = self.cursor_y + CELL_H - 1;
        if y >= self.height {
            return;
        }
        let bytes_per_pixel = self.bpp / 8;
        let row_ptr = unsafe { self.addr.add(y * self.pitch) };
        for col in 0..CELL_W {
            let x = self.cursor_x + col;
            if x >= self.width {
                continue;
            }
            unsafe {
                let pixel = row_ptr.add(x * bytes_per_pixel);
                self.write_pixel_ptr(pixel, self.fg);
            }
        }
        self.cursor_on = true;
    }

    fn hide_cursor(&mut self) {
        if !self.cursor_on {
            return;
        }
        let y = self.cursor_y + CELL_H - 1;
        if y >= self.height {
            return;
        }
        let bytes_per_pixel = self.bpp / 8;
        let row_ptr = unsafe { self.addr.add(y * self.pitch) };
        for col in 0..CELL_W {
            let x = self.cursor_x + col;
            if x >= self.width {
                continue;
            }
            unsafe {
                let pixel = row_ptr.add(x * bytes_per_pixel);
                self.write_pixel_ptr(pixel, self.bg);
            }
        }
        self.cursor_on = false;
    }

    fn draw_char(&mut self, byte: u8) {
        let glyph = glyph_for(byte);
        let bytes_per_pixel = self.bpp / 8;

        for row in 0..GLYPH_H {
            let bits = glyph[row];
            let y = self.cursor_y + row;
            if y >= self.height {
                continue;
            }
            let row_ptr = unsafe { self.addr.add(y * self.pitch) };
            for col in 0..GLYPH_W {
                let x = self.cursor_x + col;
                if x >= self.width {
                    continue;
                }
                let mask = 1u8 << (GLYPH_W - 1 - col);
                let color = if bits & mask != 0 { self.fg } else { self.bg };
                unsafe {
                    let pixel = row_ptr.add(x * bytes_per_pixel);
                    self.write_pixel_ptr(pixel, color);
                }
            }
        }

        for row in 0..GLYPH_H {
            let y = self.cursor_y + row;
            if y >= self.height {
                continue;
            }
            let row_ptr = unsafe { self.addr.add(y * self.pitch) };
            for col in GLYPH_W..CELL_W {
                let x = self.cursor_x + col;
                if x >= self.width {
                    continue;
                }
                unsafe {
                    let pixel = row_ptr.add(x * bytes_per_pixel);
                    self.write_pixel_ptr(pixel, self.bg);
                }
            }
        }

        for row in GLYPH_H..CELL_H {
            let y = self.cursor_y + row;
            if y >= self.height {
                continue;
            }
            let row_ptr = unsafe { self.addr.add(y * self.pitch) };
            for col in 0..CELL_W {
                let x = self.cursor_x + col;
                if x >= self.width {
                    continue;
                }
                unsafe {
                    let pixel = row_ptr.add(x * bytes_per_pixel);
                    self.write_pixel_ptr(pixel, self.bg);
                }
            }
        }
    }

    unsafe fn write_pixel_ptr(&self, ptr: *mut u8, color: u32) {
        let r = (color >> 16) & 0xff;
        let g = (color >> 8) & 0xff;
        let b = color & 0xff;
        let packed = ((r << self.red_shift) | (g << self.green_shift) | (b << self.blue_shift)) as u32;
        core::ptr::write_unaligned(ptr as *mut u32, packed);
    }
}

fn glyph_for(byte: u8) -> [u8; GLYPH_H] {
    let ch = to_lower(byte);
    match ch {
        b' ' => [0; GLYPH_H],
        b'0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        b'1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'2' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
        b'3' => [0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110],
        b'4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        b'5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        b'6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        b'7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        b'8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        b'9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        b'a' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        b'b' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        b'c' => [0b01111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b01111],
        b'd' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        b'e' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        b'f' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        b'g' => [0b01111, 0b10000, 0b10000, 0b10011, 0b10001, 0b10001, 0b01110],
        b'h' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        b'i' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111],
        b'j' => [0b11111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100],
        b'k' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        b'l' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        b'm' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        b'n' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        b'o' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'p' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        b'q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        b'r' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        b's' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        b't' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        b'u' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'v' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        b'w' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010],
        b'x' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        b'y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        b'z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        b'.' => [0, 0, 0, 0, 0, 0, 0b00100],
        b'/' => [0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0, 0],
        b'-' => [0, 0, 0, 0b11111, 0, 0, 0],
        b'_' => [0, 0, 0, 0, 0, 0, 0b11111],
        b':' => [0, 0b00100, 0, 0, 0, 0b00100, 0],
        b'>' => [0b10000, 0b01000, 0b00100, 0b00010, 0b00100, 0b01000, 0b10000],
        b'<' => [0b00001, 0b00010, 0b00100, 0b01000, 0b00100, 0b00010, 0b00001],
        b'?' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0, 0b00100],
        b'!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0, 0b00100],
        b'=' => [0, 0b11111, 0, 0b11111, 0, 0, 0],
        b'+' => [0, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0],
        b',' => [0, 0, 0, 0, 0, 0b00100, 0b01000],
        _ => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0, 0b00100],
    }
}

fn to_lower(byte: u8) -> u8 {
    if byte >= b'A' && byte <= b'Z' {
        byte + 32
    } else {
        byte
    }
}
