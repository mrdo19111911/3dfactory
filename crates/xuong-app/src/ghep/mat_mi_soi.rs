//! Sợi bám da mặt: lông mi (đọc `long_mi.*` của nguồn) và lông mày (nguồn không có → sinh theo cung mày).
//!
//! Mỗi điểm sợi gắn vào MỘT tam giác da: trọng tâm + độ lệch trong khung của tam giác (cạnh, pháp tuyến nội suy).
//! Lông mi: cả sợi gắn theo tam giác ở gốc → quay cứng theo bờ mí khi chớp. Lông mày: từng điểm gắn riêng → ôm da
//! khi nhướn, cau. Dưới sợi có một lớp nền mờ sát da (`BoSoi::nen`): nhìn xa sợi mảnh hơn một điểm ảnh vẫn ra mày,
//! viền mi liền. Không ghi cứng chỉ số đỉnh: gốc mi = tam giác da mặt gần nhất; cung mày đi qua ba mốc `joint_brow`.
use crate::kieu::LuoiVe;
use std::path::Path;
use xuong_kieu::kieu::{phap_tuyen, KhopRigify, Vec2, Vec3};
use xuong_mat_hinh::be_mat::gan_nhat_tam;
use xuong_ve::toc_soi_luoi::{luoi_soi_ma, ma_tu_dinh_danh};

