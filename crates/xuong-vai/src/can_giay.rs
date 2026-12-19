//! Dời cứng giày/ủng về bàn chân thân (2026-12-15, `ke_hoach/bao_cao/chan_doan_lech_ao_2026-12-15.md` bước B).
//! Giày là mảnh Cung nên vừa dáng chỉ đẩy ra, không bao giờ kéo về chân; tệp nguồn có thế đứng khác thân.
//!
//! Luật nhận GIÀY — chỉ hình học so với thân, không theo tên (cùng ngưỡng với luật giày của `lop_hinh`): mảnh Cung
//! có đáy ≤ sàn thân + `DAT_THAP` × cao thân VÀ đỉnh ≤ sàn thân + `CAO_GIAY` × cao thân (nằm sát đất, chỉ cao tới
//! gối). Mọi mảnh giày của bộ được tách thành thành phần liên thông (theo tam giác), các thành phần có hộp xz chồng
//! nhau (± `NOI_XZ`) gộp thành một CHIẾC (đế + thân + dây). Bàn chân thân = đỉnh thân thấp hơn sàn + `CHAN_Y` × cao
//! thân, chia hai bên theo tâm x của thân; tâm = giữa hộp xz. Mỗi chiếc dời x, z (giữ y) để tâm hộp xz phần đế (thấp
//! hơn đáy chiếc + `CHAN_Y` × cao thân) trùng tâm bàn chân: số chiếc = số bàn chân → ghép theo thứ tự x; một chiếc
//! (cả đôi dính liền) → về giữa hai bàn chân; khác → bàn chân gần nhất. Tất định, tuần tự.

use crate::kieu::{BoDo, LoaiManh, Vec3};
use crate::lop_hinh::{hop, CAO_GIAY, DAT_THAP};

/// Bề dày lớp "đáy" (% cao thân) dùng để lấy bàn chân thân và đế giày.
pub const CHAN_Y: f32 = 0.04;
/// Nới hộp xz (m) khi gộp thành phần liên thông thành một chiếc.
pub const NOI_XZ: f32 = 0.01;

/// Một chiếc giày đã dời: (tên mảnh đầu tiên của chiếc, số đỉnh, độ dời m).
pub type DoiGiay = (String, usize, Vec3);

fn goc(cha: &mut [usize], mut i: usize) -> usize {
    while cha[i] != i {
        cha[i] = cha[cha[i]];
        i = cha[i];
    }
    i
}

/// Các nhóm phần tử cùng gốc, theo thứ tự phần tử nhỏ nhất của nhóm (tất định).
fn nhom_theo_goc(cha: &mut [usize]) -> Vec<Vec<usize>> {
    let (mut chi_so, mut ra) = (vec![usize::MAX; cha.len()], Vec::<Vec<usize>>::new());
    for i in 0..cha.len() {
        let r = goc(cha, i);
        if chi_so[r] == usize::MAX {
            chi_so[r] = ra.len();
            ra.push(Vec::new());
        }
        ra[chi_so[r]].push(i);
    }
    ra
}

/// Tâm giữa hộp xz của các điểm (y = 0); rỗng → None.
fn tam_xz(ds: impl Iterator<Item = Vec3>) -> Option<Vec3> {
    let (lo, hi) = ds.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), p| (a.min(p), b.max(p)));
    lo.is_finite().then(|| Vec3::new((lo.x + hi.x) * 0.5, 0.0, (lo.z + hi.z) * 0.5))
}

/// Tâm bàn chân thân (0–2, theo x tăng dần).
pub fn ban_chan(than: &[Vec3]) -> Vec<Vec3> {
    let Some((lo, hi)) = hop(than) else { return Vec::new() };
    let (day, giua) = (lo.y + CHAN_Y * (hi.y - lo.y), (lo.x + hi.x) * 0.5);
    let ben = |s: f32| tam_xz(than.iter().copied().filter(|p| p.y <= day && s * (p.x - giua) >= 0.0));
    [-1.0, 1.0].into_iter().filter_map(ben).collect()
}

/// Nhận mảnh giày theo hình học (xem đầu tệp).
pub fn la_giay(m: &crate::kieu::Manh, san: f32, cao: f32) -> bool {
    m.loai == LoaiManh::Cung && hop(&m.dinh).is_some_and(|(lo, hi)| lo.y <= san + DAT_THAP * cao && hi.y <= san + CAO_GIAY * cao)
}

