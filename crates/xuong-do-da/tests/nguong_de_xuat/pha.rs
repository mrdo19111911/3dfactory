//! PHÁ THỬ trên lưới thật (Antonia, app + GOC_GON, LBS, k = 6), đo bằng thước cổng, chấm bằng ngưỡng cũ / mức A / mức B:
//! (b) lật lộ ngoài: soi gương TRONG MẶT PHẲNG TIẾP một mảng ≥ 0,5 % tam giác vùng ở chỗ xa mọi tam giác lật/bẹp/chạm
//!     sẵn có (mặt ngoài nếp) → pháp tuyến mảng đảo;
//! (c) xuyên thật: cặp đỉnh (v trong vùng, u da "ngoại" — nghỉ xa > 6 cm, pháp tuyến dự đoán ngược) gần nhất mà CHƯA xuyên;
//!     đẩy mảng quanh v (chuông, 20 mm) qua u sâu 5 mm;
//! (d) phồng / lõm ±5 mm dạng chuông dọc pháp tuyến tư thế ở 12 tâm rải đều (lấy mẫu xa nhất) trên đỉnh thước lồi.
//! (a) sụp kiểu kẹo (LBS thuần không xương phụ) và (e) mốc xấu: đọc từ `mo_phong` (dòng B_LBS, C_A18, B_GOC).
use super::bang_a::nguong_a;
use super::bang_b::kiem_b_voi;
use super::chay::{BoiCanh, ODo};
use super::do_them::{mat_na_cham, phap_dinh, ThemB, TuTheDo};
use std::fmt::Write;
use xuong_do_da::cong::VungDo;
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nguong_p_o, nhan_mm, BangP};
use xuong_do_da::{gian, lat};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

struct Ca<'a> {
    bc: &'a BoiCanh<'a>,
    ten: &'static str,
    vd: VungDo,
    d: Vec<Vec3>,
    tg: Vec<Mat4>,
    m: Vec<Mat4>,
    o: ODo,
}

impl<'a> Ca<'a> {
    fn moi(bc: &'a BoiCanh<'a>, ten: &'static str, vrm: &str) -> Self {
        let (t, d, tg, m) = bc.tu_the(ten);
        let vd = bc.vung(t, vrm);
        let (cs, b) = bc.do_o(ten, &vd, d.clone(), &tg, &m);
        let ng = nhan_mm(&nguong_p_o(BangP::Cu, ten, vrm), bc.s);
        Ca { bc, ten, vd, d, tg, m, o: ODo { tu_the: ten.into(), vrm: vrm.into(), cs, ng, b } }
    }

    /// [cũ, A, B] trượt của lưới `moi`.
    fn cham(&self, moi: Vec<Vec3>) -> ([Vec<String>; 3], ChiSo, ThemB) {
        let (cs, b) = self.bc.do_o(self.ten, &self.vd, moi, &self.tg, &self.m);
        let a = nguong_a(&self.o.tu_the, &self.o.vrm, &self.o.ng, self.bc.s);
        ([kiem(&cs, &self.o.ng), kiem(&cs, &a), kiem_b_voi(&self.o, &cs, &b, self.bc.s)], cs, b)
    }

    fn goc(&self) -> [Vec<String>; 3] {
        self.cham(self.d.clone()).0
    }
}

/// "bắt" / "lọt" / "trượt sẵn (Δ…)" cho một mức.
fn ket(goc: &[String], sau: &[String]) -> String {
    match (goc.is_empty(), sau.is_empty()) {
        (true, false) => format!("BẮT {sau:?}"),
        (true, true) => "lọt".into(),
        (false, _) => format!("trượt sẵn {goc:?} → {sau:?}"),
    }
}

