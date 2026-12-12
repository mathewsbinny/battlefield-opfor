//! ActionScript 2 `Object.prototype.addProperty` (`APT-AP1`) plus console-movie APT runtime
//! methods `getTextWidth` and `setNewTextFormat` (`B51`) for the PC EA APT runtime.
//!
//! BFBC1 and BF1943 console menus call `obj.addProperty(name, getter, setter)` (e.g.,
//! `dice.JoypadEvent.enabled`, award progress, list cells, crosshair properties), which DICE's
//! PC Frostbite 1.5 APT runtime omits (`addProperty` is absent from `frostbite.bin`).
//!
//! Verified against `engine/frostbite.bin` (build 795745):
//! - `APT_GET_MEMBER_ADDR` (`0x0130F100`, prologue `53 56 8B 74 24 0C 8B 06`, `thiscall` `ret 4`):
//!   `AptMemberTable::GetMember(EAStringC* name) -> AptValue*`.
//! - `APT_SET_MEMBER_ADDR` (`0x01316040`, prologue `53 8B 5C 24 0C 85 DB`, `thiscall` `ret 8`):
//!   `AptMemberTable::SetMember(EAStringC* name, AptValue* val)`.
//! - `APT_CALL_FUNCTION_ADDR` (`0x01313F00`, `thiscall` on `0x01BEAA38`, `ret 0x14`):
//!   `AptActionInterpreter::callFunction(this_obj, fn, argc, 0, 0)`.
//! - `APT_NATIVE_FUNC_CTOR_ADDR` (`0x00F78700`, `thiscall`): `AptNativeFunction::ctor(cdecl_fn)`.
//! - `APT_ALLOC_ADDR` (`0x012F2B70`, `stdcall` `ret 4`): `Apt::Alloc(size)`.
//!
//! Active only in `ModeId::Bfbc1 | ModeId::Bf1943`; PC BFBC2 and Vietnam pass through untouched.

#![allow(dead_code)]

use std::collections::HashMap;
#[cfg(target_arch = "x86")]
use std::cell::RefCell;
#[cfg(target_arch = "x86")]
use std::ffi::c_void;
use std::sync::Mutex;
#[cfg(target_arch = "x86")]
use std::sync::OnceLock;
#[cfg(target_arch = "x86")]
use std::sync::atomic::{AtomicUsize, Ordering};

use opfor_vfs::ModeId;

/// `AptMemberTable::GetMember(EAStringC*)` (`thiscall`, `ret 4`).
pub const APT_GET_MEMBER_ADDR: usize = 0x0130_F100;
pub const APT_GET_MEMBER_PROLOGUE: [u8; 8] = [0x53, 0x56, 0x8B, 0x74, 0x24, 0x0C, 0x8B, 0x06];

/// `AptMemberTable::SetMember(EAStringC*, AptValue*)` (`thiscall`, `ret 8`).
pub const APT_SET_MEMBER_ADDR: usize = 0x0131_6040;
pub const APT_SET_MEMBER_PROLOGUE: [u8; 7] = [0x53, 0x8B, 0x5C, 0x24, 0x0C, 0x85, 0xDB];

#[cfg(target_arch = "x86")]
const APT_CALL_FUNCTION_ADDR: usize = 0x0131_3F00;
#[cfg(target_arch = "x86")]
const APT_NATIVE_FUNC_CTOR_ADDR: usize = 0x00F7_8700;
#[cfg(target_arch = "x86")]
const APT_ALLOC_ADDR: usize = 0x012F_2B70;
#[cfg(target_arch = "x86")]
const APT_INTERPRETER_ADDR: usize = 0x01BE_AA38;
#[cfg(target_arch = "x86")]
const APT_STACK_COUNT_ADDR: usize = 0x01BE_AA38;
#[cfg(target_arch = "x86")]
const APT_STACK_BASE_PTR_ADDR: usize = 0x01BE_AA40;
#[cfg(target_arch = "x86")]
const APT_BOOL_FALSE_PTR_ADDR: usize = 0x01BE_9C9C;
#[cfg(target_arch = "x86")]
const APT_BOOL_TRUE_PTR_ADDR: usize = 0x01BE_9CA0;
#[cfg(target_arch = "x86")]
const APT_UNDEFINED_PTR_ADDR: usize = 0x01BE_9234;
#[cfg(target_arch = "x86")]
const APT_FLOAT_CTOR_ADDR: usize = 0x012F_0730;

