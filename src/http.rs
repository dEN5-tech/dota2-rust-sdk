use crate::ffi;

const DEFAULT_BUF_CAP: usize = 65536;
static mut DEFAULT_RESPONSE_BUF: [u8; DEFAULT_BUF_CAP] = [0u8; DEFAULT_BUF_CAP];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
    Patch,
    Head,
}

impl Method {
    pub const fn as_str(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
            Method::Patch => "PATCH",
            Method::Head => "HEAD",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum HttpError {
    CreateFailed,
    SendFailed,
}

pub struct Response<'a> {
    pub req_id: i32,
    pub status: i32,
    pub body: &'a [u8],
}

impl<'a> Response<'a> {
    pub const fn from_raw(req_id: i32, status: i32, body: &'a [u8]) -> Self {
        Self { req_id, status, body }
    }

    pub fn text(&self) -> Option<&'a str> {
        core::str::from_utf8(self.body).ok()
    }

    pub const fn is_success(&self) -> bool {
        self.status >= 200 && self.status < 300
    }
}

/// Reads the response slice populated by [`RequestBuilder::send`] inside the WASM callback.
///
/// # Safety
/// Only call from inside the `CreateHTTPRequestScriptVM` completion callback before another
/// [`RequestBuilder::send`] overwrites the shared static buffer.
pub unsafe fn default_response(req_id: i32, status: i32, body_len: i32) -> Response<'static> {
    let len = if body_len <= 0 {
        0
    } else {
        (body_len as usize).min(DEFAULT_BUF_CAP)
    };
    let ptr = core::ptr::addr_of!(DEFAULT_RESPONSE_BUF) as *const u8;
    let body = core::slice::from_raw_parts(ptr, len);
    Response { req_id, status, body }
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Client;

impl Client {
    pub const fn new() -> Self {
        Self
    }

    pub fn request(&self, method: Method, url: &str) -> RequestBuilder {
        let m = method.as_str();
        let req_id = unsafe { ffi::http_create(m.as_ptr(), m.len(), url.as_ptr(), url.len()) };
        RequestBuilder { req_id }
    }

    pub fn get(&self, url: &str) -> RequestBuilder {
        self.request(Method::Get, url)
    }

    pub fn post(&self, url: &str) -> RequestBuilder {
        self.request(Method::Post, url)
    }

    pub fn put(&self, url: &str) -> RequestBuilder {
        self.request(Method::Put, url)
    }

    pub fn delete(&self, url: &str) -> RequestBuilder {
        self.request(Method::Delete, url)
    }

    pub fn patch(&self, url: &str) -> RequestBuilder {
        self.request(Method::Patch, url)
    }

    pub fn head(&self, url: &str) -> RequestBuilder {
        self.request(Method::Head, url)
    }
}

pub struct RequestBuilder {
    req_id: i32,
}

impl RequestBuilder {
    pub const fn id(&self) -> i32 {
        self.req_id
    }

    pub fn header(self, name: &str, value: &str) -> Self {
        if self.req_id > 0 {
            unsafe {
                ffi::http_set_header(
                    self.req_id,
                    name.as_ptr(),
                    name.len(),
                    value.as_ptr(),
                    value.len(),
                );
            }
        }
        self
    }

    pub fn query_param(self, name: &str, value: &str) -> Self {
        if self.req_id > 0 {
            unsafe {
                ffi::http_set_param(
                    self.req_id,
                    name.as_ptr(),
                    name.len(),
                    value.as_ptr(),
                    value.len(),
                );
            }
        }
        self
    }

    pub fn body_with_type(self, content_type: &str, body: &[u8]) -> Self {
        if self.req_id > 0 {
            unsafe {
                ffi::http_set_raw_body(
                    self.req_id,
                    content_type.as_ptr(),
                    content_type.len(),
                    body.as_ptr(),
                    body.len(),
                );
            }
        }
        self
    }

    pub fn body(self, body: &str) -> Self {
        self.body_with_type("text/plain; charset=utf-8", body.as_bytes())
    }

    pub fn json(self, body: &str) -> Self {
        self.body_with_type("application/json", body.as_bytes())
    }

    pub fn timeout_ms(self, ms: i32) -> Self {
        if self.req_id > 0 {
            unsafe { ffi::http_set_timeout(self.req_id, ms) };
        }
        self
    }

    /// Dispatches the request asynchronously via Dota 2 `CScriptHTTPRequest:Send`.
    /// `callback_export` must be a `#[no_mangle] pub extern "C" fn(req_id: i32, status: i32, body_len: i32)`
    /// exported via `dota_export!`.
    pub fn send(self, callback_export: &str) -> Result<i32, HttpError> {
        let out_ptr = core::ptr::addr_of_mut!(DEFAULT_RESPONSE_BUF) as *mut u8;
        self.send_raw(callback_export, out_ptr, DEFAULT_BUF_CAP)
    }

    pub fn send_into(self, callback_export: &str, out_buf: &mut [u8]) -> Result<i32, HttpError> {
        self.send_raw(callback_export, out_buf.as_mut_ptr(), out_buf.len())
    }

    fn send_raw(
        self,
        callback_export: &str,
        out_ptr: *mut u8,
        out_cap: usize,
    ) -> Result<i32, HttpError> {
        if self.req_id <= 0 {
            return Err(HttpError::CreateFailed);
        }
        let ok = unsafe {
            ffi::http_send(
                self.req_id,
                callback_export.as_ptr(),
                callback_export.len(),
                out_ptr,
                out_cap,
            )
        };
        if ok != 0 {
            Ok(self.req_id)
        } else {
            Err(HttpError::SendFailed)
        }
    }
}

pub fn get(url: &str) -> RequestBuilder {
    Client::new().get(url)
}

pub fn post(url: &str) -> RequestBuilder {
    Client::new().post(url)
}
