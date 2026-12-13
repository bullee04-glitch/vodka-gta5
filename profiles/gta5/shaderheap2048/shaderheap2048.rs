//! shaderheap2048 - force NVIDIA shader heap setting 0x001ABC0F to 2048 MiB
//! (value 2048 << 20 = 0x80000000, the same encoding CNF `larp nv-profile
//! --mb 2048` writes) for a target executable's driver profile.
//!
//! Usage: shaderheap2048 [--check] [exe-path ...]
//!   default exe: %LOCALAPPDATA%\VODKA\vodka.exe
//! Exit: 0 = set to 2048 MiB (already or written), 1 = failed,
//!       2 = needs administrator (write refused), 3 = no NVAPI here,
//!       4 = --check only: not at 2048 MiB.
//! The application is put into the "Larp (shader heap)" driver profile if the
//! driver has no profile for it yet (same profile CNF uses for larp.exe).

use std::ffi::c_void;
use std::ptr;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
}

type Status = i32;
const NVAPI_OK: Status = 0;
const SETTING_NOT_FOUND: Status = -160;
const PROFILE_NOT_FOUND: Status = -163;
const EXECUTABLE_NOT_FOUND: Status = -166;
const INVALID_USER_PRIVILEGE: Status = -137;

const SHADER_HEAP_SETTING: u32 = 0x001A_BC0F;
const TARGET_MB: u32 = 2048;
const PROFILE_NAME: &str = "Larp (shader heap)";

const NVAPI_UNICODE_STRING_MAX: usize = 2048;
const UNION_BYTES: usize = 4100;

#[repr(C)]
struct Profile {
    version: u32,
    name: [u16; NVAPI_UNICODE_STRING_MAX],
    gpu_support: u32,
    is_predefined: u32,
    num_apps: u32,
    num_settings: u32,
}

#[repr(C)]
struct Setting {
    version: u32,
    name: [u16; NVAPI_UNICODE_STRING_MAX],
    id: u32,
    ty: i32,
    location: i32,
    is_current_predefined: u32,
    is_predefined_valid: u32,
    predefined: [u8; UNION_BYTES],
    current: [u8; UNION_BYTES],
}

#[repr(C)]
struct AppV4 {
    version: u32,
    is_predefined: u32,
    app_name: [u16; NVAPI_UNICODE_STRING_MAX],
    user_friendly_name: [u16; NVAPI_UNICODE_STRING_MAX],
    launcher: [u16; NVAPI_UNICODE_STRING_MAX],
    file_in_folder: [u16; NVAPI_UNICODE_STRING_MAX],
    bitvector: u32,
    command_line: [u16; NVAPI_UNICODE_STRING_MAX],
}

const _: () = assert!(std::mem::size_of::<Profile>() == 4116);
const _: () = assert!(std::mem::size_of::<Setting>() == 12320);
const _: () = assert!(std::mem::size_of::<AppV4>() == 20492);

const PROFILE_VER: u32 = std::mem::size_of::<Profile>() as u32 | (1 << 16);
const SETTING_VER: u32 = std::mem::size_of::<Setting>() as u32 | (1 << 16);
const APP_VER: u32 = std::mem::size_of::<AppV4>() as u32 | (4 << 16);

type FnQueryInterface = unsafe extern "system" fn(u32) -> *mut c_void;
type FnInitialize = unsafe extern "system" fn() -> Status;
type FnCreateSession = unsafe extern "system" fn(*mut *mut c_void) -> Status;
type FnSession1 = unsafe extern "system" fn(*mut c_void) -> Status;
type FnFindByName = unsafe extern "system" fn(*mut c_void, *const u16, *mut *mut c_void) -> Status;
type FnCreateProfile = unsafe extern "system" fn(*mut c_void, *mut Profile, *mut *mut c_void) -> Status;
type FnFindAppByName = unsafe extern "system" fn(*mut c_void, *const u16, *mut *mut c_void, *mut AppV4) -> Status;
type FnCreateApp = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut AppV4) -> Status;
type FnGetSetting = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut Setting, *mut u32) -> Status;
type FnSetSetting = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut Setting) -> Status;

