//! Test XEM-3.2: tiếp tuyến theo UV. In số đo (chạy với `-- --nocapture` để xem).
//! Cầu UV, tấm phẳng (dấu tay), ca hỏng, tốc độ. Phần so Blender ở `tiep_tuyen_blender.rs`.

use std::f32::consts::PI;
use xuong_ve::kieu::{tiep_tuyen, Vec2, Vec3};

fn xyz(t: &[f32; 4]) -> Vec3 {
    Vec3::new(t[0], t[1], t[2])
}

fn goc_do(a: Vec3, b: Vec3) -> f32 {
    a.normalize().dot(b.normalize()).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Cầu UV bỏ hai cực: vòng j = 1..=nv−1, cột i = 0..=nu (cột cuối trùng cột đầu, u = 1: đường nối UV).
/// Trả (vị trí, pháp, uv, tam, ∂p/∂u giải tích, −∂p/∂v_glTF giải tích).
#[allow(clippy::type_complexity)]
fn cau_uv(nu: usize, nv: usize) -> (Vec<Vec3>, Vec<Vec3>, Vec<Vec2>, Vec<[u32; 3]>, Vec<Vec3>, Vec<Vec3>) {
    let (mut p, mut uv, mut du, mut dv) = (vec![], vec![], vec![], vec![]);
    for j in 1..nv {
        let th = PI * j as f32 / nv as f32;
        for i in 0..=nu {
            let ph = 2.0 * PI * i as f32 / nu as f32;
            p.push(Vec3::new(th.sin() * ph.cos(), th.cos(), -th.sin() * ph.sin()));
            uv.push(Vec2::new(i as f32 / nu as f32, j as f32 / nv as f32));
            du.push(Vec3::new(-ph.sin(), 0.0, -ph.cos()));
            // v_glTF tăng theo θ → −∂p/∂v_glTF ∝ −∂p/∂θ.
            dv.push(-Vec3::new(th.cos() * ph.cos(), -th.sin(), -th.cos() * ph.sin()));
        }
    }
    let n: Vec<Vec3> = p.iter().map(|q| q.normalize()).collect();
    let mut tam = vec![];
    let hang = nu + 1;
    for j in 0..nv - 2 {
        for i in 0..nu {
            let a = (j * hang + i) as u32;
            let (b, c, d) = (a + 1, a + 1 + hang as u32, a + hang as u32);
            for t in [[a, b, c], [a, c, d]] {
                let [x, y, z] = t.map(|k| p[k as usize]);
                let ngoai = (y - x).cross(z - x).dot(x + y + z) > 0.0;
                tam.push(if ngoai { t } else { [t[0], t[2], t[1]] });
            }
        }
    }
    (p, n, uv, tam, du, dv)
}

fn kiem_cau(nu: usize, nv: usize) {
    let (p, n, uv, tam, du, dv) = cau_uv(nu, nv);
    let t = tiep_tuyen(&p, &n, &uv, &tam);
    assert_eq!(t.len(), p.len());
    let (mut max_dot, mut max_goc, mut max_noi, mut sai_w) = (0f32, 0f32, 0f32, 0);
    for i in 0..p.len() {
        let ti = xyz(&t[i]);
        max_dot = max_dot.max(ti.dot(n[i]).abs());
        let g = goc_do(ti, du[i]);
        // Cột i = 0 và i = nu là đường nối UV: đỉnh tách đôi, mỗi bản chỉ có tam giác một phía.
        if i % (nu + 1) == 0 || i % (nu + 1) == nu {
            max_noi = max_noi.max(g);
        } else {
            max_goc = max_goc.max(g);
        }
        if (n[i].cross(ti) * t[i][3]).dot(dv[i]) <= 0.0 {
            sai_w += 1;
        }
    }
    // Đỉnh đường nối chỉ thấy dây cung một phía → lệch đúng nửa bước kinh độ 180°/nu (MikkTSpace cũng vậy
    // vì nó cũng không gộp đỉnh khác UV).
    let nua_buoc = 180.0 / nu as f32;
    println!(
        "cầu {nu}x{nv} ({} đỉnh): max|dot(T,N)| = {max_dot:.2e}, max góc lệch ∂p/∂u: ngoài đường nối {max_goc:.4}°, \
         trên đường nối {max_noi:.4}° (nửa bước {nua_buoc:.3}°), sai dấu w = {sai_w}",
        p.len()
    );
    assert!(max_dot < 1e-4);
    assert!(max_goc <= 2.0);
    assert!(max_noi <= nua_buoc + 0.05);
    if nua_buoc <= 2.0 {
        assert!(max_noi <= 2.0);
    }
    assert_eq!(sai_w, 0);
}

#[test]
fn cau_uv_vuong_goc_va_dung_huong() {
    kiem_cau(32, 16);
    kiem_cau(64, 32);
    kiem_cau(128, 64);
}

/// Lưới phẳng z = 0 nhìn +z, (k+1)×(k+1) đỉnh; uv do hàm `f` cho.
fn tam_phang(k: usize, f: impl Fn(f32, f32) -> Vec2) -> (Vec<Vec3>, Vec<Vec3>, Vec<Vec2>, Vec<[u32; 3]>) {
    let (mut p, mut uv, mut tam) = (vec![], vec![], vec![]);
    for j in 0..=k {
        for i in 0..=k {
            let (x, y) = (i as f32 / k as f32, j as f32 / k as f32);
            p.push(Vec3::new(x, y, 0.0));
            uv.push(f(x, y));
        }
    }
    for j in 0..k {
        for i in 0..k {
            let a = (j * (k + 1) + i) as u32;
            let (b, c, d) = (a + 1, a + 2 + k as u32, a + 1 + k as u32);
            tam.push([a, b, c]);
            tam.push([a, c, d]);
        }
    }
    let n = vec![Vec3::Z; p.len()];
    (p, n, uv, tam)
}

#[test]
fn tam_phang_dau_tay() {
    // Không lật: u theo +x, v_glTF theo −y (ảnh gốc trên trái) → w = +1, T = +x.
    let (p, n, uv, tam) = tam_phang(4, |x, y| Vec2::new(x, 1.0 - y));
    let t = tiep_tuyen(&p, &n, &uv, &tam);
    assert!(t.iter().all(|t| t[3] == 1.0 && goc_do(xyz(t), Vec3::X) < 1e-3));
    // Lật gương u → w = −1, T = −x.
    let (p, n, uv, tam) = tam_phang(4, |x, y| Vec2::new(1.0 - x, 1.0 - y));
    let t = tiep_tuyen(&p, &n, &uv, &tam);
    assert!(t.iter().all(|t| t[3] == -1.0 && goc_do(xyz(t), -Vec3::X) < 1e-3));
    println!("tấm phẳng: không lật w = +1, lật u w = −1 (đúng mọi đỉnh)");
}

fn hop_le(t: &[[f32; 4]], n_mong: usize, phap: &[Vec3], ca: &str) {
    assert_eq!(t.len(), n_mong, "{ca}: sai độ dài");
    for (i, v) in t.iter().enumerate() {
        assert!(v.iter().all(|x| x.is_finite()), "{ca}: NaN ở đỉnh {i}");
        assert!((xyz(v).length() - 1.0).abs() <= 1e-4, "{ca}: |T| ≠ 1 ở đỉnh {i}");
        assert!(v[3] == 1.0 || v[3] == -1.0, "{ca}: w ở đỉnh {i}");
        if let Some(n) = phap.get(i).filter(|n| n.is_finite() && (n.length() - 1.0).abs() < 1e-3) {
            assert!(xyz(v).dot(*n).abs() < 1e-4, "{ca}: T không ⟂ N ở đỉnh {i}");
        }
    }
}

#[test]
fn ca_hong_khong_panic() {
    let (p, n, uv, tam) = tam_phang(2, |x, y| Vec2::new(x, 1.0 - y));
    let np = p.len();
    hop_le(&tiep_tuyen(&[], &[], &[], &[]), 0, &[], "rỗng");
    hop_le(&tiep_tuyen(&p, &n, &uv, &[]), np, &n, "không tam giác");
    hop_le(&tiep_tuyen(&p, &n, &uv, &[[0, 1, 999], [7, 7, 7]]), np, &n, "chỉ số ngoài mảng + tam suy biến");
    hop_le(&tiep_tuyen(&p, &n[..3], &uv, &tam), np, &n, "phap ngắn");
    hop_le(&tiep_tuyen(&p, &n, &uv[..2], &tam), np, &n, "uv ngắn");
    hop_le(&tiep_tuyen(&p, &n, &vec![Vec2::splat(0.5); np], &tam), np, &n, "UV trùng một điểm");
    let uv_thang: Vec<Vec2> = p.iter().map(|q| Vec2::new(q.x, q.x)).collect();
    hop_le(&tiep_tuyen(&p, &n, &uv_thang, &tam), np, &n, "UV thẳng hàng");
    let p_thang: Vec<Vec3> = p.iter().map(|q| Vec3::new(q.x, 0.0, 0.0)).collect();
    hop_le(&tiep_tuyen(&p_thang, &n, &uv, &tam), np, &n, "tam giác thẳng hàng");
    let mut p_co_le = p.clone();
    p_co_le.push(Vec3::new(5.0, 5.0, 5.0));
    let mut n_co_le = n.clone();
    n_co_le.push(Vec3::new(0.0, 0.0, -1.0));
    hop_le(&tiep_tuyen(&p_co_le, &n_co_le, &uv, &tam), np + 1, &n_co_le, "đỉnh lẻ không thuộc tam");
    let n_x = vec![Vec3::X; np];
    hop_le(&tiep_tuyen(&p, &n_x, &uv, &tam), np, &n_x, "pháp tuyến ∥ tiếp tuyến");
    let n_0 = vec![Vec3::ZERO; np];
    hop_le(&tiep_tuyen(&p, &n_0, &uv, &tam), np, &[], "pháp tuyến 0");
    let mut p_nan = p.clone();
    p_nan[4] = Vec3::NAN;
    let mut uv_nan = uv.clone();
    uv_nan[1] = Vec2::new(f32::INFINITY, 0.0);
    hop_le(&tiep_tuyen(&p_nan, &n, &uv_nan, &tam), np, &n, "NaN/vô cực");
    let p_nho: Vec<Vec3> = p.iter().map(|q| *q * 1e-9).collect();
    hop_le(&tiep_tuyen(&p_nho, &n, &uv, &tam), np, &n, "lưới siêu nhỏ");
    println!("ca hỏng: 13 ca đều không panic, không NaN, |T| = 1 ± 1e-4");
}

#[test]
fn toc_do_100k_dinh() {
    let k = 316;
    let (mut p, _, uv, tam) = tam_phang(k, |x, y| Vec2::new(x, 1.0 - y));
    for q in &mut p {
        q.z = 0.1 * (6.0 * q.x).sin() * (4.0 * q.y).cos();
    }
    let n = vec![Vec3::Z; p.len()];
    let bd = std::time::Instant::now();
    let t = tiep_tuyen(&p, &n, &uv, &tam);
    println!("tốc độ: {} đỉnh / {} tam giác: {:.1} ms (bản build hiện tại)", t.len(), tam.len(), bd.elapsed().as_secs_f64() * 1e3);
    hop_le(&t, p.len(), &n, "tốc độ");
}