/// Estimate pixel width of an ActionScript string for `TextField.getTextWidth` (`B51`).
#[must_use]
pub fn estimate_text_width_px(text: &str, font_size_px: f32) -> f32 {
    let sz = if font_size_px > 0.0 { font_size_px } else { 16.0 };
    let mut units = 0.0f32;
    for ch in text.chars() {
        units += match ch {
            ' ' | '\t' => 0.35,
            'i' | 'l' | 'I' | '1' | '.' | ',' | ':' | ';' | '!' | '|' | '\'' => 0.35,
            'W' | 'M' | 'w' | 'm' | '@' | '%' => 0.85,
            'A'..='Z' | '0'..='9' => 0.62,
            _ => 0.55,
        };
    }
    (units * sz).round()
}

/// A registered `addProperty` getter/setter pair on an `AptMemberTable`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertySlot {
    /// Original `AptValue*` receiver passed to `obj.addProperty(...)`.
    pub owner_obj: usize,
    /// `AptFunction*` getter (must be non-zero).
    pub getter: usize,
    /// `AptFunction*` setter (`0` = read-only property per ActionScript 2 spec).
    pub setter: usize,
}

/// Side-table storing `Object.addProperty` registrations keyed by `(member_table_ptr, prop_name)`.
#[derive(Debug, Default)]
pub struct AddPropertyRegistry {
    slots: HashMap<(usize, String), PropertySlot>,
}

impl AddPropertyRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register an ActionScript 2 virtual property.
    /// Returns `false` if `name` is empty or `getter` is null (matches Flash AS2 semantics).
    pub fn register(
        &mut self,
        table: usize,
        owner_obj: usize,
        name: &str,
        getter: usize,
        setter: usize,
    ) -> bool {
        if table == 0 || name.is_empty() || getter == 0 {
            return false;
        }
        self.slots.insert(
            (table, name.to_string()),
            PropertySlot {
                owner_obj,
                getter,
                setter,
            },
        );
        true
    }

    /// Direct lookup on a single `AptMemberTable`.
    #[must_use]
    pub fn lookup(&self, table: usize, name: &str) -> Option<PropertySlot> {
        self.slots.get(&(table, name.to_string())).copied()
    }

    /// Lookup walking a prototype chain via `parent_of(table) -> Option<usize>` (capped at 32 hops
    /// to guard against cyclic `__proto__` chains).
    #[must_use]
    pub fn lookup_chain<F>(
        &self,
        start_table: usize,
        name: &str,
        mut parent_of: F,
    ) -> Option<(usize, PropertySlot)>
    where
        F: FnMut(usize) -> Option<usize>,
    {
        let mut cur = start_table;
        for _ in 0..32 {
            if cur == 0 {
                break;
            }
            if let Some(slot) = self.lookup(cur, name) {
                return Some((cur, slot));
            }
            match parent_of(cur) {
                Some(next) if next != cur && next != 0 => cur = next,
                _ => break,
            }
        }
        None
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

static REGISTRY: Mutex<Option<AddPropertyRegistry>> = Mutex::new(None);

fn with_registry<R>(f: impl FnOnce(&mut AddPropertyRegistry) -> R) -> Option<R> {
    let mut guard = REGISTRY.lock().ok()?;
    let reg = guard.get_or_insert_with(AddPropertyRegistry::new);
    Some(f(reg))
}

#[cfg(target_arch = "x86")]
thread_local! {
    static IN_ACCESSOR: RefCell<Vec<(usize, String)>> = const { RefCell::new(Vec::new()) };
}

#[cfg(target_arch = "x86")]
type GetMemberFn =
    unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const *const u8) -> *mut c_void;
#[cfg(target_arch = "x86")]
type SetMemberFn =
    unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const *const u8, *mut c_void);
