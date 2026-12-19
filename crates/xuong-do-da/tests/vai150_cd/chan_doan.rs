//! Chẩn đoán một ô và V theo lát (dời nguyên văn từ `vai150_cd.rs`).

use super::hinh::{loai_tam, loai_xuong, tam_dvec, Hinh, LOAI, VUNG};
use crate::chung_cong::lbs;
use xuong_do_da::cong::{chuan_bi_vung, do_mot_o, gan_tu_the};
use xuong_do_da::gian::chi_tiet_gian;
use xuong_do_da::kieu::{CapCong, VungKhop};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::kiem;
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_do_da::vung::tam_doan;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

/// In chẩn đoán một ô (tư thế `tt`, vùng cánh tay bên `phai`).
pub fn chan_doan(ten: &str, nv: &NhanVat, phu: &[Box<dyn XuongPhu>], tt: &TuTheChuan, phai: bool) {
    let (i, h) = Hinh::moi(&nv.khung, phai);
    let vk = VungKhop::moi(i);
    let (dinh, tg, mt) = gan_tu_the(nv, lbs(nv).as_ref(), phu, tt).expect("gắn tư thế");
    let vd = chuan_bi_vung(nv, &vk);
    let cs = do_mot_o(nv, &vd, &mt, &tg, &dinh);
    let vrm = if phai { "rightUpperArm" } else { "leftUpperArm" };
    let ng = nguong_o_voi(BoNen::V5, "vai_150", vrm, CapCong::P);
    let b = if phai { "R" } else { "L" };
    println!("DO {ten:14} {b} | V {:.3} bep {} gian2 {} cmin {:.3} cmax {:.2} lat {} xuyen {} | truot {:?}",
             cs.v_v0, cs.bep05, cs.gian2, cs.canh_min, cs.canh_max, cs.lat, cs.xuyen_them, kiem(&cs, &ng));
    let loai = loai_xuong(&nv.khung, i);
    let ct = chi_tiet_gian(&nv.dinh, &dinh, &vd.tam_nhom);
    let mut dem = [[0u32; 4]; 8]; // [tổng, bẹp, giãn, bẹp có loại != canh_tay]
    let mut loai_bep = [[0u32; 4]; 8];
    for (n, t) in vd.tam_nhom.iter().enumerate() {
        let p = tam_dvec(&nv.dinh, t);
        let (g, _) = h.vung((p[0] + p[1] + p[2]) / 3.0);
        dem[g][0] += 1;
        if ct.mat_na_bep[n] { dem[g][1] += 1; loai_bep[g][loai_tam(nv, &loai, t)] += 1; }
        if ct.mat_na_gian[n] { dem[g][2] += 1; }
    }
    for g in (0..8).filter(|&g| dem[g][1] + dem[g][2] > 0) {
        let lb: Vec<String> = (0..4).filter(|&l| loai_bep[g][l] > 0).map(|l| format!("{}:{}", LOAI[l], loai_bep[g][l])).collect();
        println!("   VUNG {:11} tam {:4} bep {:3} gian {:3} | bep theo w {}", VUNG[g], dem[g][0], dem[g][1], dem[g][2], lb.join(" "));
    }
    for (nhan, chon_max) in [("cmax", true), ("cmin", false)] {
        let it = ct.ti_le_canh.iter().enumerate().flat_map(|(n, c)| (0..3).map(move |e| (n, e, c[e])));
        let (n, e, r) = if chon_max { it.max_by(|a, b| a.2.total_cmp(&b.2)) } else { it.min_by(|a, b| a.2.total_cmp(&b.2)) }.unwrap();
        let t = vd.tam_nhom[n];
        let p = tam_dvec(&nv.dinh, &t);
        let (g, tt_) = h.vung((p[0] + p[1] + p[2]) / 3.0);
        let l0 = (p[e] - p[(e + 1) % 3]).length() * 1000.0;
        println!("   {nhan} {r:.2} tai {} t {tt_:.2} loai_w {} canh_nghi {l0:.1} mm -> {:.1} mm", VUNG[g], LOAI[loai_tam(nv, &loai, &t)], l0 * r);
    }
    in_v(nv, &h, i, &dinh, tg[i].w_axis.truncate().as_dvec3());
}

