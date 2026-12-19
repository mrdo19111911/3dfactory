//! Một lượt chạy công cụ ở luồng nền `xuong-cong-cu`: xuất nhân vật ra `vao.glb` → `chay_huy` → (lưới) đọc glb ra.
use super::muon_mau;
use super::nap::MucLenh;
use crate::ghep::{self, nguon_glb, xuat::CachXuat};
use crate::kieu::DuAn;
use crate::kieu_ghep::NguonGhep;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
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
    /// Bản chép dự án lúc bấm Chạy: khác lúc nhận ⇒ không tự thay nhân vật.
    pub du_an: DuAn,
    /// `doi_nguon` đã chạy trong lúc lượt chạy (`CongCu::nguon_da_doi`).
    pub nguon_doi: bool,
}

/// Kết quả luồng nền gửi về.
#[derive(Default)]
pub(super) struct KqLuot {
    pub tep: Vec<String>,
    pub van_ban: String,
    pub giay: f32,
    /// Nguồn đọc từ tệp glb ra (chỉ khi lệnh `ra_luoi` và chạy xong).
    pub nguon: Option<NguonGhep>,
    /// Dòng báo "đã lấy lại màu" (D29): chỉ hiện khi app thật sự thay nhân vật bằng `nguon` (tệp trên đĩa không đổi).
    pub dong_mau: Option<String>,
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
/// Chặn lần hai (sau luật tên lúc nạp): mọi tệp vào-ra phải nằm NGAY trong thư mục của nó, nếu không thì lỗi, không chạy.
pub(super) fn lap_yeu_cau(m: &MucLenh, tham_so: BTreeMap<String, String>, thu_muc_ra: &Path) -> Result<YeuCau, String> {
    let nhan = m.xem.dung.replacen('.', "_", 1);
    let nhap = thu_muc_ra.join("_nhap");
    let lam_viec = nhap.join(&nhan);
    let mut yc = YeuCau { thu_muc_lam_viec: lam_viec.clone(), tham_so, ..Default::default() };
    yc.vao.insert(m.cong_vao.clone(), lam_viec.join("vao.glb"));
    for c in &m.lenh.ra {
        yc.ra.insert(c.ten.clone(), thu_muc_ra.join(format!("{nhan}_{}.{}", c.ten, c.loai)));
    }
    let mut kiem = vec![(lam_viec.as_path(), nhap.as_path())];
    kiem.extend(yc.vao.values().map(|p| (p.as_path(), lam_viec.as_path())));
    kiem.extend(yc.ra.values().map(|p| (p.as_path(), thu_muc_ra)));
    if let Some((p, _)) = kiem.iter().find(|(p, cha)| !ngay_trong(p, cha)) {
        return Err(format!("{}: tệp {} nằm ngoài thư mục cho phép, không chạy", m.xem.dung, p.display()));
    }
    Ok(yc)
}

/// `p` nằm ngay trong `cha` và tên chỉ gồm a-z, 0-9, `_`, `.` (không `..`).
fn ngay_trong(p: &Path, cha: &Path) -> bool {
    let ten = p.file_name().and_then(|t| t.to_str()).unwrap_or("");
    let ky_tu = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.';
    p.parent() == Some(cha) && !ten.is_empty() && !ten.contains("..") && ten.chars().all(ky_tu)
}

/// Khởi động luồng nền. Lỗi = không tạo được luồng.
pub(super) fn bat_dau(m: &MucLenh, yc: YeuCau, nv: Arc<NhanVat>, du_an: DuAn) -> Result<Luot, String> {
    let huy = Arc::new(AtomicBool::new(false));
    let (gui, nhan) = channel();
    let (plugin, lenh, cong_vao) = (m.plugin.clone(), m.lenh.ten.clone(), m.cong_vao.clone());
    let ra_glb = m.lenh.ra.iter().find(|c| c.loai == "glb").map(|c| yc.ra[&c.ten].clone());
    let co = huy.clone();
    xuong_nhat_ky::buoc!("cong_cu", "bắt đầu {} = {plugin_ten}.{lenh}; vào {:?}; ra {:?}; tham số {:?}; thư mục làm việc {} (dòng lệnh đầy đủ dựng trong xuong-tien-trinh, không lộ ra)",
        m.xem.dung, yc.vao, yc.ra, yc.tham_so, yc.thu_muc_lam_viec.display(), plugin_ten = m.xem.dung.split(" · ").next().unwrap_or(""));
    std::thread::Builder::new()
        .name("xuong-cong-cu".into())
        .spawn(move || {
            let t0 = Instant::now();
            let mut kq = chay(&plugin, &lenh, &yc, &cong_vao, ra_glb, &nv, &co);
            kq.giay = t0.elapsed().as_secs_f32();
            let _ = gui.send(kq);
        })
        .map_err(|e| format!("không tạo được luồng công cụ: {e}"))?;
    Ok(Luot { dung: m.xem.dung.clone(), huy, nhan, du_an, nguon_doi: false })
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
    // đã bấm Huỷ thì khỏi đọc lưới (nơi nhận cũng xét cờ)
    if let Some(p) = ra_glb.filter(|_| !huy.load(Ordering::Relaxed)) {
        match doc_ra(&p, &yc.vao[cong_vao]) {
            Ok((n, dong, mau)) => {
                kq.nguon = Some(n);
                kq.dong_mau = mau;
                kq.van_ban = dong.into_iter().map(|d| d + "\n").chain([std::mem::take(&mut kq.van_ban)]).collect();
            }
            Err(t) => kq.loi = Some(t),
        }
    }
    kq
}

/// Đọc tệp ra `p` như `nguon_tu_glb`, nhưng vật liệu thiếu ảnh được mượn lại từ tệp đã gửi `vao` (D29).
/// Trả thêm các dòng báo (thiếu xương) để đặt đầu `van_ban`, và dòng báo mượn màu (chỉ hiện khi thay nhân vật thật).
fn doc_ra(p: &Path, vao: &Path) -> Result<(NguonGhep, Vec<String>, Option<String>), String> {
    if nguon_glb::ten_bi_chan(p) {
        return Err(format!("Không mở tệp này ({}): tên tệp nằm trong danh sách bị chặn.", p.display()));
    }
    let mut ra = xuong_glb::kieu::doc_tep(p).map_err(|e| format!("Không đọc được tệp GLB {}: {e}", p.display()))?;
    let (mut dong, mut mau) = (Vec::new(), None);
    if !muon_mau::thieu_anh(&ra).is_empty() {
        if let Ok(cu) = xuong_glb::kieu::doc_tep(vao) {
            let (n, m) = muon_mau::muon(&mut ra, &cu);
            mau = dong_muon(n, m);
        }
    }
    if ra.nhan_vat.khung.so_xuong() == 0 || ra.nhan_vat.da.is_none() {
        dong.push("Kết quả không có xương: nhân vật này không tạo dáng hay chạy chuyển động được.".into());
    }
    nguon_glb::nguon_tu_kq(ra, p, &ghep::goc_du_an()).map(|n| (n, dong, mau))
}

/// Dòng báo mượn màu; không mượn được vật liệu nào ⇒ không báo.
fn dong_muon(n: usize, m: usize) -> Option<String> {
    (n > 0).then(|| format!("Đã lấy lại màu cho {n}/{m} vật liệu từ nhân vật cũ (công cụ không trả ảnh màu)."))
}

/// Ghép dòng mượn màu vào đầu `van_ban`; `da_thay` = app thật sự thay nhân vật (không thay ⇒ bỏ dòng, vì tệp trên đĩa không đổi).
pub(super) fn ghep_dong_mau(mau: Option<String>, da_thay: bool, van_ban: String) -> String {
    match mau {
        Some(d) if da_thay => format!("{d}\n{van_ban}"),
        _ => van_ban,
    }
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
            xuong_nhat_ky::buoc!("cong_cu", "XOÁ tệp ra cũ {} ({} byte) trước khi chạy", p.display(), crate::nhat_ky_app::co_tep(p));
            std::fs::remove_file(p).map_err(|e| format!("không ghi đè được tệp ra cũ {}: {e}", p.display()))?;
        }
    }
    let vao = &yc.vao[cong_vao];
    let cach = CachXuat { dang: Some("glb".into()), ..CachXuat::default() };
    xuong_nhat_ky::buoc!("cong_cu", "xuất nhân vật vào {} ({} đỉnh, {} xương, da: {}, {} morph)", vao.display(), nv.dinh.len(), nv.khung.so_xuong(), nv.da.is_some(), nv.hinh.len());
    ghep::xuat::xuat_tep_voi(vao, nv, &[], &cach).map(|_| ()).map_err(|t| format!("không xuất được nhân vật ra {}: {t}", vao.display()))
}

