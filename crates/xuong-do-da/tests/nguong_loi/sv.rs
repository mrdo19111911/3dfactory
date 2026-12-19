//! Đối tượng đo: app mặc định, app + GOC_GON, mốc A14/AV1/B_LBS/C_A18; bộ gắn LBS; ngữ cảnh một nhân vật đã cắt k.
use super::chung_cong::{antonia, lbs};
use super::nap;
use xuong_do_da::cong::cat::cat_nhan_vat;
use xuong_do_da::cong::CauHinhCong;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

pub struct Doi {
    pub ma: &'static str,
    pub nv: NhanVat,
    /// Có dùng xương phụ (chuỗi mặc định) khi tính tư thế.
    pub phu: bool,
}

pub fn phu_cua(co: bool) -> Vec<Box<dyn XuongPhu>> {
    if co { xuong_phu::chuoi::mac_dinh() } else { Vec::new() }
}

/// APP, APP_E, A14, AV1, B_LBS (+ C_A18 nếu `a18`).
pub fn cac_doi(a18: bool) -> Vec<Doi> {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let app_e = xuong_phu::ngon::them_vao(&app, &xuong_phu::ngon::CauHinhNgon::GOC_GON).expect("GOC_GON");
    let nv14 = xuong_phu::cau_hinh::them_theo(&goc, &xuong_phu::cau_hinh::CauHinhPhu::DE_XUAT_14).expect("#14");
    let a14 = nap::da_python(&nv14, "phu14_antonia_f32");
    let v1 = xuong_phu::chuoi::them_chuoi(&goc, &phu).expect("V1");
    let av1 = nap::da_python(&v1, "phu_antonia");
    let mut r = vec![
        Doi { ma: "APP", nv: app, phu: true },
        Doi { ma: "APP_E", nv: app_e, phu: true },
        Doi { ma: "A14", nv: a14, phu: true },
        Doi { ma: "AV1", nv: av1, phu: true },
        Doi { ma: "B_LBS", nv: goc, phu: false },
    ];
    if a18 {
        r.push(Doi { ma: "C_A18", nv: nap::nhan_vat("moc_a18"), phu: false });
    }
    r
}

pub fn gan_lbs(nvk: &NhanVat) -> Box<dyn GanDa> {
    lbs(nvk)
}

pub fn cat(nv: &NhanVat) -> NhanVat {
    cat_nhan_vat(nv, CauHinhCong::default().k)
}

/// Ô cần soi: ô đùi (hang_90, ngoi_xom) và cánh tay (vai_150).
pub fn o_can_soi(tu_the: &str, vrm: &str) -> bool {
    (matches!(tu_the, "hang_90" | "ngoi_xom") && vrm.ends_with("UpperLeg")) || (tu_the == "vai_150" && vrm.ends_with("UpperArm"))
}
