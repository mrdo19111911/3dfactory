//! Bàn tay giả 15 đốt/tay (đốt ngón để thử luật bản lề ngón, DA-2.3/DA-2.10).
//!
//! KHUNG lấy đúng điểm của `bo_xuong/_dong_gia.py` (`_KHUYU`, `_CO_TAY`, `_BAN`, `_ds_ngon`, đối xứng `_doi_xung`),
//! roll MẶC ĐỊNH của `khung_xuong_tu_dau_duoi` (Python dùng roll ngẫu nhiên — không tái tạo, cố ý bỏ).
//! LƯỚI: Python không có → tự dựng: ống elip cẳng tay + bàn tay, và một ống thon cho mỗi ngón; da trộn smoothstep
//! dọc chuỗi xương (như `_da_chuoi`), mỗi đỉnh ≤ 4 xương. Mỗi tay 17 xương: cang_tay, ban_tay, 15 đốt.

use glam::DVec3;
use xuong_kieu::kieu::NhanVat;

use crate::gia::{Gia64, GiaPy};
use crate::gia_toan::{chia_tong, chuan, da_chuoi, kep, khung_dau_duoi, linspace, tam_ong, tron, TRUC_PHU_PY};

/// (tên VRM ngón, tên nguồn, 3 đốt, lệch y, độ dài mỗi đốt) — như `_NGON` của Python.
const NGON: [(&str, &str, [&str; 3], f64, f64); 5] = [
    ("Thumb", "cai", ["Metacarpal", "Proximal", "Distal"], -0.030, 0.030),
    ("Index", "tro", ["Proximal", "Intermediate", "Distal"], -0.015, 0.030),
    ("Middle", "giua", ["Proximal", "Intermediate", "Distal"], -0.005, 0.032),
    ("Ring", "nhan", ["Proximal", "Intermediate", "Distal"], 0.005, 0.030),
    ("Little", "ut", ["Proximal", "Intermediate", "Distal"], 0.015, 0.024),
];

/// Một xương (hệ Python): tên VRM không tiền tố bên, tên nguồn, chỉ số cha trong tay (−1 = gốc), đầu, đuôi.
struct XuongTay {
    vrm: String,
    nguon: String,
    cha: i32,
    dau: DVec3,
    duoi: DVec3,
}

/// Danh sách 17 xương của tay TRÁI (hệ Python), như `_BEN` (LowerArm, Hand) + `_ds_ngon()`.
fn xuong_tay_trai() -> Vec<XuongTay> {
    let r = 40.0f64.to_radians();
    let (s, c) = (r.sin(), r.cos());
    let vai = DVec3::new(0.16, 0.0, 1.42);
    let khuyu = vai + 0.27 * DVec3::new(s, 0.0, -c);
    let co_tay = khuyu + 0.25 * DVec3::new(s, -0.03, -c);
    let ban = co_tay + 0.08 * DVec3::new(s, 0.0, -c);
    let doc = DVec3::new(s, 0.0, -c);
    let mut ra = vec![
        XuongTay { vrm: "LowerArm".into(), nguon: "cang_tay".into(), cha: -1, dau: khuyu, duoi: co_tay },
        XuongTay { vrm: "Hand".into(), nguon: "ban_tay".into(), cha: 0, dau: co_tay, duoi: ban },
    ];
    for (ten, nguon, dot, lech_y, dai) in NGON {
        let cai = ten == "Thumb";
        let mut p = (if cai { co_tay + 0.03 * doc } else { ban }) + DVec3::new(0.0, lech_y, 0.0);
        let d = if cai { DVec3::new(s * 0.6, -0.7, -c * 0.6) } else { doc };
        let d = d / chuan(d);
        let mut cha = 1;
        for (k, t) in dot.iter().enumerate() {
            ra.push(XuongTay { vrm: format!("{ten}{t}"), nguon: format!("ngon_{nguon}_{}", k + 1), cha,
                               dau: p, duoi: p + dai * d });
            p = p + dai * d;
            cha = ra.len() as i32 - 1;
        }
    }
    ra
}