#[cfg(target_arch = "x86")]
type CallFunctionFn = unsafe extern "fastcall" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *mut c_void,
    i32,
    u32,
    u32,
);
#[cfg(target_arch = "x86")]
type AptAllocFn = unsafe extern "stdcall" fn(usize) -> *mut c_void;
#[cfg(target_arch = "x86")]
type AptNativeCtorFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, usize) -> *mut c_void;

#[cfg(target_arch = "x86")]
static ORIG_GET_MEMBER: OnceLock<GetMemberFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_SET_MEMBER: OnceLock<SetMemberFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ADD_PROPERTY_FN_OBJ: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "x86")]
static mut ADD_PROPERTY_STORAGE: [u32; 9] = [0; 9];

// B51: pinned native singletons for `getTextWidth` and `setNewTextFormat`, plus a 16-slot
// static `AptFloat` ring (12 bytes each, constructed via `0x012F0730`) for return values.
#[cfg(target_arch = "x86")]
static GET_TEXT_WIDTH_FN_OBJ: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "x86")]
static mut GET_TEXT_WIDTH_STORAGE: [u32; 9] = [0; 9];
#[cfg(target_arch = "x86")]
static SET_NEW_TEXT_FORMAT_FN_OBJ: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "x86")]
static mut SET_NEW_TEXT_FORMAT_STORAGE: [u32; 9] = [0; 9];
#[cfg(target_arch = "x86")]
static FLOAT_RING_IDX: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "x86")]
static mut FLOAT_RING_STORAGE: [[u32; 3]; 16] = [[0; 3]; 16];
#[cfg(target_arch = "x86")]
static mut FLOAT_RING_INIT: [bool; 16] = [false; 16];
static NEW_TEXT_FORMATS: Mutex<Option<HashMap<usize, usize>>> = Mutex::new(None);

/// Extract ASCII string from an `EAStringC*` (`*ea_str + 8` is the NUL-terminated buffer).
#[cfg(target_arch = "x86")]
unsafe fn read_ea_string(ea_str_ptr: *const *const u8) -> Option<String> {
    if ea_str_ptr.is_null() {
        return None;
    }
    let header = unsafe { *ea_str_ptr };
    if header.is_null() {
        return None;
    }
    let cstr = unsafe { header.add(8) };
    let mut len = 0usize;
    while len < 256 {
        if unsafe { *cstr.add(len) } == 0 {
            break;
        }
        len += 1;
    }
    let slice = unsafe { std::slice::from_raw_parts(cstr, len) };
    std::str::from_utf8(slice).ok().map(str::to_string)
}

/// Extract ASCII string from an `AptValue*` (`AptString` type 1 or `AptStringObject` type 0x21).
#[cfg(target_arch = "x86")]
unsafe fn read_apt_value_string(val: *mut c_void) -> Option<String> {
    if val.is_null() {
        return None;
    }
    let flags = unsafe { *(val as *const u32).add(1) };
    if ((flags >> 4) & 1) == 0 {
        return None;
    }
    let ty = (flags as i32) >> 25;
    let str_val = if ty == 1 {
        val
    } else if ty == 0x21 {
        unsafe { *(val as *const *mut c_void).add(8) }
    } else {
        return None;
    };
    if str_val.is_null() {
        return None;
    }
    let ea_str_ptr = unsafe { (str_val as *const *const u8).add(2) };
    unsafe { read_ea_string(ea_str_ptr) }
}

/// Return true if `val` is a callable `AptFunction*` (type tag 9 = native, 0x0B/0x22 = script).
#[cfg(target_arch = "x86")]
unsafe fn is_apt_callable(val: *mut c_void) -> bool {
    if val.is_null() {
        return false;
    }
    let flags = unsafe { *(val as *const u32).add(1) };
    if ((flags >> 4) & 1) == 0 {
        return false;
    }
    let ty = (flags as i32) >> 25;
    // Exclude null (3) and undefined (0) and primitives; allow native/script functions.
    !matches!(ty, 0 | 1 | 3 | 5 | 6 | 7)
}

