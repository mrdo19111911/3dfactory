//! Trợ giúp riêng cho `kiem_gd_9_1.rs` (chỉ dời từ file đó): chạy `xuong` thật, thư mục tạm, đọc lại GLB/VRM.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

pub fn xuong(args: &[&str], cwd: Option<&Path>) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xuong"));
    c.args(args).env_remove("XUONG_NGUON_MAC_DINH").env_remove("XUONG_GOC");
    if let Some(d) = cwd {
        c.current_dir(d);
    }
    c.output().expect("chạy được xuong")
}

pub fn thu(ten: &str) -> PathBuf {
    static DEM: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!("kiem9_cli_{}_{}_{ten}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

pub fn ma(o: &Output) -> i32 {
    o.status.code().unwrap_or(-1)
}
pub fn chu(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}
pub fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// Mọi tệp trong thư mục (tên) — để khẳng định không còn `.tam`.
pub fn ten_tep(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

pub fn glb_doc_duoc(p: &Path) -> (usize, usize) {
    let (g, _b, _i) = gltf::import_slice(std::fs::read(p).expect("tệp phải có")).expect("crate gltf phải import được");
    (g.nodes().count(), g.skins().count())
}

pub fn loi_vrm(p: &Path) -> Vec<String> {
    xuong_kiem_vrm::chay::kiem_byte(&std::fs::read(p).unwrap())
        .into_iter()
        .filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi)
        .map(|l| format!("{l:?}"))
        .collect()
}
