//! Đếm MỘT LẦN theo ô (DA đợt 13): trong MỘT tư thế, mỗi phần tử lỗi chỉ được tính cho ĐÚNG MỘT ô, dù nó nằm trong
//! vùng đếm của nhiều ô. Cờ `CauHinhCong::lat_mot_o` (chỉ số lật) và `CauHinhCong::dem_mot_o` (xuyên, nếp, giãn2,
//! bẹp); cả hai mặc định TẮT.
//!
//! Vì sao: vùng đếm của ô có R = max(dài đốt, dài xương cha) (`ban_kinh_vung`), nên ô gốc ngón (cha = xương bàn
//! ~70 mm) trùm gần cả bàn tay; 4 ô gốc ngón đếm CÙNG một tập ⇒ mỗi lỗi bị tính 4–5 lần.
//!
//! Phần tử và đỉnh của nó (khoá = danh sách đỉnh, dạng chuẩn):
//! - lật, giãn2, bẹp: tam giác (3 đỉnh như trong `nv.tam`);
//! - nếp: cạnh (2 đỉnh, nhỏ trước);
//! - xuyên: CẶP tam giác (6 đỉnh: tam giác nhỏ hơn theo thứ tự từ điển trước). Cặp được coi là MỘT phần tử và xương
//!   chủ tính trên cả 6 đỉnh: đối xứng hai phía (không phụ thuộc thứ tự tam giác), một cặp chỉ tính một lần.
//!
//! Ô ứng viên = các ô ĐÃ ĐẾM phần tử đó theo đường cũ (cùng tập tam giác, cùng hàm đo); ô chủ chọn bằng luật D
//! (`xuong_chu::chon_o`). Ô chủ luôn là ứng viên ⇒ số mỗi ô khi bật ≤ khi tắt, và lỗi nằm trọn trong vùng riêng của ô
//! (chỉ ô đó đếm) vẫn về ô đó. Bảo toàn: Σ theo ô = số phần tử khác nhau mà ít nhất một ô đếm.

use super::do_o::VungDo;
use super::xuong_chu::{bang_chinh, chon_o};
use crate::lat::{mat_na_lat_f64, sang_f64, xoay_tron_f64};
use crate::{gian, nep, xuyen};
use std::collections::HashMap;
use xuong_kieu::kieu::*;

/// Phần tử đếm = danh sách đỉnh dạng chuẩn (xem đầu file).
pub type PhanTu = Vec<u32>;

/// Thứ tự chỉ số: lật, xuyên, nếp, giãn2, bẹp.
pub const TEN_CHI_SO: [&str; 5] = ["lat", "xuyen", "nep", "gian2", "bep05"];

/// Chọn chỉ số: [lật, xuyên, nếp, giãn2, bẹp].
pub type Chon = [bool; 5];

/// Chọn theo hai cờ cổng: `lat` → lật; `khac` → xuyên, nếp, giãn2, bẹp.
pub fn chon(lat: bool, khac: bool) -> Chon {
    [lat, khac, khac, khac, khac]
}

/// Ghi số đếm một lần `d` vào các chỉ số được chọn của `cs`; chỉ số không chọn giữ nguyên (đường cũ).
pub fn ghi_de(cs: &mut crate::kieu::ChiSo, d: [u32; 5], chon: Chon) {
    let o = [&mut cs.lat, &mut cs.xuyen_them, &mut cs.nep_moi, &mut cs.gian2, &mut cs.bep05];
    for ((x, v), c) in o.into_iter().zip(d).zip(chon) {
        if c {
            *x = v;
        }
    }
}

/// Phần tử mỗi ô đếm theo đường cũ: `ra[j][c]` = phần tử của ô j ở chỉ số c (chỉ số không chọn → rỗng).
pub fn tap_o(nv: &NhanVat, vds: &[VungDo], ma_tran_da: &[Mat4], dinh_moi: &[Vec3], chon: Chon) -> Vec<[Vec<PhanTu>; 5]> {
    let (n0, n1) = (sang_f64(&nv.dinh), sang_f64(dinh_moi));
    let xoay = chon[0].then(|| {
        let m: Vec<DMat4> = ma_tran_da.iter().map(|m| m.as_dmat4()).collect();
        xoay_tron_f64(nv.da.as_ref(), nv.dinh.len(), &m)
    });
    vds.iter()
        .map(|vd| {
            let t = &vd.tam_nhom;
            let mut r: [Vec<PhanTu>; 5] = Default::default();
            let theo_mat = |m: &[bool]| t.iter().zip(m).filter(|x| *x.1).map(|x| x.0.to_vec()).collect::<Vec<_>>();
            if let Some(x) = &xoay {
                r[0] = theo_mat(&mat_na_lat_f64(&n0, x, &n1, t));
            }
            if chon[1] {
                let bo = xuyen::tam_cham(&nv.dinh, t);
                r[1] = xuyen::cap_tu_xuyen(dinh_moi, t)
                    .into_iter()
                    .filter(|&(i, j)| !bo[i as usize] && !bo[j as usize])
                    .map(|(i, j)| {
                        let (a, b) = (t[i as usize], t[j as usize]);
                        let (a, b) = if a <= b { (a, b) } else { (b, a) };
                        [a, b].concat()
                    })
                    .collect();
            }
            if chon[2] {
                r[2] = nep::nep_gat(&nv.dinh, dinh_moi, t).canh.into_iter().map(|(a, b)| vec![a.min(b), a.max(b)]).collect();
            }
            if chon[3] || chon[4] {
                let g = gian::chi_tiet_gian(&nv.dinh, dinh_moi, t);
                r[3] = if chon[3] { theo_mat(&g.mat_na_gian) } else { Vec::new() };
                r[4] = if chon[4] { theo_mat(&g.mat_na_bep) } else { Vec::new() };
            }
            r
        })
        .collect()
}

