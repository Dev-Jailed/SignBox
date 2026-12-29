//! SignBox Apple authentication core.
//! Adapted from SideInstaller's Apple session module.
//! Pairing, WireGuard, USB transport, and IPA installation are excluded.

mod apple_session;
mod client_config;
mod error_text;

use std::ffi::{c_char, CStr, CString};
use std::path::Path;
use std::panic::{catch_unwind, AssertUnwindSafe};
use isideload::auth::apple_account::{TwoFactorCallbackParams, TwoFactorCallbackResponse};
use serde::{Deserialize, Serialize};

fn c_string(value: String) -> *mut c_char {
    CString::new(value.replace('\0', "�")).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}
unsafe fn read_string(ptr: *const c_char, default: &str) -> String {
    if ptr.is_null() { return default.to_string(); }
    CStr::from_ptr(ptr).to_string_lossy().into_owned()
}

pub type SbTwoFactorCallback = Option<extern "C" fn(
    ctx: *mut std::ffi::c_void,
    request_json: *const c_char,
    out_buf: *mut c_char,
    buf_len: usize,
) -> i32>;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum TwoFactorAnswer {
    Code { code: String },
    Sms { id: u32 },
    Voice { id: u32 },
    Devices,
    Resend,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TwoFactorRequest<'a> {
    method: &'static str,
    selected_number_id: Option<u32>,
    last_error: &'a Option<String>,
    numbers: Vec<TwoFactorNumber<'a>>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TwoFactorNumber<'a> {
    id: u32,
    number: &'a str,
    push_mode: &'a str,
}

fn ask_two_factor(
    callback: SbTwoFactorCallback,
    ctx: *mut std::ffi::c_void,
    params: TwoFactorCallbackParams,
) -> TwoFactorCallbackResponse {
    let Some(callback) = callback else { return TwoFactorCallbackResponse::Abort; };
    let method = if params.unknown { "choose" } else if params.voice { "voice" } else if params.sms { "sms" } else { "device" };
    let request = TwoFactorRequest {
        method,
        selected_number_id: params.selected_number_id,
        last_error: &params.last_error,
        numbers: params.numbers.iter().map(|n| TwoFactorNumber {
            id: n.id, number: &n.number_with_dial_code, push_mode: &n.push_mode
        }).collect(),
    };
    let Ok(json) = serde_json::to_string(&request) else { return TwoFactorCallbackResponse::Abort; };
    let Ok(json) = CString::new(json) else { return TwoFactorCallbackResponse::Abort; };
    let mut buffer = vec![0u8; 1024];
    let rc = callback(ctx, json.as_ptr(), buffer.as_mut_ptr() as *mut c_char, buffer.len());
    if rc == 0 { return TwoFactorCallbackResponse::Abort; }
    let end = buffer.iter().position(|b| *b == 0).unwrap_or(buffer.len());
    let Ok(answer) = serde_json::from_slice::<TwoFactorAnswer>(&buffer[..end]) else { return TwoFactorCallbackResponse::Abort; };
    match answer {
        TwoFactorAnswer::Code { code } => TwoFactorCallbackResponse::SubmitCode(code.trim().to_string()),
        TwoFactorAnswer::Sms { id } => TwoFactorCallbackResponse::SendSms(id),
        TwoFactorAnswer::Voice { id } => TwoFactorCallbackResponse::CallNumber(id),
        TwoFactorAnswer::Devices => TwoFactorCallbackResponse::SendToDevices,
        TwoFactorAnswer::Resend => TwoFactorCallbackResponse::ResendCode,
    }
}

/// Authenticate an Apple ID, complete the interactive 2FA callback, and list developer teams.
/// Returns 0 on success, 1 on an authentication error, 2 on panic/invalid arguments.
/// Caller frees out_json/out_error with sb_string_free().
#[no_mangle]
pub unsafe extern "C" fn sb_apple_signin(
    apple_id: *const c_char,
    password: *const c_char,
    anisette_url: *const c_char,
    storage_dir: *const c_char,
    twofa_cb: SbTwoFactorCallback,
    ctx: *mut std::ffi::c_void,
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
    // A raw C pointer is not Send/Sync. Carry its address as an integer through
    // the async callback and cast it back only at the synchronous FFI call.
    let callback_ctx = ctx as usize;
    let result = catch_unwind(AssertUnwindSafe(|| {
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build()
            .map_err(|e| e.to_string())?;
        rt.block_on(async {
            let (session, teams) = apple_session::open(
                &id, &password, &anisette, Path::new(&storage), true,
                move |params| std::future::ready(Ok(ask_two_factor(twofa_cb, callback_ctx as *mut std::ffi::c_void, params))),
                "SignBox Apple ID",
            ).await?;
            let team_list = teams.iter().map(|t| {
                serde_json::json!({"teamId":t.team_id.clone(),"name":t.name.clone()})
            }).collect::<Vec<_>>();
            drop(session);
            Ok::<String,String>(serde_json::json!({"appleID":id,"teams":team_list}).to_string())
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
