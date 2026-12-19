//! (3)(4) Phá thử THẬT: cấy chỗ phồng/lõm cục bộ dạng chuông dọc PHÁP TUYẾN da quanh khớp vai ở vai_150 + thước tự chép + phân rã.
use super::chung::{nvk, tu_the_gan};
use xuong_do_da::cong::{chuan_bi_vung, do_mot_o, do_mot_o_voi, ban_kinh_vung::ti_le_co, VungDo};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{nen_o_voi, nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tu_the_chuan::*;
use xuong_kieu::kieu::*;

/// Thước lồi/lõm TỰ CHÉP từ định nghĩa (đỉnh có w ngoài cây con của cha → tâm da hoá; còn lại tâm c1). Trả (v, d m).
pub fn thuoc(nv: &NhanVat, vd: &VungDo, mtd: &[Mat4], moi: &[Vec3], c1: Vec3, da_hoa: bool) -> Vec<(u32, f64)> {
    let k = &nv.khung;
    let p = k.xuong[vd.vung.xuong].cha.unwrap();
    let mut cay = vec![false; k.so_xuong()];
    cay[p] = true;
    for j in 0..k.so_xuong() { if let Some(c) = k.xuong[j].cha { if cay[c] { cay[j] = true } } }
    let (da, c0) = (nv.da.as_ref().unwrap(), vd.tam_nghi.as_dvec3());
    let mut ra = Vec::new();
    for &v in &vd.dinh_mom {
        let r0 = (nv.dinh[v as usize].as_dvec3() - c0).length();
        if !(r0 < vd.ban_kinh_mom as f64) { continue }
        let (xs, ws) = da.hang(v as usize);
        let ngoai = xs.iter().zip(ws).any(|(&b, &w)| w > 0.0 && !cay[b as usize]);
        let c = if da_hoa && ngoai {
            let (mut s, mut t) = (DVec3::ZERO, 0f64);
            for (&b, &w) in xs.iter().zip(ws) { s += mtd[b as usize].as_dmat4().transform_point3(c0) * w as f64; t += w as f64 }
            s / t
        } else { c1.as_dvec3() };
        ra.push((v, (moi[v as usize].as_dvec3() - c).length() - r0));
    }
    ra
}

fn nhom(ra: &[(u32, f64)]) -> (f64, f64) {
    (ra.iter().map(|x| x.1).fold(f64::MIN, f64::max) * 1000.0, ra.iter().map(|x| x.1).fold(f64::MAX, f64::min) * 1000.0)
}

fn phap_tuyen(nv: &NhanVat, d: &[Vec3]) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; d.len()];
    let mut vol = 0f32;
    for t in &nv.tam {
        let (a, b, c) = (d[t[0] as usize], d[t[1] as usize], d[t[2] as usize]);
        let f = (b - a).cross(c - a);
        for &i in t { n[i as usize] += f }
        vol += nv.dinh[t[0] as usize].dot(nv.dinh[t[1] as usize].cross(nv.dinh[t[2] as usize]));
    }
    let dau = if vol >= 0.0 { 1.0 } else { -1.0 };
    n.iter().map(|x| x.normalize_or_zero() * dau).collect()
}

fn phong_cuc_bo(nv: &NhanVat, d: &[Vec3], n: &[Vec3], tam: usize, rho: f32, a_mm: f32) -> Vec<Vec3> {
    d.iter().enumerate().map(|(i, &p)| {
        let r = (p - d[tam]).length();
        if r < rho { p + n[i] * (a_mm / 1000.0) * (1.0 - (r / rho).powi(2)).powi(2) } else { p }
    }).collect()
}

