//! Kiểm ĐỘC LẬP XEM-3.2 (agent kiểm, không phải tác giả): cầu/trụ/xuyến có UV giải tích, bất biến,
//! so MikkTSpace của Blender (Suzanne + 2 lưới sinh ở `kiem/anh_moi/kiem_xem_3_2`), ca hỏng.
//! Chạy `-- --nocapture` để xem số đo.

use std::f64::consts::{PI, TAU};
use xuong_ve::kieu::{tiep_tuyen, Quat, Vec2, Vec3};

type Luoi = (Vec<Vec3>, Vec<Vec3>, Vec<Vec2>, Vec<[u32; 3]>);
type F3 = [f64; 3];
type HamMat = dyn Fn(f64, f64) -> (F3, F3);

fn t3(t: &[f32; 4]) -> Vec3 { Vec3::new(t[0], t[1], t[2]) }
fn v3(a: F3) -> Vec3 { Vec3::new(a[0] as f32, a[1] as f32, a[2] as f32) }
/// Góc (độ) bằng atan2(|a×b|, a·b): chính xác cả khi góc rất nhỏ.
fn goc(a: Vec3, b: Vec3) -> f32 { a.cross(b).length().atan2(a.dot(b)).to_degrees() }

/// Lưới (nu+1)×(nv+1) theo (u, v_glTF) ∈ [0,1]², đỉnh trùng ở đường nối; trả lưới + ∂p/∂u, ∂p/∂v_glTF
/// giải tích (sai phân trung tâm f64). Đường chéo quad b–d (tác giả dùng a–c).
fn luoi(nu: usize, nv: usize, f: &HamMat) -> (Luoi, Vec<Vec3>, Vec<Vec3>) {
    let (mut p, mut n, mut uv, mut du, mut dv) = (vec![], vec![], vec![], vec![], vec![]);
    let h = 1e-6;
    let sai = |a: F3, b: F3| v3([0, 1, 2].map(|c| (a[c] - b[c]) / (2.0 * h)));
    for j in 0..=nv {
        for i in 0..=nu {
            let (u, v) = (i as f64 / nu as f64, j as f64 / nv as f64);
            let (q, m) = f(u, v);
            p.push(v3(q));
            n.push(v3(m).normalize());
            uv.push(Vec2::new(u as f32, v as f32));
            du.push(sai(f(u + h, v).0, f(u - h, v).0));
            dv.push(sai(f(u, v + h).0, f(u, v - h).0));
        }
    }
    let k = |i: usize, j: usize| (j * (nu + 1) + i) as u32;
    let mut tam = vec![];
    for j in 0..nv {
        for i in 0..nu {
            let (a, b, c, d) = (k(i, j), k(i + 1, j), k(i + 1, j + 1), k(i, j + 1));
            for t in [[a, b, d], [b, c, d]] {
                let [x, y, z] = t.map(|e| p[e as usize]);
                let m = t.iter().map(|&e| n[e as usize]).sum::<Vec3>();
                tam.push(if (y - x).cross(z - x).dot(m) >= 0.0 { t } else { [t[0], t[2], t[1]] });
            }
        }
    }
    ((p, n, uv, tam), du, dv)
}

// Hình mẫu (vị trí, pháp tuyến ngoài) theo (u, v_glTF); v_glTF tăng thì điểm đi xuống/ra sau.
fn cau(u: f64, v: f64) -> (F3, F3) {
    let (f, t) = (TAU * u, PI * v);
    ([t.sin() * f.sin(), t.cos(), t.sin() * f.cos()], [t.sin() * f.sin(), t.cos(), t.sin() * f.cos()])
}
fn tru(u: f64, v: f64) -> (F3, F3) { ([(TAU * u).sin(), 1.0 - 2.0 * v, (TAU * u).cos()], [(TAU * u).sin(), 0.0, (TAU * u).cos()]) }
fn xuyen(u: f64, v: f64) -> (F3, F3) {
    let (a, b, r) = (TAU * u, TAU * v, 1.0 + 0.35 * (TAU * v).cos());
    ([r * a.sin(), -0.35 * b.sin(), r * a.cos()], [b.cos() * a.sin(), -b.sin(), b.cos() * a.cos()])
}

