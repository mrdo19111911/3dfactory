//! Vùng môi (MAT-5.6): nhận 23 núm mouth* (để đủ 52 núm qua 8 vùng), tự dựng 15 núm `NUT_MOI`:
//! 14 núm là trường dời trên hình môi (`moi_truong`), MouthClose là hình sửa phối hợp với jawOpen của vùng hàm thật
//! (`moi_dong_moc`: phần khép + đa thức bậc 3 theo jawOpen khớp từ `moi_dong::sua_dong` trên cung hàm thật).
//! Hình cùng hàm kích được gộp làm một (`gop_cung_kich`). Lưới nghỉ phải là lưới ĐÃ GỠ cặp môi cài sẵn (`go_cai`,
//! chạy một lần lúc nạp — quyết định 2026-12-11); tầng vành cài cũ (`moi_cai`, `moi_cai_sua`, 13 + 3 hình) ngừng dùng, đã chuyển vào `bo_sao_luu_2026-12-14\mat\`.
//! Smile/Frown (dùng chung khoé, lái bằng L3 ở `cong_thuc`) và Dimple/Stretch (MAT-5.5) chưa dựng ở đây.
//!
//! Cách ghi vào `RaVung` (quyết định tạm, chờ MAT-6.1/6.2 khớp xương theo hình): da mọi đỉnh = 100 % xương gốc
//! `moi.goc` (không dời), nên lưới chỉ đổi qua hình sửa — mỗi núm một `HinhSua` kích bằng chính núm đó (tuyến tính
//! theo w). `delta_khung` hiện ghi delta HỆ THẾ GIỚI theo quy ước GIẢ của `xuong_mat::tron` (MAT-7.1 sẽ đổi sang
//! khung đỉnh). Bốn xương theo dõi (hai khoé, giữa môi trên/dưới) có dòng bảng lái = dời của đỉnh dưới nó, để vật
//! gắn theo (không lái da).

use crate::kieu::{BangLai, LoiMat, NutArkit, RaVung, TrongNut, Trs, VaoVung, Vec3, VungMat, VungTen, XuongMat};
use crate::moi_cuon::hinh_moc;
use crate::moi_dung::{dung_hinh_moi, moc_tu_khop};
use crate::moi_dong_moc::{sua_dong_moc, MOC_KHEP};
use crate::moi_tiep::sua_tiep;
use crate::moi_kieu::{HinhMoi, ThamSoMoi};
use crate::moi_nut::truong_14;
use xuong_kieu::kieu::LoaiBe;
use xuong_mat::kieu::{Da, HinhKhung, HinhSua, KhopDinh, KHONG_CHA};
use xuong_mat::tron::lai_theo_bang;

/// Vùng môi: 23 núm mouth*, dựng thật 15 núm (MAT-5.6).
pub struct VungMoi;

const NUT: &[NutArkit] = {
    use NutArkit::*;
    &[MouthClose, MouthFunnel, MouthPucker, MouthLeft, MouthRight, MouthSmileLeft, MouthSmileRight,
    MouthFrownLeft, MouthFrownRight, MouthDimpleLeft, MouthDimpleRight, MouthStretchLeft, MouthStretchRight,
    MouthRollLower, MouthRollUpper, MouthShrugLower, MouthShrugUpper, MouthPressLeft, MouthPressRight,
    MouthLowerDownLeft, MouthLowerDownRight, MouthUpperUpLeft, MouthUpperUpRight]
};

/// Tam giác da của nhân vật (nhóm `LoaiBe::Da`; không có nhóm → mọi tam giác).
pub fn tam_da(vao: &VaoVung) -> Vec<[u32; 3]> {
    let nv = vao.luoi;
    if nv.nhom.is_empty() {
        return nv.tam.clone();
    }
    nv.nhom.iter().filter(|g| g.loai == LoaiBe::Da).flat_map(|g| g.tam.clone()).filter_map(|k| nv.tam.get(k as usize).copied()).collect()
}

/// Delta thưa (bỏ đỉnh dời < 1e-9 m) thành hình sửa.
fn hinh_sua(ten: String, kich: Vec<(NutArkit, f32)>, d: &[Vec3]) -> HinhSua {
    let mut hinh = HinhKhung::default();
    for (i, v) in d.iter().enumerate().filter(|(_, v)| v.length_squared() > 1e-18) {
        hinh.chi_so.push(i as u32);
        hinh.delta_khung.push(v.to_array());
    }
    HinhSua { ten, kich, hinh }
}

