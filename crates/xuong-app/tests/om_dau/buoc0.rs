//! Bước 0: "ma trận đầu mẫu có resize cho hợp đầu không?". Đỉnh DA ĐẦU (vùng mọc tóc) của đầu mẫu sau ma trận app,
//! khoảng cách có dấu tới da nhân vật theo vùng; rồi dò co RIÊNG từng trục quanh tâm hộp đầu (và thêm dời) làm lệch nhỏ nhất.
use xuong_kieu::kieu::Vec3;
use xuong_va_cham::kieu::TruongKc;

use super::chung::Chung;

/// Vùng: 0 đỉnh, 1 trán, 2 bên, 3 gáy; None = không phải da đầu mọc tóc (mặt, tai dưới, cổ).
pub fn vung(p: Vec3, hop: (Vec3, Vec3), top: f32) -> Option<usize> {
    let c = (hop.0 + hop.1) * 0.5;
    let (dz, dx) = ((p.z - c.z) / (hop.1.z - hop.0.z) * 2.0, (p.x - c.x) / (hop.1.x - hop.0.x) * 2.0);
    let sau = top - p.y;
    if sau < 0.035 {
        return Some(0);
    }
    if dz > 0.3 && dz >= dx.abs() {
        return (sau < 0.07).then_some(1);
    }
    if dz < -0.3 && -dz >= dx.abs() {
        return (sau < 0.13).then_some(3);
    }
    (sau < 0.09).then_some(2)
}

fn thong_ke(d: &mut [f32]) -> (f32, f32, f32) {
    let tb = d.iter().sum::<f32>() / d.len().max(1) as f32;
    let mut a: Vec<f32> = d.iter().map(|x| x.abs()).collect();
    a.sort_by(f32::total_cmp);
    let q = |f: f32| a.get(((a.len() as f32 - 1.0) * f) as usize).copied().unwrap_or(f32::NAN);
    (tb * 1e3, q(0.5) * 1e3, q(0.9) * 1e3)
}

/// Lỗi trung bình |d| (m) của tập đỉnh `s` sau co `k` quanh `c` rồi dời `t`.
fn loi(c: &Chung, s: &[Vec3], tam: Vec3, k: Vec3, t: Vec3) -> f32 {
    s.iter().map(|&p| c.kc.kc(tam + (p - tam) * k + t).0.abs()).sum::<f32>() / s.len() as f32
}

/// Dò toạ độ từng trục (3 vòng), lưới 0,88–1,08 bước 0,005; `doi` = cũng dò dời ±6 mm bước 1 mm.
fn do_tim(c: &Chung, s: &[Vec3], tam: Vec3, doi: bool) -> (Vec3, Vec3, f32) {
    let (mut k, mut t) = (Vec3::ONE, Vec3::ZERO);
    for _ in 0..3 {
        for ax in 0..3 {
            let mut tot = (loi(c, s, tam, k, t), k[ax]);
            for i in 0..=40 {
                let mut k2 = k;
                k2[ax] = 0.88 + 0.005 * i as f32;
                let l = loi(c, s, tam, k2, t);
                if l < tot.0 { tot = (l, k2[ax]) }
            }
            k[ax] = tot.1;
            if doi {
                let mut tt = (loi(c, s, tam, k, t), t[ax]);
                for i in -6..=6 {
                    let mut t2 = t;
                    t2[ax] = i as f32 * 1e-3;
                    let l = loi(c, s, tam, k, t2);
                    if l < tt.0 { tt = (l, t2[ax]) }
                }
                t[ax] = tt.1;
            }
        }
    }
    (k, t, loi(c, s, tam, k, t))
}

pub fn chay(c: &Chung) -> String {
    let top = c.dm_m.dinh.iter().fold(f32::MIN, |a, p| a.max(p.y));
    let s: Vec<(Vec3, usize)> = c.dm_m.dinh.iter().filter_map(|&p| vung(p, c.hop, top).map(|v| (p, v))).collect();
    let mut ra = format!("đỉnh đầu mẫu {top:.4} m, đỉnh đầu nv {:.4} m; {} đỉnh da đầu\nvùng\tn\tTB có dấu mm\ttrung vị |d| mm\tp90 |d| mm\n", c.y_dinh, s.len());
    let ten = ["đỉnh", "trán", "bên", "gáy", "TẤT CẢ"];
    for v in 0..5 {
        let mut d: Vec<f32> = s.iter().filter(|e| v == 4 || e.1 == v).map(|e| c.kc.kc(e.0).0).collect();
        let (a, b, q) = thong_ke(&mut d);
        ra += &format!("{}\t{}\t{a:+.2}\t{b:.2}\t{q:.2}\n", ten[v], d.len());
    }
    let pts: Vec<Vec3> = s.iter().map(|e| e.0).collect();
    let tam = (c.hop.0 + c.hop.1) * 0.5;
    let l0 = loi(c, &pts, tam, Vec3::ONE, Vec3::ZERO);
    for doi in [false, true] {
        let (k, t, l) = do_tim(c, &pts, tam, doi);
        let mut d: Vec<f32> = pts.iter().map(|&p| c.kc.kc(tam + (p - tam) * k + t).0).collect();
        let (a, b, q) = thong_ke(&mut d);
        ra += &format!("co từng trục{} k=({:.3},{:.3},{:.3}) dời=({:.1},{:.1},{:.1}) mm: TB|d| {:.2} → {:.2} mm (giảm {:.0} %); TB có dấu {a:+.2}, trung vị {b:.2}, p90 {q:.2}\n",
            if doi { " + dời" } else { "" }, k.x, k.y, k.z, t.x * 1e3, t.y * 1e3, t.z * 1e3, l0 * 1e3, l * 1e3, 100.0 * (1.0 - l / l0));
    }
    ra
}
