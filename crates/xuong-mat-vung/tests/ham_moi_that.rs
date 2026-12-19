//! Tiếp xúc hàm–môi (MAT-5.7) trên dữ liệu thật, CẤU HÌNH CÓ RĂNG, lưới nghỉ ĐÃ GỠ cặp môi cài sẵn (`do_moi::ca`):
//! jawOpen MỘT MÌNH (vùng hàm thật + hình sửa theo jawOpen của vùng môi, trộn qua `tron`) không có cặp cắt nào sâu
//! > 0,1 mm (đo độc lập `do_cat`, có nhãn + không nhãn, TUYỆT ĐỐI — không trừ cặp nghỉ), và khe môi đi đơn điệu,
//! liền theo jawOpen. (Các chẩn đoán vành cài cũ đã bỏ cùng `moi_cai`/`moi_cai_sua`, 2026-12-11; tệp đã chuyển vào `bo_sao_luu_2026-12-14\mat\`.)
//!
//! Bảng: `cargo test -p xuong-mat-vung --release --test ham_moi_that -- --nocapture --test-threads 1`.

mod do_cat;
#[allow(dead_code)]
mod do_moi;
mod nap_moi;

use do_cat::{Cap, DoCat};
use do_moi::ca::{dung, Ca};
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::XUYEN_MOI_MM;
use xuong_mat::kieu::NutArkit::{self, JawOpen, MouthClose};

/// Mức jawOpen quét: 0 → 0,1 bước 0,0025 và 0,1 → 1 bước 0,05.
fn muc_quet() -> Vec<f32> {
    let mut v: Vec<f32> = (0..=40).map(|k| k as f32 * 0.0025).collect();
    v.extend((3..=20).map(|k| k as f32 * 0.05));
    v
}

/// Chẩn đoán (CHAN_DOAN): 6 cặp sâu nhất trên dáng `p` — vị trí (u, cao, trước mm so tâm miệng), nhãn.
fn chan_doan(dc: &DoCat, nen: &[Vec3], p: &[Vec3], j: f32) {
    let mut ds: Vec<(Cap, f32)> = dc.cat(p).into_iter().chain(dc.tu_cat(p)).collect();
    ds.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (c, d) in ds.iter().take(6) {
        let m = (nen[c.0 as usize] + nen[c.1 as usize]) * 0.5 - dc.tam;
        println!(
            "    j {j:.4}: sâu {:.3} mm, kiểu {}, u {:+.2}, cao {:+.2} mm, trước {:+.2} mm | nhãn cạnh {}{} tam {:?}",
            d * 1e3, c.3, dc.u(c.0 as usize), m.dot(dc.truc[1]) * 1e3, m.dot(dc.truc[2]) * 1e3, dc.nhan[c.0 as usize], dc.nhan[c.1 as usize], c.2.map(|i| dc.nhan[i as usize])
        );
    }
}

/// Quét các dáng `ws(j)` theo mức `muc`: in từng mức (nếu `in_het`), trả (mức hỏng, sâu nhất mm).
fn quet(ca: &Ca, dc: &DoCat, muc: &[f32], ws: &dyn Fn(f32) -> Vec<(NutArkit, f32)>, in_het: bool) -> (Vec<f32>, f32) {
    let chan = std::env::var("CHAN_DOAN").is_ok();
    let (mut hong, mut max) = (Vec::new(), 0.0f32);
    for &j in muc {
        let p = ca.ap(&ws(j));
        let x = dc.xuyen(&p, XUYEN_MOI_MM * 1e-3);
        max = max.max(x.sau * 1e3);
        let dat = x.so_qua == 0 && p.iter().all(|v| v.is_finite());
        if in_het || !dat {
            println!("  {j:.5}: cặp có nhãn {:>3} + không nhãn {:>3}, > 0,1 mm {:>3} / sâu {:.3} mm {}", x.so_nhan, x.so_khong, x.so_qua, x.sau * 1e3, if dat { "đạt" } else { "HỎNG" });
        }
        if chan && !dat {
            chan_doan(dc, ca.nen(), &p, j);
        }
        if !dat {
            hong.push(j);
        }
    }
    (hong, max)
}

