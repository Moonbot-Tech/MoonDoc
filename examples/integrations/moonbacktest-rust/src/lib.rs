//! Small local MoonBacktest v1 client. See reference/moonbacktest.md for the wire format.

mod input;
mod output;
pub use input::*;
pub use output::*;

use libloading::Library;
use std::{ffi::c_void, path::Path, ptr, slice};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

type Call = unsafe extern "C" fn(*mut *mut c_void, *const u8, i32, *mut *const u8, *mut i32) -> i32;
type Close = unsafe extern "C" fn(*mut c_void);

/// Private to one context. Keep it for polling, cancellation and history reuse.
#[derive(Clone, Copy)]
pub struct RunId([u8; 16]);

/// Use one owner per context. A desktop app can keep this object on a worker thread.
pub struct Session {
    context: *mut c_void,
    call: Call,
    close: Close,
    _library: Library,
}

impl Session {
    /// # Safety
    /// Load only a trusted, verified MoonBacktest library implementing the v1 ABI.
    pub unsafe fn open(path: &Path) -> Result<Self> {
        // SAFETY: the caller verified the module. Keep it loaded until after Drop.
        unsafe {
            let library = Library::new(path.canonicalize()?)?;
            Ok(Self {
                context: ptr::null_mut(),
                call: *library.get::<Call>(b"MoonBacktestLocalV1")?,
                close: *library.get::<Close>(b"MoonBacktestCloseV1")?,
                _library: library,
            })
        }
    }

    pub fn start(&mut self, history: History<'_>, settings: &Settings<'_>) -> Result<RunId> {
        let mut id = RunId([0; 16]);
        while id.0 == [0; 16] {
            getrandom::fill(&mut id.0)?;
        }
        let mut request = header(1, id).to_vec();
        history.write(&mut request)?;
        settings.write(&mut request)?;
        self.invoke(&request)?;
        Ok(id)
    }

    pub fn poll(&mut self, id: RunId) -> Result<State> {
        output::decode(self.invoke(&header(2, id))?)
    }

    /// Keep polling until a terminal state. A completed run can win the race.
    pub fn stop(&mut self, id: RunId) -> Result<()> {
        self.invoke(&header(3, id))?;
        Ok(())
    }

    // The reply borrows the session until the next call. Only owned data leaves poll().
    fn invoke(&mut self, request: &[u8]) -> Result<&[u8]> {
        let len = i32::try_from(request.len())?;
        let mut reply = ptr::null();
        let mut written = 0;
        // SAFETY: all four pointers remain valid during this serialized call.
        let status = unsafe {
            (self.call)(
                &mut self.context,
                request.as_ptr(),
                len,
                &mut reply,
                &mut written,
            )
        };
        let bytes = if written == 0 {
            &[]
        } else {
            if reply.is_null() || written < 0 {
                return Err("Invalid reply buffer".into());
            }
            // SAFETY: the verified library owns these bytes until the next call or close.
            unsafe { slice::from_raw_parts(reply, written as usize) }
        };
        if status != 0 {
            return Err(
                format!("MoonBacktest {status}: {}", String::from_utf8_lossy(bytes)).into(),
            );
        }
        Ok(bytes)
    }
}

fn header(op: u8, id: RunId) -> [u8; 18] {
    let mut bytes = [0; 18];
    bytes[0] = 1;
    bytes[1] = op;
    bytes[2..].copy_from_slice(&id.0);
    bytes
}

impl Drop for Session {
    fn drop(&mut self) {
        if !self.context.is_null() {
            // SAFETY: this context is unique, belongs to this module and is closed once.
            unsafe { (self.close)(self.context) };
        }
    }
}
