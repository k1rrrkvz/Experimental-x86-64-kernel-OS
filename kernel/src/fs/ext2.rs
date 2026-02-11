use alloc::vec;
use alloc::vec::Vec;

use crate::arch::x86_64::serial;
use crate::fs::{BlockDevice, FsError, FsNode};

const EXT2_MAGIC: u16 = 0xEF53;
const EXT2_IFDIR: u16 = 0x4000;

#[derive(Clone, Copy)]
struct Ext2Inode {
    mode: u16,
    size: u32,
    blocks: [u32; 12],
    indirect: u32,
}

pub struct Ext2Fs<D: BlockDevice> {
    dev: D,
    part_lba: u64,
    block_size: u32,
    inode_size: u16,
    inode_table_block: u32,
}

impl<D: BlockDevice> Ext2Fs<D> {
    pub fn mount(dev: D) -> Result<Self, FsError> {
        let part_lba = read_first_partition(&dev)?;
        let (block_size, inode_size, inode_table_block) = read_superblock(&dev, part_lba)?;
        serial::write_fmt(format_args!(
            "fs: ext2 block_size={} inode_size={} inode_table={}\n",
            block_size, inode_size, inode_table_block
        ));
        Ok(Self {
            dev,
            part_lba,
            block_size,
            inode_size,
            inode_table_block,
        })
    }

    pub fn lookup(&mut self, path: &str) -> Result<FsNode, FsError> {
        let mut inode_no = 2u32;
        for part in path.split('/') {
            if part.is_empty() {
                continue;
            }
            let inode = self.read_inode(inode_no)?;
            if (inode.mode & EXT2_IFDIR) == 0 {
                return Err(FsError::NotFound);
            }
            inode_no = self.find_in_dir(&inode, part.as_bytes())?;
        }
        let inode = self.read_inode(inode_no)?;
        Ok(FsNode {
            inode: inode_no,
            size: inode.size,
            is_dir: (inode.mode & EXT2_IFDIR) != 0,
        })
    }

    pub fn read(&mut self, node: &FsNode, offset: u32, buf: &mut [u8]) -> Result<usize, FsError> {
        if node.is_dir {
            return Err(FsError::Unsupported);
        }
        let inode = self.read_inode(node.inode)?;
        self.read_inode_data(&inode, offset, buf)
    }

    pub fn print_dir(&mut self, inode_no: u32, max_entries: u32) -> Result<(), FsError> {
        let inode = self.read_inode(inode_no)?;
        if (inode.mode & EXT2_IFDIR) == 0 {
            return Err(FsError::Unsupported);
        }

        let mut printed = 0u32;
        for block in inode.blocks.iter().copied() {
            if block == 0 || printed >= max_entries {
                break;
            }
            let data = self.read_block(block)?;
            let mut off = 0usize;
            while off + 8 <= data.len() && printed < max_entries {
                let inode_no = read_u32_le(&data, off) as u32;
                let rec_len = read_u16_le(&data, off + 4) as usize;
                let name_len = data[off + 6] as usize;
                if rec_len == 0 {
                    break;
                }
                if inode_no != 0 && name_len > 0 {
                    let name_off = off + 8;
                    let end = name_off.saturating_add(name_len);
                    if end <= data.len() {
                        serial::write_fmt(format_args!("fs: dir entry inode={} name=", inode_no));
                        write_name_ascii(&data[name_off..end]);
                        serial::write_str("\n");
                        printed = printed.saturating_add(1);
                    }
                }
                off = off.saturating_add(rec_len);
            }
        }
        Ok(())
    }

    fn read_inode_data(
        &mut self,
        inode: &Ext2Inode,
        offset: u32,
        buf: &mut [u8],
    ) -> Result<usize, FsError> {
        let block_size = self.block_size as usize;
        let mut remaining = core::cmp::min(buf.len() as u32, inode.size.saturating_sub(offset));
        let mut written = 0usize;
        let mut file_off = offset as usize;
        let mut block_index = file_off / block_size;
        let mut block_off = file_off % block_size;

        let max_blocks = self.block_count(inode);
        while remaining > 0 && (block_index as u32) < max_blocks {
            let block = self.block_at(inode, block_index as u32)?;
            if block == 0 {
                break;
            }
            let data = self.read_block(block)?;
            let to_copy = core::cmp::min(remaining as usize, block_size - block_off);
            buf[written..written + to_copy]
                .copy_from_slice(&data[block_off..block_off + to_copy]);
            written += to_copy;
            remaining -= to_copy as u32;
            block_index += 1;
            block_off = 0;
            file_off = file_off.saturating_add(to_copy);
        }

        Ok(written)
    }

    fn find_in_dir(&mut self, inode: &Ext2Inode, name: &[u8]) -> Result<u32, FsError> {
        let max_blocks = self.block_count(inode);
        for index in 0..max_blocks {
            let block = self.block_at(inode, index)?;
            if block == 0 {
                continue;
            }
            let data = self.read_block(block)?;
            let mut off = 0usize;
            while off + 8 <= data.len() {
                let inode_no = read_u32_le(&data, off) as u32;
                let rec_len = read_u16_le(&data, off + 4) as usize;
                let name_len = data[off + 6] as usize;
                if rec_len == 0 {
                    break;
                }
                if inode_no != 0 && name_len == name.len() {
                    let name_off = off + 8;
                    if name_off + name_len <= data.len()
                        && &data[name_off..name_off + name_len] == name
                    {
                        return Ok(inode_no);
                    }
                }
                off = off.saturating_add(rec_len);
            }
        }
        Err(FsError::NotFound)
    }

