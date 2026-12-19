//! (4) Cổ ngửa `DE_XUAT_CO`: phá thử ngoài mẫu — tư thế cổ/đầu tự dựng (ngửa 20/60, cúi 60, xoay ±70, nghiêng ±40, ngửa+xoay) × 3 dáng người,
//! mặc định vs + `DE_XUAT_CO`: V, r, lật, xuyên, bẹp, cạnh, lồi/lõm của ô neck/head.
use crate::chung_cong::lbs;
use crate::dang::{nap, CUC_TRI_1, CUC_TRI_2, MAC_DINH};
use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, do_mot_o_voi, gan_tu_the};
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan::{bo_17, TuTheChuan};
use xuong_kieu::kieu::*;

/// Tư thế cổ: mỗi phép (trục thế giới, góc độ) chia đều cho neck và head, như `Dung::chuoi`; phép sau nhân bên trái.
fn tu_the_co(nvk: &NhanVat, goc: &TuTheChuan, ops: &[(Vec3, f32)]) -> TuTheChuan {
    let mut t = goc.clone();
    for ten in ["neck", "head"] {
        let b = nvk.khung.vrm(ten).expect("neck/head");
        let r0 = Quat::from_mat4(&nvk.khung.xuong[b].nghi).normalize();
        let g = (t.tu_the.cuc_bo[b].r * goc.xoay[b].inverse()).normalize();
        let mut q = Quat::IDENTITY;
        for &(a, deg) in ops {
            q = (Quat::from_axis_angle(r0.inverse() * a.normalize(), (deg / 2.0).to_radians()) * q).normalize();
        }
        t.xoay[b] = q;
        t.tu_the.cuc_bo[b].r = (g * q).normalize();
    }
    t
}

fn do_co(nvk: &NhanVat, t: &TuTheChuan) -> Vec<(String, ChiSo)> {
    let g = lbs(nvk);
    let (d, tg, m) = gan_tu_the(nvk, g.as_ref(), &xuong_phu::chuoi::mac_dinh(), t).expect("gắn");
    t.vung.iter().map(|v| (nvk.khung.vrm_cua(v.xuong).map(|x| x.ten()).unwrap_or("?").to_string(), do_mot_o_voi(nvk, &chuan_bi_vung(nvk, v), &m, &tg, &d, false))).collect()
}

const POSES: [(&str, [(Vec3, f32); 2]); 11] = [
    ("ngửa 20", [(Vec3::X, -20.0), (Vec3::ZERO, 0.0)]),
    ("ngửa 40 (chuẩn)", [(Vec3::X, -40.0), (Vec3::ZERO, 0.0)]),
    ("ngửa 60", [(Vec3::X, -60.0), (Vec3::ZERO, 0.0)]),
    ("cúi 60", [(Vec3::X, 60.0), (Vec3::ZERO, 0.0)]),
    ("xoay +70", [(Vec3::Y, 70.0), (Vec3::ZERO, 0.0)]),
    ("xoay −70", [(Vec3::Y, -70.0), (Vec3::ZERO, 0.0)]),
    ("nghiêng +40", [(Vec3::Z, 40.0), (Vec3::ZERO, 0.0)]),
    ("nghiêng −40", [(Vec3::Z, -40.0), (Vec3::ZERO, 0.0)]),
    ("ngửa 40 + xoay 40", [(Vec3::X, -40.0), (Vec3::Y, 40.0)]),
    ("ngửa 60 + nghiêng 30", [(Vec3::X, -60.0), (Vec3::Z, 30.0)]),
    ("cúi 40 + xoay 70", [(Vec3::X, 40.0), (Vec3::Y, 70.0)]),
];

#[test]
#[ignore = "nặng"]
fn k4_pha_co() {
    for d in [MAC_DINH, CUC_TRI_1, CUC_TRI_2] {
        let nv = nap(&d).expect("dáng");
        let md = xuong_phu::cau_hinh::them_mac_dinh(&nv).unwrap();
        let co = crate::cfg::co_ngua(&md);
        let (km, kc) = (cat_nhan_vat(&md, 6), cat_nhan_vat(&co, 6));
        let goc = bo_17(&km).unwrap().into_iter().find(|t| t.ten == "co_ngua_40").unwrap();
        let (mut te, mut tot) = (0, 0);
        for (ten, ops) in POSES {
            let ops: Vec<(Vec3, f32)> = ops.iter().copied().filter(|o| o.1 != 0.0).collect();
            let (a, b) = (do_co(&km, &tu_the_co(&km, &goc, &ops)), do_co(&kc, &tu_the_co(&kc, &goc, &ops)));
            for ((v, x), (_, y)) in a.iter().zip(&b) {
                let xau = y.lat > x.lat || y.xuyen_them > x.xuyen_them || y.nep_moi > x.nep_moi || (y.v_v0 - 1.0).abs() > (x.v_v0 - 1.0).abs() + 0.02 || y.v_v0 < 0.9;
                te += xau as usize;
                tot += 1;
                println!("DO 4 [{}] {ten:<22} {v:<5} MĐ V {:.4} r {:.4} lật {} xuyên {} nếp {} bẹp {} cạnh {:.2} lồi {:.2} lõm {:.2} | CO V {:.4} r {:.4} lật {} xuyên {} nếp {} bẹp {} cạnh {:.2} lồi {:.2} lõm {:.2}{}",
                         d.ma, x.v_v0, x.r_r0, x.lat, x.xuyen_them, x.nep_moi, x.bep05, x.canh_max, x.loi_mm, x.lom_mm, y.v_v0, y.r_r0, y.lat, y.xuyen_them, y.nep_moi, y.bep05, y.canh_max, y.loi_mm, y.lom_mm, if xau { "  <== TỆ HƠN" } else { "" });
            }
        }
        println!("DO 4 [{}] tổng ô-tư thế tệ hơn mặc định: {te}/{tot}", d.ma);
    }
}