fn pha_lat(bc: &BoiCanh, ten: &'static str, vrm: &str, mo_ta: &str, trong: bool, s: &mut String) {
    let ca = Ca::moi(bc, ten, vrm);
    let t = &ca.vd.tam_nhom;
    let td = TuTheDo::moi(&bc.nvk, &ca.m, ca.d.clone(), &bc.n0, bc.s);
    let (cham, latm, bep) = (mat_na_cham(&bc.nvk, &td, t), lat::mat_na_lat(&bc.nvk, &ca.m, &ca.d, t), gian::chi_tiet_gian(&bc.nvk.dinh, &ca.d, t).mat_na_bep);
    let tam = |k: usize| t[k].iter().map(|&i| ca.d[i as usize]).sum::<Vec3>() / 3.0;
    let xau: Vec<Vec3> = (0..t.len()).filter(|&k| cham[k] || latm[k] || bep[k]).map(tam).collect();
    let c1 = ca.tg[ca.vd.vung.xuong].w_axis.truncate();
    let dai = super::do_them::dai_nep(&bc.nvk, &ca.vd, &td, &ca.m, c1);
    // trong = true: tâm mảng lấy trong "dải nếp phía trong" (thử rủi ro của mức B)
    let mut dinh: Vec<u32> = (0..t.len()).filter(|&k| !trong || dai[k]).flat_map(|k| t[k]).collect();
    dinh.sort_unstable();
    dinh.dedup();
    let r_lim = 0.6 * ca.vd.ban_kinh;
    let diem = |v: u32| xau.iter().map(|c| c.distance(ca.d[v as usize])).fold(1.0f32, f32::min);
    let Some(c) = dinh.iter().copied().filter(|&v| trong || bc.nvk.dinh[v as usize].distance(ca.vd.tam_nghi) < r_lim)
        .max_by(|&a, &b| diem(a).partial_cmp(&diem(b)).unwrap()) else {
        let _ = writeln!(s, "| (b) lật {mo_ta} | {ten}/{vrm} | không có dải nếp | | | | |");
        return;
    };
    let c = c as usize;
    let can = ((0.005 * t.len() as f32).ceil() as usize).max(4);
    let (mut rho, mut vao) = (0.003f32, Vec::new());
    while vao.len() < can && rho < 0.08 {
        rho += 0.001;
        vao = (0..t.len()).filter(|&k| t[k].iter().all(|&i| ca.d[i as usize].distance(ca.d[c]) < rho)).collect();
    }
    let tiep = td.n_du[c].any_orthonormal_vector();
    let mut moi = ca.d.clone();
    let mut dv: Vec<u32> = vao.iter().flat_map(|&k| t[k]).collect();
    dv.sort_unstable();
    dv.dedup();
    for &i in &dv {
        let p = ca.d[i as usize];
        moi[i as usize] = p - tiep * 2.0 * (p - ca.d[c]).dot(tiep);
    }
    let g = ca.goc();
    let (x, cs, b) = ca.cham(moi);
    let _ = writeln!(s, "| (b) lật {mo_ta} | {ten}/{vrm} | mảng {} tam giác ({:.2} % vùng {}), cách chỗ xấu {:.0} mm | lật {} → {} (ngoài dải nếp {} → {}) | {} | {} | {} |",
        vao.len(), 100.0 * vao.len() as f32 / t.len() as f32, t.len(), diem(c as u32) * 1000.0, ca.o.cs.lat, cs.lat, ca.o.b.lat_ngoai, b.lat_ngoai,
        ket(&g[0], &x[0]), ket(&g[1], &x[1]), ket(&g[2], &x[2]));
}

