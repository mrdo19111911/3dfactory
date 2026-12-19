//! Cờ `--cua-so`: mở cửa sổ xem riêng (`xuong-xem.exe <tep.glb>`) thành tiến trình rời, không chờ nó kết thúc.
//! `xuong-xem` tự theo dõi file và nạp lại khi file đổi, nên mỗi lần chạy luồng chỉ cần mở một lần.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Lệnh build in ra khi chưa có chương trình xem.
pub const LENH_BUILD: &str = "cargo build --release -p xuong-xem";

/// Hàm mở cửa sổ cho một file: `Ok(exe đã chạy)` hoặc `Err(lời báo cho người dùng)`.
/// Lỗi ở đây KHÔNG làm hỏng luồng — nơi gọi chỉ in lời báo.
pub type MoCuaSo<'a> = &'a dyn Fn(&Path) -> Result<PathBuf, String>;

/// Lệnh đã dựng xong, chưa chạy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LenhMo {
    pub exe: PathBuf,
    pub doi_so: Vec<OsString>,
}

/// Tên file chạy của chương trình xem (`xuong-xem.exe` trên Windows).
pub fn ten_exe() -> String {
    format!("xuong-xem{}", std::env::consts::EXE_SUFFIX)
}

/// Tìm `xuong-xem` trong thư mục chứa `xuong` rồi dựng lệnh `xuong-xem <tep>`. Không chạy gì.
/// Không biết thư mục exe, hoặc ở đó không có chương trình xem → `Err(lời báo kèm lệnh build)`.
pub fn dung_lenh(thu_muc_exe: Option<&Path>, tep: &Path) -> Result<LenhMo, String> {
    let ten = ten_exe();
    let exe = match thu_muc_exe {
        Some(t) => t.join(&ten),
        None => return Err(format!("không mở được cửa sổ xem: không biết `xuong` đang nằm ở thư mục nào để tìm `{ten}`")),
    };
    if !exe.is_file() {
        return Err(format!(
            "chưa có chương trình xem `{}` nên không mở cửa sổ; hãy build nó: {LENH_BUILD}\n(rồi mở tay: {ten} \"{}\")",
            exe.display(),
            tep.display()
        ));
    }
    Ok(LenhMo { exe, doi_so: vec![tep.as_os_str().to_os_string()] })
}

/// Chạy lệnh thành tiến trình rời: không nối bàn phím/màn hình, không chờ; trả về số tiến trình.
pub fn khoi_chay(lenh: &LenhMo) -> io::Result<u32> {
    let mut c = Command::new(&lenh.exe);
    c.args(&lenh.doi_so).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    tach_roi(&mut c);
    // Windows tạo tiến trình con với "kế thừa mọi handle được phép kế thừa": ống stdout/stderr của `xuong`
    // (vd. `xuong … | tail`) sẽ lọt sang cửa sổ xem dù đã đặt null ở trên, và `tail` chờ tới khi cửa sổ đóng.
    // Nên tắt cờ kế thừa của ba ống chuẩn trong lúc tạo tiến trình.
    let con = khong_ke_thua_ong_chuan(|| c.spawn())?;
    Ok(con.id())
}

/// Windows: không console (DETACHED_PROCESS) và nhóm tiến trình riêng để Ctrl+C ở cửa sổ lệnh của `xuong`
/// không tắt luôn cửa sổ xem. Cửa sổ đồ hoạ không phụ thuộc console nên vẫn hiện.
#[cfg(windows)]
fn tach_roi(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    c.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
}

#[cfg(not(windows))]
fn tach_roi(_c: &mut Command) {}

