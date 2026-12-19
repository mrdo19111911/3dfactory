//! (4) Tư thế `vai_150` mới: công thức đòn của `xuong_don.rs` TỰ TÍNH (chép hằng số, không gọi code tác giả), tổng nâng 150°,
//! nâng đòn trong bảng giới hạn, gương, lật/xuyên ở gốc cổ (vùng đòn/cổ/ngực trên) so tư thế cũ và mức 2:1.

use crate::chung_cong::{antonia, lbs};
use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, do_mot_o, gan_tu_the};
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan::vai_nhip::{do_goc_vai, vai_nhip};
use xuong_do_da::tu_the_chuan::*;
use xuong_kieu::kieu::*;
use TenVrm as V;

/// `xuong_don.rs::mem` (độ): 0 khi x ≤ 0, x²/(2·30) khi x < 30, x − 15 sau đó.
fn mem(x: f64) -> f64 {
    let x = x.max(0.0);
    if x < 30.0 { x * x / 60.0 } else { x - 15.0 }
}

/// `xuong_don.rs::goc_don` (độ): 0,15 × phần nâng vượt 45° (so nghỉ), trần 35°.
pub fn don_cong_thuc(e: f64, e0: f64) -> f64 {
    (0.15 * (mem(e - 45.0) - mem(e0 - 45.0))).min(35.0)
}

/// `xuong_don.rs::goc_lan` (độ): tay quá 120°, tỉ lệ 0,17, trần 40° (KHÔNG áp trong tư thế cổng).
pub fn lan_cong_thuc(e: f64, e0: f64) -> f64 {
    (0.17 * (mem(e - 120.0) - mem(e0 - 120.0))).min(40.0)
}

pub fn nghi_do(k: &BoKhung, phai: bool) -> f64 {
    let (a, b) = (k.vrm_xuong(if phai { V::RightUpperArm } else { V::LeftUpperArm }).unwrap(), k.vrm_xuong(if phai { V::RightLowerArm } else { V::LeftLowerArm }).unwrap());
    (k.dau(b) - k.dau(a)).as_dvec3().angle_between(-DVec3::Y).to_degrees()
}

fn the_gioi_tt(k: &BoKhung, t: &TuTheChuan) -> Vec<Mat4> {
    let mut w = Vec::new();
    xuong_kieu::dong_hoc::the_gioi(k, &t.tu_the, &mut w);
    w
}

#[test]
fn vai_150_moi_dung_cong_thuc_xuong_don_gioi_han_va_guong() {
    let nv = antonia();
    let k = &nv.khung;
    let t = tu_the(k, "vai_150", CachVai::KhongChiaDon).unwrap();
    let w = the_gioi_tt(k, &t);
    let e0 = [nghi_do(k, false), nghi_do(k, true)];
    println!("DO vai150_E0 trai={:.4} phai={:.4}", e0[0], e0[1]);
    assert!((e0[0] - e0[1]).abs() < 0.01, "nghỉ hai bên lệch: gương dùng cùng D");
    let d = don_cong_thuc(150.0, e0[0]);
    println!("DO vai150_D_cong_thuc={d:.4} goc_lan_khong_ap={:.3}", lan_cong_thuc(150.0, e0[0]));
    assert!((d - 13.5).abs() < 0.05, "D tự tính {d}");
    for phai in [false, true] {
        let ten = |x: V| if phai { x.doi_ben() } else { x };
        let (dn, ct, cg) = (k.vrm_xuong(ten(V::LeftShoulder)).unwrap(), k.vrm_xuong(ten(V::LeftUpperArm)).unwrap(), k.vrm_xuong(ten(V::LeftLowerArm)).unwrap());
        // tổng nâng thế giới của cánh tay
        let nang = (w[cg].w_axis - w[ct].w_axis).truncate().as_dvec3().angle_between(-DVec3::Y).to_degrees();
        // nâng đòn: góc xoay thế giới của Shoulder so với nghỉ (quanh trục hướng cánh tay × lên)
        let r = |i: usize| DQuat::from_mat3(&DMat3::from_mat4(w[i].as_dmat4() * k.xuong[i].nghi.as_dmat4().inverse())).normalize();
        let (qd, qt) = (r(dn), r(ct));
        let (don, tay) = (2.0 * qd.w.abs().acos().to_degrees(), 2.0 * qt.w.abs().acos().to_degrees());
        let huong = (k.dau(cg) - k.dau(ct)).as_dvec3().normalize();
        let truc = huong.cross(DVec3::Y).normalize();
        let song_song = |q: DQuat| { let a = DVec3::new(q.x, q.y, q.z).normalize(); a.dot(truc).abs() };
        let g = do_goc_vai(k, &t, phai).unwrap();
        println!("DO vai150_{}: nâng {nang:.4}° đòn {don:.4}° tay-thế-giới {tay:.4}° | bảng đòn {:+.3?} tay {:+.3?} vượt {:.4}", if phai { "phai" } else { "trai" }, g.don, g.tay, g.vuot_do(phai));
        // so với phép xoay đòn THẬT của `xuong_don.rs`: trục = normalize(hướng đòn × LEN) (vuông góc đòn), góc D
        let h_don = (k.dau(ct) - k.dau(dn)).as_dvec3().normalize();
        let q_app = DQuat::from_axis_angle(h_don.cross(DVec3::Y).normalize(), d.to_radians());
        let lech_app = 2.0 * (qd * q_app.inverse()).w.abs().min(1.0).acos().to_degrees();
        println!("DO vai150_don_lech_phep_xoay_xuong_don={lech_app:.3}° (trục cổng = hướng cánh tay × LEN; trục app = hướng đòn × LEN)");
        assert!((nang - 150.0).abs() < 0.01, "tổng nâng {nang}");
        // lượt 3: đòn có thêm lăn ra sau goc_lan (2,55°) ⇒ độ lớn xoay trong [D, D + lăn]; kiểm chính xác ở kiem_doi_cong3
        assert!(don >= d - 0.01 && don <= d + lan_cong_thuc(150.0, e0[0]) + 0.01, "đòn {don} ngoài [D, D+lăn] {d}");
        assert!((tay - (150.0 - e0[0])).abs() < 0.05, "tay thế giới {tay}");
        let _ = song_song(qd);
        assert!(g.vuot_do(phai) < 1e-6, "vượt bảng giới hạn {}", g.vuot_do(phai));
        assert!(g.don[1] > -10.0 && g.don[1] < 40.0, "gập (nâng) đòn ngoài bảng −10…40: {}", g.don[1]);
    }
    // gương: vị trí khớp phải = đối xứng x của trái (nghỉ đã đối xứng)
    for (a, b) in [(V::LeftShoulder, V::RightShoulder), (V::LeftUpperArm, V::RightUpperArm), (V::LeftLowerArm, V::RightLowerArm), (V::LeftHand, V::RightHand)] {
        let (p, q) = (w[k.vrm_xuong(a).unwrap()].w_axis.truncate(), w[k.vrm_xuong(b).unwrap()].w_axis.truncate());
        let l = (p - Vec3::new(-q.x, q.y, q.z)).length();
        assert!(l < 1e-4, "{a:?} lệch gương {l} m"); // nghỉ hai bên lệch ~0,004° ⇒ ≤ 2,3e-5 m
    }
    // cũ: đòn không quay; 2:1: đòn 37,7° (đã bị kiểm độc lập bác)
    let cu = voi_vai_150_cu(|| tu_the(k, "vai_150", CachVai::KhongChiaDon).unwrap());
    let dn = k.vrm_xuong(V::LeftShoulder).unwrap();
    assert_eq!(cu.xoay[dn], Quat::IDENTITY, "vai_150_cu: đòn không quay");
    let hai_mot = vai_nhip(k, 150.0).unwrap();
    let gm = do_goc_vai(k, &hai_mot, false).unwrap();
    println!("DO vai150_2_1_don={:.3}° (so luật xuong_don {d:.3}°)", gm.don[1]);
}

