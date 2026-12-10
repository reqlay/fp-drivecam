// Copyright (c) 2026 reqlay
// SPDX-License-Identifier: MIT

use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
    PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY,
    VirtualQuery,
};

use crate::physics::{Pose, Vec3};

// Build 1.0.2.1 RVAs and struct offsets
const EXPECTED_SIZE_OF_IMAGE: u32 = 0x0b06_d000;
pub const CAM_FINALIZE_CALL_SITE: usize = 0x0420_c5a1;
pub const CAM_FINALIZE_CALL_TARGET: usize = 0x00fb_cf70;
pub const CAM_FINALIZE_CALL_BYTES: [u8; 5] = [0xe8, 0xca, 0x09, 0xdb, 0xfc];

pub const VIEW_STATE_CYCLE_CHECK_SITE: usize = 0x0422_42f0;
pub const VIEW_STATE_CYCLE_CHECK_TARGET: usize = 0x0014_c9a0;
pub const VIEW_STATE_CYCLE_CHECK_BYTES: [u8; 5] = [0xe8, 0xab, 0x86, 0xf2, 0xfb];

pub const PROMPT_CAM_CYCLE_UPDATE_LABEL_SLOT: usize = 0x0649_0738;
pub const PROMPT_CAM_CYCLE_UPDATE_LABEL_ORIG: usize = 0x036c_a450;
pub const PROMPT_CAM_CYCLE_CAN_ACTIVATE_SLOT: usize = 0x0649_0750;
pub const PROMPT_CAM_CYCLE_CAN_ACTIVATE_ORIG: usize = 0x036c_a710;

pub const VIEW_STATE_PRESET_COUNT_AT: usize = 0x84;
pub const VIEW_STATE_PRESET_0_AT: usize = 0x88;
pub const VIEW_STATE_PRESET_1_AT: usize = 0x8c;
pub const VIEW_STATE_MODE_AT: usize = 0x98;
pub const VIEW_STATE_ACTIVE_IDX_AT: usize = 0xf0;
const FIRST_PERSON_MODE: u32 = 2;

const GET_VIEW_STATE_FN: usize = 0x0504_7900;
const PROMPT_MGR_GLOBAL: usize = 0x0a9b_3e18;
const PROMPT_FIRED_COUNT_AT: usize = 0xe94;
const PROMPT_FIRED_LIST_AT: usize = 0xe98;
const CAM_CYCLE_PROMPT_HASH: u32 = 0xbd4a_4d8d;
const CAM_CYCLE_ALT_PROMPT_HASH: u32 = 0xb363_75c2;

const TIMER_GAME_MS: usize = 0x0abb_ef40;
const TIMER_TIME_STEP: usize = 0x0abb_ef4c;

pub const CAM_RIGHT_AT: usize = 0x20;
pub const CAM_FWD_AT: usize = 0x30;
pub const CAM_UP_AT: usize = 0x40;
pub const CAM_POS_AT: usize = 0x50;
pub const CAM_ZOOM_X_AT: usize = 0x1b20;

const UI_FRONTEND_ACTIVE: usize = 0x0984_8c01;
const UI_HUD_MGR: usize = 0x0999_abd8;
const HUD_CELLPHONE: u32 = 0xc44a_10d7;
const USER_PAUSE: usize = 0x0abb_e2e0;
const MENU_PAUSE: usize = 0x0abb_e2e1;
const SYS_PAUSE: usize = 0x0744_6278;
const LOCAL_PLAYER: usize = 0x0ab5_6e38;
const CAM_GAMEPLAY_DIRECTOR: usize = 0x099f_ece8;
const CAM_DOMINANT_DIRECTOR: usize = 0x098c_14e8;

const PED_COMP_STRIDE: usize = 0x0abb_eecc;
const PED_COMP_MAP: usize = 0x0abb_eed8;
const PED_COMP_POOLS: usize = 0x0abb_eee8;
const PED_COMP_VEH_ALT: usize = 0x46;
const PED_COMP_VEHICLE: usize = 0x47;
const PED_COMP_WEAPON: usize = 0x4b;
const PED_WEAPON_HASH_OFF: u64 = 0x1714;
const WEAPON_UNARMED_HASH: u32 = 0xa271_9263;
const PED_IN_VEHICLE_BIT: u32 = 0x20;
const INVALID_HANDLE_IDX: u32 = 0x0001_ffff;