const ID_INITIALIZE: u32 = 0x0150E828;
const ID_CREATE_SESSION: u32 = 0x0694D52E;
const ID_DESTROY_SESSION: u32 = 0xDAD9CFF8;
const ID_LOAD_SETTINGS: u32 = 0x375DBD6B;
const ID_SAVE_SETTINGS: u32 = 0xFCBC7E14;
const ID_FIND_PROFILE_BY_NAME: u32 = 0x7E4A9A0B;
const ID_CREATE_PROFILE: u32 = 0xCC176068;
const ID_FIND_APP_BY_NAME: u32 = 0xEEE566B2;
const ID_CREATE_APP: u32 = 0x4347A9DE;
const ID_GET_SETTING: u32 = 0xEA99498D;
const ID_SET_SETTING: u32 = 0x577DD202;

struct Api {
    _module: *mut c_void,
    initialize: FnInitialize,
    create_session: FnCreateSession,
    destroy_session: FnSession1,
    load_settings: FnSession1,
    save_settings: FnSession1,
    find_profile_by_name: FnFindByName,
    create_profile: FnCreateProfile,
    find_app_by_name: FnFindAppByName,
    create_app: FnCreateApp,
    get_setting: FnGetSetting,
    set_setting: FnSetSetting,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn load_api() -> Result<Api, String> {
    let name = wide("nvapi64.dll");
    let module = unsafe { LoadLibraryW(name.as_ptr()) };
    if module.is_null() {
        return Err("nvapi64.dll not loaded (no NVIDIA driver?)".into());
    }
    let query_ptr = unsafe { GetProcAddress(module, b"nvapi_QueryInterface\0".as_ptr()) };
    if query_ptr.is_null() {
        return Err("nvapi_QueryInterface export not found".into());
    }
    let query: FnQueryInterface = unsafe { std::mem::transmute(query_ptr) };
    let get = |id: u32, what: &str| -> Result<*mut c_void, String> {
        let p = unsafe { query(id) };
        if p.is_null() {
            Err(format!("NvAPI_QueryInterface({what} {id:#010x}) returned null"))
        } else {
            Ok(p)
        }
    };
    macro_rules! cast {
        ($id:expr, $ty:ty, $what:expr) => {
            unsafe { std::mem::transmute::<*mut c_void, $ty>(get($id, $what)?) }
        };
    }
    Ok(Api {
        _module: module,
        initialize: cast!(ID_INITIALIZE, FnInitialize, "Initialize"),
        create_session: cast!(ID_CREATE_SESSION, FnCreateSession, "DRS_CreateSession"),
        destroy_session: cast!(ID_DESTROY_SESSION, FnSession1, "DRS_DestroySession"),
        load_settings: cast!(ID_LOAD_SETTINGS, FnSession1, "DRS_LoadSettings"),
        save_settings: cast!(ID_SAVE_SETTINGS, FnSession1, "DRS_SaveSettings"),
        find_profile_by_name: cast!(ID_FIND_PROFILE_BY_NAME, FnFindByName, "DRS_FindProfileByName"),
        create_profile: cast!(ID_CREATE_PROFILE, FnCreateProfile, "DRS_CreateProfile"),
        find_app_by_name: cast!(ID_FIND_APP_BY_NAME, FnFindAppByName, "DRS_FindApplicationByName"),
        create_app: cast!(ID_CREATE_APP, FnCreateApp, "DRS_CreateApplication"),
        get_setting: cast!(ID_GET_SETTING, FnGetSetting, "DRS_GetSetting"),
        set_setting: cast!(ID_SET_SETTING, FnSetSetting, "DRS_SetSetting"),
    })
}

fn refuse(status: Status, what: &str) -> i32 {
    if status == INVALID_USER_PRIVILEGE {
        println!("shader heap: {what} refused without administrator rights (status {status})");
        2
    } else {
        println!("shader heap: {what} failed (status {status:#010x})");
        1
    }
}

fn run_one(api: &Api, session: *mut c_void, exe: &str, check_only: bool) -> i32 {
    let target: u32 = TARGET_MB << 20;
    let full = wide(exe);
    let mut profile: *mut c_void = ptr::null_mut();
    let mut app: AppV4 = unsafe { std::mem::zeroed() };
    app.version = APP_VER;
    let found = unsafe { (api.find_app_by_name)(session, full.as_ptr(), &mut profile, &mut app) };
    let mut added = false;
    if found == EXECUTABLE_NOT_FOUND {
        if check_only {
            println!("shader heap: no driver profile for {exe} yet (not set)");
            return 4;
        }
        let pname = wide(PROFILE_NAME);
        let st = unsafe { (api.find_profile_by_name)(session, pname.as_ptr(), &mut profile) };
        if st == PROFILE_NOT_FOUND {
            let mut prof: Profile = unsafe { std::mem::zeroed() };
            prof.version = PROFILE_VER;
            prof.name[..pname.len() - 1].copy_from_slice(&pname[..pname.len() - 1]);
            let st = unsafe { (api.create_profile)(session, &mut prof, &mut profile) };
            if st != NVAPI_OK {
                return refuse(st, "DRS_CreateProfile");
            }
        } else if st != NVAPI_OK {
            return refuse(st, "DRS_FindProfileByName");
        }
        let base = exe.rsplit(['\\', '/']).next().unwrap_or(exe);
        let bname = wide(base);
        let mut new_app: AppV4 = unsafe { std::mem::zeroed() };
        new_app.version = APP_VER;
        new_app.app_name[..bname.len() - 1].copy_from_slice(&bname[..bname.len() - 1]);
        let st = unsafe { (api.create_app)(session, profile, &mut new_app) };
        if st != NVAPI_OK {
            return refuse(st, "DRS_CreateApplication");
        }
        added = true;
    } else if found != NVAPI_OK {
        return refuse(found, "DRS_FindApplicationByName");
    }

    let mut setting: Setting = unsafe { std::mem::zeroed() };
    setting.version = SETTING_VER;
    let mut extra: u32 = 0;
    let gst = unsafe { (api.get_setting)(session, profile, SHADER_HEAP_SETTING, &mut setting, &mut extra) };
    let before: u32 = match gst {
        NVAPI_OK if setting.ty == 0 => u32::from_le_bytes(setting.current[0..4].try_into().unwrap()),
        NVAPI_OK => {
            println!("shader heap: setting is of type {}, not a DWORD", setting.ty);
            return 1;
        }
        SETTING_NOT_FOUND => 0,
        _ => return refuse(gst, "DRS_GetSetting"),
    };

    if before == target && !added {
        println!("shader heap: already {TARGET_MB} MiB for {exe} ({SHADER_HEAP_SETTING:#010x} = {before:#010x})");
        return 0;
    }
    if check_only {
        println!("shader heap: {exe} is at {before:#010x}, target {TARGET_MB} MiB ({target:#010x})");
        return 4;
    }

    let mut set: Setting = unsafe { std::mem::zeroed() };
    set.version = SETTING_VER;
    set.id = SHADER_HEAP_SETTING;
    set.current[0..4].copy_from_slice(&target.to_le_bytes());
    let st = unsafe { (api.set_setting)(session, profile, &mut set) };
    if st != NVAPI_OK {
        return refuse(st, "DRS_SetSetting");
    }
    let st = unsafe { (api.save_settings)(session) };
    if st != NVAPI_OK {
        return refuse(st, "DRS_SaveSettings");
    }
    println!("shader heap: forced to {TARGET_MB} MiB for {exe} ({SHADER_HEAP_SETTING:#010x}: {before:#010x} -> {target:#010x})");
    0
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let check_only = args.iter().any(|a| a == "--check");
    let mut exes: Vec<String> = args.iter().filter(|a| !a.starts_with("--")).cloned().collect();
    if exes.is_empty() {
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        exes.push(format!("{local}\\VODKA\\vodka.exe"));
    }
    let api = match load_api() {
        Ok(a) => a,
        Err(e) => {
            println!("shader heap: nothing to set here ({e})");
            std::process::exit(3);
        }
    };
    if unsafe { (api.initialize)() } != NVAPI_OK {
        println!("shader heap: NvAPI_Initialize failed");
        std::process::exit(3);
    }
    let mut session: *mut c_void = ptr::null_mut();
    let code = 'outer: {
        if unsafe { (api.create_session)(&mut session) } != NVAPI_OK {
            break 'outer 1;
        }
        if unsafe { (api.load_settings)(session) } != NVAPI_OK {
            break 'outer 1;
        }
        let mut worst = 0;
        for exe in &exes {
            let c = run_one(&api, session, exe, check_only);
            if c != 0 {
                worst = if worst == 0 || c == 2 { c } else { worst };
            }
        }
        worst
    };
    if !session.is_null() {
        unsafe { (api.destroy_session)(session) };
    }
    std::process::exit(code);
}
