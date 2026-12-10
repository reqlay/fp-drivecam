// Copyright (c) 2026 reqlay
// SPDX-License-Identifier: MIT

use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_READWRITE,
    VirtualAlloc, VirtualProtect,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// Receives the hooked call's `rsi` and the saved `xmm0` slot; a value written there reaches the original call.
pub type CamFinalizeCallback = unsafe extern "C" fn(cam: *mut u8, xmm0: *mut f32);

fn alloc_near(near: usize) -> Option<*mut u8> {
    const GRANULARITY: usize = 0x1_0000;
    const MAX_DIST: usize = 0x7000_0000;
    let base = near & !(GRANULARITY - 1);
    for step in 1..(MAX_DIST / GRANULARITY) {
        let delta = step * GRANULARITY;
        for cand in [base.checked_sub(delta), base.checked_add(delta)] {
            let Some(addr) = cand else { continue };
            if !(0x1000_0000..0x0000_7fff_f000_0000).contains(&addr) {
                continue;
            }
            let p = unsafe { VirtualAlloc(addr as *const _, 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) };
            if !p.is_null() {
                return Some(p.cast::<u8>());
            }
        }
    }
    None
}

fn build_thunk(callback: usize, resume: usize) -> Vec<u8> {
    let mut c = Vec::with_capacity(192);
    // pushfq; push rax, rcx, rdx, r8..r11
    c.extend([0x9c, 0x50, 0x51, 0x52, 0x41, 0x50, 0x41, 0x51, 0x41, 0x52, 0x41, 0x53]);
    // sub rsp, 0x88 (0x20 shadow + 6*0x10 xmm0..5 + 8 align)
    c.extend([0x48, 0x81, 0xec, 0x88, 0x00, 0x00, 0x00]);
    for x in 0..6u8 {
        // movdqu [rsp + 0x20 + 0x10*x], xmmN
        c.extend([0xf3, 0x0f, 0x7f, 0x44 | (x << 3), 0x24, 0x20 + 0x10 * x]);
    }
    // mov rcx, rsi; lea rdx, [rsp + 0x20]
    c.extend([0x48, 0x89, 0xf1, 0x48, 0x8d, 0x54, 0x24, 0x20]);
    // mov rax, callback; call rax
    c.extend([0x48, 0xb8]);
    c.extend((callback as u64).to_le_bytes());
    c.extend([0xff, 0xd0]);
    for x in 0..6u8 {
        // movdqu xmmN, [rsp + 0x20 + 0x10*x]
        c.extend([0xf3, 0x0f, 0x6f, 0x44 | (x << 3), 0x24, 0x20 + 0x10 * x]);
    }
    // add rsp, 0x88
    c.extend([0x48, 0x81, 0xc4, 0x88, 0x00, 0x00, 0x00]);
    // pop r11..r8, rdx, rcx, rax; popfq
    c.extend([0x41, 0x5b, 0x41, 0x5a, 0x41, 0x59, 0x41, 0x58, 0x5a, 0x59, 0x58, 0x9d]);
    // jmp qword ptr [rip + 0]; dq resume
    c.extend([0xff, 0x25, 0x00, 0x00, 0x00, 0x00]);
    c.extend((resume as u64).to_le_bytes());
    c
}

pub unsafe fn install_call_hook(
    site: usize,
    target: usize,
    expected: &[u8; 5],
    callback: CamFinalizeCallback,
) -> Result<(), String> {
    let current = unsafe { std::slice::from_raw_parts(site as *const u8, 5) };
    if current != expected {
        return Err(format!("bytes at {site:#x} are {current:02x?}, expected {expected:02x?}"));
    }

    let thunk_bytes = build_thunk(callback as usize, target);
    let page = alloc_near(site).ok_or_else(|| "failed to allocate near thunk page".to_owned())?;
    let thunk_addr = page as usize;

    let rel = (thunk_addr as i64) - ((site + 5) as i64);
    let rel32 = i32::try_from(rel).map_err(|_| "thunk out of rel32 range".to_owned())?;

    unsafe {
        std::ptr::copy_nonoverlapping(thunk_bytes.as_ptr(), page, thunk_bytes.len());
        let mut old = 0u32;
        if VirtualProtect(page as *const _, 4096, PAGE_EXECUTE_READ, &mut old) == 0 {
            return Err("VirtualProtect(RX) on thunk page failed".to_owned());
        }
        FlushInstructionCache(GetCurrentProcess(), page as *const _, thunk_bytes.len());
    }

    let mut patch = [0u8; 5];
    patch[0] = 0xe8;
    patch[1..5].copy_from_slice(&rel32.to_le_bytes());

    unsafe {
        let mut old = 0u32;
        if VirtualProtect(site as *const _, 5, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
            return Err("VirtualProtect(RWX) on call site failed".to_owned());
        }
        std::ptr::copy_nonoverlapping(patch.as_ptr(), site as *mut u8, 5);
        VirtualProtect(site as *const _, 5, old, &mut old);
        FlushInstructionCache(GetCurrentProcess(), site as *const _, 5);
    }
    Ok(())
}

pub unsafe fn install_vtable_hook(
    slot: usize,
    expected_target: usize,
    replacement: usize,
) -> Result<usize, String> {
    let current = unsafe { (slot as *const usize).read_unaligned() };
    if current != expected_target {
        return Err(format!(
            "vtable slot {slot:#x} holds {current:#x}, expected {expected_target:#x}"
        ));
    }
    unsafe {
        let mut old = 0u32;
        if VirtualProtect(slot as *const _, 8, PAGE_READWRITE, &mut old) == 0 {
            return Err("VirtualProtect(RW) on vtable slot failed".to_owned());
        }
        (slot as *mut usize).write_unaligned(replacement);
        VirtualProtect(slot as *const _, 8, old, &mut old);
    }
    Ok(current)
}
