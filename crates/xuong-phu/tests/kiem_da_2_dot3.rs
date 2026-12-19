//! KIỂM ĐỘC LẬP đợt 3 của `xuong-phu`: DA-2.2 … DA-2.7 (agent kiểm, không phải tác giả). Bộ test trong `kiem_dot3/`;
//! file này giữ các điểm riêng: gương trái/phải, chỉ-lắc (tinh_khop đoán), `he_so` rỗng, tất định.
//! Chạy: `cargo test -p xuong-phu --test kiem_da_2_dot3 [--release] -- --nocapture --test-threads=2`.

mod kiem_dot3;

use kiem_dot3::chay::*;
use kiem_dot3::*;
use xuong_kieu::kieu::{tu_the_khung, BoKhung, Mat4, NhanVat, TuThe, Vec3, Xuong};
use xuong_phu::ban_le_tinh::tinh_sua;
use xuong_phu::can::{bang_tho, K_TRAN};
use xuong_phu::chuoi::{tao, tinh_ghi};
use xuong_phu::kieu::{nuong, GhiPhu, LuatPhu, XuongPhu};
use xuong_phu::luat::luat_xoan_mac_dinh;
use xuong_phu::xoan::Xoan;

/// Phản chiếu qua mặt x = 0: đỉnh, nghi' = S·M·S, đảo chiều tam giác (giữ pháp tuyến ngoài).
fn guong(nv: &NhanVat) -> NhanVat {
    let s = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
    let xuong = nv.khung.xuong.iter().map(|x| Xuong { nghi: s * x.nghi * s, ..x.clone() }).collect();
    NhanVat { dinh: nv.dinh.iter().map(|p| Vec3::new(-p.x, p.y, p.z)).collect(),
              tam: nv.tam.iter().map(|t| [t[0], t[2], t[1]]).collect(),
              khung: BoKhung::moi(xuong, nv.khung.ten_vrm.clone()).unwrap(), ..nv.clone() }
}

/// Gương: múi 0↔2 (hướng ±X của `duoi` đảo), mọi thứ khác giữ chỉ số.
fn doi_cot(kh: &BoKhung, j: u32) -> u32 {
    let j = j as usize;
    if kh.xuong[j].lop != xuong_kieu::kieu::LopXuong::Sua {
        return j as u32;
    }
    let dau = kh.xuong.iter().position(|x| x.lop == xuong_kieu::kieu::LopXuong::Sua).unwrap();
    let m = (j - dau) % 4;
    (j - m + [2, 1, 0, 3][m]) as u32
}

#[test]
fn guong_trai_phai_tren_du_lieu_gia() {
    for ca in ["phu_ong", "phu_vai", "phu_hang"] {
        let v0 = nv_goc(&mut G::mo(ca));
        let (a, b) = (chay_tu(&v0, None), chay_tu(&guong(&v0), None));
        assert_eq!(a.nf.khung.so_xuong(), b.nf.khung.so_xuong());
        let (ha, hb) = (hang_da(a.nf.da.as_ref().unwrap()), hang_da(b.nf.da.as_ref().unwrap()));
        let mut m = 0.0f64;
        for (x, y) in ha.iter().zip(&hb) {
            let map: std::collections::BTreeMap<u32, f64> = x.iter().map(|(k, w)| (doi_cot(&a.nf.khung, *k), *w)).collect();
            assert_eq!(map.keys().collect::<Vec<_>>(), y.keys().collect::<Vec<_>>(), "{ca}: tập xương");
            m = map.iter().fold(m, |m, (k, w)| m.max((w - y[k]).abs()));
        }
        // Bảng K chưa làm tròn: mỗi hàng φ < 180° là cùng tập giá trị (ψ → −ψ hoán vị lưới).
        let mut lk = 0.0f64;
        for (g1, g2) in a.g2.iter().chain(&a.g3).zip(b.g2.iter().chain(&b.g3)) {
            let nv1 = if g1.loai == "ban_le" { &a.n2 } else { &a.n3 };
            let nv2 = if g2.loai == "ban_le" { &b.n2 } else { &b.n3 };
            let (k1, k2) = (bang_tho(nv1, g1, K_TRAN).unwrap(), bang_tho(nv2, g2, K_TRAN).unwrap());
            for h in 0..6 {
                let (mut r1, mut r2) = (k1[h * 8..h * 8 + 8].to_vec(), k2[h * 8..h * 8 + 8].to_vec());
                r1.sort_by(f64::total_cmp);
                r2.sort_by(f64::total_cmp);
                lk = lk.max(lech(&r1, &r2));
            }
            assert!((g1.ban_kinh - g2.ban_kinh).abs() < 1e-6 && (g1.rong - g2.rong).abs() < 1e-6);
        }
        println!("KIEM guong {ca}: da lech={m:e}; bang K (hàng φ<180°, tập giá trị) lech={lk:e}");
        assert!(m <= 1e-6 && lk <= 1e-6, "{ca}");
    }
}

