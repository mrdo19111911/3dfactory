//! NGUON-7.2 — 13 mốc thân có tên, dạng `KhopDinh` (đi theo thanh trượt), hệ glTF.
//!
//! Không có đáp án Python trực tiếp; dựng bằng luật hình học trên lưới nền `nen[kieu_mac_dinh]` + khớp nguồn
//! (`khop::khop_tu_luoi`) + xương trội của từng đỉnh (trọng số da lớn nhất). Mỗi mốc là ĐỈNH DA (không lệch):
//! mốc bên trái = 1 đỉnh (w = 1), mốc bên phải = đỉnh gần ảnh gương (−x) của mốc trái; mốc giữa = cực trị
//! trong các đỉnh nằm ĐÚNG đường giữa (|x| ≤ 1e-5, 1 đỉnh), không có thì |x| ≤ 1 cm và lấy trung bình với đỉnh
//! gương (0.5/0.5). "Cực trị theo h" = đỉnh có p·h lớn nhất trong vùng.
//! Luật (hệ Python: z lên, trước = −y, +x = trái; `dau(b)` = khớp đầu xương b; LAT = ±1 cm quanh mức z):
//! - dinh_dau: cực trị +z của đỉnh trội `head`.  tai.L: cực trị +x của đỉnh trội `head` (vành tai).
//! - gay: mốc giữa, cực trị +y (sau) của đỉnh trội `neck`, LAT quanh z giữa `dau(neck)` và `dau(head)`.
//! - vai.L: cực trị +z của đỉnh trội `shoulder.L`/`upper_arm.L`, |x − dau(upper_arm.L).x| ≤ 1 cm.
//! - nguc: mức z = đỉnh thân (goc, spine.*) nhô trước nhất trên `dau(spine.002)`; mốc giữa, cực trị −y của đỉnh
//!   thân trong LAT đó.
//! - eo/hong: bề rộng thân = nửa bề rộng theo x của THIẾT DIỆN cắt cạnh tam giác (cả 3 đỉnh trội thân + đùi, nên
//!   không lẫn tay) với mặt z — không phụ thuộc khoảng cách vòng cạnh (`moc_than_lat.rs`); lấy mẫu bước 0,2 % H,
//!   làm trơn ±0,5 % H (H = chiều cao lưới). eo: mức hẹp nhất trong [dau(thigh.L).z, mức ngực]; mốc giữa, cực trị
//!   −y của đỉnh thân trong LAT.  hong: mức rộng nhất trong [dau(thigh.L).z − DUOI_HANG·(đùi), eo) — được thấp hơn
//!   khớp háng; dưới đáy chậu thiết diện là hai đùi gộp lại. Mốc hong đặt ở mức đó: giữa-trước, không có thì
//!   giữa-sau, không có thì đỉnh ngoài cùng bên trái. Mốc hong chỉ tin được ĐỘ CAO: điểm giữa-trước ở mức này
//!   thường là đáy chậu/mu (Antonia: đỉnh đáy chậu), không phải mấu chuyển hai bên.
//! - goi.L: cực trị −y của đỉnh trội `thigh.L`/`shin.L` trong LAT quanh `dau(shin.L).z`.
//! - mat_ca.L: cực trị +x (mắt cá ngoài) của đỉnh trội `shin.L`/`foot.L`, ±1.5 cm quanh `dau(foot.L).z`.
//!
//! Lỗi: không xương → `KhongCoXuong`; thiếu xương rigify cần dùng → `TenLa { loai: "xương" }`; nen sai cỡ → `SaiCo`;
//! vùng rỗng → `KhongHoTro`. Kiểm: đủ 13; cặp trái/phải đối xứng ≤ 1 mm, mốc giữa |x| ≤ 1 mm; mỗi mốc cách đỉnh da
//! gần nhất ≤ 5 mm trên Antonia (đúng theo cấu tạo: mốc là đỉnh da); kéo mọi thanh thì mốc đi theo lưới; eo là
//! cực tiểu, hông là cực đại thiết diện, eo − hông ∈ [0,10; 0,25]·H; ca tổng hợp chứng minh không bắt khe vòng cạnh.

use crate::khop::khop_tu_luoi;
use crate::kieu::{LoiNguon, MocCoTen, NcmNhanVat};
use glam::DVec3;
use xuong_kieu::kieu::KhopDinh;

#[path = "moc_than_chon.rs"]
mod chon;
use chon::{cuc_tri, giua, guong, mot};

#[path = "moc_than_lat.rs"]
mod lat;

/// Tên 13 mốc thân, đúng thứ tự trả về.
pub const TEN_MOC_THAN: [&str; 13] = [
    "dinh_dau", "tai.L", "tai.R", "gay", "vai.L", "vai.R", "nguc", "eo", "hong", "goi.L", "goi.R", "mat_ca.L",
    "mat_ca.R",
];

