//! Báo cáo khả năng (port `arkit.kha_nang_chi_tiet` + `arkit._kiem`): mỗi núm được xếp "ngay" (công thức lái
//! ngay CHẠY được trên dữ liệu: đủ hình L3 và đúng hướng/bên, hoặc đủ nhóm trọng số + khớp cho khối cứng), còn
//! lại theo kiểu chuyển động: `sua` (cuộn/phồng/ép) → "can_xuong_va_sua_hinh", khác → "can_xuong".
//! Hướng đặc tả đã ở glTF; phép đổi trục là phép quay nên cosin và toạ độ x giữ nguyên như Python.

use xuong_kieu::kieu::DVec3;

use crate::bang_arkit::{ben, dac_ta, KieuNut};
use crate::cong_thuc::{cong_thuc_goc, CongThuc};
use crate::kieu::{Hinh, KhopRigify, NhomTrongSo, NutArkit};

/// Hình sẵn có phải đi cùng hướng đặc tả ít nhất chừng này (cosin), = `arkit.NGUONG_HUONG`.
pub const NGUONG_HUONG: f64 = 0.3;

/// Tên gốc của nhóm rigify thuộc đầu, = `_arkit_nguon.GOC_MAT`.
const GOC_MAT: [&str; 14] =
    ["brow", "cheek", "chin", "ear", "forehead", "jaw", "lid", "lip", "nose", "pupil", "temple", "tongue", "eye", "teeth"];

/// Vùng đặc tả → tiền tố tên nhóm rigify làm "vốn", = `_arkit_cong_thuc.VUNG_RIGIFY`.
const VUNG_RIGIFY: [(&str, &[&str]); 15] = [
    ("mi tren", &["lid.T"]), ("mi duoi", &["lid.B"]), ("nhan cau", &["eye", "pupil"]),
    ("may", &["brow"]), ("may trong", &["brow"]), ("may ngoai", &["brow"]),
    ("ham", &["jaw", "chin", "teeth.B"]), ("luoi", &["tongue"]),
    ("moi", &["lip"]), ("moi tren", &["lip.T"]), ("moi duoi", &["lip.B"]), ("khoe mieng", &["lip", "cheek.B"]),
    ("ma", &["cheek"]), ("ma tren", &["cheek.T"]), ("canh mui", &["nose.L", "nose.R"]),
];

/// Mức khả năng, tên như `arkit.MUC` của Python.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MucKhaNang { Ngay, CanXuong, CanXuongVaSuaHinh }

impl MucKhaNang {
    pub fn ten(self) -> &'static str {
        match self {
            MucKhaNang::Ngay => "ngay",
            MucKhaNang::CanXuong => "can_xuong",
            MucKhaNang::CanXuongVaSuaHinh => "can_xuong_va_sua_hinh",
        }
    }
}

/// Một dòng báo cáo. `cach` = công thức lái (hình L3 nào / khối cứng nào) khi mức là `Ngay`, ngược lại None.
#[derive(Clone, Debug, PartialEq)]
pub struct DongKhaNang {
    pub nut: NutArkit,
    pub muc: MucKhaNang,
    pub ly_do: String,
    pub cach: Option<CongThuc>,
}

/// Dữ liệu mặt gốc dùng để kiểm. `nen` = lưới nền dáng mặc định (để tính tâm x của hình, như `nv.nen[kieu_mac_dinh]`).
pub struct DuLieuKiem<'a> {
    pub l3: &'a [Hinh],
    pub nhom: &'a NhomTrongSo,
    pub khop: &'a KhopRigify,
    pub nen: &'a [DVec3],
}

impl DuLieuKiem<'_> {
    /// Không có chút dữ liệu gốc nào (≙ Python `mat is None`: không thấy thư mục CharMorph gốc).
    pub fn rong(&self) -> bool {
        self.l3.is_empty() && self.nhom.so_nhom() == 0 && self.khop.ten.is_empty()
    }
}

/// Nhóm rigify thuộc mặt? ("DEF-lid.T.L.001" → gốc "lid"), = `la_nhom_mat`.
fn la_nhom_mat(ten: &str) -> bool {
    let than = ten.split_once('-').map(|x| x.1).unwrap_or("");
    GOC_MAT.contains(&than.split('.').next().unwrap_or(""))
}

/// Danh sách tên kiểu `repr(list)` của Python: ['a', 'b'].
fn ds_py<'a>(ten: impl IntoIterator<Item = &'a str>) -> String {
    format!("[{}]", ten.into_iter().map(|t| format!("'{t}'")).collect::<Vec<_>>().join(", "))
}