/// Chủ của mỗi phần tử: `tap[j]` = phần tử ô j đã đếm (một chỉ số). Trả phần tử → chỉ số ô.
pub fn chu(nv: &NhanVat, chinh: &[usize], vds: &[VungDo], tap: &[&[PhanTu]]) -> HashMap<PhanTu, usize> {
    let mut ung: HashMap<&PhanTu, Vec<usize>> = HashMap::new();
    for (j, ds) in tap.iter().enumerate() {
        for p in ds.iter() {
            let u = ung.entry(p).or_default();
            if u.last() != Some(&j) {
                u.push(j);
            }
        }
    }
    ung.into_iter().map(|(p, u)| (p.clone(), chon_o(nv, chinh, vds, &u, p))).collect()
}

/// Số phần tử mỗi ô làm chủ (một chỉ số). Σ = số phần tử khác nhau trong mọi `tap[j]`.
pub fn chia(nv: &NhanVat, chinh: &[usize], vds: &[VungDo], tap: &[&[PhanTu]]) -> Vec<u32> {
    let mut d = vec![0u32; vds.len()];
    for (_, j) in chu(nv, chinh, vds, tap) {
        d[j] += 1;
    }
    d
}

/// Số đếm một lần theo ô: `ra[j][c]` (c theo `TEN_CHI_SO`; chỉ số không chọn → 0). `chinh` = `bang_chinh(nv)`.
pub fn dem_mot_o(nv: &NhanVat, chinh: &[usize], vds: &[VungDo], ma_tran_da: &[Mat4], dinh_moi: &[Vec3], chon: Chon) -> Vec<[u32; 5]> {
    let tap = tap_o(nv, vds, ma_tran_da, dinh_moi, chon);
    let mut ra = vec![[0u32; 5]; vds.len()];
    for c in (0..5).filter(|&c| chon[c]) {
        let cot: Vec<&[PhanTu]> = tap.iter().map(|r| r[c].as_slice()).collect();
        for (j, x) in chia(nv, chinh, vds, &cot).into_iter().enumerate() {
            ra[j][c] = x;
        }
    }
    ra
}

/// Chỉ số lật đếm một lần (tiện cho test): `bang_chinh` tính lại mỗi lần gọi.
pub fn lat_mot_o(nv: &NhanVat, vds: &[VungDo], ma_tran_da: &[Mat4], dinh_moi: &[Vec3]) -> Vec<u32> {
    let ch = bang_chinh(nv);
    dem_mot_o(nv, &ch, vds, ma_tran_da, dinh_moi, [true, false, false, false, false]).iter().map(|x| x[0]).collect()
}

/// Số phần tử KHÁC NHAU mỗi chỉ số trong hợp các ô — vế phải của luật bảo toàn.
pub fn hop(nv: &NhanVat, vds: &[VungDo], ma_tran_da: &[Mat4], dinh_moi: &[Vec3], chon: Chon) -> [usize; 5] {
    let tap = tap_o(nv, vds, ma_tran_da, dinh_moi, chon);
    std::array::from_fn(|c| {
        let mut h: Vec<&PhanTu> = tap.iter().flat_map(|r| r[c].iter()).collect();
        h.sort_unstable();
        h.dedup();
        h.len()
    })
}

/// Số tam giác lật khác nhau trong hợp các vùng ô.
pub fn lat_hop(nv: &NhanVat, vds: &[VungDo], ma_tran_da: &[Mat4], dinh_moi: &[Vec3]) -> u32 {
    hop(nv, vds, ma_tran_da, dinh_moi, [true, false, false, false, false])[0] as u32
}
