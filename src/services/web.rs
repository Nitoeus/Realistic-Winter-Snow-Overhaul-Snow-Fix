//! One small https question, asked with the HTTP client of Windows.

use std::ffi::c_void;
use std::io;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::core::w;

const WAIT_MS: i32 = 20_000;
const HTTPS_PORT: u16 = 443;

struct Handle(*mut c_void);

impl Handle {
    fn new(handle: *mut c_void) -> io::Result<Self> {
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(handle))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle came from WinHTTP and is closed only here.
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Where the page redirects to; `None` when it does not exist.
pub fn redirect(host: &str, path: &str) -> io::Result<Option<String>> {
    let (host, path) = (wide(host), wide(path));
    let disabled =
        WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION;
    // SAFETY: every text is null-terminated and outlives its call, and the
    // handles are dropped from the innermost outwards.
    unsafe {
        let session = Handle::new(WinHttpOpen(
            null(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        check(WinHttpSetTimeouts(
            session.0, WAIT_MS, WAIT_MS, WAIT_MS, WAIT_MS,
        ))?;
        let connection = Handle::new(WinHttpConnect(session.0, host.as_ptr(), HTTPS_PORT, 0))?;
        let request = Handle::new(WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        check(WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            (&raw const disabled).cast(),
            size_of_val(&disabled) as u32,
        ))?;
        check(WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0))?;
        check(WinHttpReceiveResponse(request.0, null_mut()))?;

        let mut status = 0u32;
        let mut size = size_of_val(&status) as u32;
        check(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&raw mut status).cast(),
            &mut size,
            null_mut(),
        ))?;
        match status {
            301 | 302 | 303 | 307 | 308 => {}
            404 => return Ok(None),
            _ => return Err(io::Error::other(format!("the server answered {status}"))),
        }

        let mut target = [0u16; 2048];
        let mut size = size_of_val(&target) as u32;
        check(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_LOCATION,
            null(),
            target.as_mut_ptr().cast(),
            &mut size,
            null_mut(),
        ))?;
        Ok(Some(String::from_utf16_lossy(&target[..size as usize / 2])))
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn check(succeeded: i32) -> io::Result<()> {
    if succeeded == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