/// Kiểm công thức hình: đủ hình L3, gộp delta, đúng hướng và đúng bên → (được?, lý do).
fn kiem_hinh(n: NutArkit, ds: &[(String, f64)], du: &DuLieuKiem) -> (bool, String) {
    let thieu: Vec<&str> = ds.iter().map(|x| x.0.as_str()).filter(|t| !du.l3.iter().any(|h| &h.ten == t)).collect();
    if !thieu.is_empty() {
        return (false, format!("thiếu hình L3 {}", ds_py(thieu)));
    }
    let mut d = vec![DVec3::ZERO; du.nen.len()];
    for (t, w) in ds {
        let Some(h) = du.l3.iter().find(|h| &h.ten == t) else { return (false, format!("thiếu hình L3 {}", ds_py([t.as_str()]))) };
        for (&i, dl) in h.chi_so.iter().zip(&h.delta) {
            match d.get_mut(i as usize) {
                Some(o) => *o += dl.as_dvec3() * *w,
                None => return (false, format!("hình L3 '{t}' có chỉ số đỉnh {i} vượt lưới nền ({} đỉnh)", du.nen.len())),
            }
        }
    }
    let (mut tong, mut tong2, mut tong1, mut tx, mut so, mut lon) = (DVec3::ZERO, 0.0, 0.0, 0.0, 0usize, 0f64);
    for (v, p) in d.iter().zip(du.nen) {
        let l = v.length();
        tong += *v * l;
        tong2 += l * l;
        tong1 += l;
        tx += p.x * l;
        so += (l > 1e-6) as usize;
        lon = lon.max(l);
    }
    let cos = tong.dot(dac_ta(n).huong.as_dvec3()) / tong2.max(1e-30);
    let tam_x = tx / tong1.max(1e-30);
    let lech_ben = match ben(n) { Some(trai) => tam_x * if trai { 1.0 } else { -1.0 } <= 0.0, None => false };
    let ten: Vec<&str> = ds.iter().map(|x| x.0.as_str()).collect();
    if cos < NGUONG_HUONG || lech_ben {
        return (false, format!("hình L3 {} có nhưng lệch hướng/bên so với đặc tả (cos = {cos:.2})", ds_py(ten)));
    }
    let tieu_de = ten.join(" + ");
    (true, format!("hình L3 {tieu_de}: {so} đỉnh, dời tối đa {:.1} mm, đúng hướng (cos = {cos:.2})", lon * 1000.0))
}

/// Kiểm công thức khối cứng: đủ nhóm trọng số và khớp → (được?, lý do).
fn kiem_xuong(k: &crate::cong_thuc::KhoiCung, du: &DuLieuKiem) -> (bool, String) {
    let mut thieu: Vec<&str> = k.nhom.iter().map(|x| x.0.as_str()).filter(|t| du.nhom.nhom(t).is_none()).collect();
    thieu.extend(k.tam.iter().map(|x| x.0.as_str()).filter(|t| du.khop.tim(t).is_none()));
    if !thieu.is_empty() {
        return (false, format!("thiếu nhóm trọng số/khớp rigify {}", ds_py(thieu.into_iter().take(4))));
    }
    let mut cac = Vec::with_capacity(k.nhom.len());
    for (t, he_so) in &k.nhom {
        let Some((dinh, ts)) = du.nhom.nhom(t) else { return (false, format!("thiếu nhóm trọng số {}", ds_py([t.as_str()]))) };
        cac.push((dinh, ts, *he_so));
    }
    let lon = cac.iter().flat_map(|c| c.0.iter()).max().map_or(0, |&i| i as usize + 1);
    let mut w = vec![0.0f64; du.nen.len().max(lon)];
    for (dinh, ts, he_so) in cac {
        dinh.iter().zip(ts).for_each(|(&i, &x)| w[i as usize] += he_so * x as f64);
    }
    let so = w.iter().filter(|x| x.min(1.0) > 0.5).count();
    (true, format!("khối cứng '{}' từ {} nhóm trọng số rigify ({so} đỉnh), quay/dời quanh khớp có sẵn", k.xuong, k.nhom.len()))
}

