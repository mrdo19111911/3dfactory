//! ĐẨY MẢNH ÔM RA KHỎI THÂN sau bám da — lớp THÊM, BẬT/TẮT được của `ao_nhanh::AoNhanh` (`bat_day_om`).
//!
//! Vì sao cần CPU: xuyên còn lại của mảnh Ôm bám da (`manh.da`, LBS) là do PHẦN THÂN KHÁC chạm tới (đùi lên bụng
//! khi squat, cánh tay vào sườn khi giơ tay), không phải do trọng số (trọng số đã là nội suy tam giác thân gần
//! nhất khi cách thân ≤ 1 cm, `trong_so_sach`) — sửa trọng số không thể biết phần thân khác ở đâu.
//!
//! Luật chung (mọi mảnh Ôm có da, không theo tên): trường `om_truong::TruongDa` (da thân thật LBS mỗi khung, lưới
//! băm; KHÔNG dùng viên nang `VatNang` — lệch tới −47 mm ở háng khi squat, xem `om_truong`). Lúc dựng: khe nghỉ f0
//! mỗi đỉnh. Mỗi khung: LBS mảnh (như GPU), f = kc (O(1)/đỉnh); đích t = min(f0, `KHOANG_HO`); f < t → đẩy (t − f)
//! theo pháp tuyến da. Khe TƯƠNG ĐỐI f0: đỉnh vốn sát/lấn thân lúc nghỉ không bị thổi phồng.
//! Làm trơn: độ đẩy lan ra lân cận theo hình nón dốc `DOC_DAY` (độ lớn giảm `DOC_DAY` × độ dài cạnh nghỉ mỗi
//! bước, hàng đợi chỉ chạm vùng bị đẩy) → không gai, giãn cạnh do đẩy ≤ √(1 + DOC²) − 1. Đỉnh mà vị trí đẩy
//! có kc NHỎ HƠN trước (kẹp giữa hai phần thân: ra khỏi đùi thì vào bụng) giữ chỗ LBS.

use crate::kieu::{BoDo, Da, LoaiManh, ThanMac, TruongKc, Vec3, KHOANG_HO};
use crate::om_truong::TruongDa;
use std::collections::VecDeque;
use xuong_kieu::kieu::Mat4;
use xuong_kieu::lbs::lbs_dinh;

/// Dốc nón làm trơn độ đẩy (m đẩy giảm mỗi m cạnh nghỉ).
pub const DOC_DAY: f32 = 0.5;
/// Chỉ giữ đỉnh thân cách áo Ôm (lúc nghỉ) trong ô kề cạnh này (m): phần thân xa hơn coi như không chạm áo.
pub const VUNG_THAN: f32 = 0.2;
/// Bỏ qua độ đẩy nhỏ hơn ngưỡng này (m) — tránh rung dưới 1 mm.
pub const DAY_MIN: f32 = 0.0005;

/// Một mảnh Ôm đang được đẩy.
#[derive(Clone, Debug)]
pub struct ManhDay {
    /// Chỉ số mảnh trong `BoDo::manh`.
    pub chi_so: usize,
    goc: Vec<Vec3>,
    da: Da,
    f0: Vec<f32>,
    ke: Vec<u32>,
    canh: Vec<(u32, f32)>,
    ra: Vec<Vec3>,
    lon: Vec<f32>,
    fk: Vec<f32>,
    huong: Vec<Vec3>,
    hang: VecDeque<u32>,
    trong_hang: Vec<bool>,
    cham: Vec<u32>,
}

/// Lớp đẩy của mọi mảnh Ôm có da. Tự sở hữu, `Send`.
#[derive(Clone, Debug, Default)]
pub struct DayOm {
    pub truong: TruongDa,
    pub manh: Vec<ManhDay>,
    /// Số đỉnh bị đẩy ở khung gần nhất (gồm vùng lan).
    pub so_day: u32,
    /// ms khung gần nhất: [cập nhật trường thân, LBS + đẩy mảnh].
    pub ms: [f32; 2],
}

/// Danh sách kề CSR theo cạnh tam giác, kèm độ dài cạnh nghỉ; láng giềng tăng dần, tất định.
fn ke_canh(dinh: &[Vec3], tam: &[[u32; 3]]) -> (Vec<u32>, Vec<(u32, f32)>) {
    let mut c: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).flat_map(move |k| [(t[k], t[(k + 1) % 3]), (t[(k + 1) % 3], t[k])])).collect();
    c.sort_unstable();
    c.dedup();
    let mut ke = vec![0u32; dinh.len() + 1];
    c.iter().for_each(|&(a, _)| ke[a as usize + 1] += 1);
    (0..dinh.len()).for_each(|i| ke[i + 1] += ke[i]);
    let canh = c.into_iter().map(|(a, b)| (b, dinh[a as usize].distance(dinh[b as usize]))).collect();
    (ke, canh)
}

impl ManhDay {
    fn moi(chi_so: usize, goc: &[Vec3], tam: &[[u32; 3]], da: &Da, vat: &TruongDa) -> ManhDay {
        let n = goc.len();
        let (ke, canh) = ke_canh(goc, tam);
        let f0 = goc.iter().map(|&p| vat.kc(p).0.min(KHOANG_HO)).collect();
        ManhDay {
            chi_so, goc: goc.to_vec(), da: da.clone(), f0, ke, canh, ra: Vec::with_capacity(n),
            lon: vec![0.0; n], fk: vec![0.0; n], huong: vec![Vec3::ZERO; n], hang: VecDeque::new(), trong_hang: vec![false; n], cham: Vec::new(),
        }
    }

