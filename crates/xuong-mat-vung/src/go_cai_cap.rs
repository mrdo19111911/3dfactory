//! Phần dò của bước gỡ cài / khép môi (`go_cai`): bộ hai môi (tam giác, cạnh, kề chỉ trong vùng môi), cặp cạnh–tam
//! giác cắt nhau trong vùng môi, ràng buộc đẩy tách (và kéo lại ở chế độ khép) từng đỉnh. Chỉ chạy lúc dựng.

pub use crate::go_cai_bam::{canh_cua, cat_cap};
use crate::go_cai::{ThamSoGoCai, VaoGoCai, DUOI, TREN};
use crate::go_cai_bam::BamTam;
use crate::kieu::Vec3;
use xuong_mat_hinh::be_mat::gan_nhat_tam;
use xuong_mat_hinh::kieu::Ke;

/// |cos| tối thiểu giữa pháp tuyến tam giác và trục lên để tin phép "đỉnh nằm sau mặt môi kia" / kéo lại.
const DUNG_TOI_THIEU: f32 = 0.3;
/// Phần trục dọc trong hướng đẩy và cos nhỏ nhất khi đổi độ dời (xem `huong_day`).
const TRON_DOC: f32 = 0.3;
const COS_MIN: f32 = 0.3;
/// Chế độ khép chỉ kéo khi khe > `KEO_TU` × khe đích (dải [khe, KEO_TU·khe] là đạt), kéo về GIỮA dải (không dao động
/// kéo–đẩy qua mép dưới); dải hẹp 1,3 để khe Press ≤ 0,3 mm ở mọi cột (2,0 cũ để lọt cột 0,39 mm); đỉnh
/// được kéo phải nằm trước mặt môi kia (cos giữa (đỉnh − điểm gần nhất) và pháp tuyến ≥ `KEO_COS`).
const KEO_TU: f32 = 1.3;
const KEO_COS: f32 = 0.5;

/// Hai môi đã tách khỏi lưới: tam giác thuần từng môi (0 = trên, 1 = dưới; cho phép đo khe), đỉnh từng môi; mọi
/// tam giác/cạnh vùng môi (kể cả dải hai môi dính nhau gần khoé) + môi đa số của từng tam giác (cho phép dò cắt);
/// kề đỉnh chỉ qua tam giác vùng môi.
pub struct BoMoi {
    pub tam: [Vec<[u32; 3]>; 2],
    pub dinh: [Vec<u32>; 2],
    pub ke: Ke,
    pub tam_vung: Vec<[u32; 3]>,
    pub canh_vung: Vec<(u32, u32)>,
    /// Môi đa số (0 = trên, 1 = dưới) của từng tam giác `tam_vung`.
    pub moi_tam: Vec<usize>,
}

impl BoMoi {
    pub fn dung(vao: &VaoGoCai) -> Self {
        let nh = |i: u32| vao.nhan.get(i as usize).copied().unwrap_or(0);
        let tam_vung: Vec<[u32; 3]> = vao.tam.iter().filter(|t| t.iter().all(|&i| nh(i) > 0)).copied().collect();
        let tam = [TREN, DUOI].map(|k| tam_vung.iter().filter(|t| t.iter().all(|&i| nh(i) == k)).copied().collect::<Vec<_>>());
        let dinh = [TREN, DUOI].map(|k| (0..vao.dinh.len() as u32).filter(|&i| nh(i) == k).collect());
        let moi_tam = tam_vung.iter().map(|t| usize::from(t.iter().filter(|&&i| nh(i) == DUOI).count() >= 2)).collect();
        BoMoi { ke: Ke::tu_tam(&tam_vung, vao.dinh.len()), canh_vung: canh_cua(&tam_vung), tam, dinh, tam_vung, moi_tam }
    }
}

/// Cặp cắt trong vùng môi trên dáng `p` (cạnh × tam giác vùng môi không chung đỉnh — gồm cặp môi trên × dưới và
/// cặp ở dải hai môi dính nhau): (chỉ số cạnh `canh_vung`, chỉ số tam giác `tam_vung`, độ sâu).
pub fn cap_moi(bo: &BoMoi, p: &[Vec3]) -> Vec<(usize, usize, f32)> {
    cat_cap(p, &bo.canh_vung, &bo.tam_vung)
}

/// Pháp tuyến tam giác `t` (môi `m`) hướng về môi kia: môi dưới → cùng chiều `len`, môi trên → ngược.
fn phap_huong(p: &[Vec3], t: [u32; 3], m: usize, len: Vec3) -> Option<Vec3> {
    let q = t.map(|i| p[i as usize]);
    let n = (q[1] - q[0]).cross(q[2] - q[0]).try_normalize()?;
    let cung = n.dot(len) >= 0.0;
    Some(if cung == (m == 1) { n } else { -n })
}

/// Hướng đẩy = trộn pháp tuyến `n` (đã hướng về môi kia) với trục dọc cùng phía (phần `TRON_DOC`): ở dải hai môi dính
/// nhau gần khoé tam giác dựng đứng/xoắn, đẩy thuần theo pháp tuyến kéo hai đỉnh kề ngang ngược chiều (lật). Độ dời `m`
/// theo `n` đổi sang theo hướng mới (chia cos, kẹp dưới `COS_MIN`).
fn huong_day(n: Vec3, len: Vec3, m: f32) -> (Vec3, f32) {
    let doc = if n.dot(len) >= 0.0 { len } else { -len };
    let h = (n * (1.0 - TRON_DOC) + doc * TRON_DOC).try_normalize().unwrap_or(doc);
    (h, m / h.dot(n).max(COS_MIN))
}

