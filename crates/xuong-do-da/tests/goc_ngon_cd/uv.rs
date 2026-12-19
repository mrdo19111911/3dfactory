//! Danh sách ứng viên `goc4` (mặc định hoặc `G4_QUET="N,thay,lệch,trộn[,cái];…"`; cái = 1 → nền `DE_XUAT_CAI`) và đo
//! 12 ô ở các dáng phụ: "chỉ 4 ngón" (cái nghỉ), gập RIÊNG từng ngón (luật không chỉ khớp một tư thế).
use crate::bang::{self, Dong};
use crate::ctx::Ca;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::ngon::goc4::CauHinhGoc4;
use xuong_phu::ngon_cai::CauHinhNgonCai;

pub fn cai(ch: CauHinhGoc4) -> CauHinhGoc4 {
    CauHinhGoc4 { co_so: CauHinhNgonCai::DE_XUAT_CAI, ..ch }
}

pub fn ds() -> Vec<(String, CauHinhGoc4)> {
    let de = CauHinhGoc4::DE_XUAT_GOC;
    let Ok(s) = std::env::var("G4_QUET") else {
        return vec![("DE_XUAT_GOC".into(), de), ("+cai".into(), cai(de)),
                    ("N3".into(), CauHinhGoc4 { so_vong: 3, ..de }),
                    ("giu_goc16".into(), CauHinhGoc4 { thay_goc: false, so_vong: 16, ..de })];
    };
    s.split(';').filter(|x| !x.trim().is_empty()).map(|c| {
        let f: Vec<f64> = c.split(',').map(|x| x.trim().parse().expect("số")).collect();
        let ch = CauHinhGoc4 { so_vong: f[0] as usize, thay_goc: f.get(1).is_some_and(|&x| x != 0.0),
                               goc_lech: f.get(2).copied().unwrap_or(0.3), tron: f.get(3).copied().unwrap_or(1.0), ..de };
        (c.to_string(), if f.get(4).is_some_and(|&x| x != 0.0) { cai(ch) } else { ch })
    }).collect()
}

/// Ca (LBS, xương phụ mặc định) của nhân vật đã dựng sẵn.
pub fn ca(nv: &NhanVat) -> Ca {
    Ca::moi(nv, &xuong_phu::ngon::CauHinhNgon::default())
}

/// 12 ô ở "chỉ 4 ngón" và gập riêng trỏ / giữa / nhẫn / út cho các dòng `(mã, ca)`.
pub fn dang_phu(ds: &[(String, Ca)]) {
    let dang: [(&str, Option<u8>); 5] = [("chỉ 4 ngón (cái nghỉ)", None), ("chỉ trỏ", Some(2)), ("chỉ giữa", Some(3)),
                                        ("chỉ nhẫn", Some(4)), ("chỉ út", Some(5))];
    for (ten, c) in dang {
        let dong: Vec<Dong> = ds.iter().map(|(ma, ca)| {
            let t = match c {
                None => crate::pose::bien_the(ca, &ca.tt_nam, 1.0, 0.0),
                Some(x) => crate::thu::chi_chuoi(ca, &[x]),
            };
            bang::do_dong(ma, ca, &ca.dang(&t))
        }).collect();
        bang::in_bang(ten, &dong);
    }
}
