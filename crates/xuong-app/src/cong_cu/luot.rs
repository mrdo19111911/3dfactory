//! Một lượt chạy công cụ ở luồng nền `xuong-cong-cu`: xuất nhân vật ra `vao.glb` → `chay_huy` (ghi ra tên TẠM) →
//! thành công thì đổi tên tạm thành tên cuối (thất bại: tệp cũ còn nguyên, tệp tạm dở bị dọn, T-5.1) → (lưới) đọc glb ra
//! + đọc lại `vao.glb` làm nhân vật gốc để so / chép xương (T-1, T-4).
use super::muon_mau;
use super::nap::MucLenh;
use crate::ghep::{self, nguon_glb, xuat::CachXuat};
use crate::kieu::DuAn;
use crate::thay_nhan_vat::{the_thay, KetQuaRa};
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
    /// Lưới đọc từ tệp glb ra (chỉ khi lệnh `ra_luoi` và chạy xong): chờ người dùng quyết thay hay giữ.
    pub ra: Option<KetQuaRa>,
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

/// Đuôi tên tệp ra tạm: công cụ ghi `<plugin>_<lenh>_<cong>_tam.<loai>`, xong mới đổi thành tên cuối.
const DUOI_TAM: &str = "_tam";

/// Tên cuối của tệp ra tạm `p` (bỏ `_tam` trước đuôi).
pub(super) fn ten_cuoi(p: &Path) -> PathBuf {
    let ten = p.file_stem().map(|t| t.to_string_lossy().into_owned()).unwrap_or_default();
    let ten = ten.strip_suffix(DUOI_TAM).unwrap_or(&ten);
    p.with_file_name(match p.extension() {
        Some(e) => format!("{ten}.{}", e.to_string_lossy()),
        None => ten.to_string(),
    })
}

/// Yêu cầu: tệp vào `<ra>/_nhap/<plugin>_<lenh>/vao.glb`, tệp ra TẠM `<ra>/<plugin>_<lenh>_<cong>_tam.<loai>` (tên cuối: `ten_cuoi`).
/// Chặn lần hai (sau luật tên lúc nạp): mọi tệp vào-ra phải nằm NGAY trong thư mục của nó, nếu không thì lỗi, không chạy.
pub(super) fn lap_yeu_cau(m: &MucLenh, tham_so: BTreeMap<String, String>, thu_muc_ra: &Path) -> Result<YeuCau, String> {
    let nhan = m.xem.dung.replacen('.', "_", 1);
    let nhap = thu_muc_ra.join("_nhap");
    let lam_viec = nhap.join(&nhan);
    let mut yc = YeuCau { thu_muc_lam_viec: lam_viec.clone(), tham_so, ..Default::default() };
    yc.vao.insert(m.cong_vao.clone(), lam_viec.join("vao.glb"));
    for c in &m.lenh.ra {
        yc.ra.insert(c.ten.clone(), thu_muc_ra.join(format!("{nhan}_{}{DUOI_TAM}.{}", c.ten, c.loai)));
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
    let ra_glb = m.lenh.ra.iter().find(|c| c.loai == "glb").map(|c| ten_cuoi(&yc.ra[&c.ten]));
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
        Err(Loi::ChayLoi(t)) if t == DA_HUY => {
            don_tam(yc);
            return KqLuot { huy: true, ..Default::default() };
        }
        Err(e) => {
            don_tam(yc);
            return KqLuot::loi(e.to_string());
        }
    };
    let tep = match doi_ten_cuoi(yc) {
        Ok(t) => t,
        Err(t) => return KqLuot::loi(t),
    };
    let mut kq = KqLuot { tep: tep.iter().map(|p| p.display().to_string()).collect(), van_ban: ket_qua.van_ban, ..Default::default() };
    // đã bấm Huỷ thì khỏi đọc lưới (nơi nhận cũng xét cờ)
    if let Some(p) = ra_glb.filter(|_| !huy.load(Ordering::Relaxed)) {
        match doc_ra(&p, &yc.vao[cong_vao]) {
            Ok(r) => kq.ra = Some(r),
            Err(t) => kq.loi = Some(t),
        }
    }
    kq
}