const ENTITY_TYPE_VEHICLE: u8 = 2;
const ENTITY_TYPE_PED: u8 = 3;
const MODEL_TYPE_MASK: u8 = 0x07;
const MODEL_TYPE_VEHICLE: u8 = 5;
const VEH_MODEL_TYPE_OFF: u64 = 0x1dc;
// CVehicle -> phInst (+0x38) -> phArchetype (+0x08) -> phBoundComposite (+0x20, type 6)
const VEH_PH_INST_OFF: u64 = 0x38;
const PH_INST_ARCH_OFF: u64 = 0x08;
const PH_ARCH_BOUND_OFF: u64 = 0x20;
const PH_BOUND_TYPE_OFF: u64 = 0x10;
const PH_BOUND_GEOMETRY_TYPE: u8 = 4;
const PH_BOUND_COMPOSITE_TYPE: u8 = 6;
const PH_BOUND_MAX_OFF: u64 = 0x20;
const PH_BOUND_MIN_OFF: u64 = 0x30;
const PH_COMP_BOUNDS_OFF: u64 = 0x70;
const PH_COMP_MAX_BOUNDS_OFF: u64 = 0x98;
const PH_COMP_NUM_BOUNDS_OFF: u64 = 0x9a;
// eVehicleType: 1 plane, 2 quadbike, 5 heli, 6 blimp, 7 bike, 8 bicycle, 9 boat/jetski, 10 kayak
const VEH_TYPE_PLANE: u32 = 1;
const VEH_TYPE_QUAD: u32 = 2;
const VEH_TYPE_HELI: u32 = 5;
const VEH_TYPE_BLIMP: u32 = 6;
const VEH_TYPE_BIKE: u32 = 7;
const VEH_TYPE_BICYCLE: u32 = 8;
const VEH_TYPE_BOAT: u32 = 9;
const VEH_TYPE_KAYAK: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VehicleClass {
    Car,
    Motorbike,
    Bicycle,
    Quad,
    Watercraft,
    Plane,
    Helicopter,
}

impl VehicleClass {
    pub fn is_two_wheeler(self) -> bool {
        matches!(self, Self::Motorbike | Self::Bicycle)
    }

    pub fn is_open_bars(self) -> bool {
        matches!(self, Self::Motorbike | Self::Bicycle | Self::Quad)
    }

    pub fn is_watercraft(self) -> bool {
        matches!(self, Self::Watercraft)
    }

    pub fn is_aircraft(self) -> bool {
        matches!(self, Self::Plane | Self::Helicopter)
    }

