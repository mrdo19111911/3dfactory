//! Trường dời dùng chung cho mày/mũi/má: một phép UỐN KHÔNG GIAN trơn d(x) = w(x)·v (hoặc w(x)·biên độ·pháp
//! tuyến cho phồng), w chỉ phụ thuộc VỊ TRÍ 3D: Gauss theo khoảng cách Euclid (đủ ba trục) tới đường nguồn,
//! biên mềm, nhân hệ số né theo khoảng cách 3D tới đường né (bờ mí, gờ môi). Vì w trơn trong không gian và
//! độ dốc |∇w|·|v| < 1, các lớp da sát nhau (hai môi, mặt trong lỗ mũi, lớp lót miệng) đi cùng nhau, phép
//! uốn đơn ánh nên không tạo cặp tam giác cắt nhau mới; bán kính cắt 3D giới hạn vùng (sau đầu = 0 đúng).
//! (Bản đầu dùng mặt nạ trắc địa + `truot_mat`: hai lớp sát nhau cách xa theo bề mặt nhận trọng số khác
//! nhau, khoé miệng sinh 80–160 cặp cắt mới — đã bỏ.) Chỉ đỉnh da dời; mắt/răng/lưỡi đứng yên.
//! Đối xứng: trường bên phải là GƯƠNG CỦA HÀM bên trái, d_R(p) = gương(d_L(gương(p))) (đặt bên trái lật qua
//! x = 0), nên vẫn trơn và đơn ánh dù lưới tam giác hoá không gương; núm giữa có đặt đối xứng sẵn
//! (`hai_ben`); phồng (pháp tuyến theo đỉnh) lấy thêm trung bình với đỉnh gương. Hệ quả: mốc bên phải không
//! dùng — bên phải theo gương bên trái (cặp lệch ≤ 0,5 mm chỉ làm lệch ≤ độ dốc × 0,5 mm).
//! (Bản chép giá trị đỉnh gương sang bên phải tạo cặp cắt mới sâu 0,3 mm ở khoé phải: đã bỏ.)

use crate::kieu::Vec3;
use crate::vung_chung::NenVung;

/// Mức Gauss nơi trường về 0 (biên mềm bằng smoothstep từ mức này).
pub const CAT: f32 = 0.05;

/// Cách dời của một trường.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KieuDoi {
    /// Dời theo hướng cố định (thế giới; được chuẩn hoá), quãng = biên độ ở nguồn.
    Doi(Vec3),
    /// Phồng theo pháp tuyến đỉnh (chiều quấn tam giác, ra ngoài), quãng = biên độ × trọng số.
    Phong,
    /// Lõm: lùi sâu ngược PHÁP TUYẾN CỤC BỘ LÀM MƯỢT tại nguồn đầu tiên (trung bình pháp tuyến đỉnh da trong bán
    /// kính `.0` m; thành phần ngang lật ra ngoài, bỏ thành phần y — xem `truong`), một véc-tơ cố định cho cả
    /// trường (nên vẫn trơn, đơn ánh như `Doi`).
    Lom(f32),
    /// Lõm theo PHÁP TUYẾN ĐỈNH THÔ `.0` (ra ngoài, tại nguồn): ở tâm (nguồn) và phía ngoài khoé hướng dời = đúng
    /// −pháp tuyến; phía TRONG (về giữa miệng, hai môi) pha dần sang hướng tránh ép môi (bỏ y, ngang lật ra ngoài)
    /// khi cách nguồn theo x từ `.1[0]` đến `.1[1]` m. Một hàm vị trí trơn nên vẫn đơn ánh; gương lật `.0`.
    LomPhap(Vec3, [f32; 2]),
}

/// Đặt một trường (vị trí thế giới, m). `nguon`: điểm nguồn; `noi` = nối các nguồn thành đường gấp khúc theo thứ tự (khoảng cách tới
/// đường) hay chỉ tới từng điểm. `sigma` (m) Gauss 3D; `bien_do` (m) ở nguồn. `ne`: các đường gấp khúc vùng
/// né (điểm theo thứ tự; `ne_kin` = khép vòng) với `ne_kc` = [a, b] (m): hệ số 0 khi cách đường né gần nhất
/// ≤ a, lên 1 khi ≥ b.
#[derive(Clone, Debug, PartialEq)]
pub struct DatTruong {
    pub nguon: Vec<Vec3>,
    pub noi: bool,
    pub sigma: f32,
    pub kieu: KieuDoi,
    pub bien_do: f32,
    pub ne: Vec<Vec<Vec3>>,
    pub ne_kin: bool,
    pub ne_kc: [f32; 2],
    /// Nửa bề dày (m) "vùng chết" theo y quanh độ cao nguồn: khoảng cách tính với |Δy| bớt đi lượng này (≥ 0),
    /// nên các lớp da chồng nhau trong dải (hai môi ở khe miệng) nhận cùng trọng số và đi cùng nhau. 0 = tắt.
    pub chet_y: f32,
}

