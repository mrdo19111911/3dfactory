//! Mảnh đồ lót = nhóm đỉnh liên thông (thành phần có đỉnh cách nhau ≤ `GAN_NOI` gộp một mảnh, nên dây áo chạm thân áo đi theo
//! thân). Luật tam giác (cũ, đúng): giữ tam giác CHỈ KHI không đỉnh nào của nó bị áo ngoài che. Luật mảnh (D37): mảnh bị che quá
//! `NGUONG_CHE` thì ẩn cả mảnh, TRỪ khi phần ĐƯỢC BẢO VỆ của mảnh (mặt hướng ra trước +z và mặt hướng xuống −y: đáy dưới váy) còn hở quá
//! `LOT_BAO_VE_HO_TOI_DA` (khỏi lộ da trần mặt trước / đáy): khi đó mảnh đi theo luật tam giác. Hợp–tìm + lưới băm: O(N).
use std::collections::HashMap;
use xuong_kieu::kieu::Vec3;

/// Tỉ lệ đỉnh bị che của một mảnh, vượt mức này thì ẩn cả mảnh.
pub const NGUONG_CHE: f32 = 0.5;
/// Hai thành phần có đỉnh cách nhau ≤ chừng này (m) coi là chạm nhau, gộp một mảnh.
pub const GAN_NOI: f32 = 0.005;
/// Chốt an toàn: mảnh chỉ bị ẩn cả mảnh khi phần được bảo vệ (mặt trước + mặt dưới) còn hở (không bị áo che) không quá tỉ lệ
/// diện tích này; quá thì giữ mảnh (luật tam giác), vì ẩn đi sẽ để lộ da trần. Mặt bên (±x) và sau (−z) CHƯA được bảo vệ
/// (chờ người dùng quyết).
pub const LOT_BAO_VE_HO_TOI_DA: f32 = 0.10;
/// Hướng ra trước của người (hệ glTF: +z). Tam giác có pháp tuyến·TRUOC > `COS_HUONG` là "mặt trước", < −`COS_HUONG` là "mặt sau".
pub const TRUOC: Vec3 = Vec3::Z;
const COS_HUONG: f32 = 0.5;

/// Mặt trước / sau / sườn / dưới của một tam giác (thứ tự = chỉ số trong `ThongKe::ho`). Trước (+z trội) và Dưới (−y trội) là
/// phần được bảo vệ; trước ưu tiên hơn dưới.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Huong {
    Truoc,
    Sau,
    Suon,
    Duoi,
}

/// Đặc trưng hình học của tam giác ở dáng nghỉ (tính một lần).
#[derive(Clone, Copy, Debug)]
pub struct DacTam {
    pub dien_tich: f32,
    pub huong: Huong,
}

/// `vt` = vị trí nghỉ, `ph` = pháp tuyến ngoài của từng đỉnh (cùng chiều ra ngoài với da, không phụ thuộc chiều xoay tam giác).
pub fn dac_tam(vt: &[Vec3], ph: &[Vec3], tam: &[[u32; 3]]) -> Vec<DacTam> {
    tam.iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| vt[i as usize]);
            let pt = t.iter().map(|&i| ph[i as usize]).fold(Vec3::ZERO, |s, v| s + v).normalize_or_zero();
            let n = pt.dot(TRUOC);
            let huong = if n > COS_HUONG {
                Huong::Truoc
            } else if n < -COS_HUONG {
                Huong::Sau
            } else if pt.y < -COS_HUONG {
                Huong::Duoi
            } else {
                Huong::Suon
            };
            DacTam { dien_tich: (b - a).cross(c - a).length() * 0.5, huong }
        })
        .collect()
}

/// Số đo một mảnh.
#[derive(Clone, Debug, Default)]
pub struct ThongKe {
    pub dinh: usize,
    pub che: usize,
    pub tam: usize,
    /// Số tam giác còn lại nếu chỉ theo luật tam giác (giữ khi không đỉnh nào bị che).
    pub tam_luat_cu: usize,
    /// Diện tích mảnh (m²) và phần bị che (mỗi tam giác tính theo tỉ lệ đỉnh bị che).
    pub dt: f32,
    pub dt_che: f32,
    /// Diện tích còn hở (không bị che) theo hướng [trước, sau, sườn, dưới] (m²).
    pub ho: [f32; 4],
    /// Diện tích mặt trước / mặt dưới của mảnh (m²).
    pub dt_truoc: f32,
    pub dt_duoi: f32,
    /// Mảnh bị ẩn cả mảnh (che > `NGUONG_CHE` và phần được bảo vệ hở ≤ `LOT_BAO_VE_HO_TOI_DA`).
    pub an: bool,
}

impl ThongKe {
    /// Tỉ lệ diện tích bị che.
    pub fn ti_le_che_dt(&self) -> f32 {
        self.dt_che / self.dt.max(1e-12)
    }

    pub fn ti_le_che(&self) -> f32 {
        self.che as f32 / self.dinh.max(1) as f32
    }

    /// Tỉ lệ diện tích mặt trước còn hở (0 nếu mảnh không có mặt trước).
    pub fn ti_le_ho_truoc(&self) -> f32 {
        if self.dt_truoc > 0.0 { self.ho[0] / self.dt_truoc } else { 0.0 }
    }

