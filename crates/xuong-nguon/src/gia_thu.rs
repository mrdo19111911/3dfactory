//! Test NGUON-2.5: `ncm_gia()` trùng golden `vao.gia.nv.*` từng bit; đủ 5 loại morph; CSR tổng 1;
//! bản rigify có đỉnh > 4 xương; chạy thật MayHinh / dung và kiểm kết quả.

use super::*;
use crate::kieu::{MayHinh, AM, DON, DUONG, TAT, TO_HOP};
use std::sync::Arc;
use xuong_kieu::kieu::TuyChonDung;
use xuong_npz::npz::Npz;

/// Mở golden `vang/nguon/<ten>`; thiếu → None + "BỎ QUA" (XUONG_VANG_BAT_BUOC=1 → panic).
fn mo_vang(ten: &str) -> Option<Npz> {
    let p = xuong_vang::nap::thu_muc_goc().join("nguon").join(ten);
    match Npz::mo(&p) {
        Ok(z) => Some(z),
        Err(e) if !xuong_vang::nap::bat_buoc_tu_moi_truong() => {
            println!("BỎ QUA golden {}: {e}", p.display());
            None
        }
        Err(e) => panic!("thiếu golden bắt buộc {}: {e}", p.display()),
    }
}

#[test]
fn gia_trung_golden_tung_bit() {
    for ca in ["trong_so.npz", "luoi_nghi.npz", "tu_the.npz"] {
        let Some(mut z) = mo_vang(ca) else { continue };
        let nv = crate::doc_ncm::doc_truong(&mut z, "vao.gia.nv.", ca).unwrap();
        assert_eq!(nv, ncm_gia(), "{ca}: ncm_gia() khác golden vao.gia.nv.*");
        println!("{ca}: ncm_gia() == vao.gia.nv.* (bằng tuyệt đối, f32 từng bit)");
    }
}

fn kiem_csr(con_tro: &[usize], trong_so: &[f64], vat: &str) {
    assert_eq!(*con_tro.last().unwrap(), trong_so.len(), "{vat}");
    for (i, c) in con_tro.windows(2).enumerate() {
        let s: f64 = trong_so[c[0]..c[1]].iter().sum();
        assert!((s - 1.0).abs() <= 1e-12, "{vat} hàng {i}: tổng {s}");
    }
}

#[test]
fn gia_du_loai_va_hop_le() {
    let nv = ncm_gia();
    for l in [DON, DUONG, AM, TO_HOP, TAT] {
        assert!(nv.thanh.loai.contains(&l), "thiếu loại {l}");
    }
    assert_eq!((nv.kieu_ten.len(), nv.meta.ten.len(), nv.n_dinh(), nv.kho.so_morph()), (2, 1, 12, 9));
    assert_eq!(nv.nen.iter().map(Vec::len).collect::<Vec<_>>(), vec![12, 12]);
    assert_eq!(nv.thanh.tr_con_tro.len(), nv.kho.so_morph() + 1);
    for nv in [ncm_gia(), ncm_gia_rigify()] {
        let x = nv.xuong.as_ref().unwrap();
        kiem_csr(&x.k_con_tro, &x.k_trong_so, "khớp");
        kiem_csr(&x.d_con_tro, &x.d_trong_so, "da");
        assert_eq!(x.n_dinh(), 12);
        assert_eq!(x.k_lech.len(), x.so_khop());
        let n = x.so_xuong() as i32;
        let j = x.so_khop() as i32;
        assert!(x.cha.iter().all(|&c| (-1..n).contains(&c)));
        assert!(x.khop_dau.iter().chain(&x.khop_duoi).all(|&c| (-1..j).contains(&c)));
        assert!(x.k_chi_so.iter().all(|&i| i < 12) && x.d_xuong.iter().all(|&b| (b as i32) < n));
    }
    let r = ncm_gia_rigify().xuong.unwrap();
    assert_eq!(r.ten, ["goc", "spine.001", "upper_arm.L", "forearm.L", "upper_arm.R", "forearm.R"]);
    let nhieu = r.d_con_tro.windows(2).map(|c| c[1] - c[0]).max().unwrap();
    assert!(nhieu > 4, "cần đỉnh > 4 xương để thử cắt K (có {nhieu})");
    // Tay trái ở +x (quy ước trái nhân vật = +x).
    assert!(r.k_lech[5].x > 0.0 && r.k_lech[8].x < 0.0);
}

