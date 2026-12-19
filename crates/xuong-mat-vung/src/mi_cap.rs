//! GỠ XUYÊN DA QUANH MẮT trên một dáng (MAT-5.2): lõi của hình sửa tiếp xúc vùng mí (`mi_tiep`).
//! Mí quay quanh tâm mắt với hệ số f khác nhau theo đỉnh; ở khoé trong có NẾP GẤP da (vài tam giác chồng sát nhau,
//! cạnh nằm vắt qua mặt phẳng tam giác kề ngay ở nghỉ) và hai mép mí gặp nhau — quay lệch nhau là cắt (đo: da–da mới
//! 0,14–0,28 mm, cả khi chỉ nhắm). Luật ĐỒNG THUẬN (không cần biết phía, không cần nhãn tấm): mỗi cặp cạnh (a, b) ×
//! tam giác T cắt nhau MỚI so với nghỉ — năm đỉnh dời một phần về TRUNG BÌNH dời của chúng; ở giới hạn cụm tịnh
//! tiến cùng nhau như ở nghỉ, mà ở nghỉ cặp không cắt. Thêm: đỉnh da ngoài nhãn cầu ở nghỉ bị đưa vào sát hơn
//! min(khoảng nghỉ, khe) → đẩy ra theo bán kính (nhãn cầu quay theo dáng, đo đúng lưới `mi_cau`).
//! Mọi đẩy quy về đỉnh BÊN TRÁI (dáng bên phải: chỉ số qua cặp gương, véc-tơ lật) — hình sửa sinh một bên rồi lật,
//! ràng buộc gồm CẢ hai cách chia tam giác. Chỉ chạy lúc dựng.

use crate::go_cai_bam::canh_cua;
use crate::mi::mi_cat::cat_cap_nhanh as cat_cap;
use crate::go_cai_cap::Day;
use crate::kieu::Vec3;
use crate::mi_cau::CauDo;
use crate::mi_truong::TruongMi;
use crate::moi_guong::lat;
use crate::nhan_cau_hinh::MatCau;
use crate::vung_chung::NenVung;
use glam::Quat;
use std::collections::HashSet;

/// Phần bước về trung bình mỗi vòng (nhỏ: dừng sát lúc vừa hết cắt, ít đổi dáng).
const BUOC: f32 = 0.25;
/// Lề tách hai mí (× khe nhãn cầu) cộng vào độ sâu cắt.
const TACH_LE: f32 = 0.1;

/// Tam giác + cạnh + cặp cắt sẵn ở nghỉ của một bên.
struct Ben {
    tam: Vec<[u32; 3]>,
    canh: Vec<(u32, u32)>,
    nghi: HashSet<(usize, usize)>,
    /// Đỉnh (không trùng) của `tam`.
    dinh: Vec<u32>,
}

/// Nhớ lần dò cắt trước của MỘT dáng một bên (trong một bài giải): vị trí đỉnh `Ben::dinh` và các cặp cắt. Lần sau
/// chỉ thử lại cặp có đỉnh đã dời — cùng kết quả với dò lại toàn bộ (cặp sạch giữ nguyên vị trí → nguyên kết quả).
#[derive(Default)]
pub struct NhoCat {
    q: Vec<Vec3>,
    cap: Vec<(usize, usize, f32)>,
}

/// Bộ dữ liệu gỡ (dựng một lần).
pub struct BoGo {
    ben: [Ben; 2],
    /// Tam giác da vùng dò (hai bên) — cho kề lan điều hoà.
    pub tam: Vec<[u32; 3]>,
    /// Đỉnh được dời (dải mí).
    pub dong: Vec<bool>,
    /// Đỉnh bên trái (x ≥ 0).
    pub trai: Vec<bool>,
    an: Vec<bool>,
    pub guong: Vec<Option<u32>>,
    cau: [CauDo; 2],
    /// Khoảng nghỉ có dấu tới nhãn cầu (m) của đỉnh dải mí gần mắt; MAX = không xét.
    d0: Vec<f32>,
    khe_cau: f32,
    /// Mí của đỉnh dải (0 trên / 1 dưới).
    mi: Vec<Option<u8>>,
}

/// Đỉnh trong `k` vòng cạnh quanh tập `goc`.
fn no_rong(tam: &[[u32; 3]], goc: &[bool], k: usize) -> Vec<bool> {
    let mut v = goc.to_vec();
    for _ in 0..k {
        let cu = v.clone();
        for t in tam.iter().filter(|t| t.iter().any(|&i| cu[i as usize])) {
            t.iter().for_each(|&i| v[i as usize] = true);
        }
    }
    v
}

