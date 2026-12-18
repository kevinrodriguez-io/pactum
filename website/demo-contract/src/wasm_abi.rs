use std::alloc::{alloc as std_alloc, dealloc as std_dealloc, Layout};
use std::slice;

use pactum::Error;

use crate::{evaluate_pipeline_json, render_artifacts_json, DemoBookingStore};

#[link(wasm_import_module = "env")]
extern "C" {
    fn host_reach_available(ptr: *const u8, len: usize) -> i32;
}

struct WasmHostStore;

#[pactum::async_trait(?Send)]
impl DemoBookingStore for WasmHostStore {
    async fn reach_available(&self, reach_at: &str) -> Result<bool, Error> {
        let res = unsafe { host_reach_available(reach_at.as_ptr(), reach_at.len()) };
        if res < 0 {
            return Err(Error::host("HOST_CALLBACK_ERROR", "host resolver failed"));
        }
        Ok(res != 0)
    }
}

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let size = len.max(1);
    let Ok(layout) = Layout::from_size_align(size, 1) else {
        return std::ptr::null_mut();
    };
    unsafe { std_alloc(layout) }
}

#[no_mangle]
pub extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let size = len.max(1);
    if let Ok(layout) = Layout::from_size_align(size, 1) {
        unsafe { std_dealloc(ptr, layout) };
    }
}

fn pack_output(json: String) -> u64 {
    let bytes = json.into_bytes();
    let len = bytes.len();
    let ptr = alloc(len);
    if !ptr.is_null() && len > 0 {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, len) };
    }
    ((ptr as u64) << 32) | (len as u64)
}

#[no_mangle]
pub extern "C" fn eval_pipeline(ptr: *const u8, len: usize) -> u64 {
    let input = if ptr.is_null() || len == 0 {
        ""
    } else {
        let bytes = unsafe { slice::from_raw_parts(ptr, len) };
        std::str::from_utf8(bytes).unwrap_or("")
    };
    pack_output(evaluate_pipeline_json(input, &WasmHostStore))
}

#[no_mangle]
pub extern "C" fn render_artifacts() -> u64 {
    pack_output(render_artifacts_json())
}
