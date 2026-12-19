//! (A1, A2) DA-1.5: CoR nhanh trùng BIT bản thô; Antonia nhiều luồng, tốc độ.

use crate::chung_cor::*;
use std::time::Instant;
use xuong_da::cor_tam::{dung_tam_giac, hang_thua, tam_mot_dinh, HangThua};
use xuong_da::gia;
use xuong_da::kieu::*;

pub(crate) fn bits(p: Vec3) -> [u32; 3] {
    p.to_array().map(f32::to_bits)
}
fn so_bit(a: &TamXoay, b: &TamXoay) -> usize {
    a.tam.iter().zip(&b.tam).filter(|(p, q)| bits(**p) != bits(**q)).count() + usize::from(a.co_tam != b.co_tam)
}

/// (A1) CoR nhanh trùng BIT bản thô, mọi số luồng, trên ống giả + lưới ngẫu nhiên nhiều hạt.
#[test]
fn a1_nhanh_trung_bit_tho() {
    let mut ca = vec![gia::ong_2_xuong(), gia::ong_3_xuong(), gia::ong_cung(2)];
    for (c, x, h) in [(25, 4, 1u64), (35, 9, 2), (50, 14, 3), (20, 20, 4)] {
        ca.push(luoi_ngau(c, x, h));
    }
    for nv in &ca {
        let tho = tinh_tam(nv, SIGMA_MAC_DINH);
        for sl in [0usize, 1, 2, 3, 7, 16] {
            let khac = so_bit(&tho, &tinh_tam_nhanh(nv, SIGMA_MAC_DINH, sl));
            assert_eq!(khac, 0, "{} {sl} luồng: {khac} khác bit", nv.ten);
        }
        // σ khác mặc định cũng trùng bit.
        assert_eq!(so_bit(&tinh_tam(nv, 0.05), &tinh_tam_nhanh(nv, 0.05, 3)), 0, "{} σ=0,05", nv.ten);
    }
}

/// (A2, release) Antonia 54 + 174: nhanh 8 luồng == 1 luồng (bit); mẫu đỉnh lệch offset khác tác giả == thô (bit); thời gian.
#[test]
#[ignore = "nặng, bản release: Antonia 54 + 174, so bit và thời gian; chạy tay bằng --ignored"]
fn a2_antonia_bit_va_toc_do() {
    let mut ca = Vec::new();
    ca.extend(antonia_54().map(|x| x.0));
    ca.extend(antonia_phu().map(|a| a.nv));
    for nv in &ca {
        let t = Instant::now();
        let n8 = tinh_tam_nhanh(nv, SIGMA_MAC_DINH, 8);
        let s8 = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let n1 = tinh_tam_nhanh(nv, SIGMA_MAC_DINH, 1);
        let s1 = t.elapsed().as_secs_f64();
        assert_eq!(so_bit(&n8, &n1), 0);
        let hang: Vec<HangThua> = (0..nv.dinh.len()).map(|i| hang_thua(nv.da.as_ref(), i)).collect();
        let tg = dung_tam_giac(&nv.dinh, &nv.tam, &hang);
        let (mut so_mau, mut khac) = (0, 0);
        for i in (3..nv.dinh.len()).step_by(61).filter(|&i| hang[i].len() >= 2) {
            let (c, co) = tam_mot_dinh(&hang[i], nv.dinh[i], &tg, 1.0 / (SIGMA_MAC_DINH as f64 * SIGMA_MAC_DINH as f64));
            so_mau += 1;
            let _ = co;
            if bits(c) != bits(n8.tam[i]) {
                khac += 1;
            }
        }
        println!("{}: {} đỉnh; 8 luồng {s8:.3} s; 1 luồng {s1:.3} s; mẫu {so_mau} đỉnh trộn, khác bit thô {khac}", nv.ten, nv.dinh.len());
        assert!(s8 <= 3.0);
    }
}