/// Số điểm mỗi sợi sau khi lấy mẫu lại.
pub const DIEM: usize = 6;
/// Số sợi lông mày mỗi bên.
const MAY_SOI: u32 = 220;
/// Bề rộng gốc sợi mày (m) và độ đậm lớn nhất của nền mày.
const RONG_MAY: f32 = 0.0004;
const DAM_NEN: f32 = 0.75;
/// Nền nổi trên da ngần này (m) để cạnh gãy của lưới da không chọc qua.
const CAO_NEN: f32 = 0.00025;
/// Giữ một sợi mi trong ngần này sợi của nguồn, vẽ dày gấp mấy bán kính sợi thật: ít mà rộng thì đỡ lấm tấm khi nhìn xa.
const BO_MI: usize = 2;
const RONG_MI: f32 = 5.0;
/// Mặt cắt viền mi: (cách chân mi ra ngoài (m), độ đậm).
const VIEN_MI: [(f32, f32); 4] = [(-0.0004, 0.0), (0.0003, 0.95), (0.0013, 0.65), (0.003, 0.0)];
/// Số hàng của lớp nền dọc mỗi cung mày, mỗi bờ mí.
const NEN_HANG: usize = 24;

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
    /// Phần màu pha về da (0 = đúng màu lông, 1 = màu da; theo mắt nhìn, đổi sang ánh sáng bằng bình phương) của từng điểm, rồi của từng điểm nền.
    nhat: Vec<f32>,
    /// Lớp nền mờ sát da + tam giác (đánh số từ 0).
    nen: (Vec<DiemBam>, Vec<[u32; 3]>),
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
        BoSoi { diem, rong, ma, ..BoSoi::default() }
    }

    /// Thêm một mảnh nền: các hàng `COT` điểm liên tiếp, mỗi điểm kèm phần màu pha về da.
    fn them_nen<const COT: usize>(&mut self, hang: &[[(DiemBam, f32); COT]]) {
        let (dau, cot) = (self.nen.0.len() as u32, COT as u32);
        let o = (0..hang.len() as u32 - 1).flat_map(|h| (0..cot - 1).map(move |c| dau + h * cot + c));
        self.nen.1.extend(o.flat_map(|g| [[g, g + cot, g + 1], [g + 1, g + cot, g + cot + 1]]));
        self.nen.0.extend(hang.iter().flatten().map(|x| x.0));
        self.nhat.extend(hang.iter().flatten().map(|x| x.1));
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

    /// Dải mảnh thật = 2 điểm bám mỗi điểm sợi + tam giác. Bề ngang vuông góc với sợi, nằm dọc mặt da rồi quay
    /// `nghieng` quanh sợi (so le hai chiều), thon dần về ngọn. Sợi nghiêng lộ cả hai mặt → thêm tam giác ngược chiều.
    pub fn dai(&self, dinh: &[Vec3], phap: &[Vec3]) -> (BoSoi, Vec<[u32; 3]>) {
        let p = self.vi_tri(dinh, phap);
        let (sin, cos) = self.nghieng.sin_cos();
        let hai = |(i, d): (usize, &DiemBam)| {
            let (s, j) = (i - i % DIEM, i % DIEM);
            let huong = (p[s + (j + 1).min(DIEM - 1)] - p[s + j.saturating_sub(1)]).normalize_or_zero();
            let k = khung(d.tam, d.w, dinh, phap).1;
            let a = k[1].cross(huong).normalize_or(k[0]);
            let a = (a * cos + huong.cross(a) * if i / DIEM % 2 == 0 { sin } else { -sin }) * (self.rong * 0.5 * (1.0 - 0.85 * j as f32 / (DIEM - 1) as f32));
            [-1.0, 1.0].map(|dau| DiemBam { lech: d.lech + Vec3::from(k.map(|c| c.dot(a) * dau)), ..*d })
        };
        let mut tam = tam_dai(p.len());
        if self.nghieng != 0.0 {
            tam.extend_from_within(..);
            let giua = tam.len() / 2;
            tam[giua..].iter_mut().for_each(|t| t.swap(1, 2));
        }
        let (soi, nen) = self.nhat.split_at(self.nhat.len() - self.nen.0.len());
        let nhat = soi.iter().flat_map(|x| [*x; 2]).chain(nen.iter().copied()).collect();
        (BoSoi { diem: self.diem.iter().enumerate().flat_map(hai).collect(), nhat, nen: self.nen.clone(), ..BoSoi::default() }, tam)
    }

    /// Lưới vẽ của bộ điểm bám đôi (`dai`): khử răng cưa MSAA cho độ phủ đúng bề rộng (shader sợi vẽ mỗi sợi ≥ 1 điểm
    /// ảnh → lấm tấm). Chạy mỗi khung khi đi bộ → hai mép chung một khung da, không chuẩn hoá lại hướng sợi.
    pub fn luoi_dai(&self, tam: &[[u32; 3]], dinh: &[Vec3], phap: &[Vec3]) -> LuoiVe {
        let so = self.diem.len();
        let (mut vi_tri, mut phap_ve) = (Vec::with_capacity(so + self.nen.0.len()), Vec::with_capacity(so + self.nen.0.len()));
        for d in self.diem.chunks_exact(2).chain(self.nen.0.chunks(1)) {
            let (p, k) = khung(d[0].tam, d[0].w, dinh, phap);
            for l in d.iter().map(|x| x.lech) {
                vi_tri.push(p + k[0] * l.x + k[1] * l.y + k[2] * l.z);
                phap_ve.push(k[1]);
            }
        }
        let nen = self.nen.1.iter().map(|t| t.map(|i| i + so as u32));
        LuoiVe { vi_tri, phap: phap_ve, uv: Some(self.nhat.iter().map(|&x| Vec2::new(0.0, x * x)).collect()), tam: nen.chain(tam.iter().copied()).collect(), dong: true }
    }

    /// Nối điểm nền vào sau điểm sợi: `diem` khớp từng đỉnh của `luoi_dai` (để xuất da và nút gạt).
    pub fn gop_nen(&mut self) {
        self.diem.append(&mut self.nen.0);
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
    let rong = RONG_MI * z.doc("long_mi.ban_kinh").and_then(|m| m.mot_so()).map_err(loi)? as f32;
    let diem: Vec<Vec3> = diem.chunks_exact(3).map(|c| xuong_nguon::doi_truc::diem(Vec3::new(c[0], c[1], c[2]))).collect();
    let mut phap = Vec::new();
    phap_tuyen(dinh, tam, &mut phap);
    // Bốn viền mí: hai mắt × (trên, dưới), xếp từ khoé trong ra khoé ngoài.
    let mut vien: [Vec<[Vec3; 3]>; 4] = Default::default();
    for c in con_tro.windows(2) {
        let s = diem.get(c[0] as usize..c[1] as usize).filter(|s| s.len() >= 3).ok_or("long_mi.con_tro hỏng")?;
        let (a, d) = (s[0], s[s.len() - 1]);
        vien[usize::from(a.x < 0.0) * 2 + usize::from(d.y < a.y)].push([a, s[s.len() / 2], d]);
    }
    let (mut ra, mut nhat, mut nen) = (Vec::new(), Vec::new(), Vec::new());
    for (i, v) in vien.iter_mut().enumerate() {
        v.sort_by(|p, q| p[0].x.abs().total_cmp(&q[0].x.abs()));
        let giua = v.iter().map(|s| s[0]).sum::<Vec3>() / v.len().max(1) as f32;
        let gan = quanh(dinh, da, giua, 0.03);
        for [a, b, d] in v.iter().step_by(BO_MI) {
            let (t, w) = bam(*a, dinh, &gan).ok_or("không có da quanh mắt")?;
            let (_, k) = khung(t, w, dinh, &phap);
            for j in 0..DIEM {
                let u = j as f32 / (DIEM - 1) as f32;
                let q = *a * ((1.0 - u) * (1.0 - 2.0 * u)) + *b * (4.0 * u * (1.0 - u)) + *d * (u * (2.0 * u - 1.0)) - *a;
                ra.push(DiemBam { tam: t, w, lech: Vec3::from(k.map(|c| c.dot(q))) });
                nhat.push(0.8 * u * u);
            }
        }
        nen.push(vien_mi(v, if i % 2 == 0 { 1.0 } else { -1.0 }, dinh, &gan)?);
    }
    let mut bo = BoSoi { nghieng: std::f32::consts::FRAC_PI_4, nhat, ..BoSoi::moi(ra, rong) };
    nen.iter().for_each(|n| bo.them_nen(n));
    Ok(bo)
}

/// Viền mờ sát da dọc một bờ mí (`v` xếp theo bờ; `len` = +1 mí trên, −1 mí dưới): đậm ở chân mi, tan vào da ở hai mép
/// và hai khoé.
fn vien_mi(v: &[[Vec3; 3]], len: f32, dinh: &[Vec3], gan: &[[u32; 3]]) -> Result<Vec<[(DiemBam, f32); 4]>, String> {
    // Gốc mi lệch nhau chút ít → lấy trung bình vài gốc kề.
    let bo = |k: f32| {
        let i = (k.clamp(0.0, 1.0) * v.len().saturating_sub(1) as f32) as usize;
        let s = &v[i.saturating_sub(3)..(i + 4).min(v.len())];
        s.iter().map(|x| x[0]).sum::<Vec3>() / s.len() as f32
    };
    let hang = |h: usize| {
        let s = h as f32 / (NEN_HANG - 1) as f32;
        let (p, doc) = (bo(s), (bo(s + 0.06) - bo(s - 0.06)).normalize_or(Vec3::X));
        // Chân mi nằm ở gờ mí (pháp tuyến quay xuống cầu mắt) → đi theo phương đứng rồi ép về da, không theo pháp tuyến.
        let ra = (Vec3::Y - doc * doc.y).normalize_or(Vec3::Y) * len;
        let dam = (s.min(1.0 - s) * 6.0).min(1.0) * if len > 0.0 { 1.0 } else { 0.5 };
        let mut o = [(DiemBam { tam: [0; 3], w: [0.0; 3], lech: Vec3::Y * (CAO_NEN * 1.6) }, 1.0); 4];
        for (o, (xa, d)) in o.iter_mut().zip(VIEN_MI) {
            (o.0.tam, o.0.w) = bam(p + ra * xa, dinh, gan).ok_or("không có da quanh mắt")?;
            o.1 = 1.0 - d * dam;
        }
        Ok(o)
    };
    (0..NEN_HANG).map(hang).collect()
}

/// Lông mày: sợi ngắn rải quanh cung qua ba mốc mày (trong → giữa → ngoài), đầu trong mọc dựng, đuôi nằm theo cung.
pub fn long_may(dinh: &[Vec3], tam: &[[u32; 3]], da: &[[u32; 3]], khop: &KhopRigify) -> Result<BoSoi, String> {
    let mut phap = Vec::new();
    phap_tuyen(dinh, tam, &mut phap);
    let (mut ra, mut nhat, mut nen) = (Vec::new(), Vec::new(), Vec::new());
    for ben in ["L", "R"] {
        let moc = |duoi: &str| khop.tim(&format!("joint_brow.T.{ben}{duoi}_tail")).map(|k| k.vi_tri(dinh)).ok_or("thiếu mốc lông mày");
        let (trong, giua, ngoai) = (moc(".002")?, moc(".001")?, moc("")?);
        let gan = quanh(dinh, da, giua, 0.045);
        let cung = |s: f32| trong * ((1.0 - s) * (1.0 - 2.0 * s)) + giua * (4.0 * s * (1.0 - s)) + ngoai * (s * (2.0 * s - 1.0));
        // Nửa bề rộng cung theo vị trí dọc cung; hướng dọc cung và hướng lên nằm trên da.
        let nua = |s: f32| 0.0038 * (s / 0.12).min(1.0).sqrt() * (1.0 - 0.8 * ((s - 0.45) / 0.55).max(0.0));
        let truc = |s: f32| {
            let (p, doc) = (cung(s), (cung(s + 0.01) - cung(s - 0.01)).normalize_or(Vec3::X));
            let (t, w) = bam(p, dinh, &gan).ok_or("không có da quanh cung mày")?;
            let n = khung(t, w, dinh, &phap).1[1];
            Ok::<_, String>((p, doc, (Vec3::Y - n * n.y - doc * doc.y).normalize_or(Vec3::Y)))
        };
        // Độ đậm của nền ở `cao` (m) phía trên cung; sợi mọc lên và ra ngoài → nền dời theo nửa sợi.
        let dam = |s: f32, cao: f32| {
            let v = (cao - 0.0008) / (nua(s) + 0.0012);
            DAM_NEN * (s / 0.2).min(1.0) * ((1.0 - s) / 0.15).min(1.0) * (1.0 - v * v).max(0.0)
        };
        let mut hang = Vec::new();
        for h in 0..NEN_HANG {
            let s = h as f32 / (NEN_HANG - 1) as f32;
            let (p, doc, len) = truc(s)?;
            let mut o = [(DiemBam { tam: [0; 3], w: [0.0; 3], lech: Vec3::Y * CAO_NEN }, 1.0); 5];
            for (o, v) in o.iter_mut().zip([-1.0f32, -0.5, 0.0, 0.5, 1.0]) {
                let cao = 0.0008 + v * (nua(s) + 0.0012);
                let q = p + doc * 0.002 + len * cao;
                (o.0.tam, o.0.w) = bam(q, dinh, &gan).ok_or("không có da quanh cung mày")?;
                o.1 = 1.0 - dam(s, cao);
            }
            hang.push(o);
        }
        nen.push(hang);
        for i in 0..MAY_SOI {
            let ngau = |k: u32| ma_tu_dinh_danh(i * 8 + k) as f32 / 2047.0;
            // Thưa dần về đầu trong.
            let s = ((i as f32 + ngau(0)) / MAY_SOI as f32).powf(0.75);
            let (p, doc, len) = truc(s)?;
            // Độ dựng và độ dài sợi theo vị trí dọc cung.
            let v = ngau(1) + ngau(2) - 1.0;
            let goc = (1.15 * (1.0 - s).powi(5) + 0.30 - 0.40 * v * (1.0 - 0.5 * s)) * (0.85 + 0.3 * ngau(3));
            let dai = (0.0042 + 0.0028 * (s * std::f32::consts::PI).sin()) * (0.75 + 0.5 * ngau(4));
            let mut q = p + len * (v * nua(s));
            for j in 0..DIEM {
                let u = j as f32 / (DIEM - 1) as f32;
                let (tam, w) = bam(q, dinh, &gan).ok_or("không có da quanh cung mày")?;
                // Gốc sát da, thân sợi hơi vồng, ngọn chúc lại gần da.
                ra.push(DiemBam { tam, w, lech: Vec3::Y * (CAO_NEN + 0.0001 + 0.0006 * u * (1.4 - u)) });
                // Gốc và ngọn pha về da nhưng không nhạt hơn nền bên dưới; sợi ở đầu mày nhạt hơn.
                let soi = (0.95 - 0.4 * (1.0 - u).powi(3) - 0.6 * u.powi(3)) * (0.45 + s / 0.4).min(1.0);
                nhat.push(1.0 - soi.max(dam(s, (q - p).dot(len)) + 0.05));
                let g = goc * (1.0 - 0.55 * u);
                q += (doc * g.cos() + len * g.sin()) * (dai / (DIEM - 1) as f32);
            }
        }
    }
    let mut bo = BoSoi { nhat, ..BoSoi::moi(ra, RONG_MAY) };
    nen.iter().for_each(|n| bo.them_nen(n));
    Ok(bo)
}
