//! (2c)(2d)(2e) Chung: dữ liệu một ô gốc ngón (tập đo cũ, trọng số kề, diện tích, pháp tuyến, lồi từng đỉnh) + phân tích ngưỡng kề.
use crate::ca::{nam_tay, Ca};
use xuong_do_da::cong::chuan_bi_vung;
use xuong_do_da::cong::vung_ke::{mat_na_ke, trong_so_ke};
use xuong_kieu::kieu::*;

pub struct O {
    pub ten: String,
    pub xuong: usize,
    pub c1: Vec3,
    pub tam: Vec3,
    pub bk: f32,
    /// tập đo CŨ đã lọc r0 < R_mỏm
    pub s: Vec<u32>,
    pub wk: Vec<f64>,
    pub dien_tich: Vec<f32>,
    /// lồi từng đỉnh của `s` (mm) ở nắm tay
    pub d: Vec<f32>,
    pub r0: Vec<f32>,
    pub phap: Vec<Vec3>,
    pub nhom: Vec<String>,
    pub q: Vec<f32>,
}

fn doan(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

pub fn phap_ngoai(nv: &NhanVat, p: &[Vec3]) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; p.len()];
    for t in &nv.tam {
        let f = (p[t[1] as usize] - p[t[0] as usize]).cross(p[t[2] as usize] - p[t[0] as usize]);
        t.iter().for_each(|&v| n[v as usize] += f);
    }
    let vol: f32 = nv.tam.iter().map(|t| nv.dinh[t[0] as usize].dot(nv.dinh[t[1] as usize].cross(nv.dinh[t[2] as usize]))).sum();
    let dau = if vol >= 0.0 { 1.0 } else { -1.0 };
    n.iter().map(|x| x.normalize_or_zero() * dau).collect()
}

pub fn cac_o(c: &Ca, duoi: &str) -> Vec<O> {
    let nv = &c.nv;
    let da = nv.da.as_ref().unwrap();
    let mut dt = vec![0f32; nv.dinh.len()];
    for t in &nv.tam {
        let a = 0.5 * (nv.dinh[t[1] as usize] - nv.dinh[t[0] as usize]).cross(nv.dinh[t[2] as usize] - nv.dinh[t[0] as usize]).length() / 3.0;
        t.iter().for_each(|&v| dt[v as usize] += a);
    }
    let phap = phap_ngoai(nv, &c.p);
    let mut ra = Vec::new();
    for (vr, v) in c.o.iter().filter(|(vr, _)| vr.ends_with(duoi)) {
        let vd = chuan_bi_vung(nv, v);
        let c1 = c.tg[v.xuong].w_axis.truncate();
        let m = mat_na_ke(&nv.khung, v.xuong);
        let kh = &nv.khung;
        let cha = kh.xuong[v.xuong].cha.unwrap();
        let ke: Vec<usize> = kh.con(cha).filter(|&x| x != v.xuong && kh.vrm_cua(x).is_some()).collect();
        let s: Vec<u32> = vd.dinh_mom.iter().copied().filter(|&i| nv.dinh[i as usize].distance(vd.tam_nghi) < vd.ban_kinh_mom).collect();
        let (mut wk, mut d, mut r0, mut nhom, mut q) = (vec![], vec![], vec![], vec![], vec![]);
        for &i in &s {
            let p0 = nv.dinh[i as usize];
            wk.push(trong_so_ke(da, i as usize, &m));
            r0.push(p0.distance(vd.tam_nghi));
            d.push((c.p[i as usize].distance(c1) - p0.distance(vd.tam_nghi)) * 1e3);
            let (xs, ws) = da.hang(i as usize);
            let b = xs.iter().zip(ws).max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|(x, _)| *x as usize).unwrap();
            let mut g = b;
            while g != cha && kh.xuong[g].cha.is_some_and(|x| x != cha) {
                g = kh.xuong[g].cha.unwrap();
            }
            nhom.push(if b == cha { "bàn tay (cha)".to_string() } else if g == v.xuong { "chuỗi trỏ".into() } else if ke.contains(&g) { format!("kề:{}", kh.vrm_cua(g).map(|t| t.ten()).unwrap_or("?")) } else { format!("khác:{}", kh.xuong[g].ten) });
            let a_i = doan(p0, kh.dau(v.xuong), kh.duoi(v.xuong));
            let a_n = ke.iter().map(|&x| doan(p0, kh.dau(x), kh.duoi(x))).fold(f32::MAX, f32::min);
            q.push(a_i / (a_i + a_n).max(1e-9));
        }
        ra.push(O { ten: vr.clone(), xuong: v.xuong, c1, tam: vd.tam_nghi, bk: vd.ban_kinh_mom, dien_tich: s.iter().map(|&i| dt[i as usize]).collect(), s, wk, d, r0, phap: phap.clone(), nhom, q });
    }
    ra
}