/// Số đo: [max|T·N|, max||T|−1|, góc max thường, đường nối, vành cực, số w sai, góc max B vs −∂p/∂v_glTF].
fn do_luoi(ten: &str, nu: usize, nv: usize, f: &HamMat, cuc: bool) -> [f32; 7] {
    let ((p, n, uv, tam), du, dv) = luoi(nu, nv, f);
    let t = tiep_tuyen(&p, &n, &uv, &tam);
    assert_eq!(t.len(), p.len());
    let mut s = [0f32; 7];
    for k in 0..p.len() {
        let (i, j, ti) = (k % (nu + 1), k / (nu + 1), t3(&t[k]));
        s[0] = s[0].max(ti.dot(n[k]).abs());
        s[1] = s[1].max((ti.length() - 1.0).abs());
        if du[k].length() < 1e-4 { continue; } // điểm cực: ∂p/∂u = 0, không có hướng chuẩn
        let o = if i == 0 || i == nu { 3 } else if cuc && (j == 1 || j == nv - 1) { 4 } else { 2 };
        s[o] = s[o].max(goc(ti, du[k]));
        let w = if n[k].cross(du[k]).dot(-dv[k]) >= 0.0 { 1.0 } else { -1.0 };
        s[5] += (t[k][3] != w) as u8 as f32;
        s[6] = s[6].max(goc(n[k].cross(ti) * t[k][3], -dv[k]));
    }
    println!("{ten}: |T·N|max {:.2e}, ||T|-1|max {:.2e}, góc thường {:.4}°, đường nối {:.4}° (nửa bước {:.4}°), vành cực {:.4}°, w sai {}, B lệch max {:.4}°",
        s[0], s[1], s[2], s[3], 180.0 / nu as f32, s[4], s[5], s[6]);
    s
}

#[test]
fn cau_tru_xuyen() {
    let hinh: [(&str, usize, usize, &HamMat, bool); 4] =
        [("cầu", 48, 24, &cau, true), ("cầu", 96, 48, &cau, true), ("trụ", 64, 8, &tru, false), ("xuyến", 72, 36, &xuyen, false)];
    for (ten, nu, nv, f, cuc) in hinh {
        let s = do_luoi(&format!("{ten} {nu}×{nv}"), nu, nv, f, cuc);
        assert!(s[0] < 1e-4 && s[1] < 1e-4 && s[2] <= 2.0 && s[4] <= 2.0 && s[5] == 0.0, "{ten}");
        assert!(s[3] <= 180.0 / nu as f32 + 1e-3 && s[6] <= 5.0, "{ten}");
    }
}

