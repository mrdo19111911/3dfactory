//! Phần chung của `tests/fbx_that.rs` (DONG-8.2, FBX thật): chạy Blender nền qua `cau_hinh/chay_an_toan.py`,
//! đọc file vị trí khớp do `cong_cu/fbx_vi_tri_khop.py` ghi, dựng khung thật A, ước quãng đường chu kỳ.

use std::path::{Path, PathBuf};
use std::process::Command;
use xuong_dong_nhap::kieu::*;

pub fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

/// `DONG_FBX_BAT_BUOC=1` (hoặc `true`): thiếu Blender/FBX cũng ĐỎ thay vì bỏ qua.
pub fn bat_buoc() -> bool {
    matches!(std::env::var("DONG_FBX_BAT_BUOC").as_deref(), Ok("1") | Ok("true"))
}

/// Thiếu đầu vào KHÁCH QUAN (không có python/Blender, hoặc thiếu file FBX)? Trả lý do; None = đủ để chạy thật.
pub fn thieu_dau_vao(ten_clip: &[&str]) -> Option<String> {
    let goc = goc_du_an();
    for t in ten_clip {
        let f = goc.join("xuong/ngoai/kenney_protagonists").join(format!("{t}.fbx"));
        if !f.is_file() {
            return Some(format!("thiếu {}", f.display()));
        }
    }
    let ra = match Command::new("python").arg(goc.join("cau_hinh").join("duong_dan.py")).output() {
        Ok(r) => r,
        Err(e) => return Some(format!("không chạy được python: {e}")),
    };
    let out = String::from_utf8_lossy(&ra.stdout);
    (!ra.status.success() || out.lines().any(|l| l.starts_with("BLENDER") && l.contains("KHONG THAY")))
        .then(|| "không tìm thấy Blender (cau_hinh/duong_dan.py)".to_string())
}

/// Chạy `blender -b --python <script> -- <tham_so>` qua trình chạy an toàn. Mọi lỗi (không chạy được, LOI,
/// TIMEOUT, CHO_QUA_LAU, mã thoát ≠ 0) → panic: Blender đã có mà hỏng là lỗi thật, không được bỏ qua.
pub fn chay_blender(script: &Path, tham_so: &[&std::ffi::OsStr], log: &Path) {
    let goc = goc_du_an();
    let mut c = Command::new("python");
    c.arg(goc.join("cau_hinh").join("chay_an_toan.py"));
    c.args(["--gb", "4", "--min-free", "0.7", "--max-proc", "3", "--timeout", "600", "--log"]).arg(log);
    c.args(["--", "-b", "--python"]).arg(script).arg("--").args(tham_so).arg("--de");
    let ra = c.output().unwrap_or_else(|e| panic!("không chạy được python/chay_an_toan: {e}"));
    let out = String::from_utf8_lossy(&ra.stdout);
    let cuoi = out.lines().last().unwrap_or("").trim().to_string();
    assert!(
        ra.status.success() && cuoi.starts_with("OK"),
        "chay_an_toan: '{cuoi}' (log {}) {}",
        log.display(),
        String::from_utf8_lossy(&ra.stderr)
    );
}

/// File `fbx_vi_tri_khop.py`: (tên xương, vị trí đầu khớp [khung][xương], mét Y lên).
pub fn doc_vi_tri(p: &Path) -> (Vec<String>, Vec<Vec<V3>>) {
    let chu = std::fs::read_to_string(p).unwrap();
    let mut d = chu.lines();
    let ten: Vec<String> = d.next().unwrap().split('\t').map(String::from).collect();
    let khung = d
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let s: Vec<f64> = l.split_whitespace().map(|x| x.parse().unwrap()).collect();
            s.chunks(3).map(|c| V3::new(c[0], c[1], c[2])).collect()
        })
        .collect();
    (ten, khung)
}