/// Đích: jawOpen một mình 0 → 0,1 bước 0,0025 và 0,1 → 1 bước 0,05: 0 cặp > 0,1 mm.
#[test]
fn quet_ham_mot_minh() {
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let dc = DoCat::moi(ca.nen(), &ca.tam_da, ca.h.khoe, [ca.h.giua_tren, ca.h.giua_duoi]);
    println!("jawOpen một mình (lưới quét chuẩn), dựng vùng môi {:.0} ms, {} hình sửa:", ca.ms_dung, ca.ra.sua.len());
    let (hong, max) = quet(&ca, &dc, &muc_quet(), &|j| vec![(JawOpen, j)], true);
    println!("DO ham_moi_sau_nhat_mm={max:.4} mm");
    println!("sâu nhất {max:.3} mm");
    assert!(hong.is_empty(), "jawOpen một mình xuyên > {XUYEN_MOI_MM} mm: {hong:?}");
}

/// Không lách lưới quét: jawOpen một mình dày gấp 5 (bước 0,0005 tới 0,12) + mức rất nhỏ; Close lẻ sát 1 × jawOpen
/// dày (khe hiệu dụng (1 − c)·j nhỏ). Chỉ in mức hỏng + sâu nhất.
#[test]
fn quet_day() {
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let dc = DoCat::moi(ca.nen(), &ca.tam_da, ca.h.khoe, [ca.h.giua_tren, ca.h.giua_duoi]);
    let mut muc: Vec<f32> = vec![1e-5, 1e-4, 3e-4];
    muc.extend((1..=240).map(|k| k as f32 * 0.0005));
    let (mut hong, max) = quet(&ca, &dc, &muc, &|j| vec![(JawOpen, j)], false);
    println!("jaw một mình dày: {} mức, sâu nhất {max:.3} mm", muc.len());
    let thua: Vec<f32> = (1..=50).map(|k| k as f32 * 0.004).chain([0.3, 0.5, 0.75, 1.0]).collect();
    for c in [0.3, 0.6, 0.8, 0.9, 0.95, 0.98, 0.995] {
        let (h, m) = quet(&ca, &dc, &thua, &|j| vec![(JawOpen, j), (MouthClose, c)], false);
        println!("Close {c}: {} mức jaw, sâu nhất {m:.3} mm", thua.len());
        hong.extend(h.into_iter().map(|j| j + c * 1e3));
    }
    assert!(hong.is_empty(), "hỏng (jaw, hoặc 1000·Close + jaw): {hong:?}");
}

/// MAT-5.7 "mượt theo độ mở = C1" (lời không có số): quét jawOpen 0 → 1 bước 0,0025 (một mình và + Close 1), vận tốc
/// đỉnh môi v_k = (p(j_k+1) − p(j_k)) / Δ; nhảy đạo hàm bước k = max đỉnh |v_k+1 − v_k| (mm/đv). Đạt khi KHÔNG bước nào
/// nhảy > 3× trung vị các bước LÂN CẬN (±`LAN_CAN`; gãy C1 ở một mốc kích hoạt cho một bước nhảy lẻ). In thêm tỉ số
/// so trung vị TOÀN quét (chỉ báo: đường kích trơn nhưng cong gắt trong dải mốc khép cũng cho số lớn).
/// Số bước mỗi bên làm lân cận khi so một bước nhảy (`muot_c1`).
const LAN_CAN: usize = 4;