    pub fn uses_horizontal_freelook(self) -> bool {
        !matches!(self, Self::Car | Self::Plane)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ActiveVehicle {
    pub ptr: u64,
    pub veh_type: u32,
    pub class: VehicleClass,
    pub armed: bool,
    pub bike_peek_scale: f32,
    pub pose: Pose,
}

// fwEntity Mat34V (+0x40..+0x7F); 32 m sector (i16, i16) packed at +0x7C..+0x7F
const ENT_RIGHT_AT: u64 = 0x40;
const ENT_FWD_AT: u64 = 0x50;
const ENT_UP_AT: u64 = 0x60;
const ENT_POS_AT: u64 = 0x70;
const SECTOR_SIZE_M: f64 = 32.0;

pub fn ptr_ok(at: u64) -> bool {
    at >= 0x1_0000 && (at >> 47) == 0 && (at & 3) == 0
}

fn ptr_ok_u16(at: u64) -> bool {
    at >= 0x1_0000 && (at >> 47) == 0 && (at & 1) == 0
}

fn is_readable_protect(protect: u32) -> bool {
    if (protect & PAGE_GUARD) != 0 {
        return false;
    }
    matches!(
        protect & 0xff,
        PAGE_READONLY
            | PAGE_READWRITE
            | PAGE_WRITECOPY
            | PAGE_EXECUTE_READ
            | PAGE_EXECUTE_READWRITE
            | PAGE_EXECUTE_WRITECOPY
    )
}

pub fn find_title_base() -> Option<usize> {
    let mut addr: usize = 0x0000_0000_1000_0000;
    let limit: usize = 0x0000_7fff_f000_0000;
    let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let mbi_size = std::mem::size_of::<MEMORY_BASIC_INFORMATION>();

    while addr < limit {
        let got = unsafe { VirtualQuery(addr as *const _, &mut mbi, mbi_size) };
        if got == 0 || mbi.RegionSize == 0 {
            break;
        }
        let base = mbi.BaseAddress as usize;
        if mbi.State == MEM_COMMIT
            && mbi.BaseAddress == mbi.AllocationBase
            && mbi.RegionSize >= 0x1000
            && is_readable_protect(mbi.Protect)
        {
            if is_build_1_0_2_1_at(base) {
                return Some(base);
            }
        }
        addr = match base.checked_add(mbi.RegionSize) {
            Some(next) if next > addr => next,
            _ => break,
        };
    }
    None
}

fn is_build_1_0_2_1_at(base: usize) -> bool {
    unsafe {
        let hdr = base as *const u8;
        if hdr.read() != b'M' || hdr.add(1).read() != b'Z' {
            return false;
        }
        let pe_off = hdr.add(0x3c).cast::<u32>().read_unaligned() as usize;
        if pe_off < 0x40 || pe_off + 0x60 > 0x1000 {
            return false;
        }
        if hdr.add(pe_off).cast::<u32>().read_unaligned() != 0x0000_4550 {
            return false;
        }
        let size_of_image = hdr.add(pe_off + 24 + 56).cast::<u32>().read_unaligned();
        if size_of_image != EXPECTED_SIZE_OF_IMAGE {
            return false;
        }
    }
    let site = base + CAM_FINALIZE_CALL_SITE;
    let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    if unsafe { VirtualQuery(site as *const _, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 {
        return false;
    }
    let exec_ok = mbi.State == MEM_COMMIT
        && (mbi.Protect == PAGE_EXECUTE_READ || mbi.Protect == PAGE_EXECUTE_READWRITE);
    if !exec_ok {
        return false;
    }
    let bytes = unsafe { std::slice::from_raw_parts(site as *const u8, 5) };
    bytes == CAM_FINALIZE_CALL_BYTES
}

pub unsafe fn game_time(base: usize) -> (u32, f32) {
    unsafe {
        let ms = ((base + TIMER_GAME_MS) as *const u32).read_unaligned();
        let step = ((base + TIMER_TIME_STEP) as *const f32).read_unaligned();
        (ms, step)
    }
}

pub unsafe fn fp_vehicle_toggle_view_state(base: usize, include_aircraft: bool) -> Option<*mut u8> {
    unsafe {
        if phone_active(base) || active_vehicle(base, include_aircraft).is_none() {
            return None;
        }
        let get_vs = std::mem::transmute::<usize, extern "C" fn() -> *mut u8>(base + GET_VIEW_STATE_FN);
        let vs = get_vs();
        if !ptr_ok(vs as u64) {
            return None;
        }
        let mode = vs.add(VIEW_STATE_MODE_AT).cast::<u32>().read_unaligned();
        let count = vs.add(VIEW_STATE_PRESET_COUNT_AT).cast::<u32>().read_unaligned();
        (mode == FIRST_PERSON_MODE && count < 2).then_some(vs)
    }
}

pub unsafe fn cam_cycle_prompt_fired(base: usize) -> bool {
    unsafe {
        let mgr = ((base + PROMPT_MGR_GLOBAL) as *const u64).read_unaligned();
        if !ptr_ok(mgr) {
            return false;
        }
        let count = (mgr as *const u8).add(PROMPT_FIRED_COUNT_AT).cast::<u32>().read_unaligned();
        let list = (mgr as *const u8).add(PROMPT_FIRED_LIST_AT).cast::<u64>().read_unaligned();
        if count == 0 || !ptr_ok(list) {
            return false;
        }
        let f = std::mem::transmute::<usize, extern "C" fn(u32, u64, u32) -> u8>(
            base + VIEW_STATE_CYCLE_CHECK_TARGET,
        );
        f(count, list, CAM_CYCLE_PROMPT_HASH) != 0 || f(count, list, CAM_CYCLE_ALT_PROMPT_HASH) != 0
    }
}

pub unsafe fn active_vehicle(base: usize, include_aircraft: bool) -> Option<ActiveVehicle> {
    unsafe {
        if !in_play(base) || !gameplay_dominant(base) {
            return None;
        }
        let player = ((base + LOCAL_PLAYER) as *const u64).read_unaligned();
        if !ptr_ok(player) || ((player + 0x30) as *const u8).read() != ENTITY_TYPE_PED {
            return None;
        }
        let handle = ((player + 0x9c) as *const u32).read_unaligned();
        let veh = vehicle_ped_is_in(base, handle)?;
        let veh_type = vehicle_type(veh).unwrap_or(0);
        let class = match veh_type {
            VEH_TYPE_PLANE if include_aircraft => VehicleClass::Plane,
            VEH_TYPE_HELI if include_aircraft => VehicleClass::Helicopter,
            VEH_TYPE_PLANE | VEH_TYPE_HELI | VEH_TYPE_BLIMP => return None,
            VEH_TYPE_QUAD => VehicleClass::Quad,
            VEH_TYPE_BIKE => VehicleClass::Motorbike,
            VEH_TYPE_BICYCLE => VehicleClass::Bicycle,
            VEH_TYPE_BOAT | VEH_TYPE_KAYAK => VehicleClass::Watercraft,
            _ => VehicleClass::Car,
        };
        let pose = read_entity_pose(veh)?;
        let armed = ped_is_armed(base, handle);
        let bike_peek_scale = if class == VehicleClass::Motorbike {
            bike_peek_scale(veh)
        } else {
            1.0
        };
        Some(ActiveVehicle {
            ptr: veh,
            veh_type,
            class,
            armed,
            bike_peek_scale,
            pose,
        })
    }
}

unsafe fn in_play(base: usize) -> bool {
    unsafe {
        *((base + UI_FRONTEND_ACTIVE) as *const u8) == 0
            && *((base + USER_PAUSE) as *const u8) == 0
            && *((base + MENU_PAUSE) as *const u8) == 0
            && *((base + SYS_PAUSE) as *const u8) == 0
            && ((base + LOCAL_PLAYER) as *const u64).read_unaligned() != 0
    }
}

unsafe fn gameplay_dominant(base: usize) -> bool {
    unsafe {
        let dom = ((base + CAM_DOMINANT_DIRECTOR) as *const u64).read_unaligned();
        let gp = ((base + CAM_GAMEPLAY_DIRECTOR) as *const u64).read_unaligned();
        ptr_ok(gp) && dom == gp
    }
}

unsafe fn phone_active(base: usize) -> bool {
    unsafe {
        let mgr = ((base + UI_HUD_MGR) as *const u64).read_unaligned();
        if !ptr_ok(mgr) {
            return false;
        }
        let entries = ((mgr + 0x20) as *const u64).read_unaligned();
        let count = ((mgr + 0x28) as *const u16).read_unaligned() as usize;
        if !(1..=4096).contains(&count) || !ptr_ok(entries) {
            return false;
        }
        let (mut lo, mut hi) = (0usize, count);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let entry = entries + (mid * 16) as u64;
            let hash = (entry as *const u32).read_unaligned();
            match hash.cmp(&HUD_CELLPHONE) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    let comp = ((entry + 8) as *const u64).read_unaligned();
                    if !ptr_ok(comp) {
                        return false;
                    }
                    if ((comp + 0x3a) as *const u8).read() != 2
                        || ((comp + 0x38) as *const u16).read_unaligned() != 0
                    {
                        return false;
                    }
                    let vis = ((comp + 0x34) as *const u32).read_unaligned();
                    return (vis & 2) != 0 || (vis & 1) == 0;
                }
            }
        }
        false
    }
}

unsafe fn ped_comp_with_size(base: usize, ped_handle: u32, comp_id: usize) -> Option<(u64, u64)> {
    if (ped_handle & 0x003e_0000) != 0x0006_0000 {
        return None;
    }
    let ent_idx = (ped_handle & INVALID_HANDLE_IDX) as usize;
    if ent_idx == INVALID_HANDLE_IDX as usize {
        return None;
    }
    unsafe {
        let stride = ((base + PED_COMP_STRIDE) as *const u32).read_unaligned() as usize;
        let map = ((base + PED_COMP_MAP) as *const u64).read_unaligned();
        let pools = ((base + PED_COMP_POOLS) as *const u64).read_unaligned();
        if !(1..=512).contains(&stride) || comp_id >= stride || !ptr_ok_u16(map) || !ptr_ok(pools) {
            return None;
        }
        let slot = (map as *const u16).add(ent_idx * stride + comp_id).read_unaligned();
        if slot == 0xffff {
            return None;
        }
        let pool_base = ((pools + (comp_id * 16) as u64) as *const u64).read_unaligned();
        let elem_size = ((pools + (comp_id * 16 + 8) as u64) as *const u64).read_unaligned();
        if !ptr_ok(pool_base) || !(1..=0x4_0000).contains(&elem_size) {
            return None;
        }
        let comp = pool_base.checked_add(u64::from(slot).checked_mul(elem_size)?)?;
        ptr_ok(comp).then_some((comp, elem_size))
    }
}

unsafe fn ped_comp(base: usize, ped_handle: u32, comp_id: usize) -> Option<u64> {
    unsafe { ped_comp_with_size(base, ped_handle, comp_id).map(|(c, _)| c) }
}

unsafe fn ped_is_armed(base: usize, ped_handle: u32) -> bool {
    unsafe {
        let Some((comp, elem_size)) = ped_comp_with_size(base, ped_handle, PED_COMP_WEAPON) else {
            return false;
        };
        if elem_size < PED_WEAPON_HASH_OFF + 4 {
            return false;
        }
        let hash = ((comp + PED_WEAPON_HASH_OFF) as *const u32).read_unaligned();
        hash != 0 && hash != WEAPON_UNARMED_HASH
    }
}

unsafe fn vehicle_ped_is_in(base: usize, ped_handle: u32) -> Option<u64> {
    unsafe {
        if let Some(comp) = ped_comp(base, ped_handle, PED_COMP_VEHICLE) {
            let flags = ((comp + 0x10) as *const u32).read_unaligned();
            let veh = ((comp + 0x898) as *const u64).read_unaligned() & !0x0f;
            if flags & PED_IN_VEHICLE_BIT != 0
                && ptr_ok(veh)
                && ((veh + 0x30) as *const u8).read() == ENTITY_TYPE_VEHICLE
            {
                return Some(veh);
            }
        }
        if let Some(comp) = ped_comp(base, ped_handle, PED_COMP_VEH_ALT)
            && ((comp + 0xdb2) as *const u8).read() & 1 != 0
        {
            let veh = ((comp + 0xda0) as *const u64).read_unaligned() & !0x0f;
            if ptr_ok(veh) && ((veh + 0x30) as *const u8).read() == ENTITY_TYPE_VEHICLE {
                return Some(veh);
            }
        }
        None
    }
}

unsafe fn vehicle_type(veh: u64) -> Option<u32> {
    unsafe {
        let model_info = ((veh + 0x20) as *const u64).read_unaligned();
        if !ptr_ok(model_info)
            || ((model_info + 0x99) as *const u8).read() & MODEL_TYPE_MASK != MODEL_TYPE_VEHICLE
        {
            return None;
        }
        Some(((model_info + VEH_MODEL_TYPE_OFF) as *const u32).read_unaligned())
    }
}

unsafe fn read_vec3(ptr: u64) -> Vec3 {
    unsafe {
        let f = ptr as *const f32;
        Vec3::new(f.read_unaligned(), f.add(1).read_unaligned(), f.add(2).read_unaligned())
    }
}

pub unsafe fn read_entity_pose(entity: u64) -> Option<Pose> {
    unsafe {
        let right = read_vec3(entity + ENT_RIGHT_AT).normalized()?;
        let fwd = read_vec3(entity + ENT_FWD_AT).normalized()?;
        let up = read_vec3(entity + ENT_UP_AT).normalized()?;
        let p = (entity + ENT_POS_AT) as *const f32;
        let x = p.read_unaligned();
        let y = p.add(1).read_unaligned();
        let z = p.add(2).read_unaligned();
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return None;
        }
        let sec_x = ((entity + ENT_POS_AT + 12) as *const i16).read_unaligned();
        let sec_y = ((entity + ENT_POS_AT + 14) as *const i16).read_unaligned();
        Some(Pose {
            right,
            fwd,
            up,
            pos: [
                x as f64 + (sec_x as f64) * SECTOR_SIZE_M,
                y as f64 + (sec_y as f64) * SECTOR_SIZE_M,
                z as f64,
            ],
            sector: [sec_x, sec_y],
        })
    }
}

