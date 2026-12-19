//! DONG-8.1 — so hai cách đo khớp bản lề trên KHUNG THẬT A (antonia_e + tham_so_makima, hạ tay 45° như `do_dong_that`).
//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_do_ban_le [-- <ha_tay_do>]`
//!
//! Mỗi động tác của `danh_sach()` (tham số mặc định): số khung vượt (> `nguong.gioi_han_do`) và vượt lớn nhất
//! (xương, trục, độ) theo nhánh CŨ (`TuyChonDo::CU`) và MỚI (`TuyChonDo::HINH_HOC`, mặc định từ 2026-12-12).
//! Chỉ ĐO; không đổi bảng, ngưỡng hay bộ sinh. Bộ sinh khuỷu có thể đang được agent khác sửa ⇒ in thời điểm chạy.

use std::path::{Path, PathBuf};
use xuong_dong::gioi_han::{goc_khop_voi, vuot_thanh_phan, TuyChonDo};
use xuong_dong::gioi_han::ban_le::ban_le_nghi;
use xuong_dong::huong::{q_sang_d, xoay_nghi};
use xuong_dong_do::gioi_han_do::ds_vuot_voi;
use xuong_dong_do::kieu::{bang_gioi_han, nguong_cho};
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::ThamSo;
use xuong_kieu::kieu::{BoKhung, ChuyenDong, TuyChonDung};
use xuong_nguon::dung::tu_newcharmorph;

fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn khung_that(ha: f32) -> Result<BoKhung, String> {
    let goc = goc_du_an();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).map_err(|e| format!("antonia_e: {e}"))?;
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph/du_lieu/tham_so_makima.json")).map_err(|e| format!("{e}"))?;
    Ok(tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: ha, so_xuong_moi_dinh: 0 }).map_err(|e| format!("{e}"))?.nv.khung)
}

/// (số khung vượt, mô tả vượt lớn nhất "xương trục độ").
fn tom_tat(k: &BoKhung, cd: &ChuyenDong, nguong: f64, tc: TuyChonDo) -> (usize, String) {
    let bang = bang_gioi_han();
    let ds = ds_vuot_voi(k, cd, &bang, nguong, tc);
    let so_khung = ds.iter().map(|v| v.khung).collect::<std::collections::BTreeSet<_>>().len();
    let Some(m) = ds.iter().max_by(|a, b| a.do_vuot.total_cmp(&b.do_vuot)) else { return (0, "-".into()) };
    let Some(t) = k.vrm_cua(m.xuong) else { return (so_khung, format!("xương#{} {:.2}°", m.xuong, m.do_vuot)) };
    let gh = bang.iter().find(|g| g.ten == t).expect("bảng");
    let q = q_sang_d(cd.xoay[cd.o(m.khung, m.xuong)]);
    let goc = goc_khop_voi(k, gh, m.xuong, q, tc);
    let v = vuot_thanh_phan(gh, goc);
    let j = (0..3).max_by(|a, b| v[*a].total_cmp(&v[*b])).unwrap_or(0);
    let truc = ["xoắn", "gập", "dạng"][j];
    (so_khung, format!("{} {truc} {:+.2}° vượt {:.2}° (khung {})", t.ten(), goc[j], m.do_vuot, m.khung))
}

fn main() {
    let ha: f32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(45.0);
    let luc = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let k = match khung_that(ha) {
        Ok(k) => k,
        Err(e) => {
            eprintln!("LỖI nạp khung thật: {e}");
            std::process::exit(2);
        }
    };
    println!("Khung thật A, hạ tay {ha}°, {} xương; chạy lúc unix {luc}", k.so_xuong());
    for t in [xuong_dong::kieu::TenVrm::LeftLowerArm, xuong_dong::kieu::TenVrm::RightLowerArm,
              xuong_dong::kieu::TenVrm::LeftLowerLeg, xuong_dong::kieu::TenVrm::RightLowerLeg] {
        let Some(i) = k.vrm_xuong(t) else { continue };
        let Some(c) = k.xuong[i].cha else { continue };
        let (u, d) = (xoay_nghi(&k, c).y_axis.normalize(), xoay_nghi(&k, i).y_axis.normalize());
        let g_cu = xuong_dong::gioi_han::truc_khop_d(d, t).gap;
        let ghi = ban_le_nghi(u, d, g_cu).map_or("n không xác định".into(), |(n, g0)| {
            format!("g0 {:+.2}°, góc(n, trục gập cũ) {:.2}°", g0.to_degrees(), n.angle_between(g_cu).to_degrees())
        });
        println!("  {}: {ghi}", t.ten());
    }
    println!("{:<14} | {:>4} {:<58} | {:>4} {:<58}", "động tác", "CŨ", "vượt lớn nhất", "MỚI", "vượt lớn nhất");
    for bs in danh_sach() {
        let ten = bs.ten();
        let ra = match bs.sinh(&k, &ThamSo::moi(30.0)) {
            Ok(r) => r,
            Err(e) => {
                println!("{ten:<14} | LỖI sinh: {e}");
                continue;
            }
        };
        let ng = nguong_cho(ten).gioi_han_do;
        let (n0, m0) = tom_tat(&k, &ra.cd, ng, TuyChonDo::CU);
        let (n1, m1) = tom_tat(&k, &ra.cd, ng, TuyChonDo::HINH_HOC);
        println!("{ten:<14} | {n0:>4} {m0:<58} | {n1:>4} {m1:<58}   (/{} khung)", ra.cd.so_khung);
    }
}