/// Đo một ô quanh xương `vung` ở tư thế `tt` trên nhân vật đã cắt k, LBS + xương phụ mặc định.
pub fn do_vung(nvk: &NhanVat, tt: &TuTheChuan, vung: &VungKhop) -> ChiSo {
    let gan = lbs(nvk);
    let (dinh, tg, mtd) = gan_tu_the(nvk, gan.as_ref(), &xuong_phu::chuoi::mac_dinh(), tt).unwrap();
    do_mot_o(nvk, &chuan_bi_vung(nvk, vung), &mtd, &tg, &dinh)
}

/// Lật/xuyên/nếp/giãn/bẹp ở gốc cổ (vùng đòn trái/phải, cổ, ngực trên) và ô cánh tay: mới vs cũ vs 2:1. KHÔNG nới: mới phải
/// không tệ hơn cũ về lật + xuyên ở vùng đòn/cổ, và (đo thực) = 0.
#[test]
fn vai_150_moi_goc_co_khong_lat_xuyen() {
    let nv = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    let nvk = cat_nhan_vat(&nv, 6);
    let k = &nvk.khung;
    let moi = tu_the(k, "vai_150", CachVai::KhongChiaDon).unwrap();
    let cu = voi_vai_150_cu(|| tu_the(k, "vai_150", CachVai::KhongChiaDon).unwrap());
    let hai_mot = vai_nhip(k, 150.0).unwrap();
    let mut tong = [0u32; 3];
    for (vrm, ten) in [(V::LeftShoulder, "đòn T"), (V::RightShoulder, "đòn P"), (V::Neck, "cổ"), (V::UpperChest, "ngực trên"), (V::LeftUpperArm, "cánh tay T")] {
        let v = VungKhop::tu_vrm(k, vrm).unwrap();
        for (i, (nhan, t)) in [("mới", &moi), ("cũ", &cu), ("2:1", &hai_mot)].into_iter().enumerate() {
            let c = do_vung(&nvk, t, &v);
            println!("DO goc_co {ten:<11} {nhan:<4} lật {:>3} xuyên {:>3} nếp {:>3} giãn2 {:>3} bẹp {:>3} V {:.3} r {:.3} cmax {:.2} lồi {:+.2} lõm {:+.2}", c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05, c.v_v0, c.r_r0, c.canh_max, c.loi_mm, c.lom_mm);
            if i == 0 && vrm != V::LeftUpperArm {
                tong[0] += c.lat;
                tong[1] += c.xuyen_them;
            }
            if i == 2 && vrm != V::LeftUpperArm {
                tong[2] += c.lat + c.xuyen_them;
            }
        }
    }
    println!("DO goc_co_tong_moi lat={} xuyen={} | tong_2_1={}", tong[0], tong[1], tong[2]);
    assert_eq!((tong[0], tong[1]), (0, 0), "lật/xuyên ở gốc cổ phải bằng 0 ở tư thế mới");
}