unsafe fn bike_chassis_half_width(bound: u64) -> Option<f32> {
    unsafe {
        let max_bounds = ((bound + PH_COMP_MAX_BOUNDS_OFF) as *const u16).read_unaligned();
        let num_bounds = ((bound + PH_COMP_NUM_BOUNDS_OFF) as *const u16).read_unaligned();
        if num_bounds == 0 || num_bounds > max_bounds || num_bounds > 128 {
            return None;
        }
        let arr = ((bound + PH_COMP_BOUNDS_OFF) as *const u64).read_unaligned();
        if !ptr_ok(arr) {
            return None;
        }
        let mut best_len = 0.0f32;
        let mut best_half_w = None;
        for i in 0..u64::from(num_bounds) {
            let child = ((arr + i * 8) as *const u64).read_unaligned();
            if !ptr_ok(child) {
                continue;
            }
            if ((child + PH_BOUND_TYPE_OFF) as *const u8).read() != PH_BOUND_GEOMETRY_TYPE {
                continue;
            }
            let hi = read_vec3(child + PH_BOUND_MAX_OFF);
            let lo = read_vec3(child + PH_BOUND_MIN_OFF);
            if !hi.is_finite() || !lo.is_finite() {
                continue;
            }
            let half_w = (hi.x - lo.x) * 0.5;
            let len = hi.y - lo.y;
            let height = hi.z - lo.z;
            // Static main chassis child spans across the bike's origin and excludes the steerable fork/bars
            if lo.y < -0.15
                && hi.y > 0.30
                && height >= 0.35
                && (lo.x + hi.x).abs() < 0.15
                && (0.12..=0.65).contains(&half_w)
                && len > best_len
            {
                best_len = len;
                best_half_w = Some(half_w);
            }
        }
        best_half_w
    }
}

