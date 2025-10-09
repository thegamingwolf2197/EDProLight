use libc::c_void;
use libloading::{os::windows::Symbol, Library};
use log::debug;
use std::ffi::OsStr;
use std::iter::once;
use std::os::windows::ffi::OsStrExt;
use winapi::ctypes::wchar_t;
use winapi::shared::minwindef::DWORD;
use winapi::um::winnt::HRESULT;
use winreg::enums::HKEY_LOCAL_MACHINE;
use winreg::RegKey;

type DeviceHandle = *const c_void;

type InitializeFn = unsafe extern "C" fn(wszPluginName: *const wchar_t) -> HRESULT;
type EnumerateFn =
    unsafe extern "C" fn(pfnCb: EnumerateCallbackFn, pCtxt: &mut DirectOutput) -> HRESULT;
type EnumerateCallbackFn = extern "C" fn(hDevice: DeviceHandle, pCtxt: &mut DirectOutput);
type AddPageFn = unsafe extern "C" fn(
    hDevice: DeviceHandle,
    dwPage: DWORD,
    wszDebugName: *const wchar_t,
    dwFlags: DWORD,
) -> HRESULT;
type SetLedFn = unsafe extern "C" fn(
    hDevice: DeviceHandle,
    dwPage: DWORD,
    dwIndex: DWORD,
    dwValue: DWORD,
) -> HRESULT;

// NEW: set string on the MFD
type SetStringFn = unsafe extern "C" fn(
    hDevice: DeviceHandle,
    dwPage: DWORD,
    dwIndex: DWORD,
    cchValue: DWORD,
    wszValue: *const wchar_t,
) -> HRESULT;

const FLAG_SET_AS_ACTIVE: DWORD = 1;

// Updated branding
const PLUGIN_NAME: &str = "EDProLight";
const PAGE_ID: DWORD = 1;

const REGISTRY_KEY_NAME: &str = r"DirectOutput";
const REGISTRY_KEY_PATH: &str = r"SOFTWARE\Logitech\DirectOutput";

/// An instance of a safe wrapper around the Saitek DirectOutput library.
pub struct DirectOutput {
    // Keep the Library alive so function symbols remain valid.
    #[allow(dead_code)]
    library: Library,
    initialize_fn: Symbol<InitializeFn>,
    enumerate_fn: Symbol<EnumerateFn>,
    add_page_fn: Symbol<AddPageFn>,
    set_led_fn: Symbol<SetLedFn>,
    // NEW
    set_string_fn: Symbol<SetStringFn>,

    device: DeviceHandle,
}

impl DirectOutput {
    /// Returns a new instance of the library loaded from its default
    /// installation location. Panics if the library cannot be loaded.
    pub fn load() -> Self {
        let library = Self::load_library();
        let initialize_fn = Self::get_library_symbol(&library, b"DirectOutput_Initialize");
        let enumerate_fn = Self::get_library_symbol(&library, b"DirectOutput_Enumerate");
        let add_page_fn = Self::get_library_symbol(&library, b"DirectOutput_AddPage");
        let set_led_fn = Self::get_library_symbol(&library, b"DirectOutput_SetLed");
        // NEW
        let set_string_fn = Self::get_library_symbol(&library, b"DirectOutput_SetString");

        Self {
            library,
            initialize_fn,
            enumerate_fn,
            add_page_fn,
            set_led_fn,
            set_string_fn,
            device: std::ptr::null(),
        }
    }

    fn load_library() -> Library {
        let path = Self::directoutput_dll_path().expect(
            "Could not find path for DirectOutput.dll in registry; are the drivers installed?",
        );

        unsafe { Library::new(path).expect("Could not load DirectOutput.dll") }
    }

    fn directoutput_dll_path() -> std::io::Result<String> {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let key = hklm.open_subkey(REGISTRY_KEY_PATH)?;
        let path: String = key.get_value(REGISTRY_KEY_NAME)?;
        debug!("DirectOutput DLL path = {:?}", path);
        Ok(path)
    }

    /// Given a function name returns a symbol for that function in the
    /// DirectOutput library. Panics if the symbol cannot be found.
    fn get_library_symbol<T>(library: &Library, symbol: &[u8]) -> Symbol<T> {
        unsafe { library.get::<T>(symbol).unwrap().into_raw() }
    }

    /// Initializes the underlying library. This must be called before any
    /// other methods can be called. Panics if the initialization fails.
    pub fn initialize(&self) {
        unsafe {
            let result = (self.initialize_fn)(Self::win32_string(PLUGIN_NAME).as_ptr());
            debug!("DirectOutput_Initialize result = {:?}", result);

            if result != 0 {
                panic!("Could not initialize the DirectOutput library");
            }
        }
    }

    /// Enumerates the connected Saitek devices and selects the last given
    /// device (X52 Pro assumed). Panics if the enumeration fails.
    pub fn enumerate(&mut self) {
        extern "C" fn callback(device: DeviceHandle, target: &mut DirectOutput) {
            debug!("DirectOutput_Enumerate device = {:?}", device);
            target.device = device;
        }

        unsafe {
            let result = (self.enumerate_fn)(callback, self);
            debug!("DirectOutput_Enumerate result = {:?}", result);

            if result != 0 {
                panic!("Could not enumerate devices with DirectOutput");
            }
        }
    }

    /// Adds a display page to the device and sets it active. Panics on failure.
    pub fn add_page(&self) {
        // Despite SDK docs, passing null name causes the page not to activate reliably.
        let debug_name = Self::win32_string(PLUGIN_NAME).as_ptr();

        unsafe {
            let result = (self.add_page_fn)(self.device, PAGE_ID, debug_name, FLAG_SET_AS_ACTIVE);
            debug!("DirectOutput_AddPage result = {:?}", result);

            if result != 0 {
                panic!("Could not add page with DirectOutput");
            }
        }
    }

    /// Activates or deactivates the LED with the given `id` on the joystick.
    /// Panics if setting the LED state fails.
    pub fn set_led(&self, id: u32, active: bool) {
        let value = if active { 1 } else { 0 };
        debug!("Setting LED {} to {}", id, value);

        unsafe {
            let result = (self.set_led_fn)(self.device, PAGE_ID, id, value);

            if result != 0 {
                panic!("Can't set LED, return value {}", result);
            }
        }
    }

    /// NEW: Set a line of text on the X52 Pro MFD (indices 0..=2).
    /// Text will be clipped to 16 UTF-16 code units by the caller.
    pub fn set_string(&self, index: u32, text: &str) {
        let wide = Self::win32_string(text);
        let len = (wide.len().saturating_sub(1)) as DWORD; // exclude trailing NUL
        debug!("Setting MFD line {} = '{}' ({} chars)", index, text, len);

        unsafe {
            let result = (self.set_string_fn)(self.device, PAGE_ID, index, len, wide.as_ptr());
            if result != 0 {
                // Do not panic here—some devices don’t support strings; just log it.
                debug!("DirectOutput_SetString returned {}", result);
            }
        }
    }

    /// Given a native string `value` returns a Windows wide string with trailing NUL.
    fn win32_string(value: &str) -> Vec<u16> {
        OsStr::new(value).encode_wide().chain(once(0)).collect()
    }
}
