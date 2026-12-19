//! DA-1.2: các test gắn da cũ của `xuong-xem/tests/da.rs` chạy trên `xuong-da` (dữ liệu giả viết lại theo kiểu
//! lõi ở `chung_lbs/cu.rs`), và so TỪNG BIT với thuật toán xem cũ (chép trong `chung_lbs/cu.rs`) trên người
//! thật Antonia 36 030 đỉnh + lưới ngẫu nhiên 12 xương/đỉnh. Hai test `lay_mau_*` của xem không chép vì
//! thuộc lấy mẫu hoạt ảnh (đã có ở `xuong_kieu::doi_hoat`), không thuộc gắn da.

mod chung_lbs;

use chung_lbs::cu::{self, BAN_KINH, CAO, CUOI, KHUYU};
use glam::Quat;
use xuong_da::kieu::*;
use xuong_da::lbs::{gan_tu_the, the_gioi_du, BoDemLbs};
use xuong_kieu::kieu::{Trs, TuThe};

/// Bản xem `gan_da` dựng trên xuong-da: lưới + pháp tuyến ở tư thế `tt`.
fn gan_da(nv: &NhanVat, tt: &TuThe) -> (Vec<Vec3>, Vec<Vec3>) {
    let (mut bd, mut dinh) = (BoDemLbs::default(), Vec::new());
    gan_tu_the(nv, tt, &mut bd, &mut dinh);
    let mut phap = vec![Vec3::ZERO; dinh.len()];
    phap_tuyen_gather(&dinh, &nv.tam, &ke_tam(dinh.len(), &nv.tam), &mut phap);
    (dinh, phap)
}

fn bit(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]).collect()
}

#[test]
fn nghi_trung_luoi_goc() {
    let nv = cu::nhan_vat_gia(16, 27);
    let (dinh, phap) = gan_da(&nv, &nv.tu_the_nghi());
    assert_eq!((dinh.len(), phap.len()), (nv.dinh.len(), nv.dinh.len()));
    for (a, b) in dinh.iter().zip(&nv.dinh) {
        assert!((*a - *b).length() < 1e-6, "{a} != {b}");
    }
}

#[test]
fn gap_khuyu_90_do() {
    let (so_vong, so_tang) = (16, 27);
    let nv = cu::nhan_vat_gia(so_vong, so_tang);
    let mut tt = nv.tu_the_nghi();
    tt.cuc_bo[1].r = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let (dinh, _) = gan_da(&nv, &tt);
    let khuyu = Vec3::new(KHUYU, CAO, 0.0);
    for i in (so_tang - 1) * so_vong..so_tang * so_vong {
        let d = nv.dinh[i] - khuyu;
        let dung = khuyu + Vec3::new(-d.y, d.x, d.z);
        assert!((dinh[i] - dung).length() < 1e-5, "đỉnh {i}: {} != {dung}", dinh[i]);
    }
    let p = dinh[(so_tang - 1) * so_vong];
    assert!((p - Vec3::new(KHUYU - BAN_KINH, CAO + (CUOI - KHUYU), 0.0)).length() < 1e-5, "{p}");
    for (a, b) in dinh.iter().zip(&nv.dinh).filter(|(_, b)| b.x <= KHUYU - 0.05) {
        assert!((*a - *b).length() < 1e-6);
    }
}

#[test]
fn nut_gat_doi_dung_delta() {
    let nv = cu::nhan_vat_gia(12, 14);
    let mut tt = nv.tu_the_nghi();
    tt.hinh[0] = 1.0;
    let h = &nv.hinh[0];
    assert!(!h.chi_so.is_empty());
    let mut dich = nv.dinh.clone();
    for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
        dich[i as usize] += d;
    }
    for (a, b) in gan_da(&nv, &tt).0.iter().zip(&dich) {
        assert!((*a - *b).length() < 1e-6, "{a} != {b}");
    }
    tt.hinh[0] = 0.5;
    let i = h.chi_so[0] as usize;
    assert!((gan_da(&nv, &tt).0[i] - (nv.dinh[i] + h.delta[0] * 0.5)).length() < 1e-6);
}

#[test]
fn phap_tuyen_chia_ra_ngoai() {
    let nv = cu::nhan_vat_gia(16, 27);
    let (dinh, phap) = gan_da(&nv, &nv.tu_the_nghi());
    for (p, n) in dinh.iter().zip(&phap) {
        let tia = Vec3::new(0.0, p.y - CAO, p.z).normalize();
        assert!((n.length() - 1.0).abs() < 1e-5);
        assert!(n.dot(tia) > 0.95, "pháp {n} không chĩa ra ngoài tại {p}");
    }
}

#[test]
fn phap_tuyen_suy_bien_la_y() {
    let dinh = vec![Vec3::ZERO, Vec3::X, Vec3::Z, Vec3::ONE];
    let tam = [[0, 2, 1], [0, 1, 99]];
    let mut phap = vec![Vec3::ZERO; 4];
    phap_tuyen_gather(&dinh, &tam, &ke_tam(4, &tam), &mut phap);
    assert_eq!(phap, vec![Vec3::Y; 4]); // mặt (0,2,1) có pháp +y; đỉnh 3 không thuộc mặt nào
}

