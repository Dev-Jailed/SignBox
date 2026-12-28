//! SignBox Apple authentication core.
//! Adapted from SideInstaller's Apple session and developer-team modules.
//! Pairing, WireGuard, USB transport, and IPA installation are intentionally excluded.
mod apple_session;
mod client_config;
mod error_text;
mod team;

use std::ffi::{c_char, CStr, CString};
use std::path::Path;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn c_string(value: String) -> *mut c_char {
    CString::new(value.replace('\0', "�")).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}
unsafe fn read_string(ptr: *const c_char, default: &str) -> String {
    if ptr.is_null() { return default.to_string(); }
    CStr::from_ptr(ptr).to_string_lossy().into_owned()
}

/// Authenticate an Apple ID and list its developer teams.
/// Returns 0 on success, 1 on an authentication error, 2 on panic/invalid arguments.
/// Caller frees out_json/out_error with sb_string_free().
#[no_mangle]
pub unsafe extern "C" fn sb_apple_signin(
    apple_id: *const c_char,
    password: *const c_char,
    anisette_url: *const c_char,
    storage_dir: *const c_char,
    out_json: *mut *mut c_char,
    out_error: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() || out_error.is_null() { return 2; }
    *out_json = std::ptr::null_mut();
    *out_error = std::ptr::null_mut();
    let id = read_string(apple_id, "").trim().to_lowercase();
    let password = read_string(password, "");
    let anisette = read_string(anisette_url, "https://ani.sidestore.io");
    let storage = read_string(storage_dir, ".");
    if id.is_empty() || password.is_empty() {
        *out_error = c_string("Apple ID and password are required.".into());
        return 1;
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build()
            .map_err(|e| e.to_string())?;
        rt.block_on(async {
            let (mut session, teams) = apple_session::open(
                &id, &password, &anisette, Path::new(&storage), true,
                |_| std::future::ready(Ok(isideload::auth::apple_account::TwoFactorCallbackResponse::Abort)),
                "SignBox Apple ID",
            ).await?;
            let summary = teams.iter().map(|t| {
                serde_json::json!({"teamId":t.team_id,"name":t.name})
            }).collect::<Vec<_>>();
            let _ = &mut session;
            Ok::<String,String>(serde_json::json!({"appleID":id,"teams":summary}).to_string())
        })
    }));
    match result {
        Ok(Ok(json)) => { *out_json = c_string(json); 0 }
        Ok(Err(err)) => { *out_error = c_string(err); 1 }
        Err(_) => { *out_error = c_string("Apple sign-in failed unexpectedly.".into()); 2 }
    }
}

#[no_mangle]
pub unsafe extern "C" fn sb_string_free(value: *mut c_char) {
    if !value.is_null() { drop(CString::from_raw(value)); }
}