    /// Tỉ lệ diện tích mặt dưới còn hở (0 nếu không có mặt dưới).
    pub fn ti_le_ho_duoi(&self) -> f32 {
        if self.dt_duoi > 0.0 { self.ho[3] / self.dt_duoi } else { 0.0 }
    }

    /// Tỉ lệ hở của phần được bảo vệ (trước + dưới); 0 nếu mảnh không có phần được bảo vệ.
    pub fn ti_le_ho_bao_ve(&self) -> f32 {
        let dt = self.dt_truoc + self.dt_duoi;
        if dt > 0.0 { (self.ho[0] + self.ho[3]) / dt } else { 0.0 }
    }
}

fn tim(cha: &mut [u32], mut x: u32) -> u32 {
    while cha[x as usize] != x {
        cha[x as usize] = cha[cha[x as usize] as usize];
        x = cha[x as usize];
    }
    x
}

fn gop(cha: &mut [u32], a: u32, b: u32) {
    let (a, b) = (tim(cha, a), tim(cha, b));
    if a != b {
        cha[a.max(b) as usize] = a.min(b);
    }
}

fn o_cua(p: Vec3, c: f32) -> [i32; 3] {
    [(p.x / c).floor() as i32, (p.y / c).floor() as i32, (p.z / c).floor() as i32]
}

/// Nhãn mảnh của từng đỉnh (đỉnh không thuộc tam giác nào: `u32::MAX`), số thành phần liên thông (trước khi gộp theo
/// khoảng cách) và số mảnh.
pub fn chia_manh(vt: &[Vec3], tam: &[[u32; 3]]) -> (Vec<u32>, usize, usize) {
    let mut cha: Vec<u32> = (0..vt.len() as u32).collect();
    let mut dung = vec![false; vt.len()];
    for t in tam {
        for &i in t {
            dung[i as usize] = true;
        }
        gop(&mut cha, t[0], t[1]);
        gop(&mut cha, t[0], t[2]);
    }
    let dem = |cha: &mut Vec<u32>| (0..vt.len() as u32).filter(|&i| dung[i as usize] && tim(cha, i) == i).count();
    let so_tp = dem(&mut cha);
    let mut luoi: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
    for i in (0..vt.len() as u32).filter(|&i| dung[i as usize]) {
        luoi.entry(o_cua(vt[i as usize], GAN_NOI)).or_default().push(i);
    }
    for i in (0..vt.len() as u32).filter(|&i| dung[i as usize]) {
        let o = o_cua(vt[i as usize], GAN_NOI);
        for (dx, dy, dz) in (-1..=1).flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| (x, y, z)))) {
            for &j in luoi.get(&[o[0] + dx, o[1] + dy, o[2] + dz]).into_iter().flatten() {
                if j > i && tim(&mut cha, i) != tim(&mut cha, j) && vt[i as usize].distance(vt[j as usize]) <= GAN_NOI {
                    gop(&mut cha, i, j);
                }
            }
        }
    }
    let so_manh = dem(&mut cha);
    let nhan = (0..vt.len() as u32).map(|i| if dung[i as usize] { tim(&mut cha, i) } else { u32::MAX }).collect();
    (nhan, so_tp, so_manh)
}

/// Tam giác nào giữ (cùng thứ tự `tam`) và số đo từng mảnh (xếp theo thứ tự mảnh xuất hiện đầu tiên trong `tam`).
/// `che[i]`: đỉnh i bị áo ngoài che; `dac`: đặc trưng từng tam giác (`dac_tam`).
pub fn loc(nhan: &[u32], tam: &[[u32; 3]], che: &[bool], dac: &[DacTam]) -> (Vec<bool>, Vec<ThongKe>) {
    let mut chi: HashMap<u32, usize> = HashMap::new();
    let mut tk: Vec<ThongKe> = Vec::new();
    let mut mot = |l: u32| *chi.entry(l).or_insert_with(|| { tk.push(ThongKe::default()); tk.len() - 1 });
    let ds: Vec<usize> = tam.iter().map(|t| mot(nhan[t[0] as usize])).collect();
    let mut thay = vec![false; nhan.len()];
    for ((t, &m), d) in tam.iter().zip(&ds).zip(dac) {
        let n_che = t.iter().filter(|&&i| che[i as usize]).count();
        let s = &mut tk[m];
        s.tam += 1;
        s.tam_luat_cu += usize::from(n_che == 0);
        s.dt += d.dien_tich;
        s.dt_che += d.dien_tich * n_che as f32 / 3.0;
        let h = d.huong as usize;
        s.ho[h] += d.dien_tich * (3 - n_che) as f32 / 3.0;
        match d.huong {
            Huong::Truoc => s.dt_truoc += d.dien_tich,
            Huong::Duoi => s.dt_duoi += d.dien_tich,
            _ => {}
        }
        for &i in t {
            if !std::mem::replace(&mut thay[i as usize], true) {
                s.dinh += 1;
                s.che += usize::from(che[i as usize]);
            }
        }
    }
    for s in &mut tk {
        s.an = s.ti_le_che() > NGUONG_CHE && s.ti_le_ho_bao_ve() <= LOT_BAO_VE_HO_TOI_DA;
    }
    let giu = tam.iter().zip(&ds).map(|(t, &m)| !tk[m].an && t.iter().all(|&i| !che[i as usize])).collect();
    (giu, tk)
}