/// (d) `tinh_khop` đoán chỉ-lắc theo khung. Luật mặc định (xoắn UpperArm duoi=None) → đúng; luật xoắn tuỳ chỉnh
/// (UpperArm có duoi=Some) → Python/nướng KHÔNG chỉ-lắc, nhưng tinh_khop đoán có.
#[test]
fn d_tinh_khop_doan_chi_lac() {
    let v0 = nv_goc(&mut G::mo("phu_antonia"));
    let mut g = G::mo("phu_antonia");
    let ds: Vec<String> = ["vai_90", "vai_150", "van_than_45", "khuyu_90"].iter().map(|s| s.to_string()).collect();
    let mut cd = chuyen_dong(&mut g, "vao", &ds);
    // Thêm vặn 0,9 rad quanh Y của UpperArm hai bên (nếu không, vai chỉ lắc và lac(q) = q — không phân biệt được).
    for b in ["leftUpperArm", "rightUpperArm"] {
        let i = v0.khung.vrm(b).unwrap();
        for f in 0..cd.so_khung {
            let o = cd.o(f, i);
            cd.xoay[o] = cd.xoay[o] * xuong_kieu::kieu::Quat::from_rotation_y(0.9);
        }
    }
    let dsl: Vec<Box<dyn XuongPhu>> = ["xoan", "ban_le", "khop_cau"].iter().map(|l| tao(l).unwrap()).collect();
    for tuy_chinh in [false, true] {
        let mut luat = luat_xoan_mac_dinh(&v0.khung);
        if tuy_chinh {
            for l in luat.iter_mut() {
                let i = v0.khung.vi_tri(&l.tren).unwrap();
                let vrm = v0.khung.vrm_cua(i).unwrap().ten();
                if vrm.ends_with("UpperArm") {
                    let ben = if vrm.starts_with("left") { "leftLowerArm" } else { "rightLowerArm" };
                    *l = LuatPhu { duoi: Some(v0.khung.xuong[v0.khung.vrm(ben).unwrap()].ten.clone()), ..l.clone() };
                }
            }
        }
        let xo = Xoan::default();
        let (n1, g1) = xo.them(&v0, &luat).unwrap();
        let bl = tao("ban_le").unwrap();
        let (n2, g2) = bl.them(&n1, &bl.luat_mac_dinh(&n1.khung)).unwrap();
        let kc = tao("khop_cau").unwrap();
        let (mut nf, g3) = kc.them(&n2, &kc.luat_mac_dinh(&n2.khung)).unwrap();
        let ghi = [g1, g2, g3].concat();
        GhiPhu::them_vao(&ghi, &mut nf).unwrap();
        let ra = nuong(&nf, &cd);
        let (mut m, mut tt) = (0.0f64, TuThe::default());
        for f in 0..cd.so_khung {
            let mut mong = TuThe::default();
            tu_the_khung(&nf, &ra, f, &mut mong);
            tu_the_khung(&v0, &cd, f, &mut tt);
            tinh_ghi(&nf.khung, &ghi, &dsl, &mut tt).unwrap();
            for gi in ghi.iter().filter(|g| g.loai == "khop_cau") {
                for t in &gi.ten {
                    let j = nf.khung.vi_tri(t).unwrap();
                    m = m.max((tt.cuc_bo[j].r - mong.cuc_bo[j].r).length().min((tt.cuc_bo[j].r + mong.cuc_bo[j].r).length()) as f64);
                }
            }
        }
        println!("KIEM (d) luật xoắn {}: tinh_khop vs nướng — lệch quaternion múi khớp cầu = {m:e}", if tuy_chinh { "TUỲ CHỈNH (UpperArm duoi=Some)" } else { "mặc định" });
        if tuy_chinh { assert!(m > 1e-3, "kỳ vọng đoán sai nhưng lệch chỉ {m:e}"); } else { assert!(m <= 1e-5, "{m:e}"); }
    }
}

/// (e) `he_so` rỗng = ½ mỗi múi (như `luat.get("phan", [0.5]*n)` của Python): tinh_sua với he_so rỗng == he_so toàn ½.
#[test]
fn e_he_so_rong_la_nua() {
    let a = antonia();
    let mut g = G::mo("phu_antonia");
    let ds = g.ten_tu_the();
    let cd = chuyen_dong(&mut g, "ra", &ds);
    let nvp = NhanVat { khung: a.nf.khung.clone(), ..a.nf.clone() };
    let (mut m, mut so) = (0.0f64, 0);
    for f in [2usize, 4, 7, 15] {
        let mut tt0 = TuThe::default();
        tu_the_khung(&nvp, &cd, f, &mut tt0);
        for gi in a.g2.iter() {
            let (mut rong, mut nua) = (gi.clone(), gi.clone());
            (rong.he_so, nua.he_so) = (vec![], vec![0.5; gi.ten.len()]);
            let (mut t1, mut t2) = (tt0.clone(), tt0.clone());
            tinh_sua(&rong, &a.nf.khung, &mut t1, false).unwrap();
            tinh_sua(&nua, &a.nf.khung, &mut t2, false).unwrap();
            for t in &gi.ten {
                let j = a.nf.khung.vi_tri(t).unwrap();
                m = m.max((t1.cuc_bo[j].r - t2.cuc_bo[j].r).length() as f64);
                so += 1;
            }
        }
    }
    println!("KIEM (e) he_so rỗng vs ½: lệch xoay={m:e} trên {so} múi-khung");
    assert!(m == 0.0);
}

/// Tất định + k_toi_da (kèm kiểm tra `GhiPhu` qua ghi_chu không mất thông tin: nướng từ ghi_chu = nướng trực tiếp).
#[test]
fn tat_dinh_va_ghi_chu() {
    let a = antonia();
    let b = chay("phu_antonia");
    assert_eq!(hang_da(a.nf.da.as_ref().unwrap()), hang_da(b.nf.da.as_ref().unwrap()), "tất định: da");
    assert!(a.g1 == b.g1 && a.g2 == b.g2 && a.g3 == b.g3, "tất định: ghi");
    let doc = GhiPhu::doc_tu(&a.nf).unwrap();
    let goc: Vec<_> = a.g1.iter().chain(&a.g2).chain(&a.g3).cloned().collect();
    assert_eq!(doc, goc, "ghi_chu khứ hồi không mất số");
}