/// Reads the motorbike's main chassis collision child (excluding handlebars and
/// visual mirrors) and returns a wheelie side-peek scale.
unsafe fn bike_peek_scale(veh: u64) -> f32 {
    use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
    static CACHED_BOUND: AtomicU64 = AtomicU64::new(0);
    static CACHED_SCALE: AtomicU32 = AtomicU32::new(1.0f32.to_bits());

    unsafe {
        let inst = ((veh + VEH_PH_INST_OFF) as *const u64).read_unaligned();
        if !ptr_ok(inst) {
            return 1.0;
        }
        let arch = ((inst + PH_INST_ARCH_OFF) as *const u64).read_unaligned();
        if !ptr_ok(arch) {
            return 1.0;
        }
        let bound = ((arch + PH_ARCH_BOUND_OFF) as *const u64).read_unaligned();
        if !ptr_ok(bound) || ((bound + PH_BOUND_TYPE_OFF) as *const u8).read() != PH_BOUND_COMPOSITE_TYPE {
            return 1.0;
        }
        // Key the cache on the composite bound pointer rather than veh so vehicle pool-slot reuse does not serve a stale scale
        if CACHED_BOUND.load(Ordering::Acquire) == bound {
            return f32::from_bits(CACHED_SCALE.load(Ordering::Relaxed));
        }
        let scale = bike_chassis_half_width(bound)
            .map_or(1.0, crate::physics::bike_peek_scale_from_chassis_width);
        CACHED_SCALE.store(scale.to_bits(), Ordering::Relaxed);
        CACHED_BOUND.store(bound, Ordering::Release);
        scale
    }
}