fn pha_xuyen(bc: &BoiCanh, ten: &'static str, vrm: &str, mo_ta: &str, s: &mut String) {
    let ca = Ca::moi(bc, ten, vrm);
    let td = TuTheDo::moi(&bc.nvk, &ca.m, ca.d.clone(), &bc.n0, bc.s);
    let nv = &bc.nvk;
    let mut dinh: Vec<u32> = ca.vd.tam_nhom.iter().flatten().copied().collect();
    dinh.sort_unstable();
    dinh.dedup();
    let mut best: Option<(f32, usize, usize)> = None;
    for &v in &dinh {
        let v = v as usize;
        for u in 0..nv.dinh.len() {
            let dd = ca.d[u] - ca.d[v];
            let l = dd.length();
            if l < 0.08 && best.is_none_or(|b| l < b.0) && nv.dinh[u].distance(nv.dinh[v]) > 0.06 * bc.s
                && td.n_du[v].dot(td.n_du[u]) < -0.3 && (ca.d[v] - ca.d[u]).dot(td.n_du[u]) > 0.0 {
                best = Some((l, v, u));
            }
        }
    }
    let Some((l, v, u)) = best else {
        let _ = writeln!(s, "| (c) xuyên {mo_ta} | {ten}/{vrm} | không có cặp da ngoại trong 8 cm | | | | |");
        return;
    };
    let dich = ca.d[u] - td.n_du[u] * 0.005 * bc.s - ca.d[v];
    let rho = 0.02 * bc.s;
    let moi: Vec<Vec3> = ca.d.iter().enumerate().map(|(i, &p)| {
        let r = p.distance(ca.d[v]);
        if r < rho && nv.dinh[i].distance(nv.dinh[v]) < 1.5 * rho { p + dich * (1.0 - (r / rho).powi(2)).powi(2) } else { p }
    }).collect();
    let g = ca.goc();
    let (x, cs, b) = ca.cham(moi);
    let _ = writeln!(s, "| (c) xuyên {mo_ta} | {ten}/{vrm} | đẩy mảng 20 mm đi {:.0} mm qua da ngoại sâu 5 mm | xuyên {} → {} (ngoài dải {} → {}), sâu {:.1} → {:.1} mm | {} | {} | {} |",
        l * 1000.0 + 5.0, ca.o.cs.xuyen_them, cs.xuyen_them, ca.o.b.xuyen_ngoai, b.xuyen_ngoai, ca.o.b.sau_mm, b.sau_mm, ket(&g[0], &x[0]), ket(&g[1], &x[1]), ket(&g[2], &x[2]));
}

/// 12 tâm lấy mẫu xa nhất (lúc nghỉ) trên đỉnh thước lồi.
fn tam_mau(nv: &NhanVat, vd: &VungDo, k: usize) -> Vec<u32> {
    let mut ra = vec![vd.dinh_mom[0]];
    let mut dmin: Vec<f32> = vd.dinh_mom.iter().map(|&v| nv.dinh[v as usize].distance(nv.dinh[ra[0] as usize])).collect();
    while ra.len() < k.min(vd.dinh_mom.len()) {
        let j = (0..dmin.len()).max_by(|&a, &b| dmin[a].partial_cmp(&dmin[b]).unwrap()).unwrap();
        ra.push(vd.dinh_mom[j]);
        for (q, &v) in vd.dinh_mom.iter().enumerate() {
            dmin[q] = dmin[q].min(nv.dinh[v as usize].distance(nv.dinh[vd.dinh_mom[j] as usize]));
        }
    }
    ra
}