#[test]
fn muot_c1() {
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let dc = DoCat::moi(ca.nen(), &ca.tam_da, ca.h.khoe, [ca.h.giua_tren, ca.h.giua_duoi]);
    let moi: Vec<usize> = (0..ca.nen().len()).filter(|&i| dc.nhan[i] > 0).collect();
    let buoc = 0.0025f32;
    let mut hong = Vec::new();
    for (ten, dong) in [("jawOpen một mình", 0.0f32), ("jawOpen + Close 1", 1.0)] {
        let dang: Vec<Vec<Vec3>> = (0..=400).map(|k| {
            let p = ca.ap(&[(JawOpen, k as f32 * buoc), (MouthClose, dong)]);
            moi.iter().map(|&i| p[i]).collect()
        }).collect();
        let v: Vec<Vec<Vec3>> = dang.windows(2).map(|w| w[0].iter().zip(&w[1]).map(|(a, b)| (*b - *a) / buoc).collect()).collect();
        let nhay: Vec<f32> = v.windows(2).map(|w| w[0].iter().zip(&w[1]).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max) * 1e3).collect();
        let trung_vi = |mut s: Vec<f32>| {
            s.sort_by(f32::total_cmp);
            s.get(s.len() / 2).copied().unwrap_or(0.0)
        };
        let tv = trung_vi(nhay.clone());
        let (k, max) = nhay.iter().enumerate().fold((0, 0.0f32), |a, (k, &x)| if x > a.1 { (k, x) } else { a });
        // Gãy C1 = bước nhảy LẺ (đỉnh nhọn so với ±`LAN_CAN` bước quanh nó): cong trơn (đường kích em(r) của phần khép
        // trên 0 ≤ j ≤ 0,05) cho nhảy lớn nhưng liền nhau, không phải gãy.
        let (mut k_cuc, mut ti_cuc) = (0, 0.0f32);
        for i in 0..nhay.len() {
            let quanh: Vec<f32> = (i.saturating_sub(LAN_CAN)..(i + LAN_CAN + 1).min(nhay.len())).filter(|&x| x != i).map(|x| nhay[x]).collect();
            let t = nhay[i] / trung_vi(quanh).max(1e-6);
            if t > ti_cuc {
                (k_cuc, ti_cuc) = (i, t);
            }
        }
        let j = |k: usize| (k + 1) as f32 * buoc;
        println!("{ten}: nhảy đạo hàm đỉnh môi lớn nhất {max:.2} mm/đv ở jaw {:.4} (trung vị toàn quét {tv:.2}, tỉ số {:.1} — chỉ báo); tỉ số cục bộ lớn nhất {ti_cuc:.2} ở jaw {:.4} (ngưỡng 3)", j(k), max / tv.max(1e-9), j(k_cuc));
        if ti_cuc > 3.0 {
            hong.push(format!("{ten}: nhảy {:.2} > 3 × trung vị lân cận ở jaw {:.4}", nhay[k_cuc], j(k_cuc)));
        }
    }
    assert!(hong.is_empty(), "gãy C1: {hong:?}");
}

/// Đích mượt: khe môi (cột 1 mm) theo jawOpen một mình đơn điệu, liền; in đạo hàm số.
#[test]
fn khe_theo_ham() {
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let dc = DoCat::moi(ca.nen(), &ca.tam_da, ca.h.khoe, [ca.h.giua_tren, ca.h.giua_duoi]);
    let buoc = 0.0025f32;
    let khe: Vec<(f32, f32, f32)> = (0..=48).map(|k| {
        let j = k as f32 * buoc;
        let kc = dc.khe_cot(&ca.ap(&[(JawOpen, j)]), -0.7, 0.7);
        (j, kc.giu() * 1e3, kc.cot.iter().map(|c| c.1).fold(0.0f32, f32::max) * 1e3)
    }).collect();
    let mut hong = Vec::new();
    for w in khe.windows(2) {
        let (d, d_ca) = ((w[1].1 - w[0].1) / buoc, (w[1].2 - w[0].2) / buoc);
        println!("jaw {:.4}: khe {:.3} mm (cả cột bỏ {:.3}) | đạo hàm {d:.1} mm/đv ({d_ca:.1})", w[1].0, w[1].1, w[1].2);
        if d < -1e-3 {
            hong.push(w[1].0);
        }
    }
    let dh: Vec<f32> = khe.windows(2).map(|w| (w[1].1 - w[0].1) / buoc).collect();
    let nhay = dh.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
    println!("đạo hàm khe: nhỏ nhất {:.2}, lớn nhất {:.2}, đổi lớn nhất giữa hai bước {nhay:.2} mm/đv", dh.iter().fold(f32::MAX, |a, &b| a.min(b)), dh.iter().fold(f32::MIN, |a, &b| a.max(b)));
    assert!(hong.is_empty(), "khe giảm khi há thêm ở: {hong:?}");
}