/// Đẩy đỉnh: (đỉnh, hướng đơn vị, độ dời cần theo hướng đó).
pub type Day = (u32, Vec3, f32);

/// (a) Mỗi cặp cắt: pháp tuyến tam giác hướng về môi kia (theo môi đa số), đầu cạnh nằm phía trong ra ngoài nửa
/// (độ sâu cắt + khe) — bước theo độ sâu cắt chứ không theo đầu sâu (mặt phẳng tam giác kéo dài xa hơn mặt môi thật,
/// đầu sâu đẩy thừa; còn cắt thì vòng sau đẩy tiếp) — ba đỉnh tam giác lùi nửa còn lại.
fn day_cap(bo: &BoMoi, p: &[Vec3], len: Vec3, khe: f32, ra: &mut Vec<Day>) -> (usize, f32) {
    let cap = cap_moi(bo, p);
    let thong_ke = (cap.len(), cap.iter().map(|x| x.2).fold(0.0, f32::max));
    for (e, t, sau) in cap {
        let (a, b) = bo.canh_vung[e];
        let tg = bo.tam_vung[t];
        let Some(n) = phap_huong(p, tg, bo.moi_tam[t], len) else { continue };
        let (da, db) = ((p[a as usize] - p[tg[0] as usize]).dot(n), (p[b as usize] - p[tg[0] as usize]).dot(n));
        let (trong, s) = if da < db { (a, da) } else { (b, db) };
        let (h, m) = huong_day(n, len, 0.5 * (khe + sau.min(-s)));
        ra.push((trong, h, m));
        ra.extend(tg.iter().map(|&i| (i, -h, m)));
    }
    thong_ke
}

/// Ràng buộc trên dáng `p`: (a) `day_cap`; (b) mỗi đỉnh môi cách mặt môi kia < khe, hoặc nằm SAU mặt đó (chiếu rơi
/// trong tam giác không dựng đứng, sâu < `sau_do`) — tự lùi nửa phần thiếu (phía đối diện tự lo khi xét chiều ngược);
/// phần thiếu < `dung` × khe bỏ qua; (c) chế độ KHÉP (`keo_duoc` khác rỗng): đỉnh nằm trước mặt môi kia, khe > `KEO_TU`
/// × khe — tự tiến nửa phần thừa về phía điểm gần nhất; tập được kéo chốt ở vòng `dau` (khe < `ts.keo`), không lan
/// dây chuyền. Trả thêm (số cặp cắt vùng môi, sâu nhất) trên dáng `p`.
pub fn rang_buoc(bo: &BoMoi, p: &[Vec3], len: Vec3, ts: &ThamSoGoCai, dau: bool, keo_duoc: &mut [bool]) -> (Vec<Day>, usize, f32) {
    let (khe, dung) = (ts.khe, ts.dung);
    let mut ra = Vec::new();
    let thong_ke = day_cap(bo, p, len, khe, &mut ra);
    let r = khe.max(ts.sau_do).max(if keo_duoc.is_empty() { 0.0 } else { ts.keo });
    for k in 0..2 {
        let bam = BamTam::dung(p, &bo.tam[1 - k]);
        let (mut thay, mut ung) = (vec![u32::MAX; bo.tam[1 - k].len()], Vec::new());
        for &i in &bo.dinh[k] {
            let v = p[i as usize];
            bam.quanh(v - Vec3::splat(r), v + Vec3::splat(r), &mut thay, &mut ung);
            let gan = ung.iter().map(|&t| {
                let tg = bo.tam[1 - k][t as usize];
                (tg, gan_nhat_tam(v, p[tg[0] as usize], p[tg[1] as usize], p[tg[2] as usize]))
            }).min_by(|a, b| a.1 .0.distance_squared(v).total_cmp(&b.1 .0.distance_squared(v)));
            let Some((tg, (q, w))) = gan.filter(|g| g.1 .0.distance(v) < r) else { continue };
            let Some(n) = phap_huong(p, tg, 1 - k, len) else { continue };
            let (s, d) = ((v - q).dot(n), v.distance(q));
            let dung_ro = n.dot(len).abs() > DUNG_TOI_THIEU;
            let sau_trong = s < 0.0 && dung_ro && w.iter().all(|&x| x > 1e-4) && -s < ts.sau_do;
            if d < khe || sau_trong {
                let thieu = khe - s;
                if thieu > dung * khe {
                    ra.push(huong(i, n, len, 0.5 * thieu, 1.0));
                }
                continue;
            }
            let truoc = dung_ro && s > KEO_COS * d;
            if dau && (i as usize) < keo_duoc.len() {
                keo_duoc[i as usize] = truoc && d < ts.keo;
            }
            if truoc && d > KEO_TU * khe && keo_duoc.get(i as usize).copied().unwrap_or(false) {
                ra.push(huong(i, (v - q) / d, len, 0.5 * (d - khe * 0.5 * (1.0 + KEO_TU)), -1.0));
            }
        }
    }
    (ra, thong_ke.0, thong_ke.1)
}

/// Một đẩy (dấu 1) hoặc kéo (dấu −1) đỉnh `i` theo `n` trộn trục dọc (`huong_day`).
fn huong(i: u32, n: Vec3, len: Vec3, m: f32, dau: f32) -> Day {
    let (h, m) = huong_day(n, len, m);
    (i, h * dau, m)
}