#[test]
fn pha_thu_phong_cuc_bo_phap_tuyen_vai_150() {
    let nv = nvk();
    let t = tu_the(&nv.khung, "vai_150", CachVai::KhongChiaDon).unwrap();
    let (d0, tg, mtd) = tu_the_gan(&nv, &t);
    let nrm = phap_tuyen(&nv, &d0);
    let s = ti_le_co(&nv.dinh);
    // hướng mục tiêu (theo bên sx = +1 trái, −1 phải): (tên, x·sx, y, z)
    let huong: [(&str, [f32; 3]); 8] = [("trước", [0.0, 0.0, 1.0]), ("sau", [0.0, 0.0, -1.0]), ("trên", [0.0, 1.0, 0.0]), ("nách", [-0.5, -0.85, 0.0]),
        ("ngực_trên_sát_khớp", [-0.9, 0.2, 0.4]), ("cơ_delta", [1.0, 0.1, 0.0]), ("ngoài-dưới", [0.5, -0.85, 0.0]), ("lưng_trên", [-0.6, 0.3, -0.7])];
    for (j, vung) in t.vung.iter().enumerate() {
        let vd = chuan_bi_vung(&nv, vung);
        let vrm = nv.khung.vrm_cua(vung.xuong).unwrap().ten();
        let sx = if vd.tam_nghi.x > 0.0 { 1.0 } else { -1.0 };
        let c1 = tg[vung.xuong].w_axis.truncate();
        let nen = nen_o_voi(BoNen::V6, "vai_150", vrm).unwrap();
        let ng = nhan_mm(&nguong_o_voi(BoNen::V6, "vai_150", vrm, CapCong::N), s);
        let (tran_loi, tran_lom) = (ng.loi_max_mm.unwrap(), ng.lom_min_mm.unwrap());
        let (nl, nm) = (nen.loi.unwrap(), nen.lom.unwrap());
        let (tl, tm) = (tran_loi - nl, nm - tran_lom);
        println!("DO k3_phong ô {vrm}: nền lồi {nl:.3} lõm {nm:.3} | trần N lồi {tran_loi:.3} lõm {tran_lom:.3} (dung sai {tl:.2}/{tm:.2}) | {} đỉnh đo", vd.dinh_mom.len());
        // so thước tự chép với cổng
        let (cm, cc) = (do_mot_o_voi(&nv, &vd, &mtd, &tg, &d0, true), do_mot_o(&nv, &vd, &mtd, &tg, &d0));
        let (tm_, tc_) = (nhom(&thuoc(&nv, &vd, &mtd, &d0, c1, true)), nhom(&thuoc(&nv, &vd, &mtd, &d0, c1, false)));
        println!("DO k3_thuoc_tu_chep mới {:.4}/{:.4} (cổng {:.4}/{:.4}) cũ {:.3}/{:.3} (cổng {:.3}/{:.3})", tm_.0, tm_.1, cm.loi_mm, cm.lom_mm, tc_.0, tc_.1, cc.loi_mm, cc.lom_mm);
        assert!((tm_.0 - cm.loi_mm as f64).abs() < 2e-3 && (tm_.1 - cm.lom_mm as f64).abs() < 2e-3);
        // phủ: tỉ lệ đỉnh mà phồng thuần xuyên tâm A mm bị bắt
        let (bm, bc) = (thuoc(&nv, &vd, &mtd, &d0, c1, true), thuoc(&nv, &vd, &mtd, &d0, c1, false));
        for a in [3.0, 5.0] {
            let pc = |b: &[(u32, f64)], base: (f64, f64), dau: f64| b.iter().filter(|x| if dau > 0.0 { x.1 * 1000.0 + a > base.0 + tl as f64 } else { x.1 * 1000.0 - a < base.1 - tm as f64 }).count() as f64 / b.len() as f64;
            println!("DO k3_phu A={a}: bắt phồng thước mới {:.1}% cũ {:.1}% | bắt lõm mới {:.1}% cũ {:.1}%", 100.0 * pc(&bm, tm_, 1.0), 100.0 * pc(&bc, tc_, 1.0), 100.0 * pc(&bm, tm_, -1.0), 100.0 * pc(&bc, tc_, -1.0));
        }
        // phân rã đỉnh lồi/lõm cực trị
        let mut xs = bm.clone();
        xs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let da = nv.da.as_ref().unwrap();
        for &(v, dv) in xs.iter().take(3).chain(xs.iter().rev().take(3)) {
            let (bx, bw) = da.hang(v as usize);
            let mut top: Vec<(String, f32)> = bx.iter().zip(bw).map(|(&b, &w)| (nv.khung.xuong[b as usize].ten.clone(), w)).collect();
            top.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            println!("DO k3_cuc_tri v{v} d={:+.2}mm vị trí so khớp ({:+.0},{:+.0},{:+.0})mm trọng số {:?}", dv * 1000.0, (d0[v as usize].x - c1.x) * 1000.0 * sx, (d0[v as usize].y - c1.y) * 1000.0, (d0[v as usize].z - c1.z) * 1000.0, &top[..top.len().min(3)]);
        }
        // phá thử
        for (ten, h) in huong {
            let hv = Vec3::new(h[0] * sx, h[1], h[2]).normalize();
            let tam = vd.dinh_mom.iter().copied().filter(|&v| (d0[v as usize] - c1).length() > 0.02)
                .max_by(|&a, &b| (d0[a as usize] - c1).normalize().dot(hv).partial_cmp(&(d0[b as usize] - c1).normalize().dot(hv)).unwrap()).unwrap() as usize;
            let rad = (d0[tam] - c1).normalize().dot(nrm[tam]);
            let base = bm.iter().find(|x| x.0 as usize == tam).map(|x| x.1 * 1000.0);
            let mut dong = format!("DO k3_pha {vrm} {ten:<18} v{tam} |p−c1|={:.0}mm cos(pháp,xuyên tâm)={rad:+.2} d_nền={:+.2?} :", (d0[tam] - c1).length() * 1000.0, base);
            for a in [3.0f32, 5.0, -3.0, -5.0] {
                let b = phong_cuc_bo(&nv, &d0, &nrm, tam, 0.025, a);
                let (m, c) = (do_mot_o_voi(&nv, &vd, &mtd, &tg, &b, true), do_mot_o(&nv, &vd, &mtd, &tg, &b));
                let truot = kiem(&m, &ng);
                let bat_cu = c.loi_mm > cc.loi_mm + tl || c.lom_mm < cc.lom_mm - tm;
                dong += &format!(" [{a:+.0}] mới Δlồi {:+.2} Δlõm {:+.2} {} | cũ Δlồi {:+.2} Δlõm {:+.2} {} ;", m.loi_mm - cm.loi_mm, m.lom_mm - cm.lom_mm,
                    if truot.is_empty() { "ĐẠT-N".into() } else { format!("TRƯỢT{truot:?}") }, c.loi_mm - cc.loi_mm, c.lom_mm - cc.lom_mm, if bat_cu { "BẮT" } else { "lọt" });
            }
            println!("{dong}");
        }
        let _ = j;
    }
}