fn pha_phong(bc: &BoiCanh, ten: &'static str, vrm: &str, mo_ta: &str, s: &mut String) {
    let ca = Ca::moi(bc, ten, vrm);
    let n = phap_dinh(&ca.d, &bc.nvk.tam);
    let rho = (0.025 * bc.s).min(0.5 * ca.vd.ban_kinh_mom);
    let g = ca.goc();
    let tams = tam_mau(&bc.nvk, &ca.vd, 12);
    for a in [5.0f32, -5.0] {
        let mut bat = [0usize; 3];
        let (mut dl, mut dg) = (0f32, 0f32);
        for &c in &tams {
            let pc = ca.d[c as usize];
            let moi: Vec<Vec3> = ca.d.iter().zip(&n).map(|(&p, &q)| {
                let r = p.distance(pc);
                if r < rho { p + q * (a * bc.s / 1000.0) * (1.0 - (r / rho).powi(2)).powi(2) } else { p }
            }).collect();
            let (x, cs, b) = ca.cham(moi);
            (0..3).for_each(|k| bat[k] += !x[k].is_empty() as usize);
            dl = dl.max(if a > 0.0 { cs.loi_mm - ca.o.cs.loi_mm } else { ca.o.cs.lom_mm - cs.lom_mm });
            dg = dg.max(if a > 0.0 { b.go_mm - ca.o.b.go_mm } else { ca.o.b.lom_cb_mm - b.lom_cb_mm });
        }
        let f = |k: usize| if g[k].is_empty() { format!("{}/{}", bat[k], tams.len()) } else { format!("trượt sẵn {:?}", g[k]) };
        let _ = writeln!(s, "| (d) {} {:+.0} mm {mo_ta} | {ten}/{vrm} | ρ {:.0} mm, 12 tâm | lồi/lõm cổng {:.2}/{:.2}, Δ max {:.2}; gồ cục bộ Δ max {:.2} | {} | {} | {} |",
            if a > 0.0 { "phồng" } else { "lõm" }, a, rho * 1000.0, ca.o.cs.loi_mm, ca.o.cs.lom_mm, dl, dg, f(0), f(1), f(2));
    }
}

pub fn tat_ca(nv: &NhanVat, phu: &[Box<dyn XuongPhu>]) -> String {
    let bc = BoiCanh::moi(nv, &crate::chung_cong::lbs, phu);
    let mut s = String::from("## Phá thử (app + GOC_GON, LBS, k = 6; thước cổng)\n\n| phép phá | ô | cách cấy | số đo trước → sau | ngưỡng cũ | mức A | mức B |\n|---|---|---|---|---|---|---|\n");
    for (t, v, m) in [("hang_90", "leftUpperLeg", "mặt ngoài đùi"), ("ngoi_xom", "leftUpperLeg", "mặt ngoài đùi"), ("vai_150", "leftUpperArm", "vai"),
        ("nam_tay", "leftIndexProximal", "mu bàn tay"), ("nam_tay", "leftMiddleProximal", "mu bàn tay"), ("goi_120", "leftLowerLeg", "mặt ngoài gối"),
        ("khuyu_140", "leftLowerArm", "mặt ngoài khuỷu"), ("khuyu_90", "leftLowerArm", "mặt ngoài khuỷu")] {
        pha_lat(&bc, t, v, m, false, &mut s);
    }
    for (t, v, m) in [("khuyu_90", "leftLowerArm", "TRONG dải nếp khuỷu"), ("goi_120", "leftLowerLeg", "TRONG dải nếp gối"),
        ("vai_150", "leftUpperArm", "TRONG dải nếp vai"), ("hang_90", "leftUpperLeg", "TRONG dải nếp bẹn")] {
        pha_lat(&bc, t, v, m, true, &mut s);
    }
    for (t, v, m) in [("khuyu_90", "leftLowerArm", "cẳng tay→bắp tay"), ("hang_90", "leftUpperLeg", "đùi→bụng dưới"), ("vai_90", "leftUpperArm", "cánh tay→thân"),
        ("goi_120", "leftLowerLeg", "cẳng→đùi"), ("ngoi_xom", "leftUpperLeg", "đùi→bụng")] {
        pha_xuyen(&bc, t, v, m, &mut s);
    }
    for (t, v, m) in [("khuyu_90", "leftLowerArm", "khuỷu"), ("khuyu_140", "leftLowerArm", "khuỷu"), ("goi_120", "leftLowerLeg", "gối"),
        ("nam_tay", "leftIndexProximal", "gốc ngón trỏ"), ("nam_tay", "leftMiddleProximal", "gốc ngón giữa"), ("vai_150", "leftUpperArm", "vai"), ("vai_90", "leftUpperArm", "vai")] {
        pha_phong(&bc, t, v, m, &mut s);
    }
    s
}
