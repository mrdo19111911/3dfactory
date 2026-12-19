//! Mép khép của hai môi (Shrug): chọn đỉnh mỗi môi cách MẶT môi kia < `gan` ở lưới nghỉ, ghép mỗi đỉnh với điểm
//! gần nhất trên mặt môi kia (toạ độ trọng tâm, giữ cố định), rồi sửa để mỗi đỉnh giữ đúng độ lệch nghỉ tới điểm đó
//! (hai môi dời cùng nhau ở chỗ chạm). Hai môi cùng dời theo phần `ty_tren` / 1 − `ty_tren`; lặp kiểu Jacobi.

use crate::kieu::{LoiMat, Vec3};
use crate::moi_kieu::{HinhMoi, MepKhep};
use xuong_mat_hinh::be_mat::gan_nhat_tam;

/// Hộp miệng để chọn ứng viên: |s| < `HOP_DOC` × rộng miệng, |u| < `HOP_NGANG`.
const HOP_DOC: f32 = 0.27;
const HOP_NGANG: f32 = 1.144;
/// Số vòng khép tối đa và mức dừng (m).
const SO_VONG: usize = 300;
/// Hệ số tắt dần mỗi vòng (ghép điểm–mặt không đối ứng một–một nên bước đủ có thể dao động).
const TAT: f32 = 0.5;
/// Hệ số kéo về 0 mỗi vòng: hệ ràng buộc mép có thể mâu thuẫn (hai đỉnh cùng muốn nằm ngoài mặt nhau) → không có nó
/// lời giải trôi cả mép đi xa; có nó hội tụ về thoả hiệp bình phương nhỏ nhất có chặn.
const KEO: f32 = 0.02;
const DUNG: f32 = 1e-7;

/// (khoảng cách, tam giác, toạ độ trọng tâm) gần `p` nhất trong `tam`. Bỏ qua nhanh tam giác có cầu bao (tâm =
/// đỉnh đầu, bán kính = cạnh dài nhất) xa hơn kết quả tốt nhất hiện có.
fn gan_nhat(dinh: &[Vec3], tam: &[[u32; 3]], p: Vec3) -> Option<(f32, [u32; 3], [f32; 3])> {
    let mut tot: Option<(f32, [u32; 3], [f32; 3])> = None;
    for t in tam {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        let r = a.distance(b).max(a.distance(c));
        if tot.is_some_and(|x| p.distance(a) - r > x.0) {
            continue;
        }
        let (q, w) = gan_nhat_tam(p, a, b, c);
        let d = p.distance(q);
        if tot.is_none_or(|x| d < x.0) {
            tot = Some((d, *t, w));
        }
    }
    tot
}

/// Tam giác của một môi (ba đỉnh cùng nhãn, đều được `chon`).
fn tam_moi(tam: &[[u32; 3]], chon: &[bool], nhan: &[bool], tren: bool) -> Vec<[u32; 3]> {
    tam.iter().filter(|t| t.iter().all(|&i| chon[i as usize] && nhan[i as usize] == tren)).copied().collect()
}

/// Dựng mép khép trên lưới nghỉ `dinh` (h cần `u`, `s`, `tren`, `da`, `rong`).
pub fn mep_khep(h: &HinhMoi, dinh: &[Vec3], tam: &[[u32; 3]], gan: f32) -> MepKhep {
    let n = dinh.len().min(h.u.len()).min(h.da.len());
    let hop: Vec<bool> = (0..dinh.len())
        .map(|i| i < n && h.da[i] && h.s[i].abs() < HOP_DOC * h.rong && h.u[i].abs() < HOP_NGANG)
        .collect();
    let tam: Vec<[u32; 3]> = tam.iter().filter(|t| t.iter().all(|&i| (i as usize) < n)).copied().collect();
    // Vòng 1: đỉnh cách mặt môi kia (trong hộp) < gan.
    let (hop_tren, hop_duoi) = (tam_moi(&tam, &hop, &h.tren, true), tam_moi(&tam, &hop, &h.tren, false));
    let mep: Vec<bool> = (0..dinh.len())
        .map(|i| hop[i] && gan_nhat(dinh, if h.tren[i] { &hop_duoi } else { &hop_tren }, dinh[i]).is_some_and(|x| x.0 < gan))
        .collect();
    // Vòng 2: ghép với tam giác của môi kia có cả ba đỉnh thuộc mép (để khép lặp chỉ cần vị trí đỉnh mép).
    let (ds_tren, ds_duoi) = (tam_moi(&tam, &mep, &h.tren, true), tam_moi(&tam, &mep, &h.tren, false));
    let mut m = MepKhep::default();
    for i in (0..dinh.len()).filter(|&i| mep[i]) {
        let ds = if h.tren[i] { &ds_duoi } else { &ds_tren };
        if let Some((_, t, w)) = gan_nhat(dinh, ds, dinh[i]).filter(|x| x.0 < 2.0 * gan) {
            m.dinh.push(i as u32);
            m.tren.push(h.tren[i]);
            m.doi.push(t);
            m.bary.push(w);
        }
    }
    m
}

/// Dời từng đỉnh mép (thứ tự `m.dinh`) trên dáng `p` để độ lệch tới điểm tương ứng trở về đúng độ lệch ở lưới nghỉ
/// `nghi`. Môi trên đi phần `ty_tren` của phần dư, môi dưới phần còn lại. Lỗi khi chỉ số mép vượt `p` hoặc `nghi`.
pub fn khep_mep(m: &MepKhep, nghi: &[Vec3], p: &[Vec3], ty_tren: f32) -> Result<Vec<Vec3>, LoiMat> {
    let n = p.len().min(nghi.len());
    if m.dinh.iter().chain(m.doi.iter().flatten()).any(|&i| i as usize >= n) {
        return Err(LoiMat::KichThuoc { vat: "đỉnh mép khép".into(), can: m.dinh.len(), co: n });
    }
    let diem = |k: usize, vt: &dyn Fn(u32) -> Vec3| m.doi[k].iter().zip(&m.bary[k]).map(|(&j, &w)| vt(j) * w).sum::<Vec3>();
    let dich: Vec<Vec3> = (0..m.dinh.len()).map(|k| diem(k, &|i| nghi[i as usize]) - nghi[m.dinh[k] as usize]).collect();
    let mut vi = vec![u32::MAX; n];
    m.dinh.iter().enumerate().for_each(|(k, &i)| vi[i as usize] = k as u32);
    let mut d = vec![Vec3::ZERO; m.dinh.len()];
    let ty = ty_tren.clamp(0.0, 1.0);
    for _ in 0..SO_VONG {
        let vt = |i: u32| p[i as usize] + vi.get(i as usize).and_then(|&k| d.get(k as usize)).copied().unwrap_or(Vec3::ZERO);
        let them: Vec<Vec3> = (0..m.dinh.len())
            .map(|k| (diem(k, &vt) - vt(m.dinh[k]) - dich[k]) * (TAT * if m.tren[k] { ty } else { 1.0 - ty }))
            .collect();
        let lon = them.iter().map(|v| v.length()).fold(0.0, f32::max);
        d.iter_mut().zip(&them).for_each(|(a, b)| *a = *a * (1.0 - KEO) + *b);
        if lon < DUNG {
            break;
        }
    }
    Ok(d)
}