#[cfg(target_arch = "x86")]
unsafe fn apt_add_ref(val: *mut c_void) {
    if val.is_null() {
        return;
    }
    let vtable = unsafe { *(val as *const *const usize) };
    if vtable.is_null() {
        return;
    }
    let add_ref: unsafe extern "fastcall" fn(*mut c_void, *mut c_void) =
        unsafe { std::mem::transmute(*vtable) };
    unsafe { add_ref(val, std::ptr::null_mut()) };
}

#[cfg(target_arch = "x86")]
unsafe fn apt_release(val: *mut c_void) {
    if val.is_null() {
        return;
    }
    let vtable = unsafe { *(val as *const *const usize) };
    if vtable.is_null() {
        return;
    }
    let release: unsafe extern "fastcall" fn(*mut c_void, *mut c_void) =
        unsafe { std::mem::transmute(*vtable.add(1)) };
    unsafe { release(val, std::ptr::null_mut()) };
}

#[cfg(target_arch = "x86")]
unsafe fn apt_get_member_table(val: *mut c_void) -> usize {
    if val.is_null() {
        return 0;
    }
    let vtable = unsafe { *(val as *const *const usize) };
    if vtable.is_null() {
        return 0;
    }
    let get_tbl: unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> *mut c_void =
        unsafe { std::mem::transmute(*vtable.add(2)) };
    unsafe { get_tbl(val, std::ptr::null_mut()) as usize }
}

/// Parent member table via `*(table + 8)` (`__proto__` / `prototype` `AptValue*`).
#[cfg(target_arch = "x86")]
unsafe fn parent_member_table(table: usize) -> Option<usize> {
    if table == 0 {
        return None;
    }
    let proto_obj = unsafe { *((table as *const *mut c_void).add(2)) };
    if proto_obj.is_null() {
        return None;
    }
    let next = unsafe { apt_get_member_table(proto_obj) };
    if next != 0 { Some(next) } else { None }
}

/// Native ActionScript method: `Object.prototype.addProperty(name, getter, setter) -> Boolean`.
#[cfg(target_arch = "x86")]
unsafe extern "C" fn apt_native_add_property(
    this_obj: *mut c_void,
    argc: i32,
) -> *mut c_void {
    let ret_false = unsafe { *(APT_BOOL_FALSE_PTR_ADDR as *const *mut c_void) };
    let ret_true = unsafe { *(APT_BOOL_TRUE_PTR_ADDR as *const *mut c_void) };
    if this_obj.is_null() || argc < 2 {
        return ret_false;
    }
    let count = unsafe { *(APT_STACK_COUNT_ADDR as *const i32) };
    let base = unsafe { *(APT_STACK_BASE_PTR_ADDR as *const *mut *mut c_void) };
    if base.is_null() || count < argc {
        return ret_false;
    }
    // APT pushes args so top-of-stack is arg[0] (name), [-2] is arg[1] (getter), [-3] is arg[2] (setter).
    let arg_name = unsafe { *base.offset((count - 1) as isize) };
    let arg_getter = unsafe { *base.offset((count - 2) as isize) };
    let arg_setter = if argc >= 3 {
        unsafe { *base.offset((count - 3) as isize) }
    } else {
        std::ptr::null_mut()
    };

    let Some(name) = (unsafe { read_apt_value_string(arg_name) }) else {
        return ret_false;
    };
    if !unsafe { is_apt_callable(arg_getter) } {
        return ret_false;
    }
    let setter_ptr = if unsafe { is_apt_callable(arg_setter) } {
        arg_setter as usize
    } else {
        0
    };
    let table = unsafe { apt_get_member_table(this_obj) };
    if table == 0 {
        return ret_false;
    }

    let ok = with_registry(|reg| {
        reg.register(table, this_obj as usize, &name, arg_getter as usize, setter_ptr)
    })
    .unwrap_or(false);
    if ok {
        unsafe {
            apt_add_ref(arg_getter);
            if setter_ptr != 0 {
                apt_add_ref(setter_ptr as *mut c_void);
            }
        }
        ret_true
    } else {
        ret_false
    }
}