#[test]
fn tham_so_gia_hop_le() {
    let (nv, p) = (ncm_gia(), tham_so_gia());
    for (t, v) in &p.gia_tri {
        let k = nv.thanh.ten.iter().position(|x| x == t).expect("thanh lạ");
        assert!(nv.thanh.nho_nhat[k] <= *v && *v <= nv.thanh.lon_nhat[k]);
    }
    assert!(p.meta.keys().all(|t| nv.meta.ten.contains(t)));
}

/// Cổng NGUON-2.5 phần máy hình: đặt tham số giả, lưới hữu hạn, khác lưới mặc định, đổi khi kéo thanh,
/// trạng thái đọc lại = tham số đã đặt, cộng chênh = tính lại từ đầu.
#[test]
fn gia_chay_may_hinh() {
    let mut may = MayHinh::moi(Arc::new(ncm_gia()));
    let mac_dinh = may.luoi_nghi_py();
    assert_eq!(mac_dinh.len(), 12);
    may.dat_tham_so(&tham_so_gia()).unwrap();
    let luoi = may.luoi_nghi_py();
    assert_eq!(luoi.len(), 12);
    assert!(luoi.iter().all(|p| p.is_finite()), "lưới có số không hữu hạn");
    assert_ne!(luoi, mac_dinh, "tham số giả phải làm lưới khác mặc định");
    assert_eq!(may.tham_so(), tham_so_gia(), "tham_so() phải đọc lại đúng tham số đã đặt");
    // Kéo thanh Than_Cao (DUONG/AM, −1..1) sang đầu kia → giá trị cuối và lưới đều đổi.
    let k = may.nv().thanh.ten.iter().position(|t| t == "Than_Cao").unwrap();
    let vc = may.gia_tri_cuoi()[k];
    may.dat_thanh(k, -0.5);
    assert_ne!(may.gia_tri_cuoi()[k], vc, "giá trị cuối thanh Than_Cao không đổi");
    let keo = may.luoi_nghi_py();
    assert!(keo.iter().all(|p| p.is_finite()));
    assert_ne!(keo, luoi, "kéo thanh Than_Cao mà lưới không đổi");
    // Cộng chênh khớp tính lại từ đầu.
    let mut lai = MayHinh::moi(Arc::new(ncm_gia()));
    lai.dat_tham_so(&may.tham_so()).unwrap();
    let lech = keo.iter().zip(lai.luoi_nghi_py()).map(|(a, b)| (*a - b).abs().max_element()).fold(0.0, f64::max);
    assert!(lech <= 1e-12, "cộng chênh lệch tính lại {lech}");
}

/// Cổng NGUON-2.5 phần dựng nhân vật: đủ đỉnh/xương đúng tên, số hữu hạn, da hợp lệ và đã cắt ≤ 4 xương/đỉnh.
#[test]
fn gia_chay_dung() {
    let tc = TuyChonDung { ha_tay_do: 45.0, so_xuong_moi_dinh: 4 };
    let nguon = ncm_gia_rigify();
    let kq = crate::dung::tu_newcharmorph(&nguon, &tham_so_gia(), &tc).unwrap();
    let nv = &kq.nv;
    assert_eq!(nv.dinh.len(), 12);
    assert!(nv.dinh.iter().all(|p| p.is_finite()), "đỉnh không hữu hạn");
    assert_eq!(nv.tam, nguon.tam);
    let ten: Vec<&str> = nv.khung.xuong.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!(ten, ["goc", "spine.001", "upper_arm.L", "forearm.L", "upper_arm.R", "forearm.R"]);
    assert!(nv.khung.xuong.iter().all(|x| x.nghi.is_finite() && x.dai.is_finite()), "ma trận nghỉ không hữu hạn");
    assert_eq!(kq.tam_xoay.len(), 6);
    let da = nv.da.as_ref().expect("thiếu da");
    da.kiem(12, 6).unwrap();
    assert!((0..12).all(|i| da.hang(i).0.len() <= 4), "da chưa cắt về ≤ 4 xương/đỉnh");
    assert_eq!((kq.bao_cao.so_xuong, kq.bao_cao.so_xuong_moi_dinh_nguon), (6, 6));
    assert!(kq.bao_cao.cat > 0.0, "đỉnh 10 nghe 6 xương phải có phần cắt > 0");
}