    /// LBS + đẩy + lan nón. Trả số đỉnh bị đẩy.
    fn buoc(&mut self, mt: &[Mat4], vat: &TruongDa) -> u32 {
        lbs_dinh(&self.goc, &self.da, mt, &mut self.ra);
        for &i in &self.cham {
            self.lon[i as usize] = 0.0;
        }
        self.cham.clear();
        for (i, &p) in self.ra.iter().enumerate() {
            let (f, n) = vat.kc(p);
            self.fk[i] = f;
            let d = self.f0[i] - f;
            if d > DAY_MIN && n.is_finite() {
                self.lon[i] = d;
                self.huong[i] = n;
                self.cham.push(i as u32);
            }
        }
        // Hạt giống lớn trước (gần thứ tự Dijkstra → ít lần sửa lại khi lan); hoà → chỉ số nhỏ trước (tất định).
        let lon = &self.lon;
        self.cham.sort_unstable_by(|&a, &b| lon[b as usize].total_cmp(&lon[a as usize]).then(a.cmp(&b)));
        for &i in &self.cham {
            self.trong_hang[i as usize] = true;
            self.hang.push_back(i);
        }
        // Lan nón (label-correcting, FIFO): m_j ← max(m_j, m_i − DOC·l_ij), hướng theo nguồn.
        while let Some(i) = self.hang.pop_front() {
            let i = i as usize;
            self.trong_hang[i] = false;
            for k in self.ke[i] as usize..self.ke[i + 1] as usize {
                let (j, l) = self.canh[k];
                let (j, m) = (j as usize, self.lon[i] - DOC_DAY * l);
                if m > self.lon[j] + DAY_MIN && m > DAY_MIN {
                    if self.lon[j] == 0.0 {
                        self.cham.push(j as u32);
                    }
                    self.lon[j] = m;
                    self.huong[j] = self.huong[i];
                    if !self.trong_hang[j] {
                        self.trong_hang[j] = true;
                        self.hang.push_back(j as u32);
                    }
                }
            }
        }
        // Đẩy; đỉnh nào sau đẩy SÂU HƠN trước (kẹp giữa hai phần thân) thì giữ chỗ LBS.
        for &i in &self.cham {
            let i = i as usize;
            let q = self.ra[i] + self.lon[i] * self.huong[i];
            if vat.kc(q).0 >= self.fk[i].min(self.f0[i]) - DAY_MIN {
                self.ra[i] = q;
            }
        }
        self.cham.len() as u32
    }

    /// Đỉnh khung gần nhất.
    pub fn dinh(&self) -> &[Vec3] {
        &self.ra
    }
}

impl DayOm {
    /// Nhanh (chép thân + một lượt kc mỗi đỉnh áo). `bo` ĐÃ qua `mac_nghi_co_da`; chỉ mảnh Ôm có `da`. Không có → rỗng.
    pub fn moi(bo: &BoDo, than_nghi: &ThanMac) -> DayOm {
        let om: Vec<usize> = (0..bo.manh.len()).filter(|&i| bo.manh[i].loai == LoaiManh::Om && bo.manh[i].da.is_some()).collect();
        if om.is_empty() {
            return DayOm::default();
        }
        let vung: Vec<Vec3> = om.iter().flat_map(|&i| bo.manh[i].dinh.iter().copied()).collect();
        let vat = TruongDa::moi_gan(than_nghi, &vung, VUNG_THAN);
        let manh = om.into_iter().map(|i| {
            let m = &bo.manh[i];
            ManhDay::moi(i, &m.dinh, &m.tam, m.da.as_ref().expect("da"), &vat)
        }).collect();
        DayOm { truong: vat, manh, so_day: 0, ms: [0.0; 2] }
    }

    /// Bọc trường có sẵn (thử với dữ liệu giả). Mỗi phần tử `manh` = (chỉ số mảnh, đỉnh nghỉ, tam giác, da).
    pub fn tu_truong(vat: TruongDa, manh: &[(usize, &[Vec3], &[[u32; 3]], &Da)]) -> DayOm {
        let manh = manh.iter().map(|&(i, d, t, da)| ManhDay::moi(i, d, t, da, &vat)).collect();
        DayOm { truong: vat, manh, so_day: 0, ms: [0.0; 2] }
    }

    /// Chỉ số các mảnh app phải ghi đè đỉnh (không vẽ bằng LBS GPU) khi lớp này bật.
    pub fn ghi_de(&self) -> impl Iterator<Item = usize> + '_ {
        self.manh.iter().map(|m| m.chi_so)
    }

    /// MỘT khung: `mt` = ma trận da. Trả (chỉ số mảnh, đỉnh đã đẩy) cho MỌI mảnh của lớp.
    pub fn buoc(&mut self, mt: &[Mat4]) -> Vec<(usize, &[Vec3])> {
        let t0 = std::time::Instant::now();
        self.truong.cap_nhat(mt);
        let t1 = std::time::Instant::now();
        let vat = &self.truong;
        self.so_day = self.manh.iter_mut().map(|m| m.buoc(mt, vat)).sum();
        self.ms = [(t1 - t0).as_secs_f32() * 1e3, t1.elapsed().as_secs_f32() * 1e3];
        self.manh.iter().map(|m| (m.chi_so, m.dinh())).collect()
    }
}
