//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_doi_xung` (DONG-8.1, chẩn đoán đối xứng, chỉ đọc).
//!
//! 1) Bất đối xứng TĨNH của khung ở tư thế nghỉ (mỗi cặp trái/phải: lệch đầu, lệch đuôi sau lật gương x -> -x; lệch dài).
//! 2) Phân rã `doi_xung_mm` (cùng công thức `do_doi_xung`) của di_bo, chay: theo cặp xương, khung nào, bao nhiêu mm;
//!    thêm cột "dư" = |e(f) - e0| với e0 = vector lệch tĩnh đầu xương (trừ phần bất đối xứng của khung).
//! 3) Chạy y hệt trên khung giả để so.

use std::path::{Path, PathBuf};
use xuong_dong::gia::khung_gia;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::doi_xung::{cap_doi_xung, do_doi_xung};
use xuong_dong_do::gia_toc::vi_tri_khop;
use xuong_dong_do::kieu::{BoKhung, ChuyenDong, M4, V3};
use xuong_dong_do::lap_kin::dich_chu_ky;
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::ThamSo;
use xuong_kieu::kieu::TuyChonDung;
use xuong_nguon::dung::tu_newcharmorph;

fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn dung_khung_that() -> Result<BoKhung, String> {
    let goc = goc_du_an();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).map_err(|e| format!("nạp: {e}"))?;
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph").join("du_lieu").join("tham_so_makima.json"))
        .map_err(|e| format!("tham số: {e}"))?;
    let tc = TuyChonDung { ha_tay_do: 45.0, so_xuong_moi_dinh: 0 };
    Ok(tu_newcharmorph(&nv, &ts, &tc).map_err(|e| format!("dựng: {e}"))?.nv.khung)
}

fn guong(v: V3) -> V3 {
    V3::new(-v.x, v.y, v.z)
}

fn d3(v: glam_vec::V) -> V3 {
    V3::new(v.0 as f64, v.1 as f64, v.2 as f64)
}

/// Cầu nối nhỏ để không phụ thuộc kiểu vec f32 cụ thể.
mod glam_vec {
    pub type V = (f32, f32, f32);
}

fn ten_cap(k: &BoKhung, i: usize) -> String {
    k.vrm_cua(i).map_or(k.xuong[i].ten.clone(), |t| t.ten().to_string())
}

fn tinh(k: &BoKhung, nhan: &str) {
    println!("\n=== TĨNH {nhan}: cặp trái/phải ở tư thế nghỉ (mm) ===");
    println!("{:<22} {:>9} {:>9} {:>9} {:>9}", "cặp (trái)", "lệch đầu", "lệch đuôi", "lệch dài", "x_trái+x_phải(đầu)");
    let (mut m_dau, mut m_duoi, mut m_dai) = (0.0f64, 0.0f64, 0.0f64);
    let mut tong_x = 0.0;
    let cap = cap_doi_xung(k);
    for &(i, j) in &cap {
        let (dl, dr) = (k.dau(i), k.dau(j));
        let (ul, ur) = (k.duoi(i), k.duoi(j));
        let a = (d3((dl.x, dl.y, dl.z)) - guong(d3((dr.x, dr.y, dr.z)))).length() * 1e3;
        let b = (d3((ul.x, ul.y, ul.z)) - guong(d3((ur.x, ur.y, ur.z)))).length() * 1e3;
        let c = (k.xuong[i].dai as f64 - k.xuong[j].dai as f64).abs() * 1e3;
        let sx = (dl.x + dr.x) as f64 * 1e3;
        tong_x += sx;
        if a.max(b).max(c) > 0.5 {
            println!("{:<22} {:>9.3} {:>9.3} {:>9.3} {:>9.3}", ten_cap(k, i), a, b, c, sx);
        }
        m_dau = m_dau.max(a);
        m_duoi = m_duoi.max(b);
        m_dai = m_dai.max(c);
    }
    println!("{} cặp; max lệch đầu {m_dau:.3}, đuôi {m_duoi:.3}, dài {m_dai:.3}; trung bình x_trái+x_phải {:.3} mm (≠0 => mặt giữa lệch x=0)", cap.len(), tong_x / cap.len().max(1) as f64);
}

struct Mau {
    cap: usize,
    f: usize,
    lp: f64,
    du: f64,
}