impl BoGo {
    /// `khe_cau` theo mét: khe tới nhãn cầu cho đỉnh nghỉ đã cách xa hơn.
    pub fn dung(nen: &NenVung, mat: &[MatCau; 2], tr: &TruongMi, an: &[bool], khe_cau: f32) -> BoGo {
        let n = nen.dinh.len();
        let dong: Vec<bool> = (0..n).map(|i| tr.dai.get(i).is_some_and(|d| d.is_some())).collect();
        let gan = no_rong(&nen.tam, &dong, 3);
        let tam: Vec<[u32; 3]> = nen.tam.iter().filter(|t| t.iter().any(|&i| gan[i as usize])).copied().collect();
        let trai: Vec<bool> = nen.dinh.iter().map(|p| p.x >= 0.0).collect();
        let ben = [true, false].map(|l| {
            let tam: Vec<[u32; 3]> = tam.iter().filter(|t| t.iter().any(|&i| trai[i as usize] == l)).copied().collect();
            let canh = canh_cua(&tam);
            let nghi = cat_cap(&nen.dinh, &canh, &tam, None).into_iter().map(|(e, t, _)| (e, t)).collect();
            let mut dinh: Vec<u32> = tam.iter().flatten().copied().collect();
            dinh.sort_unstable();
            dinh.dedup();
            Ben { tam, canh, nghi, dinh }
        });
        let cau = [CauDo::moi(&mat[0], &nen.dinh), CauDo::moi(&mat[1], &nen.dinh)];
        let d0 = (0..n)
            .map(|i| {
                let b = usize::from(!trai[i]);
                let gan_mat = nen.dinh[i].distance(mat[b].tam) < 1.6 * mat[b].r_lon_nhat();
                if dong[i] && gan_mat { cau[b].kc(nen.dinh[i]) } else { f32::MAX }
            })
            .collect();
        let mi = (0..n).map(|i| tr.he_so.get(i).copied().flatten().map(|h| h.0)).collect();
        BoGo { ben, tam, dong, trai, an: an.to_vec(), guong: nen.cap.clone(), cau, d0, khe_cau, mi }
    }

    /// Cặp cắt (cạnh, tam giác, sâu) bên `ben` trên dáng `q`, dò tăng dần theo `nho` (rồi cập nhật `nho`).
    fn cat_nho(&self, q: &[Vec3], ben: usize, nho: &mut Option<NhoCat>) -> Vec<(usize, usize, f32)> {
        let b = &self.ben[ben];
        let ban: Option<Vec<bool>> = nho.as_ref().map(|c| {
            let mut v = vec![false; q.len()];
            b.dinh.iter().zip(&c.q).filter(|(&i, p)| q[i as usize] != **p).for_each(|(&i, _)| v[i as usize] = true);
            v
        });
        let moi = cat_cap(q, &b.canh, &b.tam, ban.as_deref());
        let cc = match (nho.take(), &ban) {
            (Some(c), Some(bn)) => {
                let sach = |(e, t, _): &(usize, usize, f32)| {
                    let (x, y) = b.canh[*e];
                    !bn[x as usize] && !bn[y as usize] && b.tam[*t].iter().all(|&i| !bn[i as usize])
                };
                let mut v: Vec<(usize, usize, f32)> = c.cap.into_iter().filter(sach).chain(moi).collect();
                v.sort_by_key(|x| (x.0, x.1));
                v
            }
            _ => moi,
        };
        *nho = Some(NhoCat { q: b.dinh.iter().map(|&i| q[i as usize]).collect(), cap: cc.clone() });
        cc
    }

    /// Đẩy (đã quy về đỉnh bên trái) trên dáng `q` của bên `ben` (nhãn cầu bên đó quay `q_mat`); `nho` = nhớ dò cắt
    /// của dáng này giữa các vòng (None lần đầu).
    pub fn day(&self, nen: &[Vec3], q: &[Vec3], ben: usize, q_mat: Quat, nho: &mut Option<NhoCat>) -> Vec<Day> {
        let mut ra = Vec::new();
        let an = |i: u32| self.an.get(i as usize).copied().unwrap_or(false);
        let b = &self.ben[ben];
        let c = self.cau[ben].tam();
        let cc = self.cat_nho(q, ben, nho);
        for (e, t, sau) in cc {
            let ((x, y), tg) = (b.canh[e], b.tam[t]);
            // Bỏ cặp có tam giác lót khuất (cả 3 đỉnh trong nhãn cầu) hoặc cạnh khuất: không nhìn thấy; gỡ cả chúng thì
            // khe nhắm hẹp lề (đo: 0,08 → 0,22 mm, ngưỡng 0,3).
            if b.nghi.contains(&(e, t)) || tg.iter().all(|&i| an(i)) || (an(x) && an(y)) {
                continue;
            }
            if !self.tach(q, c, [x, y], tg, sau, &mut ra) {
                self.dong_thuan(nen, q, [x, y, tg[0], tg[1], tg[2]], &mut ra);
            }
        }
        for i in (0..q.len()).filter(|&i| self.d0[i] >= 0.0 && self.d0[i] < f32::MAX && self.trai[i] == (ben == 0)) {
            let thieu = self.d0[i].min(self.khe_cau) - self.cau[ben].kc_quay(q[i] - c, q_mat);
            if thieu > 0.0 {
                ra.push((i as u32, (q[i] - c).normalize_or_zero(), thieu));
            }
        }
        ra.into_iter().filter_map(|(i, h, m)| self.ve_trai(i, h).map(|(j, g)| (j, g, m))).collect()
    }

