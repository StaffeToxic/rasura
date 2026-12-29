//! Interface for the web page, written by hand so that the crate keeps having no dependencies.
//!
//! The page writes the arguments in memory, one per line, and reads back a JSON answer.

use crate::app::{answer, escape, json, parse_args};

/// Reserves `len` bytes for the request. `rasura_run` takes them back.
#[unsafe(no_mangle)]
pub extern "C" fn rasura_alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// Answers a request and returns its address (high 32 bits) and length (low 32 bits).
///
/// # Safety
/// `ptr` and `len` must come from one `rasura_alloc` call, not used before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rasura_run(ptr: *mut u8, len: usize, today: i32) -> u64 {
    // SAFETY: guaranteed by the caller, see above.
    let request = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let out = respond(&String::from_utf8_lossy(&request), i64::from(today))
        .unwrap_or_else(|e| format!("{{\"erro\":\"{}\"}}", escape(&e)));
    let out = Box::leak(out.into_bytes().into_boxed_slice());
    ((out.as_ptr() as u64) << 32) | out.len() as u64
}

/// Releases an answer already read by the page.
///
/// # Safety
/// `ptr` and `len` must be the ones returned by `rasura_run`, released only once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rasura_free(ptr: *mut u8, len: usize) {
    // SAFETY: guaranteed by the caller, see above.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
}

fn respond(request: &str, today: i64) -> Result<String, String> {
    let argv: Vec<String> = request.lines().map(str::to_owned).collect();
    let (kind, rest) = argv.split_first().ok_or("faltou o tipo de documento")?;
    let mut args = parse_args(kind, rest)?;
    args.today = today;
    let reading = args.reading.as_deref().ok_or("faltou a leitura")?;
    let (a, describe) = answer(kind, reading, &args)?;
    Ok(json("", &a, describe))
}
