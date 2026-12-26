use base64::{engine::general_purpose::STANDARD as B64, Engine as _};

#[cfg(windows)]
#[repr(C)]
struct DataBlob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[cfg(windows)]
#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        p_data_in: *const DataBlob,
        sz_data_descr: *const u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut std::ffi::c_void,
        p_prompt_struct: *mut std::ffi::c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;

    fn CryptUnprotectData(
        p_data_in: *const DataBlob,
        ppsz_data_descr: *mut *mut u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut std::ffi::c_void,
        p_prompt_struct: *mut std::ffi::c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(hmem: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
}

/// Encrypts a sensitive token using Windows DPAPI (`CurrentUser`) formatted identically to WPF `ConfigService.cs`: `"dpapi:<base64>"`.
pub fn protect_token(plain: &str) -> String {
    if plain.is_empty() || plain == "0" || plain.starts_with("dpapi:") {
        return plain.to_string();
    }
    #[cfg(windows)]
    unsafe {
        let mut bytes = plain.as_bytes().to_vec();
        let in_blob = DataBlob {
            cb_data: bytes.len() as u32,
            pb_data: bytes.as_mut_ptr(),
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: std::ptr::null_mut(),
        };
        // CRYPTPROTECT_UI_FORBIDDEN = 0x1
        let ok = CryptProtectData(
            &in_blob,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0x1,
            &mut out_blob,
        );
        if ok != 0 && !out_blob.pb_data.is_null() {
            let slice = std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize);
            let encoded = format!("dpapi:{}", B64.encode(slice));
            LocalFree(out_blob.pb_data as *mut _);
            return encoded;
        }
    }
    plain.to_string()
}

/// Decrypts a WPF/Rust `"dpapi:<base64>"` token via Windows DPAPI; passes plaintext through unchanged.
pub fn unprotect_token(raw: &str) -> String {
    let Some(b64) = raw.strip_prefix("dpapi:") else {
        return raw.to_string();
    };
    #[cfg(windows)]
    if let Ok(mut cipher) = B64.decode(b64.trim()) {
        unsafe {
            let in_blob = DataBlob {
                cb_data: cipher.len() as u32,
                pb_data: cipher.as_mut_ptr(),
            };
            let mut out_blob = DataBlob {
                cb_data: 0,
                pb_data: std::ptr::null_mut(),
            };
            let ok = CryptUnprotectData(
                &in_blob,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0x1,
                &mut out_blob,
            );
            if ok != 0 && !out_blob.pb_data.is_null() {
                let slice = std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize);
                let plain = String::from_utf8_lossy(slice).to_string();
                LocalFree(out_blob.pb_data as *mut _);
                return plain;
            }
        }
    }
    String::new()
}