impl DatTruong {
    /// Trường không né, nguồn rời.
    pub fn moi(nguon: Vec<Vec3>, sigma: f32, kieu: KieuDoi, bien_do: f32) -> DatTruong {
        DatTruong { nguon, noi: false, sigma, kieu, bien_do, ne: Vec::new(), ne_kin: false, ne_kc: [0.0; 2], chet_y: 0.0 }
    }

    /// Đặt lật qua x = 0 (nguồn, đường né, hướng dời).
    pub fn guong(&self) -> DatTruong {
        let kieu = match self.kieu {
            KieuDoi::Doi(h) => KieuDoi::Doi(lat(h)),
            KieuDoi::LomPhap(n, kc) => KieuDoi::LomPhap(lat(n), kc),
            k => k,
        };
        DatTruong { nguon: self.nguon.iter().map(|p| lat(*p)).collect(), ne: self.ne.iter().map(|d| d.iter().map(|p| lat(*p)).collect()).collect(), kieu, ..self.clone() }
    }

    /// Đặt đối xứng cho núm giữa: nguồn và đường né của bên trái cộng bản lật (nguồn không nối qua giữa).
    pub fn hai_ben(&self) -> DatTruong {
        let g = self.guong();
        DatTruong { nguon: [self.nguon.clone(), g.nguon].concat(), noi: false, ne: [self.ne.clone(), g.ne].concat(), ..self.clone() }
    }
}

/// smoothstep trên [0, 1].
fn em(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Gương qua mặt x = 0.
pub fn lat(v: Vec3) -> Vec3 {
    Vec3::new(-v.x, v.y, v.z)
}

/// Bán kính nơi Gauss σ rơi xuống `CAT`: ngoài bán kính này (3D) trường đúng bằng 0.
pub fn ban_kinh(sigma: f32) -> f32 {
    sigma * (-2.0 * CAT.ln()).sqrt()
}

/// Khoảng cách từ `p` tới đường gấp khúc `diem` (nối liền nếu `noi`, khép vòng nếu `kin`); rỗng → ∞.
pub fn kc_duong(p: Vec3, diem: &[Vec3], noi: bool, kin: bool) -> f32 {
    let doan = |a: Vec3, b: Vec3| {
        let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-20)).clamp(0.0, 1.0);
        p.distance(a + (b - a) * t)
    };
    let mut d = diem.iter().map(|q| p.distance(*q)).fold(f32::INFINITY, f32::min);
    if noi && diem.len() > 1 {
        let so = if kin { diem.len() } else { diem.len() - 1 };
        d = (0..so).map(|k| doan(diem[k], diem[(k + 1) % diem.len()])).fold(d, f32::min);
    }
    d
}

/// Dời `p` về phía độ cao trung bình của nguồn tối đa `h` theo y (ánh xạ 1-Lipschitz; h = 0 giữ nguyên).
fn ep_y(p: Vec3, nguon: &[Vec3], h: f32) -> Vec3 {
    if h <= 0.0 || nguon.is_empty() {
        return p;
    }
    let y0 = nguon.iter().map(|q| q.y).sum::<f32>() / nguon.len() as f32;
    Vec3::new(p.x, y0 + (p.y - y0).signum() * ((p.y - y0).abs() - h).max(0.0), p.z)
}

impl NenVung {
    /// Trọng số trường (0..1) của mọi đỉnh; đỉnh không phải da = 0.
    pub fn trong_so(&self, dat: &DatTruong) -> Vec<f32> {
        let (s, r) = (dat.sigma.max(1e-6), ban_kinh(dat.sigma.max(1e-6)));
        let (a, b) = (dat.ne_kc[0], dat.ne_kc[1].max(dat.ne_kc[0] + 1e-6));
        self.dinh
            .iter()
            .zip(&self.la_da)
            .map(|(p, &da)| {
                let d = if da { kc_duong(ep_y(*p, &dat.nguon, dat.chet_y), &dat.nguon, dat.noi, false) } else { f32::INFINITY };
                if !(d < r) {
                    return 0.0;
                }
                let w = em(((-d * d / (2.0 * s * s)).exp() - CAT) / (1.0 - CAT));
                let e = dat.ne.iter().map(|d| kc_duong(*p, d, true, dat.ne_kin)).fold(f32::INFINITY, f32::min);
                if e.is_finite() { w * em((e - a) / (b - a)) } else { w }
            })
            .collect()
    }

