//! Sợi bám da mặt: lông mi (đọc `long_mi.*` của nguồn) và lông mày (nguồn không có → sinh theo cung mày).
//!
//! Mỗi điểm sợi gắn vào MỘT tam giác da: trọng tâm + độ lệch trong khung của tam giác (cạnh, pháp tuyến nội suy).
//! Lông mi: cả sợi gắn theo tam giác ở gốc → quay cứng theo bờ mí khi chớp. Lông mày: từng điểm gắn riêng → ôm da
//! khi nhướn, cau. Không ghi cứng chỉ số đỉnh: gốc mi = tam giác da mặt gần nhất; cung mày đi qua ba mốc `joint_brow`.
use crate::kieu::LuoiVe;
use std::path::Path;
use xuong_kieu::kieu::{phap_tuyen, KhopRigify, Vec3};
use xuong_mat_hinh::be_mat::gan_nhat_tam;
use xuong_ve::toc_soi_luoi::{luoi_soi_ma, ma_tu_dinh_danh};

/// Số điểm mỗi sợi sau khi lấy mẫu lại.
pub const DIEM: usize = 6;
/// Số sợi lông mày mỗi bên.
const MAY_SOI: u32 = 800;

/// Một điểm gắn vào tam giác da.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiemBam {
    pub tam: [u32; 3],
    pub w: [f32; 3],
    /// Lệch trong khung (cạnh ab, pháp tuyến, tích có hướng), m.
    pub lech: Vec3,
}

/// Nhiều sợi cùng số điểm.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoSoi {
    pub diem: Vec<DiemBam>,
    /// Bề rộng ở gốc (m).
    pub rong: f32,
    /// Góc quay dải quanh sợi so với mặt da (rad): sợi dựng khỏi da cần nghiêng để nhìn từ bên vẫn thấy.
    pub nghieng: f32,
    ma: Vec<u32>,
}

/// Gốc + khung (cạnh, pháp tuyến, tích có hướng) của điểm bám trên thân hiện tại.
pub fn khung(tam: [u32; 3], w: [f32; 3], dinh: &[Vec3], phap: &[Vec3]) -> (Vec3, [Vec3; 3]) {
    let cong = |v: &[Vec3]| (0..3).map(|k| v[tam[k] as usize] * w[k]).sum::<Vec3>();
    let n = cong(phap).normalize_or(Vec3::Y);
    let ab = dinh[tam[1] as usize] - dinh[tam[0] as usize];
    let t = (ab - n * ab.dot(n)).normalize_or(Vec3::X);
    (cong(dinh), [t, n, t.cross(n)])
}

impl BoSoi {
    pub fn moi(diem: Vec<DiemBam>, rong: f32) -> Self {
        let ma = (0..(diem.len() / DIEM) as u32).map(ma_tu_dinh_danh).collect();
        BoSoi { diem, rong, nghieng: 0.0, ma }
    }

    /// Vị trí mọi điểm trên thân `dinh` (pháp tuyến đỉnh `phap`).
    pub fn vi_tri(&self, dinh: &[Vec3], phap: &[Vec3]) -> Vec<Vec3> {
        self.diem
            .iter()
            .map(|d| {
                let (p, k) = khung(d.tam, d.w, dinh, phap);
                p + k[0] * d.lech.x + k[1] * d.lech.y + k[2] * d.lech.z
            })
            .collect()
    }

    pub fn luoi(&self, dinh: &[Vec3], phap: &[Vec3]) -> LuoiVe {
        LuoiVe { dong: true, ..luoi_soi_ma(&self.vi_tri(dinh, phap), DIEM, self.rong, &self.ma) }
    }

    /// Dải mảnh thật: mỗi điểm sợi → (vị trí, khung da, nửa bề ngang). Bề ngang vuông góc với sợi, nằm dọc mặt da rồi
    /// quay `nghieng` quanh sợi (so le hai chiều), thon dần về ngọn.
    fn ngang(&self, dinh: &[Vec3], phap: &[Vec3]) -> Vec<(Vec3, [Vec3; 3], Vec3)> {
        let p = self.vi_tri(dinh, phap);
        let (sin, cos) = self.nghieng.sin_cos();
        let mot = |(i, d): (usize, &DiemBam)| {
            let (s, j) = (i - i % DIEM, i % DIEM);
            let huong = (p[s + (j + 1).min(DIEM - 1)] - p[s + j.saturating_sub(1)]).normalize_or_zero();
            let k = khung(d.tam, d.w, dinh, phap).1;
            let a = k[1].cross(huong).normalize_or(k[0]);
            let a = a * cos + huong.cross(a) * if i / DIEM % 2 == 0 { sin } else { -sin };
            (p[i], k, a * (self.rong * 0.5 * (1.0 - 0.85 * j as f32 / (DIEM - 1) as f32)))
        };
        self.diem.iter().enumerate().map(mot).collect()
    }