#[test]
fn bat_bien() {
    let ((p, n, uv, tam), _, _) = luoi(40, 20, &xuyen);
    let t0 = tiep_tuyen(&p, &n, &uv, &tam);
    let q = Quat::from_axis_angle(Vec3::new(1.0, 2.0, 3.0).normalize(), 0.7);
    let pq: Vec<Vec3> = p.iter().map(|x| q * *x + Vec3::new(0.3, -2.0, 5.0)).collect();
    let nq: Vec<Vec3> = n.iter().map(|x| q * *x).collect();
    let tx = tiep_tuyen(&pq, &nq, &uv, &tam);
    let xoay = (0..p.len()).map(|k| goc(q * t3(&t0[k]), t3(&tx[k])).to_radians()).fold(0f32, f32::max);
    let w_xoay = (0..p.len()).all(|k| t0[k][3] == tx[k][3]);
    let lech = |a: &[[f32; 4]]| a.iter().zip(&t0).flat_map(|(x, y)| (0..4).map(move |c| (x[c] - y[c]).abs())).fold(0f32, f32::max);
    let dao: Vec<[u32; 3]> = tam.iter().rev().copied().collect();
    let l_dao = lech(&tiep_tuyen(&p, &n, &uv, &dao));
    let vong: Vec<[u32; 3]> = tam.iter().map(|t| [t[1], t[2], t[0]]).collect();
    let l_vong = lech(&tiep_tuyen(&p, &n, &uv, &vong));
    let uv_tt: Vec<Vec2> = uv.iter().map(|x| Vec2::new(x.x + 0.3, x.y)).collect();
    let l_tt = lech(&tiep_tuyen(&p, &n, &uv_tt, &tam));
    let uv_g: Vec<Vec2> = uv.iter().map(|x| Vec2::new(1.0 - x.x, x.y)).collect();
    let tg = tiep_tuyen(&p, &n, &uv_g, &tam);
    let w_doi = (0..p.len()).all(|k| tg[k][3] == -t0[k][3]);
    let g_guong = (0..p.len()).map(|k| goc(-t3(&t0[k]), t3(&tg[k]))).fold(0f32, f32::max);
    println!("bất biến (xuyến 40×20): xoay lệch {xoay:.2e} rad, w giữ {w_xoay}; đảo mảng tam {l_dao:.2e}; xoay vòng góc {l_vong:.2e}; u+0.3 {l_tt:.2e}; gương u: w đổi dấu {w_doi}, T vs −T {g_guong:.2e}°");
    assert!(xoay <= 1e-3 && w_xoay && l_dao <= 1e-5 && l_tt <= 1e-4 && w_doi && g_guong <= 0.05);
}

/// Đọc file định dạng `xuat_mikk.py`: `v px py pz nx ny nz u v tx ty tz w` + `f a b c`.
fn doc(duong: &str) -> (Luoi, Vec<[f32; 4]>) {
    let (mut p, mut n, mut uv, mut tam, mut tc) = (vec![], vec![], vec![], vec![], vec![]);
    for dong in std::fs::read_to_string(duong).expect(duong).lines() {
        let mut it = dong.split_whitespace();
        let tag = it.next();
        let s: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
        if tag == Some("v") {
            (p.push(Vec3::new(s[0], s[1], s[2])), n.push(Vec3::new(s[3], s[4], s[5]).normalize()));
            (uv.push(Vec2::new(s[6], s[7])), tc.push([s[8], s[9], s[10], s[11]]));
        } else if tag == Some("f") {
            tam.push([s[0] as u32, s[1] as u32, s[2] as u32]);
        }
    }
    ((p, n, uv, tam), tc)
}

#[test]
fn so_blender() {
    let goc_ = concat!(env!("CARGO_MANIFEST_DIR"), "/");
    let tep = ["tests/dl/suzanne_mikk.txt", "../../kiem/anh_moi/kiem_xem_3_2/xuyen_mikk.txt", "../../kiem/anh_moi/kiem_xem_3_2/ico_mikk.txt"];
    for ten in tep {
        let ((p, n, uv, tam), bl) = doc(&format!("{goc_}{ten}"));
        let t = tiep_tuyen(&p, &n, &uv, &tam);
        let mut g: Vec<f32> = (0..p.len()).map(|k| goc(t3(&t[k]), t3(&bl[k]))).collect();
        let duoi5 = g.iter().filter(|&&x| x <= 5.0).count() as f32 / p.len() as f32 * 100.0;
        let w = (0..p.len()).filter(|&k| t[k][3] == bl[k][3]).count() as f32 / p.len() as f32 * 100.0;
        g.sort_by(f32::total_cmp);
        // Kiểm đổi trục/lật v của script: so dấu T_Blender với ∂p/∂u mặt và B_Blender với −∂p/∂v_glTF mặt.
        let (mut goc_dung, mut tong, mut dotn) = (0usize, 0usize, 0f32);
        for tr in &tam {
            let [a, b, c] = tr.map(|i| i as usize);
            let (e1, e2, d1, d2) = (p[b] - p[a], p[c] - p[a], uv[b] - uv[a], uv[c] - uv[a]);
            let r = d1.x * d2.y - d2.x * d1.y;
            if r.abs() < 1e-9 { continue; }
            let (fu, fv) = ((e1 * d2.y - e2 * d1.y) / r, (e2 * d1.x - e1 * d2.x) / r);
            for k in [a, b, c] {
                let (tb, bb) = (t3(&bl[k]), n[k].cross(t3(&bl[k])) * bl[k][3]);
                goc_dung += (tb.dot(fu) > 0.0 && bb.dot(-fv) > 0.0) as usize;
                tong += 1;
                dotn = dotn.max(tb.dot(n[k]).abs());
            }
        }
        let truc = goc_dung as f32 / tong as f32 * 100.0;
        println!("{ten} ({} đỉnh): {duoi5:.2}% ≤5°, trung vị {:.3}°, p95 {:.3}°, max {:.2}°, w trùng {w:.2}%; quy ước file: {truc:.2}% góc tam giác khớp dấu T/B, |T_bl·N|max {dotn:.1e}",
            p.len(), g[g.len() / 2], g[(g.len() - 1) * 95 / 100], g[g.len() - 1]);
        assert!(duoi5 >= 95.0 && truc >= 95.0, "{ten}");
    }
}

