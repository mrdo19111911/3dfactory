//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_doi_xung2` (DONG-8.1, chỉ đọc).
//! 1) Bảng thước cũ / mới (a) chuẩn hoá dài / mới (b) so góc khớp cho di_bo, chay trên ba khung:
//!    makima (tham số thật L≠R), antonia mặc định (ThamSo::default), khung giả.
//! 2) Chẩn đoán 4,3 mm trên makima: giả thuyết "lệch dài liên kết bị tay vung xoay đi".
//!    pred(f) = Σ_{liên kết a trong chuỗi} [(dL−m)·û_L(f) − (dR−m)·M û_R(g)], so với e_đầy đủ.

use std::path::{Path, PathBuf};
use xuong_dong::gia::khung_gia;
use xuong_dong::xoay_tg::{the_gioi_d, KhungD};
use xuong_dong_do::doi_xung::{cap_doi_xung, do_doi_xung_cu, do_doi_xung_tuy, KieuDoiXung};
use xuong_dong_do::kieu::{BoKhung, ChuyenDong, V3};
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::ThamSo;
use xuong_kieu::kieu::TuyChonDung;
use xuong_nguon::dung::tu_newcharmorph;

fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn dung(ts_json: Option<&str>) -> Result<BoKhung, String> {
    let goc = goc_du_an();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).map_err(|e| format!("nạp: {e}"))?;
    let ts = match ts_json {
        Some(t) => xuong_nguon::tham_so::nap(&goc.join("newcharmorph").join("du_lieu").join(t)).map_err(|e| format!("tham số: {e}"))?,
        None => xuong_nguon::kieu::ThamSo::default(),
    };
    let tc = TuyChonDung { ha_tay_do: 45.0, so_xuong_moi_dinh: 0 };
    Ok(tu_newcharmorph(&nv, &ts, &tc).map_err(|e| format!("dựng: {e}"))?.nv.khung)
}

fn guong(v: V3) -> V3 {
    V3::new(-v.x, v.y, v.z)
}

fn d3(v: glam::Vec3) -> V3 {
    V3::new(v.x as f64, v.y as f64, v.z as f64)
}

fn ten(k: &BoKhung, i: usize) -> String {
    k.vrm_cua(i).map_or(k.xuong[i].ten.clone(), |t| t.ten().to_string())
}

fn bang(k: &BoKhung, nhan: &str) {
    println!("\n##### {nhan}");
    println!("{:<8} {:>9} {:>9} | {:>9} {:>9} | {:>9} {:>9}", "clip", "cũ mm", "cũ °", "(a) mm", "(a) °", "(b) mm", "(b) °");
    for bs in danh_sach() {
        if !matches!(bs.ten(), "di_bo" | "chay") {
            continue;
        }
        let Ok(ra) = bs.sinh(k, &ThamSo::moi(30.0)) else {
            eprintln!("{}: lỗi sinh", bs.ten());
            continue;
        };
        let lp = xuong_dong_do::bao_cao::lech_pha(&ra.cd);
        let cu = do_doi_xung_cu(k, &ra.cd, lp);
        assert_eq!(cu, do_doi_xung_tuy(k, &ra.cd, lp, KieuDoiXung::Cu), "Cu phải trùng bit");
        let a = do_doi_xung_tuy(k, &ra.cd, lp, KieuDoiXung::ChuanHoaDai);
        let b = do_doi_xung_tuy(k, &ra.cd, lp, KieuDoiXung::SoGocKhop);
        println!("{:<8} {:>9.3} {:>9.3} | {:>9.3} {:>9.3} | {:>9.3} {:>9.3}", bs.ten(), cu.0, cu.1, a.0, a.1, b.0, b.1);
    }
}

