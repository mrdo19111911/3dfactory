//! DA-2.10 vòng 6 — XƯƠNG KẼ NGÓN (`ngon::ke`, `ngon::them_ke_vao`) trên dữ liệu giả `ngon::ke_gia` (3 chuỗi, tấm
//! da kẽ). Kiểm: tắt = y nguyên (kể cả `KHUYEN_DUNG`/`GOC_GON` trùng từng bit vì `ke = 0`); chọn kẽ theo CẤU TRÚC (kẽ
//! rộng trước, đổi tên vẫn vậy); da hợp lệ (Σw = 1, số xương/đỉnh không tăng, hàng ngoài kẽ y nguyên); nghỉ = nghỉ;
//! hai chuỗi cùng xoay → trùng LBS cũ; hai chuỗi xoay ngược → kẽ quay slerp, da kẽ không co như LBS.
//! Chạy: `cargo test -p xuong-phu --test ngon_ke`.

use glam::{DQuat, DVec3, Quat};
use xuong_kieu::kieu::{lbs, BoKhung, NhanVat, TuThe, Vec3};
use xuong_phu::chuoi::{ba_loai, mac_dinh, them_chuoi, tinh_khung};
use xuong_phu::gia::ban_tay_gia;
use xuong_phu::kieu::GhiPhu;
use xuong_phu::ngon::ke::{tron_cung, tron_kep, Cung, KHOA_KE};
use xuong_phu::ngon::ke_gia::tay_ke_gia;
use xuong_phu::ngon::{them_vao, CauHinhNgon};
use xuong_phu::xoan_tinh::nghi_mot;

fn ke(nv: &NhanVat, so: usize) -> NhanVat {
    xuong_phu::ngon::them_ke_vao(nv, [so, 1], 1.0, 6).unwrap()
}

/// Tư thế nghỉ đủ xương; xoay đốt 1 của chuỗi k quanh X (gập) góc `goc[k]` (độ).
fn tu_the(nv: &NhanVat, goc: [f32; 3]) -> TuThe {
    let kh = &nv.khung;
    let mut tt = TuThe { cuc_bo: (0..kh.so_xuong()).map(|b| nghi_mot(kh, b)).collect(), ..Default::default() };
    for (k, g) in goc.iter().enumerate() {
        let i = kh.vi_tri(&format!("n{k}1")).unwrap();
        tt.cuc_bo[i].r = Quat::from_rotation_x(g.to_radians()) * tt.cuc_bo[i].r;
    }
    tt
}

/// Lưới sau LBS (xương phụ tính qua `chuoi::tinh_khung`, đúng đường app gọi).
fn bien_dang(nv: &NhanVat, goc: [f32; 3]) -> Vec<Vec3> {
    let mut tt = tu_the(nv, goc);
    tinh_khung(nv, &mac_dinh(), &mut tt).unwrap();
    let mut ra = Vec::new();
    lbs(nv, &tt, &mut ra);
    ra
}

fn ghi_ke(nv: &NhanVat) -> Vec<GhiPhu> {
    GhiPhu::doc_tu(nv).unwrap().into_iter().filter(|g| g.bo_sung.contains_key(KHOA_KE)).collect()
}

#[test]
fn tat_la_y_nguyen() {
    let nv = tay_ke_gia();
    assert_eq!(ke(&nv, 0), nv);
    for ch in [CauHinhNgon::KHUYEN_DUNG, CauHinhNgon::GOC_GON, CauHinhNgon::VONG_1] {
        assert_eq!(ch.ke, 0, "cấu hình cũ phải tắt kẽ");
    }
    let co = them_chuoi(&ban_tay_gia(true), &ba_loai()).unwrap();
    let k = CauHinhNgon::KHUYEN_DUNG;
    assert_eq!(them_vao(&co, &CauHinhNgon { ke_tron: 0.7, ..k }).unwrap(), them_vao(&co, &k).unwrap());
    // Bàn tay giả cũ: mỗi ngón một ống riêng ⇒ không có da kẽ ⇒ bật kẽ cũng y nguyên.
    assert_eq!(them_vao(&co, &CauHinhNgon { ke: 4, ke_tron: 1.0, ..k }).unwrap(), them_vao(&co, &k).unwrap());
}