    /// Lưới vẽ dạng dải thật: khử răng cưa MSAA cho độ phủ đúng bề rộng (shader sợi vẽ mỗi sợi ≥ 1 điểm ảnh → lấm tấm).
    pub fn luoi_dai(&self, dinh: &[Vec3], phap: &[Vec3]) -> LuoiVe {
        let d = self.ngang(dinh, phap);
        LuoiVe {
            vi_tri: d.iter().flat_map(|(p, _, a)| [*p - *a, *p + *a]).collect(),
            phap: d.iter().flat_map(|(_, k, _)| [k[1]; 2]).collect(),
            uv: None,
            tam: tam_dai(d.len()),
            dong: true,
        }
    }

    /// Như `luoi_dai` nhưng trả điểm bám (2 điểm mỗi điểm sợi) + tam giác, để xuất.
    pub fn dai(&self, dinh: &[Vec3], phap: &[Vec3]) -> (BoSoi, Vec<[u32; 3]>) {
        let d = self.ngang(dinh, phap);
        let hai = |(b, (_, k, a)): (&DiemBam, &(Vec3, [Vec3; 3], Vec3))| [-1.0, 1.0].map(|dau| DiemBam { lech: b.lech + Vec3::from(k.map(|c| c.dot(*a) * dau)), ..*b });
        (BoSoi { diem: self.diem.iter().zip(&d).flat_map(hai).collect(), ..BoSoi::default() }, tam_dai(d.len()))
    }
}

/// Tam giác của các dải 2 đỉnh mỗi điểm sợi, `n` điểm sợi.
fn tam_dai(n: usize) -> Vec<[u32; 3]> {
    (0..n as u32).filter(|i| (*i as usize + 1) % DIEM > 0).map(|i| i * 2).flat_map(|g| [[g, g + 2, g + 1], [g + 1, g + 2, g + 3]]).collect()
}

/// Tam giác da gần `p` nhất trong `ds` + trọng tâm.
fn bam(p: Vec3, dinh: &[Vec3], ds: &[[u32; 3]]) -> Option<([u32; 3], [f32; 3])> {
    let mut tot = (f32::INFINITY, None);
    for t in ds {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        let (q, w) = gan_nhat_tam(p, a, b, c);
        let d = q.distance_squared(p);
        if d < tot.0 {
            tot = (d, Some((*t, w)));
        }
    }
    tot.1
}

/// Tam giác của `ds` có đỉnh đầu cách `tam` ≤ `r`.
fn quanh(dinh: &[Vec3], ds: &[[u32; 3]], tam: Vec3, r: f32) -> Vec<[u32; 3]> {
    ds.iter().filter(|t| dinh[t[0] as usize].distance(tam) <= r).copied().collect()
}

/// Lông mi của nguồn: 3 điểm mỗi sợi → `DIEM` điểm trên parabol qua 3 điểm đó, cả sợi gắn theo gốc.
pub fn long_mi(goc: &Path, dinh: &[Vec3], tam: &[[u32; 3]], da: &[[u32; 3]]) -> Result<BoSoi, String> {
    let tep = goc.join("newcharmorph/du_lieu/antonia_e.toc.npz");
    let loi = |e: xuong_npz::kieu::LoiNpz| format!("{}: {e}", tep.display());
    let mut z = xuong_npz::npz::Npz::mo(&tep).map_err(loi)?;
    let diem = z.doc("long_mi.diem").and_then(|m| m.f32()).map_err(loi)?;
    let con_tro = z.doc("long_mi.con_tro").and_then(|m| m.i64()).map_err(loi)?;
    // Vẽ dày gấp đôi sợi thật (0,12 mm) vì dải nghiêng 45° chỉ lộ 0,7 bề rộng và để còn thấy ở cỡ cả đầu.
    let rong = 4.0 * z.doc("long_mi.ban_kinh").and_then(|m| m.mot_so()).map_err(loi)? as f32;
    let diem: Vec<Vec3> = diem.chunks_exact(3).map(|c| xuong_nguon::doi_truc::diem(Vec3::new(c[0], c[1], c[2]))).collect();
    let mut phap = Vec::new();
    phap_tuyen(dinh, tam, &mut phap);
    let giua = |dau: f32| {
        let g: Vec<Vec3> = diem.iter().filter(|p| p.x * dau > 0.0).copied().collect();
        g.iter().sum::<Vec3>() / g.len().max(1) as f32
    };
    let gan = [1.0, -1.0].map(|d| quanh(dinh, da, giua(d), 0.025));
    let mut ra = Vec::new();
    for c in con_tro.windows(2) {
        let s = diem.get(c[0] as usize..c[1] as usize).filter(|s| s.len() >= 3).ok_or("long_mi.con_tro hỏng")?;
        let (a, b, d) = (s[0], s[s.len() / 2], s[s.len() - 1]);
        let (t, w) = bam(a, dinh, &gan[usize::from(a.x < 0.0)]).ok_or("không có da quanh mắt")?;
        let (_, k) = khung(t, w, dinh, &phap);
        ra.extend((0..DIEM).map(|j| {
            let u = j as f32 / (DIEM - 1) as f32;
            let q = a * ((1.0 - u) * (1.0 - 2.0 * u)) + b * (4.0 * u * (1.0 - u)) + d * (u * (2.0 * u - 1.0)) - a;
            DiemBam { tam: t, w, lech: Vec3::from(k.map(|c| c.dot(q))) }
        }));
    }
    Ok(BoSoi { nghieng: std::f32::consts::FRAC_PI_4, ..BoSoi::moi(ra, rong) })
}