/// Nửa bề dày lát quanh một mức z (m).
const LAT: f64 = 0.01;
/// Cận dưới vùng tìm hông = khớp háng hạ xuống phần này của chiều dài đùi (khớp háng → khớp gối).
const DUOI_HANG: f64 = 0.5;
/// Đỉnh coi là nằm đúng đường giữa khi |x| ≤ GIUA (m).
const GIUA: f64 = 1e-5;
const TRUOC: DVec3 = DVec3::NEG_Y;

/// Dữ liệu dùng chung khi chọn mốc (hệ Python).
pub(crate) struct Dl {
    pub(crate) p: Vec<DVec3>,
    /// Xương trội của từng đỉnh (u32::MAX = hàng da rỗng).
    troi: Vec<u32>,
    ten: Vec<String>,
    khop: Vec<DVec3>,
    khop_dau: Vec<i32>,
    tam: Vec<[u32; 3]>,
}

impl Dl {
    fn xuong(&self, ten: &str) -> Result<u32, LoiNguon> {
        self.ten.iter().position(|t| t == ten).map(|b| b as u32).ok_or_else(|| LoiNguon::TenLa { loai: "xương", ten: ten.into() })
    }
    fn dau(&self, ten: &str) -> Result<DVec3, LoiNguon> {
        let b = self.xuong(ten)? as usize;
        let j = self.khop_dau.get(b).copied().unwrap_or(-1);
        Ok(if j < 0 { DVec3::ZERO } else { self.khop.get(j as usize).copied().unwrap_or(DVec3::ZERO) })
    }
    fn bo(&self, ten: &[&str]) -> Result<Vec<u32>, LoiNguon> {
        ten.iter().map(|t| self.xuong(t)).collect()
    }
    fn thuoc(&self, i: usize, bo: &[u32]) -> bool {
        bo.contains(&self.troi[i])
    }
}

fn dung_dl(nv: &NcmNhanVat) -> Result<Dl, LoiNguon> {
    let x = nv.xuong.as_ref().ok_or_else(|| LoiNguon::KhongCoXuong(nv.ten.clone()))?;
    let nen = nv.nen.get(nv.kieu_mac_dinh).ok_or(LoiNguon::SaiCo { vat: "nen (kiểu mặc định)".into(), can: nv.kieu_mac_dinh + 1, co: nv.nen.len() })?;
    let n = nv.n_dinh();
    if nen.len() != n || x.n_dinh() != n {
        return Err(LoiNguon::SaiCo { vat: "nen / da (N)".into(), can: n, co: nen.len().min(x.n_dinh()) });
    }
    let p: Vec<DVec3> = nen.iter().map(|q| DVec3::from_array(q.map(f64::from))).collect();
    let troi = x
        .d_con_tro
        .windows(2)
        .map(|c| {
            let hang = c[0]..c[1].min(x.d_xuong.len()).min(x.d_trong_so.len());
            hang.fold((u32::MAX, f64::NEG_INFINITY), |t, o| if x.d_trong_so[o] > t.1 { (x.d_xuong[o], x.d_trong_so[o]) } else { t }).0
        })
        .collect();
    Ok(Dl { khop: khop_tu_luoi(x, &p), p, troi, ten: x.ten.clone(), khop_dau: x.khop_dau.clone(), tam: nv.tam.clone() })
}

/// Mốc giữa: cực trị theo `h` của đỉnh thuộc `bo` trong LAT quanh mức z; ưu tiên đỉnh nằm ĐÚNG đường giữa
/// (|x| ≤ GIUA, 1 đỉnh, luôn trên da khi kéo thanh lệch bên), không có thì |x| ≤ LAT (trung bình với đỉnh gương).
fn giua_theo(dl: &Dl, h: DVec3, bo: &[u32], z: f64, moc: &str) -> Result<KhopDinh, LoiNguon> {
    let vung = |i: usize, rong: f64| dl.thuoc(i, bo) && dl.p[i].x.abs() <= rong && (dl.p[i].z - z).abs() <= LAT;
    let i = cuc_tri(dl, h, moc, |i| vung(i, GIUA)).or_else(|_| cuc_tri(dl, h, moc, |i| vung(i, LAT)))?;
    Ok(giua(dl, i))
}

/// Đỉnh bên trái theo luật (tai, vai, goi, mat_ca).
fn ben_trai(dl: &Dl) -> Result<[usize; 4], LoiNguon> {
    let head = dl.bo(&["head"])?;
    let tai = cuc_tri(dl, DVec3::X, "tai.L", |i| dl.thuoc(i, &head))?;
    let (vx, vai_bo) = (dl.dau("upper_arm.L")?.x, dl.bo(&["shoulder.L", "upper_arm.L"])?);
    let vai = cuc_tri(dl, DVec3::Z, "vai.L", |i| dl.thuoc(i, &vai_bo) && (dl.p[i].x - vx).abs() <= LAT)?;
    let (gz, goi_bo) = (dl.dau("shin.L")?.z, dl.bo(&["thigh.L", "shin.L"])?);
    let goi = cuc_tri(dl, TRUOC, "goi.L", |i| dl.thuoc(i, &goi_bo) && (dl.p[i].z - gz).abs() <= LAT)?;
    let (mz, ca_bo) = (dl.dau("foot.L")?.z, dl.bo(&["shin.L", "foot.L"])?);
    let ca = cuc_tri(dl, DVec3::X, "mat_ca.L", |i| dl.thuoc(i, &ca_bo) && (dl.p[i].z - mz).abs() <= 1.5 * LAT)?;
    Ok([tai, vai, goi, ca])
}

