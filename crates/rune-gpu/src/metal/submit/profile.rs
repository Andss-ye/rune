use std::fs::File;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

use super::Pending;

pub(super) fn log_completion(pending: &Pending, device: usize) {
    static PATH: OnceLock<Option<std::ffi::OsString>> = OnceLock::new();
    let Some(path) = PATH.get_or_init(|| {
        let mut path = rune_core::env::var_os("RUNE_FRAME_LOG")?;
        path.push(".metal.jsonl");
        Some(path)
    }) else { return };
    let t = super::super::query::presentation_timestamp().0;
    let submission = pending.value;
    let drawable = pending.drawable.is_some();
    pending.cb.on_gpu_times(move |start, end| {
        let exec_ns = gpu_exec_ns(start, end)
            .map_or_else(|| "null".to_owned(), |ns| ns.to_string());
        static OUT: OnceLock<Option<Mutex<File>>> = OnceLock::new();
        if let Some(out) = OUT.get_or_init(|| File::create(path).ok().map(Mutex::new))
            && let Ok(mut out) = out.lock()
        {
            writeln!(out, "{{\"t\":{t},\"device\":{device},\"submission\":{submission},\"drawable\":{drawable},\"gpu_exec_ns\":{exec_ns}}}").ok();
        }
    });
}

pub(super) fn gpu_exec_ns(start: f64, end: f64) -> Option<u64> {
    (start > 0.0 && end >= start && end.is_finite())
        .then(|| ((end - start) * 1e9).round() as u64)
}