/// Chạy `f` trong lúc ba handle chuẩn của tiến trình này tạm không cho kế thừa, rồi trả cờ như cũ.
#[cfg(windows)]
fn khong_ke_thua_ong_chuan<R>(f: impl FnOnce() -> R) -> R {
    use std::ffi::c_void;
    const HANDLE_FLAG_INHERIT: u32 = 1;
    // STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE = -10, -11, -12
    const CAC_ONG: [u32; 3] = [-10i32 as u32, -11i32 as u32, -12i32 as u32];
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(loai: u32) -> *mut c_void;
        fn GetHandleInformation(h: *mut c_void, co: *mut u32) -> i32;
        fn SetHandleInformation(h: *mut c_void, mat_na: u32, co: u32) -> i32;
    }
    let mut da_tat = Vec::new();
    for loai in CAC_ONG {
        // SAFETY: gọi API Win32 với handle do chính hệ điều hành trả; handle rỗng/hỏng thì bỏ qua.
        unsafe {
            let h = GetStdHandle(loai);
            let mut co = 0u32;
            let hop_le = !h.is_null() && h as isize != -1 && GetHandleInformation(h, &mut co) != 0;
            if hop_le && co & HANDLE_FLAG_INHERIT != 0 && SetHandleInformation(h, HANDLE_FLAG_INHERIT, 0) != 0 {
                da_tat.push(h);
            }
        }
    }
    let ra = f();
    for h in da_tat {
        // SAFETY: như trên; trả lại cờ kế thừa cho các tiến trình con khác của `xuong`.
        unsafe {
            SetHandleInformation(h, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
        }
    }
    ra
}

#[cfg(not(windows))]
fn khong_ke_thua_ong_chuan<R>(f: impl FnOnce() -> R) -> R {
    f()
}

/// Tìm + dựng + chạy; mọi trục trặc đổi thành lời báo tiếng Việt.
pub fn mo(thu_muc_exe: Option<&Path>, tep: &Path) -> Result<PathBuf, String> {
    let lenh = dung_lenh(thu_muc_exe, tep)?;
    match khoi_chay(&lenh) {
        Ok(_) => Ok(lenh.exe),
        Err(e) => Err(format!("không khởi chạy được `{}`: {e}", lenh.exe.display())),
    }
}

#[cfg(test)]
mod thu {
    use std::fs;

    use super::*;
    use crate::thu_chay::nhap;

    #[test]
    fn ten_exe_theo_he_dieu_hanh() {
        assert!(ten_exe().starts_with("xuong-xem"));
        assert_eq!(ten_exe().ends_with(".exe"), cfg!(windows));
    }

    #[test]
    fn co_exe_thi_dung_lenh_voi_mot_doi_so() {
        let d = nhap("cua_so_co");
        fs::write(d.join(ten_exe()), "").unwrap();
        let tep = d.join("thu muc").join("kết quả.glb");
        let lenh = dung_lenh(Some(&d), &tep).unwrap();
        assert_eq!(lenh.exe, d.join(ten_exe()));
        // đường dẫn có dấu cách và dấu tiếng Việt vẫn là MỘT đối số, giữ nguyên
        assert_eq!(lenh.doi_so, vec![tep.into_os_string()]);
    }

    #[test]
    fn thieu_exe_thi_bao_lenh_build() {
        let d = nhap("cua_so_thieu");
        let loi = dung_lenh(Some(&d), Path::new("a.glb")).unwrap_err();
        assert!(loi.contains(LENH_BUILD) && loi.contains(&ten_exe()) && loi.contains("a.glb"), "{loi}");
        // thư mục trùng tên không phải là file chạy
        fs::create_dir_all(d.join(ten_exe())).unwrap();
        assert!(dung_lenh(Some(&d), Path::new("a.glb")).is_err());
        // `mo` cũng chỉ báo, không chạy gì
        assert!(mo(Some(&d), Path::new("a.glb")).unwrap_err().contains(LENH_BUILD));
    }

    #[test]
    fn tam_tat_ke_thua_tra_ve_ket_qua() {
        // chỉ kiểm phần bọc: chạy đúng một lần, trả nguyên kết quả, gọi lại nhiều lần vẫn được
        let mut dem = 0;
        assert_eq!(khong_ke_thua_ong_chuan(|| { dem += 1; 7 }), 7);
        assert_eq!(khong_ke_thua_ong_chuan(|| { dem += 1; 8 }), 8);
        assert_eq!(dem, 2);
    }

    #[test]
    fn khong_biet_thu_muc_exe() {
        let loi = dung_lenh(None, Path::new("a.glb")).unwrap_err();
        assert!(loi.contains(&ten_exe()), "{loi}");
    }
}