/// Lazily construct the singleton `AptNativeFunction*` wrapping `apt_native_add_property`.
#[cfg(target_arch = "x86")]
unsafe fn get_or_create_add_property_fn() -> *mut c_void {
    let cached = ADD_PROPERTY_FN_OBJ.load(Ordering::Acquire);
    if cached != 0 {
        return cached as *mut c_void;
    }
    let ctor: AptNativeCtorFn = unsafe { std::mem::transmute(APT_NATIVE_FUNC_CTOR_ADDR) };
    let mem = std::ptr::addr_of_mut!(ADD_PROPERTY_STORAGE) as *mut c_void;
    let fn_obj = unsafe {
        ctor(
            mem,
            std::ptr::null_mut(),
            apt_native_add_property as *const () as usize,
        )
    };
    if fn_obj.is_null() {
        return std::ptr::null_mut();
    }
    // Pin refcount so GC never collects our static built-in singleton (matches `0x01BE91DC`).
    unsafe {
        let flags_ptr = (fn_obj as *mut u32).add(1);
        *flags_ptr = (*flags_ptr & 0xFF07_FFFF) | 0x0004_0000;
        apt_add_ref(fn_obj);
    }
    ADD_PROPERTY_FN_OBJ.store(fn_obj as usize, Ordering::Release);
    fn_obj
}

#[cfg(target_arch = "x86")]
unsafe fn make_apt_float(value: f32) -> *mut c_void {
    type FloatCtorFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void);
    let slot = FLOAT_RING_IDX.fetch_add(1, Ordering::Relaxed) & 15;
    unsafe {
        let ptr = FLOAT_RING_STORAGE[slot].as_mut_ptr() as *mut c_void;
        if !FLOAT_RING_INIT[slot] {
            let ctor: FloatCtorFn = std::mem::transmute(APT_FLOAT_CTOR_ADDR);
            ctor(ptr, std::ptr::null_mut());
            let flags_ptr = (ptr as *mut u32).add(1);
            *flags_ptr = (*flags_ptr & 0xFF07_FFFF) | 0x0004_0000;
            apt_add_ref(ptr);
            FLOAT_RING_INIT[slot] = true;
        }
        *(ptr as *mut f32).add(2) = value;
        ptr
    }
}

/// Native ActionScript method (`B51`): `TextField.getTextWidth([str]) -> Number`.
#[cfg(target_arch = "x86")]
unsafe extern "C" fn apt_native_get_text_width(
    this_obj: *mut c_void,
    argc: i32,
) -> *mut c_void {
    let mut text = String::new();
    if argc >= 1 {
        let count = unsafe { *(APT_STACK_COUNT_ADDR as *const i32) };
        let base = unsafe { *(APT_STACK_BASE_PTR_ADDR as *const *mut *mut c_void) };
        if !base.is_null() && count >= 1 {
            let arg0 = unsafe { *base.offset((count - 1) as isize) };
            if let Some(s) = unsafe { read_apt_value_string(arg0) } {
                text = s;
            }
        }
    }
    if text.is_empty() && !this_obj.is_null() {
        let table = unsafe { apt_get_member_table(this_obj) };
        if table != 0
            && let Some(orig) = ORIG_GET_MEMBER.get()
        {
            // Minimal stack EAStringC header for `"text\0"` (8-byte header + NUL-terminated ASCII). It must be
            // writable: `GetMember` (0x0130F100) caches the key's hash in the header (`+6`, the write at
            // 0x0130F120); a `static` lands in the exe's read-only data and faulted there (Harbour D2 /
            // Beachhead D2, round BC1-FIX-08).
            #[repr(C, align(4))]
            struct EaTextKey {
                hdr: [u32; 2],
                buf: [u8; 8],
            }
            let mut key_text = EaTextKey {
                hdr: [4, 4],
                buf: *b"text\0\0\0\0",
            };
            let key_ptr: *const u8 = (&raw mut key_text).cast_const().cast();
            let val = unsafe { orig(table as *mut c_void, std::ptr::null_mut(), &key_ptr) };
            if let Some(s) = unsafe { read_apt_value_string(val) } {
                text = s;
            }
        }
    }
    let width = estimate_text_width_px(&text, 16.0);
    unsafe { make_apt_float(width) }
}

