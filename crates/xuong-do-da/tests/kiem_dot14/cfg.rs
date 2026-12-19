//! Dựng các cấu hình nhân vật + hàm chạy cổng/đếm dùng chung (tự viết).
use crate::chung_cong::{antonia, lbs, vrm_cua_ten};
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nguong::{kiem, nguong_p_o, nhan_mm, BangP};
use xuong_kieu::kieu::*;
use xuong_phu::ngon::{CauHinhNgon, CauHinhNgon2};
use xuong_phu::ngon_cai::{them_vao as them_cai, CauHinhNgonCai};

pub fn mac_dinh() -> NhanVat {
    xuong_phu::cau_hinh::them_mac_dinh(&antonia()).expect("mặc định")
}

/// `GOC_GON` (cai = false) hoặc `GOC_GON` + `DE_XUAT_CAI` (cai = true) trên `app`.
pub fn ngon(app: &NhanVat, cai: bool) -> NhanVat {
    let co_so = CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() };
    let ch = if cai { CauHinhNgonCai { co_so, ..CauHinhNgonCai::DE_XUAT_CAI } } else { CauHinhNgonCai { co_so, ..Default::default() } };
    them_cai(app, &ch).expect("ngón")
}

pub fn co_ngua(nv: &NhanVat) -> NhanVat {
    xuong_phu::co_ngua::them_vao(nv, &xuong_phu::co_ngua::DE_XUAT_CO).expect("cổ ngửa")
}

pub fn chay(nv: &NhanVat, cap: CapCong) -> KetQuaCong {
    chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, &CauHinhCong::default())
}

pub fn dat(kq: &KetQuaCong) -> usize {
    kq.o.iter().filter(|o| o.truot.is_empty()).count()
}

pub fn nam_tay_dat(kq: &KetQuaCong) -> (usize, usize) {
    let v: Vec<_> = kq.o.iter().filter(|o| o.tu_the == "nam_tay").collect();
    (v.iter().filter(|o| o.truot.is_empty()).count(), v.len())
}

/// Trượt của ô theo bảng `b` (tính lại từ ChiSo; ngưỡng nhân cỡ người của chính nhân vật).
pub fn truot_bang(nv: &NhanVat, kq: &KetQuaCong, b: BangP) -> Vec<(String, String, Vec<String>)> {
    let nvk = cat_nhan_vat(nv, CauHinhCong::default().k);
    let s = ti_le_co(&nvk.dinh);
    kq.o.iter().map(|o| {
        let v = vrm_cua_ten(&nvk.khung, &o.vung);
        (o.tu_the.clone(), o.vung.clone(), kiem(&o.chi_so, &nhan_mm(&nguong_p_o(b, &o.tu_the, &v), s)))
    }).collect()
}

pub fn dat_bang(nv: &NhanVat, kq: &KetQuaCong, b: BangP) -> usize {
    truot_bang(nv, kq, b).iter().filter(|x| x.2.is_empty()).count()
}

/// Mô tả chỉ số thiếu của ô: "tên giá trị vs giới hạn".
pub fn thieu(o: &KetQuaTuThe) -> String {
    let (c, n) = (&o.chi_so, &o.nguong);
    let mut r = Vec::new();
    let mut f = |t: &str, ok: Option<bool>, s: String| if ok == Some(false) { r.push(s.replace("{}", t)) };
    f("v_min", n.v_min.map(|m| c.v_v0 >= m), format!("{{}} {:.4}<{:.4}", c.v_v0, n.v_min.unwrap_or(0.0)));
    f("v_max", n.v_max.map(|m| c.v_v0 <= m), format!("{{}} {:.4}>{:.4}", c.v_v0, n.v_max.unwrap_or(0.0)));
    f("r_min", n.r_min.map(|m| c.r_r0 >= m), format!("{{}} {:.4}<{:.4}", c.r_r0, n.r_min.unwrap_or(0.0)));
    f("lat", n.lat_max.map(|m| c.lat <= m), format!("{{}} {}>{}", c.lat, n.lat_max.unwrap_or(0)));
    f("xuyen", n.xuyen_max.map(|m| c.xuyen_them <= m), format!("{{}} {}>{}", c.xuyen_them, n.xuyen_max.unwrap_or(0)));
    f("nep", n.nep_max.map(|m| c.nep_moi <= m), format!("{{}} {}>{}", c.nep_moi, n.nep_max.unwrap_or(0)));
    f("gian2", n.gian2_max.map(|m| c.gian2 <= m), format!("{{}} {}>{}", c.gian2, n.gian2_max.unwrap_or(0)));
    f("bep05", n.bep05_max.map(|m| c.bep05 <= m), format!("{{}} {}>{}", c.bep05, n.bep05_max.unwrap_or(0)));
    f("canh_max", n.canh_max_max.map(|m| c.canh_max <= m), format!("{{}} {:.3}>{:.3}", c.canh_max, n.canh_max_max.unwrap_or(0.0)));
    f("canh_min", n.canh_min_min.map(|m| c.canh_min >= m), format!("{{}} {:.3}<{:.3}", c.canh_min, n.canh_min_min.unwrap_or(0.0)));
    f("loi", n.loi_max_mm.map(|m| c.loi_mm <= m), format!("{{}} {:.2}>{:.2}", c.loi_mm, n.loi_max_mm.unwrap_or(0.0)));
    f("lom", n.lom_min_mm.map(|m| c.lom_mm >= m), format!("{{}} {:.2}<{:.2}", c.lom_mm, n.lom_min_mm.unwrap_or(0.0)));
    r.join(", ")
}
