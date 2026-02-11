#![allow(static_mut_refs)]

pub mod ext2;

use crate::arch::x86_64::{serial, virtio_blk};

pub trait BlockDevice {
    fn read_sector(&self, lba: u64, buf: &mut [u8]) -> bool;
    fn sector_size(&self) -> usize {
        512
    }
}

#[derive(Clone, Copy)]
pub struct FsNode {
    pub inode: u32,
    pub size: u32,
    pub is_dir: bool,
}

#[derive(Clone, Copy)]
pub enum FsError {
    DeviceMissing,
    Io,
    Corrupt,
    NotFound,
    Unsupported,
}

pub struct VirtioBlkDevice;

impl VirtioBlkDevice {
    pub fn new() -> Option<Self> {
        if virtio_blk::is_ready() {
            Some(Self)
        } else {
            None
        }
    }
}

impl BlockDevice for VirtioBlkDevice {
    fn read_sector(&self, lba: u64, buf: &mut [u8]) -> bool {
        virtio_blk::read_sector(lba, buf)
    }
}

static mut FS: Option<ext2::Ext2Fs<VirtioBlkDevice>> = None;

pub fn init() {
    serial::write_str("fs: init\n");

    let dev = match VirtioBlkDevice::new() {
        Some(dev) => dev,
        None => {
            log_fs_error(FsError::DeviceMissing);
            return;
        }
    };

    match ext2::Ext2Fs::mount(dev) {
        Ok(fs) => {
            serial::write_str("fs: ext2 mounted\n");
            unsafe { FS = Some(fs); }
            let _ = with_fs(|fs| {
                if let Ok(root) = fs.lookup("/") {
                    serial::write_fmt(format_args!(
                        "fs: / inode={} size={} dir={}\n",
                        root.inode,
                        root.size,
                        root.is_dir
                    ));
                    let _ = fs.print_dir(root.inode, 32);
                }
                if let Ok(node) = fs.lookup("/lost+found") {
                    serial::write_fmt(format_args!(
                        "fs: /lost+found inode={} size={} dir={}\n",
                        node.inode,
                        node.size,
                        node.is_dir
                    ));
                }

                if let Ok(node) = fs.lookup("/hello.txt") {
                    let mut buf = [0u8; 128];
                    match fs.read(&node, 0, &mut buf) {
                        Ok(read) => {
                            serial::write_str("fs: /hello.txt head=");
                            write_bytes_ascii(&buf[..read]);
                            serial::write_str("\n");
                        }
                        Err(err) => log_fs_error(err),
                    }
                } else {
                    serial::write_str("fs: /hello.txt not found\n");
                }
                Ok(())
            });
        }
        Err(err) => log_fs_error(err),
    }
}

pub fn ls(path: &str) -> Result<(), FsError> {
    with_fs(|fs| {
        let node = fs.lookup(path)?;
        fs.print_dir(node.inode, 64)
    })
}

pub fn cat(path: &str) -> Result<(), FsError> {
    with_fs(|fs| {
        let node = fs.lookup(path)?;
        let mut buf = [0u8; 256];
        let read = fs.read(&node, 0, &mut buf)?;
        serial::write_str("fs: cat ");
        write_bytes_ascii(&buf[..read]);
        serial::write_str("\n");
        Ok(())
    })
}

fn log_fs_error(err: FsError) {
    match err {
        FsError::DeviceMissing => serial::write_str("fs: no block device\n"),
        FsError::Io => serial::write_str("fs: io error\n"),
        FsError::Corrupt => serial::write_str("fs: corrupt\n"),
        FsError::NotFound => serial::write_str("fs: not found\n"),
        FsError::Unsupported => serial::write_str("fs: unsupported\n"),
    }
}

fn with_fs<F, R>(f: F) -> Result<R, FsError>
where
    F: FnOnce(&mut ext2::Ext2Fs<VirtioBlkDevice>) -> Result<R, FsError>,
{
    unsafe {
        match FS.as_mut() {
            Some(fs) => f(fs),
            None => Err(FsError::DeviceMissing),
        }
    }
}

fn write_bytes_ascii(bytes: &[u8]) {
    for &byte in bytes.iter().take(128) {
        if byte.is_ascii_graphic() || byte == b' ' {
            serial::write_byte(byte);
        } else if byte == b'\n' || byte == b'\r' || byte == b'\t' {
            serial::write_byte(byte);
        } else {
            serial::write_byte(b'.');
        }
    }
}