pub fn max_d(o: &O, giu: impl Fn(usize) -> bool) -> f32 {
    (0..o.s.len()).filter(|&k| giu(k)).map(|k| o.d[k]).fold(f32::NEG_INFINITY, f32::max)
}

#[test]
#[ignore = "nặng vừa"]
fn k2c_ngưỡng_kề_gốc_trỏ() {
    let c = nam_tay();
    for o in cac_o(&c, "IndexProximal") {
        let n = o.s.len() as f32;
        let at: f32 = o.dien_tich.iter().sum();
        println!("DO 2c {}: {} đỉnh đo (cũ), diện tích {:.1} cm², R_mỏm {:.1} mm, lồi max {:.2}", o.ten, o.s.len(), at * 1e4, o.bk * 1e3, max_d(&o, |_| true));
        for th in [0.02f64, 0.05, 0.08, 0.1, 0.12, 0.16, 0.2, 0.3, 0.5, 0.7, 0.9] {
            let bo: Vec<usize> = (0..o.s.len()).filter(|&k| o.wk[k] >= th).collect();
            let ab: f32 = bo.iter().map(|&k| o.dien_tich[k]).sum();
            println!("DO 2c   θ={th:<4}: loại {:>4} đỉnh = {:>5.1} % ; diện tích {:>5.1} % ; lồi còn lại {:>6.2} mm ; lồi của phần loại {:>6.2}", bo.len(), 100.0 * bo.len() as f32 / n, 100.0 * ab / at,
                     max_d(&o, |k| o.wk[k] < th), max_d(&o, |k| o.wk[k] >= th));
        }
        // nhóm đỉnh bị loại ở 0,1 / 0,2 / 0,5 theo xương chủ
        for th in [0.1f64, 0.2, 0.5] {
            let mut g: std::collections::BTreeMap<String, (usize, f32)> = Default::default();
            for k in (0..o.s.len()).filter(|&k| o.wk[k] >= th) {
                let e = g.entry(o.nhom[k].clone()).or_default();
                e.0 += 1;
                e.1 = e.1.max(o.d[k]);
            }
            println!("DO 2c   loại ở θ={th}: theo xương chủ (số đỉnh, lồi max) {g:?}");
        }
        // phân bố wk và q
        let hist = |f: &dyn Fn(usize) -> f64, b: &[f64]| -> Vec<usize> { (0..b.len() - 1).map(|i| (0..o.s.len()).filter(|&k| f(k) >= b[i] && f(k) < b[i + 1]).count()).collect() };
        println!("DO 2c   hist wk [0,.02,.05,.1,.15,.2,.3,.5,.7,.9,1.01): {:?}", hist(&|k| o.wk[k], &[0.0, 1e-9, 0.02, 0.05, 0.1, 0.15, 0.2, 0.3, 0.5, 0.7, 0.9, 1.01]));
        println!("DO 2c   hist q [0,.1,..,1]: {:?}", hist(&|k| o.q[k] as f64, &[0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.01]));
        // tiêu chí hình học khách quan: "kẽ" = đỉnh gần mặt phân đôi giữa trục trỏ và trục kề (q ≥ qc); θ nào khớp nhất
        for qc in [0.35f32, 0.4, 0.45, 0.5] {
            let kz: Vec<bool> = o.q.iter().map(|&q| q >= qc).collect();
            let nk = kz.iter().filter(|&&x| x).count();
            let mut best = (0.0f64, 0.0f32);
            let mut dong = String::new();
            for th in [0.02f64, 0.05, 0.08, 0.1, 0.12, 0.16, 0.2, 0.3, 0.5] {
                let (mut tp, mut fp, mut fnn) = (0usize, 0usize, 0usize);
                for k in 0..o.s.len() {
                    let bo = o.wk[k] >= th;
                    tp += (bo && kz[k]) as usize;
                    fp += (bo && !kz[k]) as usize;
                    fnn += (!bo && kz[k]) as usize;
                }
                let f1 = 2.0 * tp as f32 / (2 * tp + fp + fnn).max(1) as f32;
                if f1 > best.1 { best = (th, f1); }
                dong += &format!(" θ{th}:F1={f1:.2}(P{:.2}/R{:.2})", tp as f32 / (tp + fp).max(1) as f32, tp as f32 / (tp + fnn).max(1) as f32);
            }
            println!("DO 2c   tiêu chí q ≥ {qc} ({nk} đỉnh 'kẽ'): θ tốt nhất {} (F1 {:.2}) ;{dong}", best.0, best.1);
        }
    }
}