/// Ống elip dọc `huong` từ `goc`, s ∈ [s0, s1], khớp tại `khop`; chuỗi xương `chuoi` (len = khop + 1).
/// Thêm đỉnh/tam/da (4 cột) vào các vec ra.
#[allow(clippy::too_many_arguments)]
fn ong_tay(goc: DVec3, huong: DVec3, ban_truc: [f64; 2], s01: [f64; 2], khop: &[f64], chuoi: &[u32],
           luoi: [usize; 2], ra: &mut (Vec<DVec3>, Vec<[u32; 3]>, Vec<u32>, Vec<f64>)) {
    let [so_vong, so_tang] = luoi;
    let ngang = DVec3::Y - DVec3::Y.dot(huong) * huong;
    let ngang = ngang / chuan(ngang);
    let doc = huong.cross(ngang);
    let lech = ra.0.len();
    for &x in &linspace(s01[0], s01[1], so_tang, true) {
        let thon = 1.0 - 0.3 * kep((x - s01[0]) / (s01[1] - s01[0]), 0.0, 1.0);
        let u: Vec<f64> = khop.iter().map(|&m| tron(x, m, 0.012)).collect();
        let mut w = da_chuoi(&u);
        chia_tong(&mut w);
        for &g in &linspace(0.0, 2.0 * std::f64::consts::PI, so_vong, false) {
            let (a, b) = (ban_truc[0] * thon, ban_truc[1] * thon);
            ra.0.push(goc + huong * x + ngang * (a * g.cos()) + doc * (b * g.sin()));
            for j in 0..4 {
                ra.2.push(*chuoi.get(j).unwrap_or(&chuoi[0]));
                ra.3.push(*w.get(j).unwrap_or(&0.0));
            }
        }
    }
    ra.1.extend(tam_ong(so_vong, so_tang, lech));
}

/// Bản f64 (hệ glTF). `hai_tay` = thêm tay phải đối xứng qua x = 0 (hệ Python), hậu tố `_P`; tay trái `_T`.
pub fn ban_tay_gia_f64(hai_tay: bool) -> Gia64 {
    let trai = xuong_tay_trai();
    let mut ben = vec![("left", "_T", 1.0)];
    if hai_tay {
        ben.push(("right", "_P", -1.0));
    }
    let (mut ten, mut vrm, mut cha, mut nghi, mut dai) = (vec![], vec![], vec![], vec![], vec![]);
    let mut ra = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (tien_to, hau_to, sx) in ben {
        let lat = |p: DVec3| DVec3::new(p.x * sx, p.y, p.z);
        let goc_ben = ten.len() as i32;
        for x in &trai {
            ten.push(format!("{}{hau_to}", x.nguon));
            vrm.push((format!("{tien_to}{}", x.vrm), format!("{}{hau_to}", x.nguon)));
            cha.push(if x.cha < 0 { -1 } else { x.cha + goc_ben });
            nghi.push(khung_dau_duoi(lat(x.dau), lat(x.duoi), TRUC_PHU_PY).expect("xương dài > 0"));
            dai.push(chuan(x.duoi - x.dau));
        }
        let b = goc_ben as u32;
        let (co_tay, ban) = (lat(trai[1].dau), lat(trai[1].duoi));
        let h = (ban - co_tay) / chuan(ban - co_tay);
        ong_tay(co_tay, h, [0.03, 0.013], [-0.06, 0.085], &[0.0], &[b, b + 1], [12, 15], &mut ra);
        for f in 0..5 {
            let (p0, p3) = (lat(trai[2 + 3 * f].dau), lat(trai[4 + 3 * f].duoi));
            let l = chuan(trai[2 + 3 * f].duoi - trai[2 + 3 * f].dau);
            let d = (p3 - p0) / chuan(p3 - p0);
            let r = if f == 0 { 0.010 } else { 0.008 };
            let c = b + 2 + 3 * f as u32;
            ong_tay(p0, d, [r, r * 0.85], [-0.01, 3.0 * l], &[0.0, l, 2.0 * l], &[b + 1, c, c + 1, c + 2], [8, 13],
                    &mut ra);
        }
    }
    let ten_ref: Vec<&str> = ten.iter().map(String::as_str).collect();
    let vrm_ref: Vec<(&str, &str)> = vrm.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    Gia64::tu_py(GiaPy {
        nguon: "ban_tay_gia", dinh: ra.0, tam: ra.1, ten: &ten_ref, cha: &cha, nghi, dai, vrm: &vrm_ref, k: 4,
        cot: ra.2, w: ra.3,
    })
}

/// Bàn tay giả ép f32, hệ glTF: 17 xương/tay (15 đốt ngón), 700 đỉnh/tay.
pub fn ban_tay_gia(hai_tay: bool) -> NhanVat {
    ban_tay_gia_f64(hai_tay).thanh_nhan_vat()
}
