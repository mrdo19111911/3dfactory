//! Vá dây cung bắc qua khe hẹp bằng đường theo cạnh (nằm hẳn trên da). Tách từ `duong_tinh`.

use crate::be_mat::{BeMat, DiemTam};
use crate::duong::duong_ngan_nhat;
use crate::duong_muot::DuongMuot;
use crate::duong_sach::{LECH_CAT, TRUNG_TOI_DA};
use crate::duong_tinh::{lech_day, HanhLang};
use crate::kieu::{LoiMat, Vec3};

/// Vá dây cung bắc qua khe hẹp (khe môi, chỗ hai mép da gần nhau nhưng nối nhau qua đáy khe): trung điểm vẫn
/// cách da > `sai` sau `tinh_chinh` → chèn đường theo cạnh (nằm hẳn trên da) giữa một đỉnh của hai tam
/// giác hai đầu (đỉnh hướng về đầu kia), cạnh dài chia đều ≤ `buoc`. Trả số dây đã vá.
pub fn va_khe(be: &BeMat, d: &mut DuongMuot, kin: bool, buoc: f32, sai: f32, hl: &HanhLang) -> Result<usize, LoiMat> {
    let n = d.diem.len();
    let so_cung = if kin && n > 2 { n } else { n.saturating_sub(1) };
    let (mut moi, mut chen, mut so) = (Vec::with_capacity(n), vec![0usize; n + 1], 0);
    for i in 0..n {
        moi.push(d.diem[i]);
        chen[i + 1] = chen[i];
        if i >= so_cung {
            continue;
        }
        let (a, b) = (d.diem[i], d.diem[(i + 1) % n]);
        let g = (be.vi_tri(&a) + be.vi_tri(&b)) * 0.5;
        if be.vi_tri(&be.chieu_lan(g, a.tam, hl.cho(&d.ghim, kin, i))).distance(g) <= sai {
            continue;
        }
        let (pa, pb) = (be.vi_tri(&a), be.vi_tri(&b));
        let route = duong_ngan_nhat("va_khe", be.dinh, &be.ke, dinh_huong(be, &a, pb), dinh_huong(be, &b, pa))?;
        let them = diem_theo_canh(be, &route.dinh, buoc)?;
        // Đường vá "lặn" (dài > 3 × dây: đi vòng qua đáy khe môi rồi lên mép kia) mà dây chỉ lệch da (xét mọi
        // tam giác) ≤ LECH_CAT → giữ dây, không vá: vá thì tạo lại nhánh quay lại mà `don_duong` vừa cắt.
        let dai_va: f32 = them.windows(2).map(|w| be.vi_tri(&w[0]).distance(be.vi_tri(&w[1]))).sum();
        if dai_va > 3.0 * pa.distance(pb) + TRUNG_TOI_DA && lech_day(be, &a, &b, None) <= LECH_CAT {
            continue;
        }
        chen[i + 1] += them.len();
        moi.extend(them);
        so += 1;
    }
    d.ghim.iter_mut().for_each(|g| *g += chen[*g]);
    d.diem = moi;
    Ok(so)
}

/// Đỉnh của tam giác chứa `p` gần điểm đích `toi` nhất: đường vá đi thẳng về phía đầu kia, không lùi ra sau
/// rồi quay lại (lấy "đỉnh nặng nhất" từng tạo nhánh đảo hướng 168° ở nếp mí).
fn dinh_huong(be: &BeMat, p: &DiemTam, toi: Vec3) -> u32 {
    let t = be.tam[p.tam as usize];
    let kc = |k: usize| be.dinh[t[k] as usize].distance_squared(toi);
    t[(0..3).fold(0, |m, k| if kc(k) < kc(m) { k } else { m })]
}

/// Điểm dọc chuỗi đỉnh liền cạnh, mỗi cạnh chia đều bước ≤ `buoc` (gồm cả hai đầu).
fn diem_theo_canh(be: &BeMat, ch: &[u32], buoc: f32) -> Result<Vec<DiemTam>, LoiMat> {
    let loi = |v: u32| LoiMat::Khac(format!("va_khe: đỉnh {v} rời"));
    let mut ra = Vec::new();
    for w in ch.windows(2) {
        let so = ((be.dinh[w[0] as usize].distance(be.dinh[w[1] as usize]) / buoc.max(1e-6)).ceil() as usize).max(1);
        for j in 0..so {
            ra.push(be.tren_canh(w[0], w[1], j as f32 / so as f32).ok_or_else(|| loi(w[0]))?);
        }
    }
    if let Some(&c) = ch.last() {
        ra.push(be.tai_dinh(c).ok_or_else(|| loi(c))?);
    }
    Ok(ra)
}