/// Mốc giữa: [dinh_dau, gay, nguc, eo, hong].
fn mien_giua(dl: &Dl) -> Result<[KhopDinh; 5], LoiNguon> {
    let (head, neck) = (dl.bo(&["head"])?, dl.bo(&["neck"])?);
    let dinh = giua(dl, cuc_tri(dl, DVec3::Z, "dinh_dau", |i| dl.thuoc(i, &head))?);
    let gz = 0.5 * (dl.dau("neck")?.z + dl.dau("head")?.z);
    let gay = giua_theo(dl, DVec3::Y, &neck, gz, "gay")?;
    let than = dl.bo(&["goc", "spine.001", "spine.002", "spine.003"])?;
    let (nz, hong_bo) = nguc_va_bo(dl, &than)?;
    let (eo, hong) = eo_hong(dl, &hong_bo, nz)?;
    Ok([dinh, gay, giua_theo(dl, TRUOC, &than, nz, "nguc")?, giua_theo(dl, TRUOC, &than, eo.z, "eo")?, dat_hong(dl, &hong_bo, hong.z)?])
}

/// Mức z ngực và bộ xương "thân + đùi" dùng cho eo/hông.
fn nguc_va_bo(dl: &Dl, than: &[u32]) -> Result<(f64, Vec<u32>), LoiNguon> {
    let z2 = dl.dau("spine.002")?.z;
    let nz = dl.p[cuc_tri(dl, TRUOC, "nguc", |i| dl.thuoc(i, than) && dl.p[i].z > z2)?].z;
    let mut bo = than.to_vec();
    bo.extend(dl.bo(&["thigh.L", "thigh.R"])?);
    Ok((nz, bo))
}

/// Mẫu thiết diện của eo và hông (luật ở đầu file).
fn eo_hong(dl: &Dl, bo: &[u32], z_nguc: f64) -> Result<(lat::Mau, lat::Mau), LoiNguon> {
    let (z_hang, z_goi) = (dl.dau("thigh.L")?.z, dl.dau("shin.L")?.z);
    let (lo, hi) = dl.p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q.z), b.max(q.z)));
    let td = lat::ThietDien::moi(&dl.p, &dl.tam, |i| dl.thuoc(i, bo));
    lat::chon_eo_hong(&td, hi - lo, z_hang - DUOI_HANG * (z_hang - z_goi), z_hang, z_nguc)
}

/// Mốc `hong` tại mức z: giữa-trước (đúng đường giữa), rồi giữa-sau, rồi giữa ±LAT trước/sau; không có thì
/// đỉnh ngoài cùng bên trái (+x) — khi đó chỉ ĐỘ CAO của mốc là tin được (xem doc đầu file).
fn dat_hong(dl: &Dl, bo: &[u32], z: f64) -> Result<KhopDinh, LoiNguon> {
    let vung = |i: usize, rong: f64| dl.thuoc(i, bo) && dl.p[i].x.abs() <= rong && (dl.p[i].z - z).abs() <= LAT;
    for (h, rong) in [(TRUOC, GIUA), (DVec3::Y, GIUA), (TRUOC, LAT), (DVec3::Y, LAT)] {
        if let Ok(i) = cuc_tri(dl, h, "hong", |i| vung(i, rong)) {
            return Ok(giua(dl, i));
        }
    }
    Ok(mot(cuc_tri(dl, DVec3::X, "hong", |i| dl.thuoc(i, bo) && (dl.p[i].z - z).abs() <= LAT)?))
}

/// 13 mốc thân trên lưới nền kiểu mặc định của `nv`.
pub fn moc_than(nv: &NcmNhanVat) -> Result<Vec<MocCoTen>, LoiNguon> {
    let dl = dung_dl(nv)?;
    let [tai, vai, goi, ca] = ben_trai(&dl)?;
    let [dinh, gay, nguc, eo, hong] = mien_giua(&dl)?;
    let g = |i: usize| mot(guong(&dl, i));
    let khop = [dinh, mot(tai), g(tai), gay, mot(vai), g(vai), nguc, eo, hong, mot(goi), g(goi), mot(ca), g(ca)];
    Ok(TEN_MOC_THAN.iter().zip(khop).map(|(t, khop)| MocCoTen { ten: t.to_string(), khop }).collect())
}

#[cfg(test)]
#[path = "moc_than_thu.rs"]
mod thu;
#[cfg(test)]
#[path = "moc_than_lat_thu.rs"]
mod lat_thu;