#[path = "moi_khep_hop.rs"]
mod khep_hop;
use khep_hop::{kich_em, sua_khep_hop};


/// Gộp các hình sửa có cùng hàm kích (cùng tập (núm, mốc), không kể thứ tự) thành một: delta cộng lại (tên nối "+").
fn gop_cung_kich(sua: Vec<HinhSua>) -> Vec<HinhSua> {
    let khoa = |s: &HinhSua| {
        let mut k: Vec<(usize, u32)> = s.kich.iter().map(|(n, m)| (n.chi_so(), m.to_bits())).collect();
        k.sort_unstable();
        k
    };
    let mut ra: Vec<(Vec<(usize, u32)>, HinhSua, Vec<Vec3>)> = Vec::new();
    for s in sua {
        let k = khoa(&s);
        let mut d = vec![Vec3::ZERO; s.hinh.chi_so.iter().map(|&i| i as usize + 1).max().unwrap_or(0)];
        s.hinh.chi_so.iter().zip(&s.hinh.delta_khung).for_each(|(&i, v)| d[i as usize] = Vec3::from(*v));
        match ra.iter_mut().find(|x| x.0 == k) {
            Some(x) => {
                x.1.ten = format!("{}+{}", x.1.ten, s.ten);
                x.2.resize(x.2.len().max(d.len()), Vec3::ZERO);
                x.2.iter_mut().zip(&d).for_each(|(a, b)| *a += *b);
            }
            None => ra.push((k, s, d)),
        }
    }
    ra.into_iter().map(|(_, s, d)| hinh_sua(s.ten, s.kich, &d)).collect()
}

/// Xương gốc + 4 xương theo dõi.
fn xuong_moi(h: &HinhMoi) -> (Vec<XuongMat>, [u32; 4]) {
    let theo = [h.khoe[0], h.khoe[1], h.giua_tren, h.giua_duoi];
    let ten = ["moi.khoe.L", "moi.khoe.R", "moi.tren", "moi.duoi"];
    let mot = |i: u32| KhopDinh { chi_so: vec![i], trong_so: vec![1.0], lech: Vec3::ZERO };
    let mut x = vec![XuongMat { ten: "moi.goc".into(), cha: KHONG_CHA, dau: KhopDinh::co_dinh(h.tam), duoi: KhopDinh::co_dinh(h.tam + h.truc[1] * 0.01) }];
    for (t, &i) in ten.iter().zip(&theo) {
        let duoi = KhopDinh { lech: h.truc[2] * 0.005, ..mot(i) };
        x.push(XuongMat { ten: (*t).into(), cha: 0, dau: mot(i), duoi });
    }
    (x, theo)
}

