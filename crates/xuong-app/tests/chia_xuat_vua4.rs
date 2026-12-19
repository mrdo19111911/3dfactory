//! X12 VỪA-4 (đợt 1812d): morph đỉnh mới khớp tham chiếu độc lập trên nhân vật nhiều nguồn; "K đủ dùng" sau chia.
//! (Tách từ `chia_xuat.rs` cho ≤ 300 dòng; nội dung phép kiểm không đổi.)
use std::collections::BTreeMap;
use xuong_app::ghep::chia_xuat::chia_nhan_vat;
use xuong_chia::{lap_bang, BangChia, ThamSo};
use xuong_kieu::kieu::{LoaiBe, NhanVat, Vec3};

#[path = "chia_xuat_chung/mod.rs"]
mod chia_xuat_chung;
use chia_xuat_chung::{nhan_vat_thu, ts};

/// Nguồn tham chiếu dựng lại ĐỘC LẬP với `chia_xuat` (mọi nhóm Da gộp một, mỗi nhóm Vai một): (lo, hi, bảng, đỉnh mới đầu).
fn nguon_tham_chieu(nv: &NhanVat, t: &ThamSo) -> Vec<(usize, usize, BangChia, u32)> {
    let mut ds: Vec<Vec<usize>> = vec![Vec::new()];
    for g in &nv.nhom {
        match g.loai {
            LoaiBe::Da => ds[0].extend(g.tam.start as usize..g.tam.end as usize),
            LoaiBe::Vai => ds.push((g.tam.start as usize..g.tam.end as usize).collect()),
            _ => {}
        }
    }
    let (mut ra, mut dau) = (Vec::new(), nv.dinh.len() as u32);
    for ids in ds.iter().filter(|d| !d.is_empty()) {
        let it = || ids.iter().flat_map(|&t| nv.tam[t]);
        let (lo, hi) = (it().min().unwrap() as usize, it().max().unwrap() as usize + 1);
        let tam: Vec<[u32; 3]> = ids.iter().map(|&t| nv.tam[t].map(|i| i - lo as u32)).collect();
        let b = lap_bang(&nv.dinh[lo..hi], &tam, t);
        if !b.khong_chia() {
            let moi = b.cha.len() as u32;
            ra.push((lo, hi, b, dau));
            dau += moi;
        }
    }
    ra
}

/// VỪA-4 (a): morph của đỉnh mới == `dat_dinh(nghỉ + delta) − dat_dinh(nghỉ)` trên nhân vật NHIỀU nguồn (thân, 2 vải).
/// Sai số 1e-6 m: đỉnh mới giữ delta chỉ khi |Δ| > 1e-7 m (bỏ phần nhỏ hơn) + làm tròn f32 (~6e-8 ở toạ độ ≤ 0,5 m).
#[test]
fn vua4_morph_khop_tham_chieu_nhieu_nguon() {
    let (nv, t) = (nhan_vat_thu(), ts());
    let (ra, _) = chia_nhan_vat(&nv, &t).unwrap();
    let nguon = nguon_tham_chieu(&nv, &t);
    assert!(nguon.len() >= 3, "thân + 2 vải đều chia: {}", nguon.len());
    for (h, hr) in nv.hinh.iter().zip(&ra.hinh) {
        let dm: BTreeMap<u32, Vec3> = hr.chi_so.iter().copied().zip(hr.delta.iter().copied()).collect();
        let mut cham = 0;
        for (lo, hi, b, dau) in &nguon {
            let n = b.so_dinh_goc as usize;
            let mut vao = nv.dinh[*lo..*hi].to_vec();
            for (&i, d) in h.chi_so.iter().zip(&h.delta).filter(|(&i, _)| (*lo..*hi).contains(&(i as usize))) {
                vao[i as usize - lo] += *d;
            }
            let (mut nghi, mut moi, mut ph) = (Vec::new(), Vec::new(), Vec::new());
            b.dat_dinh(&nv.dinh[*lo..*hi], &[], &mut nghi, &mut ph);
            b.dat_dinh(&vao, &[], &mut moi, &mut ph);
            for k in 0..b.cha.len() {
                let id = dau + k as u32;
                let nhan = ra.dinh[id as usize] + dm.get(&id).copied().unwrap_or(Vec3::ZERO);
                assert!(nhan.distance(moi[n + k]) <= 1e-6, "{} đỉnh mới {id}: {nhan:?} ≠ {:?}", h.ten, moi[n + k]);
                cham += dm.contains_key(&id) as u32;
            }
            assert_eq!(ra.dinh[*dau as usize..*dau as usize + b.cha.len()], nghi[n..], "vị trí nghỉ đỉnh mới");
        }
        if h.ten == "nhieu_nguon" {
            assert!(cham > 100, "nút gạt nhiều nguồn có delta ở đỉnh mới của cả ba nguồn: {cham}");
        }
    }
}

/// VỪA-4 (c): "K đủ dùng" sau chia == trước chia; mỗi hàng ≤ K gốc xương, tổng trọng số = 1.
#[test]
fn vua4_k_du_dung_bang_k_goc() {
    let nv = nhan_vat_thu();
    let (ra, _) = chia_nhan_vat(&nv, &ts()).unwrap();
    let (d0, d1) = (nv.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
    assert_eq!(xuong_xuat::cat_da::k_du_dung(d1), xuong_xuat::cat_da::k_du_dung(d0));
    for i in (0..d1.con_tro.len() - 1).filter(|&i| !d1.hang(i).0.is_empty()) {
        let (x, w) = d1.hang(i);
        assert!(x.len() <= d0.nhieu_nhat(), "đỉnh {i}: {} xương", x.len());
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5, "đỉnh {i}: Σw = {}", w.iter().sum::<f32>());
    }
}