    /// Mí (0 trên / 1 dưới) của nhóm đỉnh: chỉ khi mọi đỉnh dải trong nhóm cùng một mí.
    fn mi_cua(&self, ds: &[u32]) -> Option<u8> {
        let mut m = ds.iter().filter_map(|&i| self.mi.get(i as usize).copied().flatten());
        let a = m.next()?;
        m.all(|b| b == a).then_some(a)
    }

    /// Cặp cắt giữa HAI MÍ KHÁC NHAU (mép trên và mép dưới gặp nhau lúc nhắm): tách theo BÁN KÍNH — phía nằm ngoài
    /// (bán kính trung bình lớn hơn) ra thêm độ sâu cắt, như hai lớp ngói chồng; không kéo hai mép về trung bình
    /// (đồng thuận kéo mép nhắm tách nhau theo góc → hở khe nhắm khi nhìn xuống/vào). Trả false nếu không phải cặp hai mí.
    fn tach(&self, q: &[Vec3], c: Vec3, canh: [u32; 2], tg: [u32; 3], sau: f32, ra: &mut Vec<Day>) -> bool {
        let (Some(a), Some(b)) = (self.mi_cua(&canh), self.mi_cua(&tg)) else { return false };
        if a == b {
            return false;
        }
        let r = |ds: &[u32]| ds.iter().map(|&i| q[i as usize].distance(c)).sum::<f32>() / ds.len() as f32;
        let (ngoai, trong): (&[u32], &[u32]) = if r(&canh) >= r(&tg) { (&canh, &tg) } else { (&tg, &canh) };
        let dong = |ds: &[u32]| ds.iter().copied().filter(|&i| self.dong[i as usize]).collect::<Vec<u32>>();
        let (dn, dt) = (dong(ngoai), dong(trong));
        let m = sau + TACH_LE * self.khe_cau;
        if dn.is_empty() {
            // Phía ngoài không dời được: phía trong lùi vào theo bán kính.
            dt.iter().for_each(|&i| ra.push((i, -(q[i as usize] - c).normalize_or_zero(), m)));
            return !dt.is_empty();
        }
        dn.iter().for_each(|&i| ra.push((i, (q[i as usize] - c).normalize_or_zero(), m)));
        // Ghim phía trong (đẩy 0): không để lan điều hoà kéo nó theo phía ngoài (cặp cắt mãi, dời trôi dần).
        dt.iter().for_each(|&i| ra.push((i, Vec3::ZERO, 0.0)));
        true
    }

    /// Năm đỉnh của một cặp dời một phần về trung bình dời của chúng.
    fn dong_thuan(&self, nen: &[Vec3], q: &[Vec3], ds: [u32; 5], ra: &mut Vec<Day>) {
        let u = |i: u32| q[i as usize] - nen[i as usize];
        let tb = ds.iter().map(|&i| u(i)).sum::<Vec3>() / 5.0;
        for &i in ds.iter().filter(|&&i| self.dong[i as usize]) {
            let v = (tb - u(i)) * BUOC;
            let m = v.length();
            if m > 1e-9 {
                ra.push((i, v / m, m));
            }
        }
    }

    /// Quy đẩy về đỉnh bên trái: đỉnh bên phải → cặp gương, véc-tơ lật.
    pub(crate) fn ve_trai(&self, i: u32, h: Vec3) -> Option<(u32, Vec3)> {
        if !self.dong.get(i as usize).copied().unwrap_or(false) {
            return None;
        }
        if self.trai[i as usize] {
            return Some((i, h));
        }
        self.guong.get(i as usize).copied().flatten().filter(|&j| self.trai[j as usize]).map(|j| (j, lat(h)))
    }
}