/// Lông mày: sợi ngắn rải quanh cung qua ba mốc mày (trong → giữa → ngoài), đầu trong mọc dựng, đuôi nằm theo cung.
pub fn long_may(dinh: &[Vec3], tam: &[[u32; 3]], da: &[[u32; 3]], khop: &KhopRigify) -> Result<BoSoi, String> {
    let mut phap = Vec::new();
    phap_tuyen(dinh, tam, &mut phap);
    let mut ra = Vec::new();
    for ben in ["L", "R"] {
        let moc = |duoi: &str| khop.tim(&format!("joint_brow.T.{ben}{duoi}_tail")).map(|k| k.vi_tri(dinh)).ok_or("thiếu mốc lông mày");
        let (trong, giua, ngoai) = (moc(".002")?, moc(".001")?, moc("")?);
        let gan = quanh(dinh, da, giua, 0.045);
        let cung = |s: f32| trong * ((1.0 - s) * (1.0 - 2.0 * s)) + giua * (4.0 * s * (1.0 - s)) + ngoai * (s * (2.0 * s - 1.0));
        for i in 0..MAY_SOI {
            let ngau = |k: u32| ma_tu_dinh_danh(i * 8 + k) as f32 / 2047.0;
            // Thưa dần về đầu trong.
            let s = ((i as f32 + ngau(0)) / MAY_SOI as f32).powf(0.75);
            let (p, doc) = (cung(s), (cung(s + 0.01) - cung(s - 0.01)).normalize_or(Vec3::X));
            let (t, w) = bam(p, dinh, &gan).ok_or("không có da quanh cung mày")?;
            let n = khung(t, w, dinh, &phap).1[1];
            let len = (Vec3::Y - n * n.y - doc * doc.y).normalize_or(Vec3::Y);
            // Nửa bề rộng cung, độ dựng và độ dài sợi theo vị trí dọc cung.
            let nua = 0.0038 * (s / 0.12).min(1.0).sqrt() * (1.0 - 0.8 * ((s - 0.45) / 0.55).max(0.0));
            let v = ngau(1) + ngau(2) - 1.0;
            let goc = (1.15 * (1.0 - s).powi(5) + 0.30 - 0.40 * v * (1.0 - 0.5 * s)) * (0.85 + 0.3 * ngau(3));
            let dai = (0.0042 + 0.0028 * (s * std::f32::consts::PI).sin()) * (0.75 + 0.5 * ngau(4));
            let mut q = p + len * (v * nua);
            for j in 0..DIEM {
                let u = j as f32 / (DIEM - 1) as f32;
                let (tam, w) = bam(q, dinh, &gan).ok_or("không có da quanh cung mày")?;
                // Gốc sát da, thân sợi hơi vồng, ngọn chúc lại gần da.
                ra.push(DiemBam { tam, w, lech: Vec3::Y * (0.0001 + 0.0006 * u * (1.4 - u)) });
                let g = goc * (1.0 - 0.55 * u);
                q += (doc * g.cos() + len * g.sin()) * (dai / (DIEM - 1) as f32);
            }
        }
    }
    Ok(BoSoi::moi(ra, 0.00011))
}
