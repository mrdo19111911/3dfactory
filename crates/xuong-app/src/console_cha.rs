//! Exe là chương trình GUI (không mở cửa sổ đen). Chạy từ terminal thì gắn lại console của terminal để chữ in ra vẫn thấy;
//! chuyển hướng ra tệp (`> log 2>&1`) giữ nguyên, vì tay cầm chuẩn đã hợp lệ thì không đụng.

/// Gắn console của tiến trình cha (nếu có). Trả true = gắn được. Nơi khác Windows: false.
#[cfg(windows)]
pub fn gan() -> bool {
    use std::os::windows::io::IntoRawHandle;
    extern "system" {
        fn AttachConsole(pid: u32) -> i32;
        fn GetStdHandle(id: u32) -> isize;
        fn SetStdHandle(id: u32, h: isize) -> i32;
    }
    const CHA: u32 = u32::MAX; // ATTACH_PARENT_PROCESS
    // SAFETY: gọi API Win32 đơn giản, không giữ con trỏ.
    if unsafe { AttachConsole(CHA) } == 0 {
        return false;
    }
    // Tay cầm chuẩn rỗng (không chuyển hướng) thì trỏ vào console vừa gắn; đã có (tệp, ống) thì giữ.
    for (id, ten) in [(-11i32 as u32, "CONOUT$"), (-12i32 as u32, "CONOUT$")] {
        // SAFETY: như trên.
        let h = unsafe { GetStdHandle(id) };
        if h == 0 || h == -1 {
            if let Ok(f) = std::fs::OpenOptions::new().write(true).open(ten) {
                unsafe { SetStdHandle(id, f.into_raw_handle() as isize) };
            }
        }
    }
    true
}

#[cfg(not(windows))]
pub fn gan() -> bool {
    false
}

#[cfg(test)]
mod tests {
    #[test]
    fn ten_app_va_anh() {
        assert!(!crate::TEN_APP.is_empty());
        assert_eq!(crate::BIEU_TUONG_RGBA.len(), 64 * 64 * 4);
    }
}