/// Native ActionScript method (`B51`): `TextField.setNewTextFormat(textFormat) -> undefined`.
#[cfg(target_arch = "x86")]
unsafe extern "C" fn apt_native_set_new_text_format(
    this_obj: *mut c_void,
    argc: i32,
) -> *mut c_void {
    if !this_obj.is_null() && argc >= 1 {
        let count = unsafe { *(APT_STACK_COUNT_ADDR as *const i32) };
        let base = unsafe { *(APT_STACK_BASE_PTR_ADDR as *const *mut *mut c_void) };
        if !base.is_null() && count >= 1 {
            let fmt = unsafe { *base.offset((count - 1) as isize) };
            let table = unsafe { apt_get_member_table(this_obj) };
            if table != 0 && !fmt.is_null() {
                unsafe { apt_add_ref(fmt) };
                if let Ok(mut guard) = NEW_TEXT_FORMATS.lock() {
                    let map = guard.get_or_insert_with(HashMap::new);
                    if let Some(prev) = map.insert(table, fmt as usize)
                        && prev != 0
                    {
                        unsafe { apt_release(prev as *mut c_void) };
                    }
                }
            }
        }
    }
    unsafe { *(APT_UNDEFINED_PTR_ADDR as *const *mut c_void) }
}

#[cfg(target_arch = "x86")]
unsafe fn get_or_create_pinned_fn(
    cache: &AtomicUsize,
    storage: *mut [u32; 9],
    cb: usize,
) -> *mut c_void {
    let cached = cache.load(Ordering::Acquire);
    if cached != 0 {
        return cached as *mut c_void;
    }
    let ctor: AptNativeCtorFn = unsafe { std::mem::transmute(APT_NATIVE_FUNC_CTOR_ADDR) };
    let fn_obj = unsafe { ctor(storage.cast(), std::ptr::null_mut(), cb) };
    if fn_obj.is_null() {
        return std::ptr::null_mut();
    }
    unsafe {
        let flags_ptr = (fn_obj as *mut u32).add(1);
        *flags_ptr = (*flags_ptr & 0xFF07_FFFF) | 0x0004_0000;
        apt_add_ref(fn_obj);
    }
    cache.store(fn_obj as usize, Ordering::Release);
    fn_obj
}

#[cfg(target_arch = "x86")]
unsafe fn get_or_create_get_text_width_fn() -> *mut c_void {
    unsafe {
        get_or_create_pinned_fn(
            &GET_TEXT_WIDTH_FN_OBJ,
            std::ptr::addr_of_mut!(GET_TEXT_WIDTH_STORAGE),
            apt_native_get_text_width as *const () as usize,
        )
    }
}

#[cfg(target_arch = "x86")]
unsafe fn get_or_create_set_new_text_format_fn() -> *mut c_void {
    unsafe {
        get_or_create_pinned_fn(
            &SET_NEW_TEXT_FORMAT_FN_OBJ,
            std::ptr::addr_of_mut!(SET_NEW_TEXT_FORMAT_STORAGE),
            apt_native_set_new_text_format as *const () as usize,
        )
    }
}

#[cfg(target_arch = "x86")]
unsafe fn invoke_apt_getter(this_obj: *mut c_void, getter_fn: *mut c_void) -> *mut c_void {
    let call_fn: CallFunctionFn = unsafe { std::mem::transmute(APT_CALL_FUNCTION_ADDR) };
    let before = unsafe { *(APT_STACK_COUNT_ADDR as *const i32) };
    unsafe {
        call_fn(
            APT_INTERPRETER_ADDR as *mut c_void,
            std::ptr::null_mut(),
            this_obj,
            getter_fn,
            0,
            0,
            0,
        );
    }
    let after = unsafe { *(APT_STACK_COUNT_ADDR as *const i32) };
    let base = unsafe { *(APT_STACK_BASE_PTR_ADDR as *const *mut *mut c_void) };
    if !base.is_null() && after > before && after > 0 {
        let res = unsafe { *base.offset((after - 1) as isize) };
        unsafe { *(APT_STACK_COUNT_ADDR as *mut i32) = after - 1 };
        res
    } else {
        unsafe { *(APT_UNDEFINED_PTR_ADDR as *const *mut c_void) }
    }
}