#[test]
fn chon_ke_theo_cau_truc() {
    let nv = tay_ke_gia();
    let mot = ghi_ke(&ke(&nv, 1));
    assert_eq!(mot.len(), 1, "1 kẽ");
    let (a, b) = (mot[0].duoi.clone().unwrap(), mot[0].bo_sung[KHOA_KE].clone());
    assert!(a.starts_with("n0") && b.starts_with("n1"), "kẽ rộng nhất trước: {a} {b}");
    assert_eq!(mot[0].tren, "b");
    assert_eq!(ghi_ke(&ke(&nv, 4)).len(), 2, "chỉ hai cặp kề có da chung");
    // Đổi tên mọi xương: cùng cặp chỉ số.
    let mut x = nv.khung.xuong.clone();
    x.iter_mut().enumerate().for_each(|(i, b)| b.ten = format!("q{i}"));
    let nv2 = NhanVat { khung: BoKhung::moi(x, Vec::new()).unwrap(), ..nv.clone() };
    let g2 = ghi_ke(&ke(&nv2, 1));
    let id = |k: &BoKhung, s: &str| k.vi_tri(s).unwrap();
    assert_eq!(id(&nv2.khung, g2[0].duoi.as_deref().unwrap()), id(&nv.khung, &a));
    assert_eq!(id(&nv2.khung, &g2[0].bo_sung[KHOA_KE]), id(&nv.khung, &b));
}

#[test]
fn da_hop_le() {
    let nv = tay_ke_gia();
    let ra = ke(&nv, 4);
    assert_eq!(ra.dinh, nv.dinh);
    assert_eq!(ra.khung.so_xuong(), nv.khung.so_xuong() + 2);
    let (d0, d1) = (nv.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
    let mut doi = 0;
    for v in 0..nv.dinh.len() {
        let (h0, h1) = (d0.hang(v), d1.hang(v));
        assert!(h1.0.len() <= h0.0.len(), "đỉnh {v}: số xương tăng");
        assert!((h1.1.iter().sum::<f32>() - 1.0).abs() < 1e-5, "đỉnh {v}: Σw");
        let co_ke = h1.0.iter().any(|&c| c as usize >= nv.khung.so_xuong());
        if co_ke { doi += 1 } else { assert_eq!(h0, h1, "đỉnh {v}: ngoài kẽ phải y nguyên") }
    }
    assert!(doi > 10, "có đỉnh kẽ: {doi}");
    let lan2 = xuong_phu::ngon::them_ke_vao(&ra, [4, 1], 1.0, 6);
    assert!(matches!(lan2, Err(xuong_phu::kieu::LoiPhu::DaCoXuongPhu(_))), "thêm lần hai: {lan2:?}");
}

#[test]
fn nghi_va_cung_xoay() {
    let nv = tay_ke_gia();
    let ra = ke(&nv, 4);
    let sai = |a: &[Vec3], b: &[Vec3]| a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0f32, f32::max);
    assert!(sai(&bien_dang(&ra, [0.0; 3]), &nv.dinh) < 1e-6, "nghỉ = nghỉ");
    // Hai chuỗi cùng một phép xoay (khác tâm): trộn cứng = trộn tuyến tính ⇒ trùng LBS không kẽ.
    let g = [35.0; 3];
    assert!(sai(&bien_dang(&ra, g), &bien_dang(&nv, g)) < 1e-5);
}

/// Tỉ lệ dài cạnh tư thế / nghỉ nhỏ nhất trên mọi cạnh tam giác (da co).
fn canh_min(nv: &NhanVat, p: &[Vec3]) -> f32 {
    let d = |q: &[Vec3], a: u32, b: u32| q[a as usize].distance(q[b as usize]);
    nv.tam.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])])
        .map(|(a, b)| d(p, a, b) / d(&nv.dinh, a, b)).fold(f32::INFINITY, f32::min)
}

