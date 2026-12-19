//! Vùng lưới thân cho đẩy đỉnh tóc nhanh (TOC-3.6): chọn tam giác theo xương chính của đỉnh (`XUONG_VUNG`),
//! hàn đỉnh theo vị trí (đường may UV làm đứt kề cạnh), giữ thành phần liên thông LỚN NHẤT (da; bỏ nhãn
//! cầu, răng, mi… nằm trong), nén chỉ số đỉnh, dựng kề cạnh. Chạy MỘT lần lúc dựng.
//! Kề cạnh: bản riêng (ý như `xuong_vai::ke_tam::ke_canh`) vì xuong-vai phụ thuộc xuong-toc → không dùng ngược.

use crate::kieu::{BoKhung, Da, TenVrm, ThanVung, Vec3};
use xuong_va_cham::han_dinh::han_dinh;

/// Dung sai hàn đỉnh (m) như `KcHop` của test.
pub const DUNG_SAI_HAN: f32 = 1e-6;

/// Xương mà đỉnh da (theo trọng số lớn nhất) thuộc vùng đẩy CHÍNH (phần 0): đầu/cổ/ngực/vai.
pub const XUONG_VUNG: [TenVrm; 6] =
    [TenVrm::Head, TenVrm::Neck, TenVrm::UpperChest, TenVrm::Chest, TenVrm::LeftShoulder, TenVrm::RightShoulder];

/// Xương tay — mỗi xương một PHẦN đẩy riêng (người dùng chốt 2026-12-11: "vai" gồm cả cánh tay trên; cẳng
/// tay thêm vì rẻ). Tách phần vì tay chuyển động nhanh và khác đầu: cận dời mỗi phần chỉ tính trên phần đó
/// (giơ tay không bắt đo lại mọi đỉnh tóc so với đầu), và tóc theo dõi tam giác riêng trên tay (đi bộ trên
/// lưới đầu không bao giờ thấy tay áp vào).
pub const XUONG_TAY: [TenVrm; 4] = [TenVrm::LeftUpperArm, TenVrm::RightUpperArm, TenVrm::LeftLowerArm, TenVrm::RightLowerArm];

/// Các phần đẩy: phần 0 = `XUONG_VUNG`, rồi mỗi xương `XUONG_TAY` có trong khung và có tam giác (thứ tự cố định).
/// Mỗi phần gồm cả xương PHỤ (không tên VRM, vd xương xoắn cẳng tay) có xương VRM gần nhất phía trên thuộc phần đó:
/// da của xương phụ nằm giữa vùng của xương VRM ấy, bỏ ra thì phần thủng lỗ và tóc lọt qua.
pub fn cac_vung(dinh: &[Vec3], tam: &[[u32; 3]], da: &Da, khung: &BoKhung) -> Vec<ThanVung> {
    let mut ra = vec![vung_than(dinh, tam, &chon_theo_xuong(tam, da, &voi_xuong_phu(khung, &xuong_vung(khung))))];
    for b in XUONG_TAY.iter().filter_map(|&t| khung.vrm_xuong(t)) {
        let v = vung_than(dinh, tam, &chon_theo_xuong(tam, da, &voi_xuong_phu(khung, &[b as u32])));
        if !v.tam.is_empty() {
            ra.push(v);
        }
    }
    ra
}

/// Chỉ số xương của `XUONG_VUNG` có trong khung (xương thiếu bỏ qua).
pub fn xuong_vung(khung: &BoKhung) -> Vec<u32> {
    XUONG_VUNG.iter().filter_map(|&t: &TenVrm| khung.vrm_xuong(t)).map(|i| i as u32).collect()
}

/// `xuong` + mọi xương không tên VRM có xương VRM gần nhất phía trên (tổ tiên) thuộc `xuong`.
pub fn voi_xuong_phu(khung: &BoKhung, xuong: &[u32]) -> Vec<u32> {
    let chu = |mut i: usize| loop {
        match (khung.vrm_cua(i), khung.xuong[i].cha) {
            (None, Some(c)) if c < i => i = c,
            _ => return i as u32,
        }
    };
    (0..khung.so_xuong()).filter(|&i| xuong.contains(&chu(i))).map(|i| i as u32).collect()
}

/// Cờ chọn tam giác: có ít nhất một đỉnh mà xương trọng số lớn nhất thuộc `xuong`.
pub fn chon_theo_xuong(tam: &[[u32; 3]], da: &Da, xuong: &[u32]) -> Vec<bool> {
    let chinh = |i: u32| {
        let (xs, ws) = da.hang(i as usize);
        xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map(|(&b, _)| b)
    };
    tam.iter().map(|t| t.iter().any(|&i| chinh(i).is_some_and(|b| xuong.contains(&b)))).collect()
}