#[test]
fn ca_hong() {
    let kiem = |ten: &str, p: &[Vec3], n: &[Vec3], uv: &[Vec2], tam: &[[u32; 3]]| {
        let t = tiep_tuyen(p, n, uv, tam);
        assert_eq!(t.len(), p.len(), "{ten}");
        for x in &t {
            let ok = x.iter().all(|c| c.is_finite()) && (t3(x).length() - 1.0).abs() <= 1e-4 && x[3].abs() == 1.0;
            assert!(ok, "{ten}: {x:?}");
        }
    };
    let p = vec![Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::new(1.0, 1.0, 0.0), Vec3::Z];
    let n = vec![Vec3::Z; 5];
    let uv: Vec<Vec2> = p.iter().map(|x| Vec2::new(x.x, -x.y)).collect();
    let tam = [[0, 1, 2], [1, 3, 2]];
    let nan = |mut v: Vec<Vec3>| { v[1].x = f32::NAN; v };
    let uv_nan: Vec<Vec2> = uv.iter().enumerate().map(|(i, x)| if i == 2 { Vec2::NAN } else { *x }).collect();
    kiem("rỗng", &[], &[], &[], &[]);
    kiem("không tam", &p, &n, &uv, &[]);
    kiem("phap ngắn", &p, &n[..2], &uv, &tam);
    kiem("uv ngắn", &p, &n, &uv[..2], &tam);
    kiem("chỉ số ngoài", &p, &n, &uv, &[[0, 1, 99], [u32::MAX, 0, 1], [0, 1, 2]]);
    kiem("NaN vị trí", &nan(p.clone()), &n, &uv, &tam);
    kiem("NaN pháp", &p, &nan(n.clone()), &uv, &tam);
    kiem("NaN uv", &p, &n, &uv_nan, &tam);
    kiem("pháp 0", &p, &[Vec3::ZERO; 5], &uv, &tam);
    kiem("uv toàn 0", &p, &n, &[Vec2::ZERO; 5], &tam);
    kiem("tam suy biến", &[Vec3::ZERO, Vec3::X, Vec3::X * 2.0], &[Vec3::Z; 3], &uv[..3], &[[0, 1, 2], [0, 0, 1]]);
    kiem("cỡ 1e-20", &p.iter().map(|x| *x * 1e-20).collect::<Vec<_>>(), &n, &uv, &tam);
    kiem("cỡ 1e30", &p.iter().map(|x| *x * 1e30).collect::<Vec<_>>(), &n, &uv, &tam);
    kiem("vô cùng", &[Vec3::INFINITY; 3], &[Vec3::INFINITY; 3], &uv[..3], &[[0, 1, 2]]);
    println!("ca hỏng: 14 ca không panic/NaN; đỉnh mồ côi 4 → {:?}", tiep_tuyen(&p, &n, &uv, &tam)[4]);
}
