//! Trợ giúp chung cho test tác giả GD-9.x của xuong-cli: chạy bản dựng thật của `xuong`, thư mục tạm, đọc lại glTF.
#![allow(dead_code)]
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

pub fn thu_muc(ten: &str) -> PathBuf {
    static DEM: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!("xuong_cli_tg_{}_{}_{ten}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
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

/// GLB đọc được bằng crate `gltf`: có nút, có skin; trả (số nút, số skin, số animation).
pub fn doc_gltf(duong: &Path) -> (usize, usize, usize) {
    let g = gltf::Gltf::from_slice(&std::fs::read(duong).expect("tệp phải có")).expect("crate gltf phải đọc được");
    (g.nodes().count(), g.skins().count(), g.animations().count())
}