/// Dời cứng từng chiếc giày của `bo` về bàn chân của thân `than` (đỉnh dáng nghỉ); trả các chiếc đã dời.
pub fn can_giay(bo: &mut BoDo, than: &[Vec3]) -> Vec<DoiGiay> {
    let (Some((tlo, thi)), chan) = (hop(than), ban_chan(than)) else { return Vec::new() };
    let cao = thi.y - tlo.y;
    // Thành phần liên thông của mọi mảnh giày: (mảnh, danh sách đỉnh).
    let mut tp: Vec<(usize, Vec<usize>)> = Vec::new();
    for (mi, m) in bo.manh.iter().enumerate().filter(|(_, m)| la_giay(m, tlo.y, cao)) {
        let mut cha: Vec<usize> = (0..m.dinh.len()).collect();
        for t in &m.tam {
            let (a, b, c) = (goc(&mut cha, t[0] as usize), goc(&mut cha, t[1] as usize), goc(&mut cha, t[2] as usize));
            cha[b] = a;
            let c = goc(&mut cha, c);
            cha[c] = a;
        }
        for ds in nhom_theo_goc(&mut cha) {
            tp.push((mi, ds));
        }
    }
    if tp.is_empty() || chan.is_empty() {
        return Vec::new();
    }
    // Gộp thành phần có hộp xz chồng nhau thành chiếc.
    let hop_tp: Vec<(Vec3, Vec3)> = tp.iter().map(|(mi, ds)| hop(&ds.iter().map(|&i| bo.manh[*mi].dinh[i]).collect::<Vec<_>>()).unwrap()).collect();
    let mut cha: Vec<usize> = (0..tp.len()).collect();
    for i in 0..tp.len() {
        for j in i + 1..tp.len() {
            let ((a0, a1), (b0, b1)) = (hop_tp[i], hop_tp[j]);
            let cham = a0.x <= b1.x + NOI_XZ && b0.x <= a1.x + NOI_XZ && a0.z <= b1.z + NOI_XZ && b0.z <= a1.z + NOI_XZ;
            if cham {
                let (ri, rj) = (goc(&mut cha, i), goc(&mut cha, j));
                cha[rj.max(ri)] = ri.min(rj);
            }
        }
    }
    let chiec = nhom_theo_goc(&mut cha);
    // Tâm đế mỗi chiếc, sắp theo x.
    let (tp_r, manh) = (&tp, &bo.manh);
    let diem = |c: &Vec<usize>| -> Vec<Vec3> { c.iter().flat_map(|&k| tp_r[k].1.iter().map(move |&i| manh[tp_r[k].0].dinh[i])).collect() };
    let mut de: Vec<(Vec3, usize)> = chiec
        .iter()
        .enumerate()
        .filter_map(|(k, c)| {
            let ds = diem(c);
            let day = ds.iter().map(|p| p.y).fold(f32::INFINITY, f32::min) + CHAN_Y * cao;
            tam_xz(ds.into_iter().filter(|p| p.y <= day)).map(|t| (t, k))
        })
        .collect();
    de.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    let giua = chan.iter().fold(Vec3::ZERO, |a, c| a + *c) / chan.len() as f32;
    let mut ra = Vec::new();
    for (vt, &(t, k)) in de.iter().enumerate() {
        let dich = if de.len() == chan.len() {
            chan[vt]
        } else if de.len() == 1 {
            giua
        } else {
            *chan.iter().min_by(|a, b| (**a - t).length().total_cmp(&(**b - t).length())).unwrap()
        };
        let doi = dich - t;
        let mut n = 0;
        for &tk in &chiec[k] {
            let (mi, ref ds) = tp[tk];
            ds.iter().for_each(|&i| bo.manh[mi].dinh[i] += doi);
            n += ds.len();
        }
        ra.push((bo.manh[tp[chiec[k][0]].0].ten.clone(), n, doi));
    }
    ra
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::Manh;

    /// Hộp đặc 8 đỉnh 12 tam giác (một thành phần liên thông).
    fn hop_luoi(lo: Vec3, hi: Vec3, bu: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let d = (0..8).map(|i| Vec3::new([lo.x, hi.x][i & 1], [lo.y, hi.y][(i >> 1) & 1], [lo.z, hi.z][i >> 2])).collect();
        let t = [[0, 1, 3], [0, 3, 2], [4, 5, 7], [4, 7, 6], [0, 1, 5], [0, 5, 4], [2, 3, 7], [2, 7, 6], [0, 2, 6], [0, 6, 4], [1, 3, 7], [1, 7, 5]];
        (d, t.iter().map(|t| t.map(|i| i + bu)).collect())
    }

    #[test]
    fn doi_giay_dung_ve_tung_ban_chan() {
        // Thân giả: hai cột chân ở x = ±0,1, z = 0, cao 1,6 m.
        let than: Vec<Vec3> = [-0.1f32, 0.1].iter().flat_map(|&x| (0..=16).flat_map(move |k| [-0.03f32, 0.03].map(|d| Vec3::new(x + d, k as f32 * 0.1, d)))).collect();
        // Một mảnh chứa cả đôi (hai khối rời), đứng rộng và lệch: x = -0,05 và 0,35, z = 0,2.
        let (mut d, mut t) = hop_luoi(Vec3::new(-0.09, 0.0, 0.08), Vec3::new(-0.01, 0.12, 0.32), 0);
        let (d2, t2) = hop_luoi(Vec3::new(0.31, 0.0, 0.08), Vec3::new(0.39, 0.12, 0.32), 8);
        d.extend(d2);
        t.extend(t2);
        let mut bo = BoDo { manh: vec![Manh { ten: "giay".into(), loai: LoaiManh::Cung, dinh: d, tam: t, ..Default::default() }], ..Default::default() };
        let ra = can_giay(&mut bo, &than);
        assert_eq!(ra.len(), 2, "{ra:?}");
        assert!((ra[0].2 - Vec3::new(-0.05, 0.0, -0.2)).length() < 1e-5 && (ra[1].2 - Vec3::new(-0.25, 0.0, -0.2)).length() < 1e-5, "{ra:?}");
        assert!(bo.manh[0].dinh.iter().all(|p| p.y == 0.0 || p.y == 0.12), "giữ y");
        // Mảnh Om ở cùng chỗ không phải giày.
        bo.manh[0].loai = LoaiManh::Om;
        assert!(can_giay(&mut bo, &than).is_empty());
    }
}