/// V theo lát dọc trục (mỗi lát đóng nắp riêng) và ΔV/V0 quy cho từng vùng (đóng góp có dấu quanh tâm khớp, không nắp).
pub fn in_v(nv: &NhanVat, h: &Hinh, i: usize, dinh: &[Vec3], c1: DVec3) {
    let lay = |tu: f32, den: f32| -> Vec<[u32; 3]> { tam_doan(nv, i, tu, den).iter().map(|&k| nv.tam[k as usize]).collect() };
    let tat = lay(-0.4, 0.4);
    let v0 = the_tich_kin(&nv.dinh, &tat);
    let lat: Vec<String> = [(-0.4, -0.2), (-0.2, 0.0), (0.0, 0.2), (0.2, 0.4)].iter().map(|&(a, b)| {
        let t = lay(a, b);
        let (x0, x1) = (the_tich_kin(&nv.dinh, &t), the_tich_kin(dinh, &t));
        format!("[{a:+.1},{b:+.1}] {:.3} (dV {:+.4})", x1 / x0.max(1e-30), (x1 - x0) / v0)
    }).collect();
    println!("   V lat: {}", lat.join(" | "));
    let mut dv = [0f64; 8];
    let det = |p: [DVec3; 3], o: DVec3| (p[0] - o).dot((p[1] - o).cross(p[2] - o)) / 6.0;
    for t in &tat {
        let (p0, p1) = (tam_dvec(&nv.dinh, t), tam_dvec(dinh, t));
        dv[h.vung((p0[0] + p0[1] + p0[2]) / 3.0).0] += det(p1, c1) - det(p0, h.c0);
    }
    let s: Vec<String> = (0..8).map(|g| format!("{} {:+.4}", VUNG[g], dv[g] / v0)).collect();
    println!("   dV/V0 theo vung (khong nap, tong {:+.4}): {}", dv.iter().sum::<f64>() / v0, s.join(" | "));
}

/// Góc mức XƯƠNG của tư thế: nâng cánh tay so với buông (thế giới), góc cánh tay so với xương đòn (ổ chảo–cánh tay).
pub fn goc_xuong(nv: &NhanVat, tt: &TuTheChuan, phai: bool) -> String {
    let (i, _) = Hinh::moi(&nv.khung, phai);
    let j = nv.khung.vrm_xuong(if phai { TenVrm::RightLowerArm } else { TenVrm::LeftLowerArm }).unwrap();
    let don = nv.khung.xuong[i].cha.unwrap();
    let mut tg = Vec::new();
    the_gioi(&nv.khung, &tt.tu_the, &mut tg);
    let huong = |m: &[Mat4]| (m[j].w_axis.truncate() - m[i].w_axis.truncate()).as_dvec3().normalize();
    let nghi: Vec<Mat4> = nv.khung.xuong.iter().map(|x| x.nghi).collect();
    let (d0, d1) = (huong(&nghi), huong(&tg));
    let nang = |d: DVec3| d.angle_between(-DVec3::Y).to_degrees();
    let r_don = |m: &[Mat4]| DQuat::from_mat4(&m[don].as_dmat4()).normalize();
    let gh = (r_don(&tg).inverse() * d1).angle_between(r_don(&nghi).inverse() * d0).to_degrees();
    let dd = r_don(&tg).angle_between(r_don(&nghi)).to_degrees();
    format!("nang nghi {:.1} -> {:.1} | xuong don quay {dd:.1} | canh tay so voi don quay {gh:.1}", nang(d0), nang(d1))
}