    /// Trường dời (m) ở w = 1; ngoài vùng đúng bằng 0.
    pub fn truong(&self, dat: &DatTruong) -> Vec<Vec3> {
        let w = self.trong_so(dat);
        match dat.kieu {
            KieuDoi::Doi(h) => {
                let v = h.normalize_or_zero() * dat.bien_do;
                w.iter().map(|&k| v * k).collect()
            }
            // Chiều lấy THẲNG từ pháp tuyến đỉnh (`phap_tuyen` = tổng diện tích có hướng theo chiều quấn, ra ngoài
            // theo quy ước lưới): không còn so với tâm mọi đỉnh da (lưới cả người → tâm ở bụng → chiều lật).
            KieuDoi::Phong => (0..w.len()).map(|i| if w[i] > 0.0 { self.phap[i] * (dat.bien_do * w[i]) } else { Vec3::ZERO }).collect(),
            KieuDoi::LomPhap(n, kc) => {
                let c = dat.nguon.first().copied().unwrap_or(Vec3::ZERO);
                let (tam, ne) = (-n.normalize_or_zero(), Vec3::new(n.x, 0.0, -n.z).normalize_or_zero());
                let b = kc[1].max(kc[0] + 1e-6);
                (0..w.len())
                    .map(|i| {
                        if w[i] <= 0.0 {
                            return Vec3::ZERO;
                        }
                        let u = (c.x - self.dinh[i].x) * if c.x >= 0.0 { 1.0 } else { -1.0 };
                        let t = em((u - kc[0]) / (b - kc[0]));
                        (tam * (1.0 - t) + ne * t).normalize_or_zero() * (dat.bien_do * w[i])
                    })
                    .collect()
            }
            KieuDoi::Lom(r) => {
                // p = pháp tuyến cục bộ làm mượt (ra ngoài). Thành phần SÂU (−z, ngược p) giữ nguyên; thành phần
                // ngang của −p ở khoé miệng trỏ VÀO giữa miệng (đo thật: ép hai môi, cặp cắt mới 0,3 mm), nên được
                // lật ra ngoài (khoé lùi và giãn ngang, như dimple thật); bỏ thành phần y (ép dọc hai lớp môi).
                let p = self.phap_cuc_bo(dat.nguon.first().copied().unwrap_or(Vec3::ZERO), r);
                let v = Vec3::new(p.x, 0.0, -p.z).normalize_or_zero() * dat.bien_do;
                w.iter().map(|&k| v * k).collect()
            }
        }
    }

    /// Pháp tuyến cục bộ làm mượt tại `p`: tổng pháp tuyến đỉnh da trong bán kính `r` (m), chuẩn hoá; không có → 0.
    pub fn phap_cuc_bo(&self, p: Vec3, r: f32) -> Vec3 {
        let t: Vec3 = (0..self.dinh.len()).filter(|&i| self.la_da[i] && self.dinh[i].distance(p) <= r).map(|i| self.phap[i]).sum();
        t.normalize_or_zero()
    }

    /// Núm giữa: d_i ← ½ (d_i + gương(d_gương(i))) trên mọi cặp gương; đỉnh không cặp giữ nguyên.
    pub fn doi_xung_giua(&self, d: &mut [Vec3]) {
        let goc = d.to_vec();
        for (i, c) in self.cap.iter().enumerate() {
            if let Some(j) = *c {
                d[i] = 0.5 * (goc[i] + lat(goc[j as usize]));
            }
        }
    }

    /// Cặp trường (trái, phải): phải = gương của hàm trường trái (xem đầu tệp).
    pub fn cap_truong(&self, trai: &DatTruong) -> (Vec<Vec3>, Vec<Vec3>) {
        (self.truong(trai), self.truong(&trai.guong()))
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn kc_duong_doan_va_diem() {
        let d = [Vec3::ZERO, Vec3::X];
        let p = Vec3::new(0.5, 1.0, 0.0);
        assert!((kc_duong(p, &d, true, false) - 1.0).abs() < 1e-6);
        assert!((kc_duong(p, &d, false, false) - 1.25f32.sqrt()).abs() < 1e-6);
        assert_eq!(kc_duong(p, &[], true, false), f32::INFINITY);
        assert!((ban_kinh(0.01) - 0.024477).abs() < 1e-5);
    }

    #[test]
    fn truong_dung_bien_do_va_ngoai_vung_bang_0() {
        let g = crate::vung_gia::dau_gia_co_moc();
        let nen = NenVung::moi(&g.vao(xuong_mat::kieu::Muc::Phim)).unwrap();
        let s = nen.moc(&g.khop, &["joint_nose.L_tail"]).unwrap();
        let dat = DatTruong::moi(vec![nen.dinh[s as usize]], 0.01, KieuDoi::Doi(Vec3::new(0.0, 2.0, 0.0)), 0.004);
        let d = nen.truong(&dat);
        assert!((d[s as usize] - Vec3::Y * 0.004).length() < 1e-7);
        let p = nen.dinh[s as usize];
        for (i, v) in d.iter().enumerate() {
            if nen.dinh[i].distance(p) >= ban_kinh(0.01) || !nen.la_da[i] {
                assert_eq!(*v, Vec3::ZERO, "đỉnh {i}");
            }
        }
        let (l, r) = nen.cap_truong(&dat);
        let hai = nen.truong(&dat.hai_ben());
        let mut giua = l.clone();
        nen.doi_xung_giua(&mut giua);
        for (i, c) in nen.cap.iter().enumerate() {
            let j = c.unwrap() as usize;
            let e = nen.dinh[i].distance(lat(nen.dinh[j]));
            assert!(r[i].distance(lat(l[j])) <= 0.5 * e + 1e-7, "gương hàm: lệch ≤ độ dốc × lệch cặp");
            assert!(hai[i].distance(lat(hai[j])) <= 0.5 * e + 1e-7 && giua[i].distance(lat(giua[j])) < 1e-9);
        }
    }
}
