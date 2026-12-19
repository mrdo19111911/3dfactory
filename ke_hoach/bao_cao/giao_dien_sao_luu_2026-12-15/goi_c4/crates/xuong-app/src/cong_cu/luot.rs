//! Một lượt chạy công cụ ở luồng nền `xuong-cong-cu`: xuất nhân vật ra `vao.glb` → `chay_huy` → (lưới) đọc glb ra.
use super::nap::MucLenh;
use crate::ghep::{self, nguon_glb, xuat::CachXuat};
use crate::kieu_ghep::NguonGhep;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Instant;
use xuong_kieu::kieu::NhanVat;
use xuong_loi::{Loi, YeuCau};
use xuong_tien_trinh::DA_HUY;

/// Lượt đang chạy.
pub(super) struct Luot {
    pub dung: String,
    pub huy: Arc<AtomicBool>,
    pub nhan: Receiver<KqLuot>,
}

/// Kết quả luồng nền gửi về.
#[derive(Default)]
pub(super) struct KqLuot {
    pub tep: Vec<String>,
    pub van_ban: String,
    pub giay: f32,
    /// Nguồn đọc từ tệp glb ra (chỉ khi lệnh `ra_luoi` và chạy xong).
    pub nguon: Option<NguonGhep>,
    pub loi: Option<String>,
    /// Bị huỷ (`Loi::ChayLoi(DA_HUY)`).
    pub huy: bool,
}

impl KqLuot {
    pub fn loi(t: String) -> Self {
        KqLuot { loi: Some(t), ..Default::default() }
    }
}

/// Mặc định của lệnh + chữ người dùng gõ (ô trống = dùng mặc định). Tên lạ / thiếu tham số bắt buộc ⇒ lỗi.
pub(super) fn kiem_tham_so(m: &MucLenh, ds: &[(String, String)]) -> Result<BTreeMap<String, String>, String> {
    let mut day_du = m.lenh.tham_so.clone();
    for (k, v) in ds {
        let Some(o) = day_du.get_mut(k) else { return Err(format!("{}: không có tham số tên `{k}`", m.xem.dung)) };
        if !v.trim().is_empty() {
            *o = v.clone();
        }
    }
    match day_du.iter().find(|(_, v)| v.is_empty()) {
        Some((k, _)) => Err(format!("{}: thiếu tham số bắt buộc `{k}`", m.xem.dung)),
        None => Ok(day_du),
    }
}

/// Yêu cầu: tệp vào `<ra>/_nhap/<plugin>_<lenh>/vao.glb`, tệp ra `<ra>/<plugin>_<lenh>_<cong>.<loai>`.
pub(super) fn lap_yeu_cau(m: &MucLenh, tham_so: BTreeMap<String, String>, thu_muc_ra: &Path) -> YeuCau {
    let nhan = m.xem.dung.replacen('.', "_", 1);
    let lam_viec = thu_muc_ra.join("_nhap").join(&nhan);
    let mut yc = YeuCau { thu_muc_lam_viec: lam_viec.clone(), tham_so, ..Default::default() };
    yc.vao.insert(m.cong_vao.clone(), lam_viec.join("vao.glb"));
    for c in &m.lenh.ra {
        yc.ra.insert(c.ten.clone(), thu_muc_ra.join(format!("{nhan}_{}.{}", c.ten, c.loai)));
    }
    yc
}

/// Khởi động luồng nền. Lỗi = không tạo được luồng.
pub(super) fn bat_dau(m: &MucLenh, yc: YeuCau, nv: Arc<NhanVat>) -> Result<Luot, String> {
    let huy = Arc::new(AtomicBool::new(false));
    let (gui, nhan) = channel();
    let (plugin, lenh, cong_vao) = (m.plugin.clone(), m.lenh.ten.clone(), m.cong_vao.clone());
    let ra_glb = m.lenh.ra.iter().find(|c| c.loai == "glb").map(|c| yc.ra[&c.ten].clone());
    let co = huy.clone();
    std::thread::Builder::new()
        .name("xuong-cong-cu".into())
        .spawn(move || {
            let t0 = Instant::now();
            let mut kq = chay(&plugin, &lenh, &yc, &cong_vao, ra_glb, &nv, &co);
            kq.giay = t0.elapsed().as_secs_f32();
            let _ = gui.send(kq);
        })
        .map_err(|e| format!("không tạo được luồng công cụ: {e}"))?;
    Ok(Luot { dung: m.xem.dung.clone(), huy, nhan })
}

/// Thân luồng nền.
fn chay(
    plugin: &xuong_tien_trinh::PluginTienTrinh,
    lenh: &str,
    yc: &YeuCau,
    cong_vao: &str,
    ra_glb: Option<PathBuf>,
    nv: &NhanVat,
    huy: &AtomicBool,
) -> KqLuot {
    if let Err(t) = chuan_bi(yc, cong_vao, nv) {
        return KqLuot::loi(t);
    }
    let ket_qua = match plugin.chay_huy(lenh, yc, huy) {
        Ok(k) => k,
        Err(Loi::ChayLoi(t)) if t == DA_HUY => return KqLuot { huy: true, ..Default::default() },
        Err(e) => return KqLuot::loi(e.to_string()),
    };
    let mut kq = KqLuot {
        tep: ket_qua.ra.values().map(|p| p.display().to_string()).collect(),
        van_ban: ket_qua.van_ban,
        ..Default::default()
    };
    if let Some(p) = ra_glb {
        match nguon_glb::nguon_tu_glb(&p, &ghep::goc_du_an()) {
            Ok(n) => kq.nguon = Some(n),
            Err(t) => kq.loi = Some(t),
        }
    }
    kq
}

/// Tạo thư mục, bỏ tệp ra cũ (do chính công cụ sinh lần trước; để kiểm "có ghi tệp ra" không nhầm bản cũ),
/// xuất nhân vật ra cổng vào glb (như nút Xuất GLB, KHÔNG kèm chuyển động).
fn chuan_bi(yc: &YeuCau, cong_vao: &str, nv: &NhanVat) -> Result<(), String> {
    let tao = |d: &Path| std::fs::create_dir_all(d).map_err(|e| format!("không tạo được thư mục {}: {e}", d.display()));
    tao(&yc.thu_muc_lam_viec)?;
    for p in yc.ra.values() {
        if let Some(cha) = p.parent() {
            tao(cha)?;
        }
        if p.is_file() {
            std::fs::remove_file(p).map_err(|e| format!("không ghi đè được tệp ra cũ {}: {e}", p.display()))?;
        }
    }
    let vao = &yc.vao[cong_vao];
    let cach = CachXuat { dang: Some("glb".into()), ..CachXuat::default() };
    ghep::xuat::xuat_tep_voi(vao, nv, &[], &cach).map(|_| ()).map_err(|t| format!("không xuất được nhân vật ra {}: {t}", vao.display()))
}