/// Khung thật A (antonia_e + tham_so_makima, hạ tay `ha_tay_do`), như `xuong-dong-tac/examples/do_dong_that.rs`.
pub fn khung_that(ha_tay_do: f32) -> Result<BoKhung, String> {
    let goc = goc_du_an();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).map_err(|e| format!("nạp antonia_e: {e}"))?;
    let tsp = goc.join("newcharmorph").join("du_lieu").join("tham_so_makima.json");
    let ts = xuong_nguon::tham_so::nap(&tsp).map_err(|e| format!("nạp {}: {e}", tsp.display()))?;
    let tc = xuong_kieu::kieu::TuyChonDung { ha_tay_do, so_xuong_moi_dinh: 0 };
    let kq = xuong_nguon::dung::tu_newcharmorph(&nv, &ts, &tc).map_err(|e| format!("dựng khung: {e}"))?;
    Ok(kq.nv.khung)
}

/// Đầu khớp thế giới mọi khung (FK f64 của lõi).
pub fn dau_moi_khung(k: &BoKhung, cd: &ChuyenDong) -> Vec<Vec<V3>> {
    (0..cd.so_khung)
        .map(|f| xuong_dong::xoay_tg::the_gioi_d(k, cd, f).iter().map(|m| m.w_axis.truncate()).collect())
        .collect()
}

/// Clip lặp xuất từ DCC thường lặp lại khung đầu ở cuối (dải khung đóng). Khung cuối trùng khung đầu
/// (mọi đầu khớp lệch < 1e-6 m) → bỏ khung cuối để `lap = true` không có bước 0 ở mối nối. Trả true nếu đã bỏ.
pub fn bo_khung_cuoi_trung(k: &BoKhung, cd: &mut ChuyenDong) -> bool {
    let n = cd.so_khung;
    if n < 3 {
        return false;
    }
    let (a, b) = (xuong_dong::xoay_tg::the_gioi_d(k, cd, 0), xuong_dong::xoay_tg::the_gioi_d(k, cd, n - 1));
    if a.iter().zip(&b).any(|(x, y)| (x.w_axis - y.w_axis).length() > 1e-6) {
        return false;
    }
    cd.so_khung = n - 1;
    cd.xoay.truncate((n - 1) * cd.so_xuong);
    cd.tinh_tien.truncate((n - 1) * cd.so_xuong);
    for (_, v) in cd.hinh.iter_mut() {
        v.truncate(n - 1);
    }
    true
}

/// Ước quãng đường một chu kỳ (mét, khung NGUỒN) cho clip đi/chạy tại chỗ: chân đang chạm đất trôi lùi với vận tốc
/// đất. Điểm mỗi bàn = đầu xương Toes (thiếu thì Foot); chạm = cao ≤ thấp nhất + 1 % chiều cao hông; vận tốc đất
/// = trung vị của −Δz giữa hai khung liền nhau cùng chạm (cả hai bàn). qd = v · số khung. Không đủ mẫu → 0.
pub fn uoc_quang_duong(dau: &[Vec<V3>], xa: &std::collections::BTreeMap<TenVrm, usize>, cao_hong: f64) -> f64 {
    let mut v = Vec::new();
    for (ngon, ban) in [(TenVrm::LeftToes, TenVrm::LeftFoot), (TenVrm::RightToes, TenVrm::RightFoot)] {
        let Some(&j) = xa.get(&ngon).or_else(|| xa.get(&ban)) else { continue };
        let y_min = dau.iter().map(|d| d[j].y).fold(f64::MAX, f64::min);
        let cham = |f: usize| dau[f][j].y <= y_min + 0.01 * cao_hong;
        let n = dau.len();
        v.extend((0..n).filter(|&f| cham(f) && cham((f + 1) % n)).map(|f| -(dau[(f + 1) % n][j].z - dau[f][j].z)));
    }
    if v.len() < 3 {
        return 0.0;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2].max(0.0) * dau.len() as f64
}
