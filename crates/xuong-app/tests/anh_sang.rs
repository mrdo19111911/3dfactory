//! Ánh sáng của khung nhìn theo gói đèn (`src/anh_sang.rs`, `src/goi/anh_sang.rs`): mở app = `deu` (chỉ môi trường,
//! không đèn, không bóng); `LenhXem::AnhSang(mã)` đổi đèn của cảnh (1 đèn: một đèn có bóng; 2 đèn: hai đèn, chỉ một có
//! bóng), dải Góc nhìn thấy mã đang dùng + danh sách tên, không vào hoàn tác, không đổi dự án. Phần số: độ rọi trung
//! bình trên cầu ≈ 1 ở mọi gói mặc định. Không cần GPU.
mod gd_7_chung;

use gd_7_chung::Khung;
use xuong_app::anh_sang::AnhSangCanh;
use xuong_app::goi::anh_sang::{doc, MAC_DINH};
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::den::{do_roi_moi_truong, kieu_moi};
use xuong_ve::kieu::Vec3;

#[test]
fn mo_app_la_deu_va_doi_che_do_doi_den() {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    let c = u.canh.canh();
    assert_eq!(u.xem.goc_nhin.anh_sang, "deu", "mở app = Đều");
    let ten: Vec<&str> = u.xem.goc_nhin.ds_anh_sang.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(ten, ["Đều", "1 đèn", "2 đèn"], "dải Góc nhìn có đủ ba gói");
    assert!(c.den.is_empty() && c.moi_truong > 0.0, "Đều: không đèn hướng nào, chỉ môi trường");
    assert!(kieu_moi(&c), "Đều vẫn đi đường vẽ mới");
    let du_an = u.du_an.clone();
    let buoc = u.lich_su.so_buoc_lui();
    for (ma, so_den) in [("mot_den", 1), ("hai_den", 2), ("deu", 0), ("hai_den", 2)] {
        u.xu_ly(&[Lenh::Xem(LenhXem::AnhSang(ma.into()))]);
        k.chay(&mut u);
        let c = u.canh.canh();
        assert_eq!(u.xem.goc_nhin.anh_sang, ma, "dải Góc nhìn thấy gói đang dùng");
        assert_eq!(c.den.len(), so_den, "{ma}");
        assert_eq!(c.den.iter().filter(|d| d.bong).count(), so_den.min(1), "{ma}: đúng một đèn có bóng (Đều: không)");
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

#[test]
fn danh_sach_4_ten_chon_goi_thu_tu() {
    let goc = std::env::temp_dir().join(format!("xuong_anh_sang_4_ten_{}", std::process::id()));
    let thu_muc = goc.join("anh_sang").join("toi");
    std::fs::create_dir_all(&thu_muc).unwrap();
    let nd = "ten = \"Tối\"\nthu_tu = 4\nmoi_truong = 0.5\n[[den]]\nhuong = [0.0, -1.0, 0.0]\ncuong_do = 2.0\nbong = true\n";
    std::fs::write(thu_muc.join("goi.toml"), nd).unwrap();
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    u.dat_goc_goi(Some(goc.clone()));
    let ten: Vec<&str> = u.xem.goc_nhin.ds_anh_sang.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(ten, ["Đều", "1 đèn", "2 đèn", "Tối"]);
    u.xu_ly(&[Lenh::Xem(LenhXem::AnhSang("toi".into()))]);
    assert_eq!(u.xem.goc_nhin.anh_sang, "toi");
    let a = &u.canh.anh_sang;
    assert_eq!((a.den.len(), a.moi_truong, a.den[0].cuong_do), (1, 0.5, 2.0));
    u.xu_ly(&[Lenh::Xem(LenhXem::AnhSang("khong_co".into()))]);
    assert_eq!(u.xem.goc_nhin.anh_sang, "toi", "mã không có trong kho → bỏ qua");
    std::fs::remove_dir_all(&goc).ok(); // thư mục tạm do chính test tạo
}

fn sang(e: [f32; 3]) -> f64 {
    0.2126 * e[0] as f64 + 0.7152 * e[1] as f64 + 0.0722 * e[2] as f64
}

/// Độ rọi (độ sáng) theo pháp tuyến đơn vị `n` của một gói, không tính bóng đổ.
fn do_roi(a: &AnhSangCanh, n: Vec3) -> f64 {
    let den: f64 = a.den.iter().map(|d| d.cuong_do as f64 * n.dot(-d.huong.normalize()).max(0.0) as f64).sum();
    a.moi_truong as f64 * sang(do_roi_moi_truong(n)) + den
}

#[test]
fn moi_che_do_trung_binh_1_va_ti_le_khuat_sang() {
    let n = 20000;
    for (ma, nd) in MAC_DINH {
        let a = AnhSangCanh::tu_goi(&doc(ma, nd).unwrap());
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
        let ma_ = ti_le(Vec3::new(0.6, 0.0, 0.8), Vec3::new(-0.6, 0.0, 0.8));
        println!("{ma}: độ rọi trung bình trên cầu {tb:.3}; khuất/sáng (ước tính, không bóng) eo {eo:.3}, má {ma_:.3}");
        assert!((tb - 1.0).abs() < 0.12, "{ma}: trung bình {tb}");
        assert!(eo > 0.4 && ma_ > 0.5, "{ma}: phía khuất quá tối");
    }
}
