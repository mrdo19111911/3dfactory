//! Tuỳ chọn cân bằng lặp trên tư thế khó (`can_lap`): TẮT (mặc định) trùng từng bit `them_theo`; BẬT chỉ đổi hàng
//! φ ≥ `phi_tu_do`, giữ kích thước bảng, K trong biên kẹp, số lật trên các ô xét không tăng.
//! Chạy: `cargo test -p xuong-phu --test can_lap`.

use xuong_phu::ban_le_tinh::{PHI_BANG_DO, SO_PSI};
use xuong_phu::can_lap::{can_lap, CauHinhLap};
use xuong_phu::cau_hinh::{them_theo, them_theo_lap, CauHinhPhu};
use xuong_phu::gia;
use xuong_phu::kieu::GhiPhu;

fn ca() -> Vec<xuong_kieu::kieu::NhanVat> {
    vec![gia::ong_thu(), gia::vai_gia(), gia::hang_gia()]
}

#[test]
fn tat_trung_tung_bit() {
    assert!(!CauHinhLap::default().bat);
    for nv in ca() {
        let ch = CauHinhPhu::default();
        assert_eq!(them_theo_lap(&nv, &ch, &CauHinhLap::default()).unwrap(), them_theo(&nv, &ch).unwrap());
    }
}

#[test]
fn bat_chi_doi_hang_kho_trong_bien() {
    let (ch, lap) = (CauHinhPhu::default(), CauHinhLap::bat());
    let mut co_ghi = 0;
    for nv in ca() {
        let nvp = them_theo(&nv, &ch).unwrap();
        let cu = GhiPhu::doc_tu(&nvp).unwrap();
        let mut moi = cu.clone();
        let [truoc, sau] = can_lap(&nvp, &mut moi, &lap, ch.k_tran).unwrap();
        assert!(sau <= truoc, "lật tăng {truoc} → {sau}");
        for (a, b) in cu.iter().zip(&moi).filter(|(a, _)| a.loai != "xoan" && a.bang_k.is_some()) {
            co_ghi += 1;
            let (ka, kb) = (a.bang_k.as_ref().unwrap(), b.bang_k.as_ref().unwrap());
            assert_eq!((kb.so_phi, kb.so_psi), (PHI_BANG_DO.len(), SO_PSI));
            for (o, (x, y)) in ka.k.iter().zip(&kb.k).enumerate() {
                if (PHI_BANG_DO[o / SO_PSI] as f64) < lap.phi_tu_do {
                    assert_eq!(x.to_bits(), y.to_bits(), "ô {o} ngoài hàng khó bị đổi");
                } else {
                    assert!(y.abs() <= lap.tran_boi * ch.k_tran + 1e-9, "ô {o}: K {y} ngoài biên");
                }
            }
        }
        assert_eq!(them_theo_lap(&nv, &ch, &lap).unwrap().ghi_chu.len(), nvp.ghi_chu.len());
    }
    assert!(co_ghi > 0, "ca thử phải có ghi sửa khớp");
}