#[test]
fn xoay_nguoc_ke_cung() {
    // slerp quanh tâm p: hai xoay ±0,7 ⇒ 0; p tới trung điểm hai ảnh.
    let a = Cung { q: DQuat::from_rotation_z(0.7), t: DVec3::X * 0.01 };
    let b = Cung { q: DQuat::from_rotation_z(-0.7), t: DVec3::ZERO };
    let p = DVec3::new(0.0, 0.1, 0.0);
    let m = tron_cung(&a, &b, 0.5, p);
    assert!(m.q.angle_between(DQuat::IDENTITY) < 1e-9 && (m.ap(p) - (a.ap(p) + b.ap(p)) * 0.5).length() < 1e-12);
    // Phép trộn (DQB, `tron_kep`): hai xoay ±40° quanh cùng trục Z qua gốc ⇒ trung gian 0°; tịnh tiến thuần ⇒ trung bình; bằng nhau
    // ⇒ chính nó; t = 0 / 1 ⇒ a / b.
    let a = Cung { q: DQuat::from_rotation_z(0.7), t: DVec3::ZERO };
    let b = Cung { q: DQuat::from_rotation_z(-0.7), t: DVec3::ZERO };
    let m = tron_kep(&a, &b, 0.5);
    assert!(m.q.angle_between(DQuat::IDENTITY) < 1e-9 && m.t.length() < 1e-12);
    let (u, w) = (Cung { q: DQuat::IDENTITY, t: DVec3::X }, Cung { q: DQuat::IDENTITY, t: DVec3::Y });
    assert!((tron_kep(&u, &w, 0.5).t - DVec3::new(0.5, 0.5, 0.0)).length() < 1e-12);
    let c = Cung { q: DQuat::from_rotation_x(1.1), t: DVec3::new(0.1, -0.2, 0.3) };
    let p = DVec3::new(0.3, 0.1, -0.2);
    assert!((tron_kep(&c, &c, 0.3).ap(p) - c.ap(p)).length() < 1e-12);
    assert!((tron_kep(&c, &a, 1.0).ap(p) - a.ap(p)).length() < 1e-12);
    // Trên lưới giả: chuỗi 0 gập 90°, chuỗi 1 thẳng. Đỉnh dính TRỌN xương kẽ (a = b ở kẽ) đi theo một phép cứng:
    // khoảng cách đôi một giữ nguyên (LBS thì co theo dây cung). Cạnh co nhỏ nhất chỉ in để so (tâm kẽ cố định nên
    // xa tâm phép trộn cứng lệch trộn tuyến tính).
    let nv = tay_ke_gia();
    let ra = ke(&nv, 4);
    let g = [90.0, 0.0, 0.0];
    let (p0, p1) = (bien_dang(&nv, g), bien_dang(&ra, g));
    println!("cạnh min/nghỉ: LBS {:.3} → kẽ {:.3}", canh_min(&nv, &p0), canh_min(&ra, &p1));
    let d = ra.da.as_ref().unwrap();
    let ke0 = nv.khung.so_xuong() as u32; // xương kẽ đầu tiên (kẽ rộng nhất)
    let tron: Vec<usize> = (0..ra.dinh.len()).filter(|&v| {
        let (x, w) = d.hang(v);
        x.iter().zip(w).any(|(&c, &w)| c == ke0 && w > 0.999)
    }).collect();
    assert!(tron.len() >= 3, "đỉnh trọn kẽ: {}", tron.len());
    let lech = |p: &[Vec3]| tron.iter().flat_map(|&a| tron.iter().map(move |&b| (a, b)))
        .map(|(a, b)| (p[a].distance(p[b]) - ra.dinh[a].distance(ra.dinh[b])).abs()).fold(0.0f32, f32::max);
    println!("lệch khoảng cách đỉnh trọn kẽ: LBS {:.2e} → kẽ {:.2e}", lech(&p0), lech(&p1));
    assert!(lech(&p1) < 1e-5 && lech(&p0) > 1e-3);
}

#[test]
fn nhieu_nut() {
    let nv = tay_ke_gia();
    let ra = xuong_phu::ngon::them_ke_vao(&nv, [1, 3], 1.0, 6).unwrap();
    let g = ghi_ke(&ra);
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].ten.len(), 3);
    assert_eq!(g[0].he_so, vec![0.25, 0.5, 0.75]);
    let d = ra.da.as_ref().unwrap();
    for v in 0..nv.dinh.len() {
        assert!(d.hang(v).0.len() <= nv.da.as_ref().unwrap().hang(v).0.len() + 1, "đỉnh {v}: thêm > 1 xương");
        assert!((d.hang(v).1.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }
    let sai = |a: &[Vec3], b: &[Vec3]| a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0f32, f32::max);
    assert!(sai(&bien_dang(&ra, [0.0; 3]), &nv.dinh) < 1e-6, "nghỉ = nghỉ");
    assert!(sai(&bien_dang(&ra, [35.0; 3]), &bien_dang(&nv, [35.0; 3])) < 1e-5, "cùng xoay = LBS cũ");
}
