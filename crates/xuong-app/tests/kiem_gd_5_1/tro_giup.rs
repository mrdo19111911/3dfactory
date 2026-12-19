//! Hàm trợ giúp của `kiem_gd_5_1.rs` (tách để mỗi tệp ≤ 300 dòng; nội dung phép thử không đổi).

use std::path::{Path, PathBuf};

use xuong_app::kieu::DuAn;
use xuong_app::thu_vien::{self, LOAI};

pub fn goc(ten: &str) -> PathBuf {
    let nano = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot4").join(format!("gd51_{nano}_{ten}"));
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub fn du_an(k: usize) -> DuAn {
    let mut d = DuAn::default();
    for i in 0..60 {
        d.than.insert(format!("than_{i:02}"), ((k * 7 + i) % 100) as f32 / 100.0);
    }
    for i in 0..52 {
        d.mat.insert(format!("mat_{i:02}"), ((k * 3 + i) % 100) as f32 / 100.0);
    }
    d.toc = Some(format!("toc_{k}"));
    d.do_mac.insert(format!("do_{k}"));
    d.do_mac.insert(format!("do_{}", k + 1));
    d.clip = Some(format!("clip_{k}"));
    d
}

pub fn tao(g: &Path, n: usize) {
    for k in 0..n {
        thu_vien::luu_mau(g, LOAI[k % 5], &format!("Mẫu {k}"), &du_an(k)).unwrap();
    }
}

pub fn thong_ke(mut v: Vec<f64>) -> (f64, f64, f64) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v[0], v[v.len() / 2], *v.last().unwrap())
}
