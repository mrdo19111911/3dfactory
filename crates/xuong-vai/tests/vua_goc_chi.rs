//! Chẩn đoán cho ĐỀ XUẤT luật kiểm đầu vào "sát đúng chi" (VAI-2.3, `#[ignore]`; KHÔNG sửa `kiem_dau_vao.rs`).
//! Mỗi đỉnh mảnh (tệp gốc đã co giãn theo chiều cao — đúng dữ liệu luật đầu vào thấy) → tam giác thân gần nhất →
//! xương trội (trọng số da lớn nhất của đỉnh thân đầu tam giác). Theo từng xương: tỉ lệ đỉnh và ĐỘ BAO QUANH = số ô
//! góc (12 ô quanh trục xương) có đỉnh / 12. Mảnh ôm thật BAO QUANH đoạn chi/thân nó nằm sát (áo quanh ngực, găng
//! quanh cổ tay); mảnh nằm áp một phía của phần thân khác (găng đặt trước bụng) chỉ phủ vài ô.
//! Điểm mảnh = Σ_xương tỉ lệ đỉnh × độ bao. In cho mọi mảnh của 3 bộ chuẩn. Chạy:
//! `cargo test --release --offline -p xuong-vai --test vua_goc_chi -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_vua::mac;
use xuong_vai::gian_vuot::ThanNghi;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::ti_le_cao;

const BO: [&str; 3] = ["vay_xanh_mu", "do_chien", "bo_cong_so"];
const O: usize = 12;

#[test]
#[ignore = "chẩn đoán GLB thật"]
fn sat_dung_chi() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let than = mac(&t.nv);
    let tn = ThanNghi::moi(than.dinh, than.tam);
    let (da, xs) = (than.da, &t.nv.khung.xuong);
    // Xương trội mỗi đỉnh thân.
    let troi: Vec<usize> = (0..than.dinh.len())
        .map(|i| {
            let (a, b) = (da.con_tro[i] as usize, da.con_tro[i + 1] as usize);
            (a..b).max_by(|x, y| da.trong_so[*x].total_cmp(&da.trong_so[*y]).then(y.cmp(x))).map_or(0, |k| da.xuong[k] as usize)
        })
        .collect();
    let kho = KhoThat::mo();
    for ten in BO {
        let (mut bo, cao) = kho.nap(ten).expect("nạp");
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let s = ti_le_cao(&than, cao);
        for m in &bo.manh {
            // (xương → (số đỉnh, cờ ô góc)).
            let mut theo: Vec<(usize, u32, [bool; O])> = Vec::new();
            let mut n = 0u32;
            for &p0 in &m.dinh {
                let p = p0 * s;
                let Some(ti) = tn.gan_nhat(p, 0.5) else { continue };
                let b = troi[than.tam[ti as usize][0] as usize];
                let x = &xs[b];
                let (dau, truc) = (x.nghi.w_axis.truncate(), x.nghi.y_axis.truncate().normalize_or_zero());
                let u = truc.any_orthonormal_vector();
                let v = truc.cross(u);
                let r = p - dau - truc * (p - dau).dot(truc).clamp(0.0, x.dai.max(1e-4));
                let g = r.dot(v).atan2(r.dot(u));
                let o = (((g + std::f32::consts::PI) / std::f32::consts::TAU * O as f32) as usize).min(O - 1);
                n += 1;
                match theo.iter_mut().find(|e| e.0 == b) {
                    Some(e) => (e.1 += 1, e.2[o] = true).1,
                    None => theo.push((b, 1, { let mut c = [false; O]; c[o] = true; c })),
                }
            }
            theo.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            let bao = |e: &(usize, u32, [bool; O])| e.2.iter().filter(|&&c| c).count() as f32 / O as f32;
            let diem: f32 = theo.iter().map(|e| e.1 as f32 / n.max(1) as f32 * bao(e)).sum();
            let dau: Vec<String> = theo.iter().take(3).map(|e| format!("{} {:.0}% bao {:.2}", xs[e.0].ten, e.1 as f32 * 100.0 / n.max(1) as f32, bao(e))).collect();
            println!("{ten:>12} {:<40} {:?} điểm bao {diem:.2} | {}", m.ten, m.loai, dau.join("; "));
        }
    }
}