fn phan_ra(k: &BoKhung, cd: &ChuyenDong, lech_pha: f64) -> Vec<Mau> {
    let n = cd.so_khung;
    let cap = cap_doi_xung(k);
    let s = (lech_pha * n as f64).round().rem_euclid(n as f64) as usize;
    let d = if cd.lap { dich_chu_ky(cd, &vi_tri_khop(k, cd), k.so_xuong()) } else { V3::ZERO };
    let w: Vec<Vec<M4>> = (0..n).map(|f| the_gioi_d(k, cd, f)).collect();
    let e0: Vec<V3> = cap
        .iter()
        .map(|&(i, j)| {
            let (a, b) = (k.dau(i), k.dau(j));
            d3((a.x, a.y, a.z)) - guong(d3((b.x, b.y, b.z)))
        })
        .collect();
    let mut ra = Vec::new();
    for f in 0..n {
        let g = f + s;
        if g >= n && !cd.lap {
            continue;
        }
        let bu = d * ((g / n) as f64 - s as f64 / n as f64);
        for (c, &(i, j)) in cap.iter().enumerate() {
            let e = w[f][i].w_axis.truncate() - guong(w[g % n][j].w_axis.truncate() + bu);
            ra.push(Mau { cap: c, f, lp: e.length() * 1e3, du: (e - e0[c]).length() * 1e3 });
        }
    }
    ra
}

fn in_phan_ra(k: &BoKhung, ten: &str, cd: &ChuyenDong, lech_pha: f64) {
    let cap = cap_doi_xung(k);
    let (mm, do_) = do_doi_xung(k, cd, lech_pha);
    let ra = phan_ra(k, cd, lech_pha);
    let max_lp = ra.iter().map(|m| m.lp).fold(0.0, f64::max);
    let max_du = ra.iter().map(|m| m.du).fold(0.0, f64::max);
    println!("\n--- {ten}: {} khung, lap={}, lệch pha {lech_pha}; do_doi_xung = {mm:.3} mm, {do_:.3}° | tự đo lại: max {max_lp:.3} mm, max DƯ (đã trừ lệch tĩnh) {max_du:.3} mm", cd.so_khung, cd.lap);
    let mut theo_cap: Vec<(usize, f64, usize, f64, f64)> = Vec::new(); // cặp, max lp, khung, dư tại khung đó, max dư
    for c in 0..cap.len() {
        let t: Vec<&Mau> = ra.iter().filter(|m| m.cap == c).collect();
        if let Some(m) = t.iter().max_by(|a, b| a.lp.total_cmp(&b.lp)) {
            theo_cap.push((c, m.lp, m.f, m.du, t.iter().map(|x| x.du).fold(0.0, f64::max)));
        }
    }
    theo_cap.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("  {:<22} {:>9} {:>6} {:>10} {:>9}", "cặp (trái)", "max lệch", "khung", "dư@khung", "max dư");
    for (c, lp, f, du, mdu) in theo_cap.iter().take(8) {
        println!("  {:<22} {:>9.3} {:>6} {:>10.3} {:>9.3}", ten_cap(k, cap[*c].0), lp, f, du, mdu);
    }
    // lệch theo khung: khung nào tệ nhất
    let n = cd.so_khung;
    let mut theo_khung: Vec<(usize, f64)> = (0..n).map(|f| (f, ra.iter().filter(|m| m.f == f).map(|m| m.lp).fold(0.0, f64::max))).collect();
    theo_khung.sort_by(|a, b| b.1.total_cmp(&a.1));
    let ds: Vec<String> = theo_khung.iter().take(5).map(|(f, v)| format!("{f}:{v:.2}")).collect();
    let tb = theo_khung.iter().map(|x| x.1).sum::<f64>() / n.max(1) as f64;
    println!("  khung tệ nhất (khung:mm) {}; trung bình max/khung {tb:.3} mm", ds.join(" "));
}

fn chay_bo(k: &BoKhung, nhan: &str) {
    println!("\n##### {nhan}");
    tinh(k, nhan);
    for bs in danh_sach() {
        let ten = bs.ten();
        if ten != "di_bo" && ten != "chay" {
            continue;
        }
        match bs.sinh(k, &ThamSo::moi(30.0)) {
            Ok(ra) => {
                let lp = xuong_dong_do::bao_cao::lech_pha(&ra.cd);
                in_phan_ra(k, ten, &ra.cd, lp);
            }
            Err(e) => eprintln!("{ten}: LỖI sinh {e}"),
        }
    }
}

fn main() {
    match dung_khung_that() {
        Ok(k) => {
            let cao = (0..k.so_xuong()).flat_map(|i| [k.dau(i).y, k.duoi(i).y]).fold(f32::MIN, f32::max);
            println!("Khung thật: {} xương, cao {cao:.3} m", k.so_xuong());
            chay_bo(&k, "KHUNG THẬT");
        }
        Err(e) => eprintln!("LỖI nạp khung thật: {e}"),
    }
    chay_bo(&khung_gia(0, true, &[]), "KHUNG GIẢ");
}