#[test]
fn muoi_hai_xuong_moi_dinh() {
    let nv = cu::luoi_ngau(200, 300, 20, 12, 3, 40);
    let da = nv.da.as_ref().unwrap();
    assert_eq!(da.nhieu_nhat(), 12);
    let tt = cu::tu_the_ngau(&nv, 7);
    let mut tg = Vec::new();
    the_gioi_du(&nv.khung, &tt, &mut tg);
    for (i, x) in nv.khung.xuong.iter().enumerate() {
        let (mut m, mut c) = (tt.cuc_bo[i].ma_tran(), x.cha);
        while let Some(k) = c {
            m = tt.cuc_bo[k].ma_tran() * m;
            c = nv.khung.xuong[k].cha;
        }
        assert!(m.abs_diff_eq(tg[i], 1e-4), "xương {i}");
    }
    let (dinh, _) = gan_da(&nv, &tt);
    let mut goc = nv.dinh.clone();
    for (h, &w) in nv.hinh.iter().zip(&tt.hinh) {
        for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
            goc[i as usize] += d * w;
        }
    }
    for (i, p) in goc.iter().enumerate() {
        let mut tong = Vec3::ZERO;
        for j in da.con_tro[i] as usize..da.con_tro[i + 1] as usize {
            let b = da.xuong[j] as usize;
            tong += da.trong_so[j] * (tg[b] * nv.khung.nghich_gan_cua(b)).transform_point3(*p);
        }
        assert!((dinh[i] - tong).length() < 1e-4, "đỉnh {i}: {} != {tong}", dinh[i]);
    }
}

#[test]
fn tu_the_lech_co_khong_panic() {
    let mut nv = cu::nhan_vat_gia(8, 10);
    for (a, b) in gan_da(&nv, &TuThe::default()).0.iter().zip(&nv.dinh) {
        assert!((*a - *b).length() < 1e-6); // thiếu hết → như tư thế nghỉ
    }
    let thua = TuThe { cuc_bo: vec![Trs::DON_VI; 9], hinh: vec![0.5; 9] };
    assert_eq!(gan_da(&nv, &thua).0.len(), nv.dinh.len());
    let da = nv.da.as_mut().unwrap();
    let n0 = da.con_tro[1];
    da.xuong.drain(..n0 as usize);
    da.trong_so.drain(..n0 as usize);
    for c in da.con_tro.iter_mut().skip(1) {
        *c -= n0;
    }
    let mut tt = nv.tu_the_nghi();
    tt.cuc_bo[0].t += Vec3::new(1.0, 2.0, 3.0);
    let dinh = gan_da(&nv, &tt).0;
    assert_eq!(dinh[0], nv.dinh[0]);
    assert!((dinh[1] - nv.dinh[1] - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-5);
    nv.da = None;
    assert_eq!(gan_da(&nv, &tt).0, nv.dinh);
}

/// Trùng bản xem cũ TỪNG BIT (đỉnh và pháp tuyến), cùng ma trận da đầu vào.
fn so_bit_voi_cu(ten: &str, da: &Da, ma: &[Mat4], dinh: &[Vec3], tam: &[[u32; 3]]) {
    let mut moi = vec![Vec3::ZERO; dinh.len()];
    lbs_csr(da, ma, dinh, &mut moi);
    let mut cu_ = dinh.to_vec();
    cu::gan_xuong_cu(da, &cu::ma34(ma), &mut cu_);
    let khac = bit(&moi).iter().zip(bit(&cu_)).filter(|(a, b)| **a != *b).count();
    assert_eq!(khac, 0, "{ten}: {khac} đỉnh khác bit bản xem cũ");
    let (mut p_moi, mut p_cu) = (vec![Vec3::ZERO; dinh.len()], Vec::new());
    phap_tuyen_gather(&moi, tam, &ke_tam(dinh.len(), tam), &mut p_moi);
    cu::phap_tuyen_cu(&cu_, tam, &mut p_cu);
    let khac_p = bit(&p_moi).iter().zip(bit(&p_cu)).filter(|(a, b)| **a != *b).count();
    assert_eq!(khac_p, 0, "{ten}: {khac_p} pháp tuyến khác bit bản xem cũ");
}

#[test]
fn trung_bit_ban_xem_cu_antonia() {
    let Some(a) = chung_lbs::nap_antonia() else { return };
    for (tt, ma) in a.tu_the.iter().zip(&a.ma_tran_da) {
        so_bit_voi_cu(tt, &a.da, ma, &a.dinh, &a.tam);
    }
    println!("DA-1.2 trùng bit bản xem cũ: Antonia {} đỉnh × {} tư thế, đỉnh + pháp tuyến: 0 khác", a.dinh.len(), a.tu_the.len());
}

#[test]
fn trung_bit_ban_xem_cu_muoi_hai_xuong() {
    let nv = cu::luoi_ngau(3000, 6000, 40, 12, 0, 0);
    let mut bd = BoDemLbs::default();
    let mut ra = Vec::new();
    for hat in 0..4 {
        gan_tu_the(&nv, &cu::tu_the_ngau(&nv, 100 + hat), &mut bd, &mut ra);
        so_bit_voi_cu("ngẫu nhiên 12 xương/đỉnh", nv.da.as_ref().unwrap(), &bd.ma_tran_da, &bd.dinh, &nv.tam);
    }
}