#[cfg(target_arch = "x86")]
unsafe fn invoke_apt_setter(
    this_obj: *mut c_void,
    setter_fn: *mut c_void,
    val: *mut c_void,
) {
    let call_fn: CallFunctionFn = unsafe { std::mem::transmute(APT_CALL_FUNCTION_ADDR) };
    let count_ptr = APT_STACK_COUNT_ADDR as *mut i32;
    let base = unsafe { *(APT_STACK_BASE_PTR_ADDR as *const *mut *mut c_void) };
    if base.is_null() {
        return;
    }
    let before = unsafe { *count_ptr };
    unsafe {
        apt_add_ref(val);
        *base.offset(before as isize) = val;
        *count_ptr = before + 1;
        call_fn(
            APT_INTERPRETER_ADDR as *mut c_void,
            std::ptr::null_mut(),
            this_obj,
            setter_fn,
            1,
            0,
            0,
        );
        let after = *count_ptr;
        if after > before && after > 0 {
            let popped = *base.offset((after - 1) as isize);
            apt_release(popped);
            *count_ptr = after - 1;
        }
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_get_member(
    this: *mut c_void,
    edx: *mut c_void,
    name_ptr: *const *const u8,
) -> *mut c_void {
    if let Some(name) = unsafe { read_ea_string(name_ptr) } {
        let table = this as usize;
        if matches!(
            name.as_str(),
            "addProperty" | "getTextWidth" | "setNewTextFormat"
        ) {
            let orig_val = if let Some(orig) = ORIG_GET_MEMBER.get() {
                unsafe { orig(this, edx, name_ptr) }
            } else {
                std::ptr::null_mut()
            };
            if !orig_val.is_null() {
                return orig_val;
            }
            return match name.as_str() {
                "addProperty" => unsafe { get_or_create_add_property_fn() },
                "getTextWidth" => unsafe { get_or_create_get_text_width_fn() },
                "setNewTextFormat" => unsafe { get_or_create_set_new_text_format_fn() },
                _ => std::ptr::null_mut(),
            };
        }

        let slot = with_registry(|reg| reg.lookup(table, &name)).flatten();
        if let Some(slot) = slot {
            let already_in = IN_ACCESSOR.with(|v| {
                v.borrow().iter().any(|(t, n)| *t == table && n == &name)
            });
            if !already_in {
                IN_ACCESSOR.with(|v| v.borrow_mut().push((table, name.clone())));
                let res = unsafe {
                    invoke_apt_getter(slot.owner_obj as *mut c_void, slot.getter as *mut c_void)
                };
                IN_ACCESSOR.with(|v| {
                    v.borrow_mut().pop();
                });
                return res;
            }
        }
    }

    if let Some(orig) = ORIG_GET_MEMBER.get() {
        unsafe { orig(this, edx, name_ptr) }
    } else {
        std::ptr::null_mut()
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_set_member(
    this: *mut c_void,
    edx: *mut c_void,
    name_ptr: *const *const u8,
    val: *mut c_void,
) {
    if !val.is_null() {
        if let Some(name) = unsafe { read_ea_string(name_ptr) } {
            let table = this as usize;
            let hit = with_registry(|reg| {
                reg.lookup_chain(table, &name, |t| unsafe { parent_member_table(t) })
            })
            .flatten();
            if let Some((owner_table, slot)) = hit {
                let already_in = IN_ACCESSOR.with(|v| {
                    v.borrow()
                        .iter()
                        .any(|(t, n)| *t == owner_table && n == &name)
                });
                if !already_in {
                    if slot.setter == 0 {
                        // Read-only property: silently ignore writes per ActionScript 2 spec.
                        return;
                    }
                    IN_ACCESSOR.with(|v| v.borrow_mut().push((owner_table, name.clone())));
                    unsafe {
                        invoke_apt_setter(
                            slot.owner_obj as *mut c_void,
                            slot.setter as *mut c_void,
                            val,
                        );
                    }
                    IN_ACCESSOR.with(|v| {
                        v.borrow_mut().pop();
                    });
                    return;
                }
            }
        }
    }

    if let Some(orig) = ORIG_SET_MEMBER.get() {
        unsafe { orig(this, edx, name_ptr, val) };
    }
}

/// Install the `APT-AP1` (`Object.addProperty`) hooks for console eras (`Bfbc1`, `Bf1943`).
/// Returns `(installed, expected)`.
#[cfg(target_arch = "x86")]
pub unsafe fn install(initial_mode: ModeId) -> (usize, usize) {
    if !matches!(initial_mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        return (0, 0);
    }
    let mut installed = 0usize;
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            APT_GET_MEMBER_ADDR,
            &APT_GET_MEMBER_PROLOGUE,
            detour_get_member as *const c_void,
        )
    } {
        let _ = ORIG_GET_MEMBER
            .set(unsafe { std::mem::transmute::<*const c_void, GetMemberFn>(tramp) });
        installed += 1;
    }
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            APT_SET_MEMBER_ADDR,
            &APT_SET_MEMBER_PROLOGUE,
            detour_set_member as *const c_void,
        )
    } {
        let _ = ORIG_SET_MEMBER
            .set(unsafe { std::mem::transmute::<*const c_void, SetMemberFn>(tramp) });
        installed += 1;
    }
    (installed, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_rejects_empty_name_or_null_getter() {
        let mut reg = AddPropertyRegistry::new();
        assert!(!reg.register(0, 0x1000, "enabled", 0x2000, 0x3000));
        assert!(!reg.register(0x1008, 0x1000, "", 0x2000, 0x3000));
        assert!(!reg.register(0x1008, 0x1000, "enabled", 0, 0x3000));
        assert!(reg.is_empty());
    }

    #[test]
    fn lookup_direct_and_prototype_chain() {
        let mut reg = AddPropertyRegistry::new();
        assert!(reg.register(0x2008, 0x2000, "enabled", 0xAAA0, 0xBBB0));

        // Direct lookup on prototype
        let direct = reg.lookup(0x2008, "enabled").expect("direct hit");
        assert_eq!(direct.getter, 0xAAA0);
        assert_eq!(direct.setter, 0xBBB0);

        // Inherited lookup from instance -> prototype
        let inherited = reg
            .lookup_chain(0x1008, "enabled", |t| if t == 0x1008 { Some(0x2008) } else { None })
            .expect("inherited hit");
        assert_eq!(inherited.0, 0x2008);
        assert_eq!(inherited.1.owner_obj, 0x2000);
    }

    #[test]
    fn readonly_property_has_zero_setter() {
        let mut reg = AddPropertyRegistry::new();
        assert!(reg.register(0x3008, 0x3000, "progress", 0xCCC0, 0));
        let slot = reg.lookup(0x3008, "progress").unwrap();
        assert_eq!(slot.setter, 0);
    }

    #[test]
    fn overwrite_replaces_existing_accessor() {
        let mut reg = AddPropertyRegistry::new();
        assert!(reg.register(0x4008, 0x4000, "x", 0x1110, 0x2220));
        assert!(reg.register(0x4008, 0x4000, "x", 0x3330, 0x4440));
        assert_eq!(reg.len(), 1);
        let slot = reg.lookup(0x4008, "x").unwrap();
        assert_eq!(slot.getter, 0x3330);
        assert_eq!(slot.setter, 0x4440);
    }

    #[test]
    fn prototype_cycle_terminates_cleanly() {
        let reg = AddPropertyRegistry::new();
        let hit = reg.lookup_chain(0x1008, "missing", |t| {
            if t == 0x1008 { Some(0x2008) } else { Some(0x1008) }
        });
        assert!(hit.is_none());
    }

    #[test]
    fn b51_get_text_width_estimates_proportional_pixels() {
        assert_eq!(estimate_text_width_px("", 16.0), 0.0);
        let narrow = estimate_text_width_px("iiii", 16.0);
        let wide = estimate_text_width_px("WWWW", 16.0);
        assert!(wide > narrow * 2.0, "wide={wide} narrow={narrow}");
        assert_eq!(estimate_text_width_px("00:45", 16.0), 45.0);
        assert_eq!(estimate_text_width_px("00:45", 0.0), 45.0);
    }
}
