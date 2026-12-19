//! Test XEM-3.2 (phần so Blender): so tiếp tuyến với MikkTSpace chuẩn của Blender.
//! Dữ liệu tham chiếu `dl/suzanne_mikk.txt` (do `dl/xuat_mikk.py` tạo): Suzanne tam giác hoá,
//! `calc_tangents()` của Blender 5.3, đã đổi trục Blender → glTF (x, z, −y) và v_glTF = 1 − v_Blender,
//! gộp góc trùng (đỉnh, uv). Chạy với `-- --nocapture` để xem số đo.

use xuong_ve::kieu::{tiep_tuyen, Vec2, Vec3};

fn xyz(t: &[f32; 4]) -> Vec3 {
    Vec3::new(t[0], t[1], t[2])
}

fn goc_do(a: Vec3, b: Vec3) -> f32 {
    a.normalize().dot(b.normalize()).clamp(-1.0, 1.0).acos().to_degrees()
}

fn doc_suzanne() -> (Vec<Vec3>, Vec<Vec3>, Vec<Vec2>, Vec<[u32; 3]>, Vec<[f32; 4]>) {
    let (mut p, mut n, mut uv, mut tam, mut tc) = (vec![], vec![], vec![], vec![], vec![]);
    for dong in include_str!("dl/suzanne_mikk.txt").lines() {
        let mut it = dong.split_whitespace();
        match it.next() {
            Some("v") => {
                let s: Vec<f32> = it.map(|x| x.parse().unwrap()).collect();
                p.push(Vec3::new(s[0], s[1], s[2]));
                n.push(Vec3::new(s[3], s[4], s[5]).normalize());
                uv.push(Vec2::new(s[6], s[7]));
                tc.push([s[8], s[9], s[10], s[11]]);
            }
            Some("f") => {
                let s: Vec<u32> = it.map(|x| x.parse().unwrap()).collect();
                tam.push([s[0], s[1], s[2]]);
            }
            _ => {}
        }
    }
    (p, n, uv, tam, tc)
}

#[test]
fn so_voi_blender_mikktspace() {
    let (p, n, uv, tam, chuan) = doc_suzanne();
    let t = tiep_tuyen(&p, &n, &uv, &tam);
    let mut goc: Vec<f32> = (0..p.len()).map(|i| goc_do(xyz(&t[i]), xyz(&chuan[i]))).collect();
    let dung_w = (0..p.len()).filter(|&i| t[i][3] == chuan[i][3]).count();
    let duoi5 = goc.iter().filter(|&&g| g <= 5.0).count();
    goc.sort_by(f32::total_cmp);
    let tl = |q: f32| goc[((goc.len() - 1) as f32 * q) as usize];
    let pt = 100.0 * duoi5 as f32 / p.len() as f32;
    println!(
        "Suzanne/Blender 5.3 ({} đỉnh, {} tam): {pt:.2}% đỉnh ≤ 5°, trung vị {:.3}°, p95 {:.3}°, max {:.3}°, w trùng {}/{}",
        p.len(), tam.len(), tl(0.5), tl(0.95), tl(1.0), dung_w, p.len()
    );
    assert!(pt >= 95.0);
}