/// = `arkit._kiem`.
fn kiem(n: NutArkit, ct: &Option<CongThuc>, du: &DuLieuKiem) -> (bool, String) {
    match ct {
        None => (false, "không có hình biểu cảm hay khối cứng nào ứng với núm này".into()),
        Some(_) if du.rong() => (false, "gói newcharmorph không có xương mặt/hình biểu cảm, và không thấy dữ liệu CharMorph gốc".into()),
        Some(CongThuc::Hinh(ds)) => kiem_hinh(n, ds, du),
        Some(CongThuc::Xuong(k)) => kiem_xuong(k, du),
    }
}

/// 52 dòng theo thứ tự ARKit (= `arkit.kha_nang_chi_tiet`). Dữ liệu rỗng hoàn toàn → 0 núm "ngay".
pub fn kha_nang(du: &DuLieuKiem) -> Vec<DongKhaNang> {
    let san: Vec<&str> = du.nhom.ten.iter().map(String::as_str).filter(|t| la_nhom_mat(t)).collect();
    NutArkit::tat_ca()
        .map(|n| {
            let ct = cong_thuc_goc(n);
            let (duoc, ly_do) = kiem(n, &ct, du);
            if duoc {
                return DongKhaNang { nut: n, muc: MucKhaNang::Ngay, ly_do, cach: ct };
            }
            let dt = dac_ta(n);
            let goc = VUNG_RIGIFY.iter().find(|v| v.0 == dt.vung).map_or(&[][..], |v| v.1);
            let von = san.iter().filter(|t| goc.iter().any(|g| t.split_once('-').map_or(**t, |x| x.1).starts_with(g))).count();
            let them = match von {
                0 => format!("vùng '{}' chưa có xương nào", dt.vung),
                _ => format!("vùng '{}' đã có {von} nhóm trọng số rigify làm vốn, thiếu bảng lái", dt.vung),
            };
            let (muc, duoi) = match dt.kieu {
                KieuNut::Sua => (MucKhaNang::CanXuongVaSuaHinh, "; chuyển động có cuộn/phồng/ép nên xương không đủ"),
                _ => (MucKhaNang::CanXuong, ""),
            };
            DongKhaNang { nut: n, muc, ly_do: format!("{ly_do}; {them}{duoi}"), cach: None }
        })
        .collect()
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::dau_gia;

    fn dem(k: &[DongKhaNang], m: MucKhaNang) -> usize {
        k.iter().filter(|d| d.muc == m).count()
    }

    #[test]
    fn dau_gia_va_du_lieu_rong() {
        let g = dau_gia();
        let nen: Vec<DVec3> = g.nv.dinh.iter().map(|p| p.as_dvec3()).collect();
        let k = kha_nang(&DuLieuKiem { l3: &g.l3, nhom: &g.nhom, khop: &g.khop, nen: &nen });
        assert_eq!(k.len(), 52);
        let ngay: Vec<&str> = k.iter().filter(|d| d.muc == MucKhaNang::Ngay).map(|d| d.nut.ten()).collect();
        assert_eq!(ngay, ["eyeBlinkLeft", "eyeBlinkRight", "mouthSmileLeft"], "đầu giả chỉ có 3 hình L3, khớp không mang tên rigify");
        assert!(k.iter().all(|d| d.cach.is_some() == (d.muc == MucKhaNang::Ngay)));
        let (rong_n, rong_k) = (NhomTrongSo::rong(), KhopRigify::default());
        let r = kha_nang(&DuLieuKiem { l3: &[], nhom: &rong_n, khop: &rong_k, nen: &[] });
        assert_eq!((dem(&r, MucKhaNang::Ngay), dem(&r, MucKhaNang::CanXuong), dem(&r, MucKhaNang::CanXuongVaSuaHinh)), (0, 44, 8));
        assert!(r[0].ly_do.contains("không thấy dữ liệu CharMorph gốc") && r[0].ly_do.ends_with("chưa có xương nào"));
    }

    #[test]
    fn lech_ben_thi_khong_ngay() {
        let g = dau_gia();
        // Lật x của lưới nền: hình UprLidDnLeft nằm bên phải → Python coi là lệch bên.
        let nen: Vec<DVec3> = g.nv.dinh.iter().map(|p| DVec3::new(-p.x as f64, p.y as f64, p.z as f64)).collect();
        let k = kha_nang(&DuLieuKiem { l3: &g.l3, nhom: &g.nhom, khop: &g.khop, nen: &nen });
        assert_eq!(k[0].muc, MucKhaNang::CanXuong);
        assert!(k[0].ly_do.starts_with("hình L3 ['UprLidDnLeft'] có nhưng lệch hướng/bên"), "{}", k[0].ly_do);
    }
}