/// Đọc tệp ra `p` (vật liệu thiếu ảnh mượn lại từ tệp đã gửi `vao`, D29) và đọc `vao` làm nhân vật gốc để so / chép xương.
fn doc_ra(p: &Path, vao: &Path) -> Result<KetQuaRa, String> {
    if nguon_glb::ten_bi_chan(p) {
        return Err(format!("Không mở tệp này ({}): tên tệp nằm trong danh sách bị chặn.", p.display()));
    }
    let mut ra = xuong_glb::kieu::doc_tep(p).map_err(|e| format!("Không đọc được tệp kết quả {}: {e}", p.display()))?;
    let cu = match xuong_glb::kieu::doc_tep(vao) {
        Ok(c) => Some(c),
        Err(e) => {
            xuong_nhat_ky::buoc!("loi", "đọc lại tệp vào {} để so / chép xương LỖI: {e}", vao.display());
            None
        }
    };
    let mut dong_mau = None;
    if let Some(c) = cu.as_ref().filter(|_| !muon_mau::thieu_anh(&ra).is_empty()) {
        let (n, m) = muon_mau::muon(&mut ra, c);
        dong_mau = dong_muon(n, m);
    }
    let the = the_thay(p, cu.as_ref(), &ra);
    Ok(KetQuaRa { kq: ra, cu: cu.map(|c| Arc::new(c.nhan_vat)), tep: p.to_path_buf(), dong_mau, the })
}

/// Dòng báo mượn màu; không mượn được vật liệu nào ⇒ không báo.
fn dong_muon(n: usize, m: usize) -> Option<String> {
    (n > 0).then(|| format!("Đã lấy lại màu cho {n}/{m} vật liệu từ nhân vật cũ (công cụ không trả ảnh màu)."))
}

/// Tạo thư mục, dọn tệp ra TẠM sót lại (tệp ra cũ tên cuối GIỮ nguyên tới khi lượt này thành công),
/// xuất nhân vật ra cổng vào glb (như nút Xuất GLB, KHÔNG kèm chuyển động).
fn chuan_bi(yc: &YeuCau, cong_vao: &str, nv: &NhanVat) -> Result<(), String> {
    let tao = |d: &Path| std::fs::create_dir_all(d).map_err(|e| format!("không tạo được thư mục {}: {e}", d.display()));
    tao(&yc.thu_muc_lam_viec)?;
    for p in yc.ra.values() {
        if let Some(cha) = p.parent() {
            tao(cha)?;
        }
    }
    don_tam(yc);
    let vao = &yc.vao[cong_vao];
    let cach = CachXuat { dang: Some("glb".into()), ..CachXuat::default() };
    xuong_nhat_ky::buoc!("cong_cu", "xuất nhân vật vào {} ({} đỉnh, {} xương, da: {}, {} morph)", vao.display(), nv.dinh.len(), nv.khung.so_xuong(), nv.da.is_some(), nv.hinh.len());
    ghep::xuat::xuat_tep_voi(vao, nv, &[], &cach).map(|_| ()).map_err(|t| format!("không xuất được nhân vật ra {}: {t}", vao.display()))
}

/// Xoá các tệp ra tạm (sót từ lần trước, hoặc dở dang khi công cụ lỗi / bị huỷ).
fn don_tam(yc: &YeuCau) {
    for p in yc.ra.values().filter(|p| p.is_file()) {
        let kq = std::fs::remove_file(p);
        xuong_nhat_ky::buoc!("cong_cu", "dọn tệp ra tạm {}: {}", p.display(), kq.map_or_else(|e| format!("LỖI {e}"), |_| "đã xoá".into()));
    }
}

/// Công cụ chạy xong: đổi tên tệp tạm thành tên cuối (thay tệp cũ cùng tên). Trả tên cuối của mọi cổng ra.
fn doi_ten_cuoi(yc: &YeuCau) -> Result<Vec<PathBuf>, String> {
    let mut ra = Vec::new();
    for p in yc.ra.values() {
        let cuoi = ten_cuoi(p);
        if p.is_file() {
            std::fs::rename(p, &cuoi).map_err(|e| format!("không đổi được tên {} thành {}: {e}", p.display(), cuoi.display()))?;
            xuong_nhat_ky::buoc!("cong_cu", "đổi tên tệp tạm {} → {} ({} byte)", p.display(), cuoi.display(), crate::nhat_ky_app::co_tep(&cuoi));
        }
        ra.push(cuoi);
    }
    Ok(ra)
}

#[cfg(test)]
mod test {
    use super::{dong_muon, ngay_trong, ten_cuoi};
    use std::path::Path;

    #[test]
    fn dong_mau_chi_hien_khi_muon_duoc() {
        let d = dong_muon(2, 3);
        assert_eq!(dong_muon(0, 3), None);
        assert!(d.as_deref().is_some_and(|t| t.starts_with("Đã lấy lại màu cho 2/3")));
    }

    #[test]
    fn ten_tam_va_ten_cuoi() {
        let cha = Path::new(r"C:\ra\cong_cu");
        assert_eq!(ten_cuoi(&cha.join("thu_sao_luoi_tam.glb")), cha.join("thu_sao_luoi.glb"));
        assert_eq!(ten_cuoi(&cha.join("thu_do_bao_cao_tam.txt")), cha.join("thu_do_bao_cao.txt"));
        assert!(ngay_trong(&cha.join("thu_sao_luoi_tam.glb"), cha));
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
