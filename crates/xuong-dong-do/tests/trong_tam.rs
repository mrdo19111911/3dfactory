//! Test DONG-7.4: trọng tâm theo bảng tỉ lệ khối đoạn (de Leva 1996, nữ).

use xuong_dong::gia::khung_gia;
use xuong_dong_do::kieu::*;
use xuong_dong_do::trong_tam::*;

fn nghi(k: &BoKhung) -> ChuyenDong {
    ChuyenDong::nghi(k, 1, 30.0, "nghi")
}

fn dau(k: &BoKhung, t: TenVrm) -> V3 {
    sang_d(k.dau(k.vrm_xuong(t).unwrap()))
}

#[test]
fn tong_ti_le_bang_mot_va_doi_xung() {
    let tong: f64 = ti_le_chuan().iter().map(|x| x.1).sum();
    assert!((tong - 1.0).abs() < 1e-12, "tổng {tong}");
    for &(t, m, v) in TI_LE_KHOI {
        let doi = TI_LE_KHOI.iter().find(|x| x.0 == t.doi_ben()).expect("thiếu bên kia");
        assert!(m == doi.1 && v == doi.2, "{} lệch trái/phải", t.ten());
        assert!(m > 0.0 && (0.0..=1.0).contains(&v));
    }
    let k = khung_gia(0, true, &[]);
    let ds = khoi_doan(&bang_nghi(&k));
    assert_eq!(ds.len(), 16);
    assert!((ds.iter().map(|x| x.1).sum::<f64>() - 1.0).abs() < 1e-12);
}

#[test]
fn khung_doi_xung_nghi_x_bang_0() {
    for hat in 0..4 {
        for co_ngon in [false, true] {
            let k = khung_gia(hat, co_ngon, &[]);
            let c = trong_tam_nghi(&k);
            println!("hat {hat} ngon {co_ngon}: x = {:e}", c.x);
            assert!(c.x.abs() < 1e-9, "x = {}", c.x);
            let c2 = trong_tam(&k, &nghi(&k), 0);
            assert!((c2 - c).length() < 1e-9, "FK nghỉ lệch {}", (c2 - c).length());
        }
    }
    // Dữ liệu f64 đối xứng TUYỆT ĐỐI: chép nửa trái sang phải bằng phản chiếu, xương giữa x = 0.
    let mut b = bang_nghi(&khung_gia(1, true, &[]));
    let lat = |p: V3| V3::new(-p.x, p.y, p.z);
    for t in TenVrm::TAT_CA {
        match t.ben() {
            Some(Ben::Trai) => b[t.doi_ben().chi_so()] = b[t.chi_so()].map(|(a, d)| (lat(a), lat(d))),
            None => b[t.chi_so()] = b[t.chi_so()].map(|(a, d)| (V3::new(0.0, a.y, a.z), V3::new(0.0, d.y, d.z))),
            _ => {}
        }
    }
    let x = trong_tam_dau_duoi(&b).x;
    println!("f64 đối xứng tuyệt đối: x = {x:e}");
    assert!(x.abs() < 1e-12);
}

#[test]
fn bo_xuong_tuy_chon_dich_it() {
    use TenVrm::*;
    let goc = trong_tam_nghi(&khung_gia(0, true, &[]));
    let bo = [LeftToes, RightToes, LeftShoulder, RightShoulder, Neck, UpperChest];
    for (ten, ds) in [("ngon", &[][..]), ("ngon+tuy_chon", &bo[..])] {
        let k = khung_gia(0, false, ds);
        let b = bang_nghi(&k);
        let tong: f64 = khoi_doan(&b).iter().map(|x| x.1).sum();
        assert!((tong - 1.0).abs() < 1e-12);
        let d = (trong_tam_dau_duoi(&b) - goc).length();
        println!("bỏ {ten}: dịch {:.3} mm", d * 1000.0);
        assert!(d <= 0.02, "dịch {d}");
    }
}

#[test]
fn trong_tam_dung_hop_ly_giai_phau() {
    let k = khung_gia(0, true, &[]);
    let b = bang_nghi(&k);
    let cao = b[TenVrm::Head.chi_so()].unwrap().1.y;
    let ti = trong_tam_dau_duoi(&b).y / cao;
    println!("trọng tâm ở {:.2}% chiều cao {cao:.3} m", ti * 100.0);
    assert!((0.53..=0.58).contains(&ti), "{ti}");
}

#[test]
fn ca_giai_tich_hai_doan() {
    let (a, b) = (V3::new(0.0, 0.0, 0.0), V3::new(0.0, 2.0, 0.0));
    let (c, d) = (V3::new(1.0, 0.0, 0.0), V3::new(3.0, 0.0, 4.0));
    let c1 = tam_doan(a, b, 0.25); // (0, 0.5, 0)
    let c2 = tam_doan(c, d, 0.5); // (2, 0, 2)
    let ra = trong_tam_khoi(&[(1.0, c1), (3.0, c2)]);
    let dung = V3::new(6.0 / 4.0, 0.5 / 4.0, 6.0 / 4.0);
    assert!((ra - dung).length() < 1e-12, "{ra:?}");
    assert_eq!(trong_tam_khoi(&[]), V3::ZERO);
}

#[test]
fn doi_ca_nguoi_doi_trong_tam() {
    let k = khung_gia(2, true, &[]);
    let mut cd = nghi(&k);
    let goc = trong_tam(&k, &cd, 0);
    let v = glam::Vec3::new(0.3, 0.1, -0.2);
    let o = cd.o(0, 0);
    cd.tinh_tien[o] = v;
    let sai = (trong_tam(&k, &cd, 0) - goc - sang_d(v)).length();
    println!("dời cả người: sai {sai:e} m");
    assert!(sai < 1e-12);
}

#[test]
fn gio_tay_trai_sang_ngang() {
    let k = khung_gia(3, true, &[]);
    let mut cd = nghi(&k);
    let goc = trong_tam(&k, &cd, 0);
    // Cánh tay giả nghiêng 40° khỏi phương thẳng đứng: xoay +50° quanh TRUOC ⇒ duỗi ngang về +x (bên trái).
    let q = Q::from_axis_angle(TRUOC, 50f64.to_radians());
    xoay_the_gioi(&k, &mut cd, 0, k.vrm_xuong(TenVrm::LeftUpperArm).unwrap(), q);
    let moi = trong_tam(&k, &cd, 0);
    // Công thức tay: mỗi đoạn tay quay cứng quanh vai s: Δ = Σ m_i·(R(c_i − s) − (c_i − s)) / Σ m.
    let (s, e, w, mcp) = (
        dau(&k, TenVrm::LeftUpperArm),
        dau(&k, TenVrm::LeftLowerArm),
        dau(&k, TenVrm::LeftHand),
        dau(&k, TenVrm::LeftMiddleProximal),
    );
    let doan = [(0.0255, s + (e - s) * 0.5754), (0.0138, e + (w - e) * 0.4559), (0.0056, w + (mcp - w) * 0.7474)];
    let r = glam::DMat3::from_quat(q);
    let delta = doan.iter().fold(V3::ZERO, |acc, &(m, c)| acc + (r * (c - s) - (c - s)) * m) / 0.9999;
    let sai = ((moi - goc) - delta).length();
    println!("giơ tay: Δ = {:?} (tay tính {:?}), sai {sai:e} m", moi - goc, delta);
    assert!(delta.x > 0.0 && (moi - goc).x > 0.0);
    assert!(sai < 1e-6, "sai {sai}");
}