/// Dựng vùng môi trên `vao.luoi` (lưới nghỉ đã kéo dáng) với tham số `ts`.
pub fn dung_moi(vao: &VaoVung, ts: &ThamSoMoi) -> Result<(RaVung, HinhMoi), LoiMat> {
    let dinh = &vao.luoi.dinh;
    if dinh.is_empty() {
        return Err(LoiMat::ThieuDuLieu("lưới rỗng".into()));
    }
    let tam = tam_da(vao);
    let h = dung_hinh_moi(dinh, &tam, &moc_tu_khop(vao.khop, dinh)?, ts)?;
    let (xuong, theo) = xuong_moi(&h);
    let (mut bang, mut sua) = (BangLai::default(), Vec::new());
    for (n, d) in truong_14(&h, dinh)? {
        for (b, &i) in theo.iter().enumerate() {
            if d[i as usize].length_squared() > 1e-18 {
                bang.dong.push((n, b as u16 + 1, Trs { t: d[i as usize], ..Trs::DON_VI }));
            }
        }
        if matches!(n, NutArkit::MouthRollUpper | NutArkit::MouthRollLower) {
            // Cuộn: đường gãy qua các mốc `MOC_CUON` (nhiều hình sửa cùng núm), không nội suy thẳng.
            for (m, dm) in hinh_moc(&h, dinh, n == NutArkit::MouthRollUpper) {
                sua.push(hinh_sua(format!("moi.{}@{m}", n.ten()), vec![(n, m)], &dm));
            }
        } else {
            sua.push(hinh_sua(format!("moi.{}", n.ten()), vec![(n, 1.0)], &d));
        }
    }
    // Vành cài (`moi_cai_sua`, đã chuyển vào `bo_sao_luu_2026-12-14\mat\`) NGỪNG DÙNG 2026-12-11: lưới nghỉ đã gỡ cặp môi cài sẵn lúc nạp (`go_cai`), nên không
    // còn cặp cắt sẵn để giữ/ép; phần khép K của Close kích một đường (MOC_KHEP), Press × Close không bớt phần ép.
    let mut khep = vec![(MOC_KHEP, 1.0)];
    // MouthClose: cần vùng hàm thật và môi nghỉ có chỗ chạm; thiếu thì bỏ (núm không dời gì). Phần khép + đa thức
    // theo jawOpen (`moi_dong_moc`) vì hàm thật quay theo cung.
    if let Ok(phan) = sua_dong_moc(&h, vao, dinh) {
        for (n, m, d) in phan {
            if m < 1.0 {
                for &(mk, k) in &khep {
                    for (he, kich) in kich_em(mk, &[(NutArkit::MouthClose, 1.0)]) {
                        let dk: Vec<Vec3> = d.iter().map(|v| *v * k * he).collect();
                        sua.push(hinh_sua(format!("moi.jawOpen_mouthClose.khep@{mk:.4}x{}", kich.len()), kich, &dk));
                    }
                }
                continue;
            }
            let mut kich = vec![(NutArkit::JawOpen, m); n];
            kich.push((NutArkit::MouthClose, 1.0));
            sua.push(hinh_sua(format!("moi.jawOpen_mouthClose.bac{n}"), kich, &d));
        }
    } else {
        khep.clear();
    }
    // Hợp các phần khép (Press, Funnel, Close): không khép hai lần (`khep_hop`).
    sua.extend(sua_khep_hop(&h, &khep));
    // Hình sửa tiếp xúc hai môi (tổ hợp chấm + jawLeft/Right/Forward), trên dáng của các hình đã dựng.
    let tiep = sua_tiep(&h, vao, dinh, &tam, &sua);
    sua.extend(tiep.into_iter().map(|(ten, kich, d)| hinh_sua(ten, kich, &d)));
    let sua = gop_cung_kich(sua);
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for _ in 0..dinh.len() {
        da.xuong.push(0);
        da.trong_so.push(1.0);
        da.con_tro.push(da.xuong.len() as u32);
    }
    Ok((RaVung { xuong, da, bang, sua }, h))
}

impl VungMat for VungMoi {
    fn ten(&self) -> VungTen {
        VungTen::Moi
    }
    fn nut(&self) -> &'static [NutArkit] {
        NUT
    }
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat> {
        dung_moi(vao, &ThamSoMoi::default()).map(|r| r.0)
    }
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]) {
        lai_theo_bang(&ra.bang, w, tu_the);
    }
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)] {
        &[]
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_mat::gia::dau_gia;
    use xuong_mat::kieu::Muc;
    use xuong_mat::tron::tron;

    #[test]
    fn chay_tren_dau_gia() {
        crate::gia::kiem_vung(&VungMoi);
        assert_eq!(VungMoi.ten(), VungTen::Moi);
    }

    #[test]
    fn tron_ra_dung_truong() {
        let g = dau_gia();
        let (ra, h) = dung_moi(&g.vao(Muc::Phim), &ThamSoMoi::default()).unwrap();
        assert_eq!(ra.sua.len(), 20, "14 núm, hai núm cuộn mỗi núm 4 mốc; khe miệng đầu giả hở 8 mm: không có cặp khép nên không có MouthClose");
        let nen = g.nv.dinh.clone();
        let mut out = vec![Vec3::ZERO; nen.len()];
        let mut w = [0.0f32; 52];
        w[NutArkit::MouthUpperUpLeft.chi_so()] = 0.5;
        tron(&[&VungMoi], std::slice::from_ref(&ra), &w, &nen, &mut out);
        let d = crate::moi_truong::truong(&h, &nen, NutArkit::MouthUpperUpLeft).unwrap();
        let lech = (0..nen.len()).map(|i| (out[i] - nen[i]).distance(d[i] * 0.5)).fold(0.0, f32::max);
        assert!(lech < 1e-6, "trộn w = 0,5 phải ra nửa trường: {lech}");
    }
}
