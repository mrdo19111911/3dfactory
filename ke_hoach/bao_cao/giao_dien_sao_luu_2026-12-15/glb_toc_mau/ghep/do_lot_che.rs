//! Mặt nạ đồ lót: đỉnh nào có tia ra ngoài (theo pháp tuyến thân) cắt một tam giác của áo ngoài thì bị che.
//! Lưới ô 4 cm chứa tam giác áo; tia lùi vào 1 cm rồi dài 25 cm đi qua các ô, thử Möller–Trumbore hai mặt.
use crate::kieu::LuoiVe;
use std::collections::HashMap;
use xuong_kieu::kieu::Vec3;

/// Cỡ ô lưới tìm giao tia (m) và độ dài tia che (m).
const O: f32 = 0.04;
const TIA: f32 = 0.25;
/// Tia bắt đầu lùi vào trong chừng này (m): quần/váy ôm sát da hơn lớp đồ lót thì mặt áo nằm DƯỚI đỉnh lót, tia đi ra không
/// gặp. Đo (test `khong_lot_ra_sau_ao`): đỉnh lót có mặt áo dưới nó 1/2/3/4/6/10 mm = 31–44/35–56/38–59/41–60/48–63/53–64.
pub const LUI: f32 = 0.010;

fn o_cua(p: Vec3) -> [i32; 3] {
    [(p.x / O).floor() as i32, (p.y / O).floor() as i32, (p.z / O).floor() as i32]
}

/// Đỉnh nào có tia ra ngoài (theo pháp tuyến) cắt một tam giác của `ngoai`.
pub fn che_boi(vt: &[Vec3], ph: &[Vec3], ngoai: &[LuoiVe]) -> Vec<bool> {
    if ngoai.is_empty() {
        return vec![false; vt.len()];
    }
    let mut luoi: HashMap<[i32; 3], Vec<(u16, u32)>> = HashMap::new();
    for (k, l) in ngoai.iter().enumerate() {
        for (ti, t) in l.tam.iter().enumerate() {
            let p = t.map(|i| l.vi_tri[i as usize]);
            let (a, b) = (o_cua(p[0].min(p[1]).min(p[2])), o_cua(p[0].max(p[1]).max(p[2])));
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    for z in a[2]..=b[2] {
                        luoi.entry([x, y, z]).or_default().push((k as u16, ti as u32));
                    }
                }
            }
        }
    }
    vt.iter().zip(ph).map(|(&p, &n)| tia_cat(p - n * LUI, n, &luoi, ngoai)).collect()
}

fn tia_cat(g: Vec3, h: Vec3, luoi: &HashMap<[i32; 3], Vec<(u16, u32)>>, ngoai: &[LuoiVe]) -> bool {
    let dai = TIA + LUI;
    let buoc = (dai / (O * 0.5)) as i32;
    let mut cu = [i32::MIN; 3];
    for s in 0..=buoc {
        let o = o_cua(g + h * (s as f32 * O * 0.5));
        if o == cu {
            continue;
        }
        cu = o;
        for &(k, ti) in luoi.get(&o).into_iter().flatten() {
            let l = &ngoai[k as usize];
            let [a, b, c] = l.tam[ti as usize].map(|i| l.vi_tri[i as usize]);
            if giao(g, h, a, b, c).is_some_and(|t| t < dai) {
                return true;
            }
        }
    }
    false
}

/// Möller–Trumbore hai mặt: tham số `t ≥ 0` dọc tia, hoặc `None`.
fn giao(g: Vec3, h: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let p = h.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let ngh = 1.0 / det;
    let s = g - a;
    let u = s.dot(p) * ngh;
    let q = s.cross(e1);
    let v = h.dot(q) * ngh;
    let t = e2.dot(q) * ngh;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t >= 0.0).then_some(t)
}

