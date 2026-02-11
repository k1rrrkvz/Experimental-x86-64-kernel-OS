use crate::arch::x86_64::io::{inl, outl};
use crate::arch::x86_64::serial;

const CONFIG_ADDRESS: u16 = 0xCF8;
const CONFIG_DATA: u16 = 0xCFC;

pub fn read_config_dword(bus: u8, slot: u8, func: u8, offset: u8) -> u32 {
    let address = (1u32 << 31)
        | ((bus as u32) << 16)
        | ((slot as u32) << 11)
        | ((func as u32) << 8)
        | ((offset as u32) & 0xFC);
    unsafe {
        outl(CONFIG_ADDRESS, address);
        inl(CONFIG_DATA)
    }
}

pub fn write_config_dword(bus: u8, slot: u8, func: u8, offset: u8, value: u32) {
    let address = (1u32 << 31)
        | ((bus as u32) << 16)
        | ((slot as u32) << 11)
        | ((func as u32) << 8)
        | ((offset as u32) & 0xFC);
    unsafe {
        outl(CONFIG_ADDRESS, address);
        outl(CONFIG_DATA, value);
    }
}

pub fn enable_bus_master(bus: u8, slot: u8, func: u8) {
    let value = read_config_dword(bus, slot, func, 0x04);
    let command = (value & 0xFFFF) as u16;
    let status = (value >> 16) as u16;
    let new_command = command | (1 << 2) | (1 << 1) | (1 << 0);
    if new_command != command {
        let new_value = (status as u32) << 16 | new_command as u32;
        write_config_dword(bus, slot, func, 0x04, new_value);
        serial::write_fmt(format_args!(
            "pci: bus master enabled {}:{}:{}\n",
            bus, slot, func
        ));
    }
}

pub fn read_bar(bus: u8, slot: u8, func: u8, index: u8) -> (u64, bool, bool) {
    let offset = 0x10 + index * 4;
    let low = read_config_dword(bus, slot, func, offset);
    if low == 0 {
        return (0, false, false);
    }

    let is_io = (low & 0x1) != 0;
    if is_io {
        return ((low & 0xFFFF_FFFC) as u64, true, false);
    }

    let bar_type = (low >> 1) & 0x3;
    let is_64 = bar_type == 0x2;
    if is_64 {
        let high = read_config_dword(bus, slot, func, offset + 4);
        let addr = ((high as u64) << 32) | ((low & 0xFFFF_FFF0) as u64);
        (addr, false, true)
    } else {
        ((low & 0xFFFF_FFF0) as u64, false, false)
    }
}

pub fn scan_bus() {
    for bus in 0u8..=255 {
        for slot in 0u8..32 {
            for func in 0u8..8 {
                let id = read_config_dword(bus, slot, func, 0x00);
                if id == 0xFFFF_FFFF {
                    if func == 0 {
                        break;
                    }
                    continue;
                }
                let vendor = (id & 0xFFFF) as u16;
                let device = (id >> 16) as u16;
                if vendor == 0xFFFF {
                    continue;
                }
                serial::write_fmt(format_args!(
                    "pci: {}:{}:{} vendor={:#x} device={:#x}\n",
                    bus, slot, func, vendor, device
                ));
            }
        }
    }
}