#[cfg(test)]
mod test {
    use super::{dong_muon, ghep_dong_mau, ngay_trong};
    use std::path::Path;

    #[test]
    fn dong_mau_chi_hien_khi_that_su_thay_nhan_vat() {
        let d = dong_muon(2, 3);
        assert_eq!(dong_muon(0, 3), None);
        assert!(d.as_deref().is_some_and(|t| t.contains("2/3")));
        assert_eq!(ghep_dong_mau(d.clone(), false, "vb".into()), "vb");
        assert_eq!(ghep_dong_mau(None, true, "vb".into()), "vb");
        let co = ghep_dong_mau(d, true, "vb".into());
        assert!(co.starts_with("Đã lấy lại màu cho 2/3") && co.ends_with("\nvb"));
    }

    #[test]
    fn chi_nhan_tep_ngay_trong_thu_muc() {
        let cha = Path::new(r"C:\ra\cong_cu");
        assert!(ngay_trong(&cha.join("thu_l_mesh.glb"), cha));
        for ten in [r"x\..\..\y.glb", "../y.glb", "a/b.glb", "c:d.glb", "a..glb", "Hoa.glb"] {
            assert!(!ngay_trong(&cha.join(ten), cha), "{ten}");
        }
        assert!(!ngay_trong(Path::new(r"C:\khac\a.glb"), cha));
    }
}