/// Phân rã theo cặp trên makima cho một clip.
fn chan_doan(k: &BoKhung, ten_clip: &str, cd: &ChuyenDong, lech_pha: f64) {
    let kd = KhungD::tu_khung(k);
    let cap = cap_doi_xung(k);
    let n = cd.so_khung;
    let s = (lech_pha * n as f64).round() as usize % n;
    let d = if cd.lap {
        xuong_dong_do::lap_kin::dich_chu_ky(cd, &xuong_dong_do::gia_toc::vi_tri_khop(k, cd), k.so_xuong())
    } else {
        V3::ZERO
    };
    let l0 = |b: usize| kd.cha[b].map_or(V3::ZERO, |c| (kd.nghi[c].inverse() * kd.nghi[b]).w_axis.truncate());
    let mut doi = vec![None; k.so_xuong()];
    for &(i, j) in &cap {
        (doi[i], doi[j]) = (Some(j), Some(i));
    }
    let w: Vec<_> = (0..n).map(|f| the_gioi_d(k, cd, f)).collect();
    let dir = |f: usize, a: usize| (w[f][a].w_axis.truncate() - w[f][kd.cha[a].unwrap()].w_axis.truncate()).normalize_or_zero();
    println!("\n--- chẩn đoán makima {ten_clip}: cặp | max|e| | max|e−e0| | max|pred| | max|e−pred| | δ liên kết (mm) trên chuỗi");
    let mut tong = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut dong = Vec::new();
    for &(i, j) in &cap {
        let e0 = d3(k.dau(i)) - guong(d3(k.dau(j)));
        let (mut m_e, mut m_r, mut m_p, mut m_x) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for f in 0..n {
            let g = f + s;
            if g >= n && !cd.lap {
                continue;
            }
            let bu = d * ((g / n) as f64 - s as f64 / n as f64);
            let e = w[f][i].w_axis.truncate() - guong(w[g % n][j].w_axis.truncate() + bu);
            let mut pred = V3::ZERO;
            let mut a = Some(i);
            while let Some(x) = a {
                if let (Some(p), Some(_)) = (doi[x], kd.cha[x]) {
                    let (dl, dr) = (l0(x).length(), l0(p).length());
                    let m = 0.5 * (dl + dr);
                    pred += (dl - m) * dir(f, x) - (dr - m) * guong(dir(g % n, p));
                }
                a = kd.cha[x];
            }
            m_e = m_e.max(e.length());
            m_r = m_r.max((e - e0).length());
            m_p = m_p.max(pred.length());
            m_x = m_x.max((e - pred).length());
        }
        let dl = (l0(i).length() - l0(j).length()) * 1e3;
        dong.push((m_e * 1e3, format!("{:<22} {:>8.3} {:>9.3} {:>9.3} {:>10.3}   δ={dl:+.2}", ten(k, i), m_e * 1e3, m_r * 1e3, m_p * 1e3, m_x * 1e3)));
        tong = (tong.0.max(m_e), tong.1.max(m_r), tong.2.max(m_p), tong.3.max(m_x));
    }
    dong.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, t) in dong.iter().take(6) {
        println!("  {t}");
    }
    println!("  TỔNG max|e| {:.3}  max|e−e0| {:.3}  max|pred| {:.3}  max|e−pred| {:.3} mm", tong.0 * 1e3, tong.1 * 1e3, tong.2 * 1e3, tong.3 * 1e3);
}

fn main() {
    let khung = [
        ("KHUNG THẬT makima (L≠R)", dung(Some("tham_so_makima.json"))),
        ("KHUNG antonia THAM SỐ MẶC ĐỊNH", dung(None)),
        ("KHUNG GIẢ", Ok(khung_gia(0, true, &[]))),
    ];
    for (nhan, k) in &khung {
        match k {
            Ok(k) => bang(k, nhan),
            Err(e) => eprintln!("{nhan}: LỖI {e}"),
        }
    }
    if let Ok(k) = &khung[0].1 {
        for bs in danh_sach() {
            if matches!(bs.ten(), "di_bo" | "chay") {
                if let Ok(ra) = bs.sinh(k, &ThamSo::moi(30.0)) {
                    chan_doan(k, bs.ten(), &ra.cd, xuong_dong_do::bao_cao::lech_pha(&ra.cd));
                }
            }
        }
    }
}