    fn read_inode(&mut self, inode_no: u32) -> Result<Ext2Inode, FsError> {
        if inode_no == 0 {
            return Err(FsError::Corrupt);
        }
        let inode_index = inode_no - 1;
        let inode_size = self.inode_size as u32;
        let block_size = self.block_size;
        let inode_block = self.inode_table_block + (inode_index * inode_size) / block_size;
        let inode_off = (inode_index * inode_size) % block_size;

        let data = self.read_block(inode_block)?;
        let off = inode_off as usize;
        if off + 64 > data.len() {
            return Err(FsError::Corrupt);
        }
        let mode = read_u16_le(&data, off);
        let size = read_u32_le(&data, off + 4);
        let mut blocks = [0u32; 12];
        for i in 0..12usize {
            blocks[i] = read_u32_le(&data, off + 40 + i * 4);
        }
        let indirect = read_u32_le(&data, off + 40 + 12 * 4);
        Ok(Ext2Inode {
            mode,
            size,
            blocks,
            indirect,
        })
    }

    fn read_block(&mut self, block: u32) -> Result<Vec<u8>, FsError> {
        read_block_raw(&self.dev, self.part_lba, self.block_size, block)
    }

    fn block_count(&self, inode: &Ext2Inode) -> u32 {
        if inode.size == 0 {
            return 0;
        }
        let block_size = self.block_size as u32;
        (inode.size + block_size - 1) / block_size
    }

    fn block_at(&mut self, inode: &Ext2Inode, index: u32) -> Result<u32, FsError> {
        if index < 12 {
            return Ok(inode.blocks[index as usize]);
        }

        let indirect = inode.indirect;
        if indirect == 0 {
            return Ok(0);
        }

        let data = self.read_block(indirect)?;
        let entry = index.saturating_sub(12) as usize;
        let off = entry * 4;
        if off + 4 > data.len() {
            return Ok(0);
        }
        Ok(read_u32_le(&data, off))
    }
}

fn write_name_ascii(bytes: &[u8]) {
    for &byte in bytes.iter().take(64) {
        if byte.is_ascii_graphic() || byte == b' ' {
            serial::write_byte(byte);
        } else {
            serial::write_byte(b'?');
        }
    }
}

fn read_first_partition<D: BlockDevice>(dev: &D) -> Result<u64, FsError> {
    let mut mbr = [0u8; 512];
    if !dev.read_sector(0, &mut mbr) {
        return Err(FsError::Io);
    }
    if mbr[510] != 0x55 || mbr[511] != 0xAA {
        return Err(FsError::Corrupt);
    }

    for idx in 0..4usize {
        let off = 446 + idx * 16;
        let part_type = mbr[off + 4];
        let lba_start = read_u32_le(&mbr, off + 8);
        let lba_count = read_u32_le(&mbr, off + 12);
        if part_type != 0 && lba_start != 0 && lba_count != 0 {
            serial::write_fmt(format_args!(
                "fs: mbr p{} type={:#x} lba_start={} sectors={}\n",
                idx, part_type, lba_start, lba_count
            ));
            return Ok(lba_start as u64);
        }
    }

    Err(FsError::NotFound)
}

fn read_superblock<D: BlockDevice>(
    dev: &D,
    part_lba: u64,
) -> Result<(u32, u16, u32), FsError> {
    let mut sb = vec![0u8; 1024];
    if !dev.read_sector(part_lba + 2, &mut sb[0..512]) {
        return Err(FsError::Io);
    }
    if !dev.read_sector(part_lba + 3, &mut sb[512..]) {
        return Err(FsError::Io);
    }

    let magic = read_u16_le(&sb, 56);
    if magic != EXT2_MAGIC {
        return Err(FsError::Corrupt);
    }

    let log_block_size = read_u32_le(&sb, 24);
    let block_size = 1024u32 << log_block_size;
    let inode_size = read_u16_le(&sb, 88);
    let inode_size = if inode_size == 0 { 128 } else { inode_size };

    let gdt_block = if block_size == 1024 { 2 } else { 1 };
    let gdt = read_block_raw(dev, part_lba, block_size, gdt_block)?;
    let inode_table_block = read_u32_le(&gdt, 8);

    Ok((block_size, inode_size, inode_table_block))
}

fn read_block_raw<D: BlockDevice>(
    dev: &D,
    part_lba: u64,
    block_size: u32,
    block: u32,
) -> Result<Vec<u8>, FsError> {
    let sector_size = dev.sector_size();
    let block_size = block_size as usize;
    if sector_size == 0 || block_size == 0 || block_size % sector_size != 0 {
        return Err(FsError::Unsupported);
    }

    let sectors = block_size / sector_size;
    let mut data = vec![0u8; block_size];
    let lba_start = part_lba + (block as u64) * (block_size as u64 / sector_size as u64);
    for i in 0..sectors {
        let off = i * sector_size;
        let dst = &mut data[off..off + sector_size];
        if !dev.read_sector(lba_start + i as u64, dst) {
            return Err(FsError::Io);
        }
    }
    Ok(data)
}

fn read_u32_le(buf: &[u8], offset: usize) -> u32 {
    let b0 = buf[offset] as u32;
    let b1 = buf[offset + 1] as u32;
    let b2 = buf[offset + 2] as u32;
    let b3 = buf[offset + 3] as u32;
    b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)
}

fn read_u16_le(buf: &[u8], offset: usize) -> u16 {
    let b0 = buf[offset] as u16;
    let b1 = buf[offset + 1] as u16;
    b0 | (b1 << 8)
}