/// Gốc trong rừng hợp-tìm (nén nửa đường).
fn goc_ht(cha: &mut [u32], mut x: u32) -> u32 {
    while cha[x as usize] != x {
        let c = cha[cha[x as usize] as usize];
        cha[x as usize] = c;
        x = c;
    }
    x
}

/// Dựng vùng từ lưới thân `dinh`/`tam` (tư thế nghỉ) và cờ `chon[t]`. Tam giác có chỉ số ngoài phạm vi bị bỏ.
pub fn vung_than(dinh: &[Vec3], tam: &[[u32; 3]], chon: &[bool]) -> ThanVung {
    let loc: Vec<[u32; 3]> = tam
        .iter()
        .zip(chon)
        .filter(|(t, &c)| c && t.iter().all(|&i| (i as usize) < dinh.len()))
        .map(|(t, _)| *t)
        .collect();
    let (dh, th, map) = han_dinh(dinh, &loc, DUNG_SAI_HAN);
    // Đại diện gốc của mỗi đỉnh hàn = chỉ số gốc nhỏ nhất ánh xạ vào nó.
    let mut dai_dien = vec![u32::MAX; dh.len()];
    for (i, &m) in map.iter().enumerate() {
        if let Some(d) = dai_dien.get_mut(m as usize) {
            *d = (*d).min(i as u32);
        }
    }
    // Thành phần liên thông theo cạnh; giữ thành phần nhiều tam giác nhất (hoà → gốc nhỏ hơn).
    let mut cha: Vec<u32> = (0..dh.len() as u32).collect();
    for t in &th {
        for k in 0..3 {
            let (a, b) = (goc_ht(&mut cha, t[k]), goc_ht(&mut cha, t[(k + 1) % 3]));
            if a != b {
                cha[a.max(b) as usize] = a.min(b);
            }
        }
    }
    let mut dem = vec![0u32; dh.len()];
    let nhan: Vec<u32> = th.iter().map(|t| goc_ht(&mut cha, t[0])).collect();
    nhan.iter().for_each(|&g| dem[g as usize] += 1);
    let lon = (0..dem.len()).max_by(|&a, &b| dem[a].cmp(&dem[b]).then(b.cmp(&a))).unwrap_or(0) as u32;
    // Nén đỉnh theo thứ tự xuất hiện.
    let mut moi = vec![u32::MAX; dh.len()];
    let (mut goc, mut tam_v) = (Vec::new(), Vec::new());
    for (t, &g) in th.iter().zip(&nhan) {
        if g != lon {
            continue;
        }
        tam_v.push(t.map(|i| {
            if moi[i as usize] == u32::MAX {
                moi[i as usize] = goc.len() as u32;
                goc.push(dai_dien[i as usize]);
            }
            moi[i as usize]
        }));
    }
    let ke = ke_canh(&tam_v);
    ThanVung { goc, tam: tam_v, ke }
}

/// `ke[t][k]` = tam giác kề t qua cạnh k = (t[k], t[k+1]); biên/không đa tạp (≥ 3 tam giác: ghép hai tam
/// giác đầu theo chỉ số) → `u32::MAX`. Gom cạnh bằng sắp xếp khoá (không HashMap). O(m log m).
pub fn ke_canh(tam: &[[u32; 3]]) -> Vec<[u32; 3]> {
    let khoa = |a: u32, b: u32| ((a.min(b) as u64) << 32) | a.max(b) as u64;
    let mut canh: Vec<(u64, u32)> = Vec::with_capacity(tam.len() * 3);
    for (ti, t) in tam.iter().enumerate() {
        for k in 0..3 {
            canh.push((khoa(t[k], t[(k + 1) % 3]), (ti * 3 + k) as u32));
        }
    }
    canh.sort_unstable();
    let mut ke = vec![[u32::MAX; 3]; tam.len()];
    let mut i = 0;
    while i < canh.len() {
        let j = i + canh[i..].iter().take_while(|c| c.0 == canh[i].0).count();
        if j - i >= 2 {
            let (a, b) = (canh[i].1, canh[i + 1].1);
            ke[(a / 3) as usize][(a % 3) as usize] = b / 3;
            ke[(b / 3) as usize][(b % 3) as usize] = a / 3;
        }
        i = j;
    }
    ke
}
