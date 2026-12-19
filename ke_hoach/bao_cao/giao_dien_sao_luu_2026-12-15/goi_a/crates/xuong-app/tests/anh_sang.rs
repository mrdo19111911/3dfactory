//! Chế độ ánh sáng của khung nhìn (`src/anh_sang.rs`): mở app = Đều (chỉ môi trường, không đèn, không bóng);
//! `LenhXem::AnhSang` đổi đèn của cảnh (1 đèn: một đèn có bóng; 2 đèn: hai đèn, chỉ một có bóng), dải Góc nhìn thấy
//! chế độ đang dùng, không vào hoàn tác, không đổi dự án. Phần số: độ rọi trung bình trên cầu ≈ 1 ở mọi chế độ.
//! Không cần GPU.
mod gd_7_chung;

use gd_7_chung::Khung;
use xuong_app::anh_sang::AnhSangCanh;
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::CheDoAnhSang;
use xuong_ve::den::{do_roi_moi_truong, kieu_moi};
use xuong_ve::kieu::Vec3;

#[test]
fn mo_app_la_deu_va_doi_che_do_doi_den() {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    let c = u.canh.canh();
    assert_eq!(u.xem.goc_nhin.anh_sang, CheDoAnhSang::Deu, "mở app = Đều");
    assert!(c.den.is_empty() && c.moi_truong > 0.0, "Đều: không đèn hướng nào, chỉ môi trường");
    assert!(kieu_moi(&c), "Đều vẫn đi đường vẽ mới");
    let du_an = u.du_an.clone();
    let buoc = u.lich_su.so_buoc_lui();
    for (che_do, so_den) in [(CheDoAnhSang::MotDen, 1), (CheDoAnhSang::HaiDen, 2), (CheDoAnhSang::Deu, 0), (CheDoAnhSang::HaiDen, 2)] {
        u.xu_ly(&[Lenh::Xem(LenhXem::AnhSang(che_do))]);
        k.chay(&mut u);
        let c = u.canh.canh();
        assert_eq!(u.xem.goc_nhin.anh_sang, che_do, "dải Góc nhìn thấy chế độ đang dùng");
        assert_eq!(c.den.len(), so_den, "{che_do:?}");
        assert_eq!(c.den.iter().filter(|d| d.bong).count(), so_den.min(1), "{che_do:?}: đúng một đèn có bóng (Đều: không)");
        assert!(c.moi_truong > 0.0 && kieu_moi(&c));
        if so_den == 2 {
            let (chinh, phu) = (-c.den[0].huong, -c.den[1].huong);
            assert!(c.den[0].bong && chinh.x > 0.0 && phu.x < 0.0 && phu.z > 0.0, "đèn phụ phía đối diện, phía trước");
            assert!(c.den[1].cuong_do < c.den[0].cuong_do, "đèn phụ yếu hơn");
        }
    }
    assert_eq!(u.lich_su.so_buoc_lui(), buoc, "không vào hoàn tác");
    assert_eq!(u.du_an, du_an, "không đổi dự án");
}

fn sang(e: [f32; 3]) -> f64 {
    0.2126 * e[0] as f64 + 0.7152 * e[1] as f64 + 0.0722 * e[2] as f64
}

/// Độ rọi (độ sáng) theo pháp tuyến đơn vị `n` của một chế độ, không tính bóng đổ.
fn do_roi(a: &AnhSangCanh, n: Vec3) -> f64 {
    let den: f64 = a.den.iter().map(|d| d.cuong_do as f64 * n.dot(-d.huong.normalize()).max(0.0) as f64).sum();
    a.moi_truong as f64 * sang(do_roi_moi_truong(n)) + den
}

#[test]
fn moi_che_do_trung_binh_1_va_ti_le_khuat_sang() {
    let n = 20000;
    for che_do in CheDoAnhSang::TAT_CA {
        let a = AnhSangCanh::moi(che_do);
        let tb = (0..n)
            .map(|i| {
                let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
                let r = (1.0 - y * y).sqrt();
                let g = i as f32 * 2.399_963;
                do_roi(&a, Vec3::new(r * g.cos(), y, r * g.sin()))
            })
            .sum::<f64>()
            / n as f64;
        let ti_le = |s: Vec3, k: Vec3| do_roi(&a, k.normalize()) / do_roi(&a, s.normalize());
        let eo = ti_le(Vec3::new(0.9, 0.0, 0.4), Vec3::new(-0.9, 0.0, 0.4));
        let ma = ti_le(Vec3::new(0.6, 0.0, 0.8), Vec3::new(-0.6, 0.0, 0.8));
        println!("{che_do:?}: độ rọi trung bình trên cầu {tb:.3}; khuất/sáng (ước tính, không bóng) eo {eo:.3}, má {ma:.3}");
        assert!((tb - 1.0).abs() < 0.12, "{che_do:?}: trung bình {tb}");
        assert!(eo > 0.4 && ma > 0.5, "{che_do:?}: phía khuất quá tối");
    }
}
