//! Mảnh RỘNG bước theo khung — ĐƯỜNG NHANH (THÊM, không thay `rong_khung::RongSong`): cùng proxy XPBD + ghim + máy
//! đẩy lưới đẹp như đường cũ, nhưng MỌI truy vấn khoảng cách đi qua `VatNang` (viên nang theo xương, cập nhật mỗi
//! khung bằng ma trận da) thay cho `KcLuoi` + `KcHop` dựng lại mỗi khung, và thân KHÔNG skin cả lưới: chỉ LBS các đỉnh
//! thân mà ghim cần (đỉnh tam giác ghim + vòng tam giác kề, để pháp tuyến đỉnh đúng như skin cả thân).
//! Mỗi khung: O(|đỉnh thân cần| + |T thân| (pháp tuyến) + bộ giải XPBD + truy vấn O(1) mỗi điểm).
//! Khởi tạo lắng nghỉ cũng va chạm `VatNang` (đỡ dựng `KcLuoi` mỗi khung lắng). Mọi thứ sở hữu → `Send`.
//! SONG SONG (`buoc_tre`): đẩy lưới hiển thị của khung f−1 chạy ở luồng thứ hai (`std::thread::scope`) trong lúc bộ giải
//! chạy khung f → thời gian thực ≈ max(giải, đẩy). Hai việc không chung dữ liệu (đẩy dùng ảnh chụp proxy + collider của
//! khung trước) nên kết quả TẤT ĐỊNH và đúng bằng `buoc` trễ một khung (test so bit trong `tests/do_ao_nhanh.rs`).

use crate::buoc_nhanh::BuocNhanh;
use crate::day_dep::DayDep;
use crate::kieu::{Da, Manh, MoPhongRong, ThamSoVai, ThanMac, Vec3};
use crate::kieu_rong::{BoMoPhongRong, MEM_UON_RONG};
use crate::mac_khung::{DT, MAT_DO, N_LANG_NGHI};
use crate::proxy::ap_proxy;
use crate::vai_rong::thu_khoi_tao_voi;
use crate::vat_nang::VatNang;
use xuong_kieu::kieu::Mat4;

/// Số bước con mỗi khung của đường nhanh (đường cũ 12). ĐO 2026-12-15 (`tests/do_ao_nhanh.rs`, 120 khung, vay/công sở):
/// 12 → 39/18 ms, 6 → 17/7, 4 → 15/5, 3 → 15/4, 2 → 15/3 ms (ít bước con thì proxy kém hơn → đẩy lưới hiển thị đắt
/// lên, tổng váy không giảm dưới ~14 ms); giãn hiển thị max 4,6 % (4) / 4,8 % (3) / 7,8 % (2) → chọn 4.
pub const BUOC_CON_NHANH: u32 = 4;
/// Số lượt kéo sau va chạm của đường nhanh (đường cũ 16): với 4 bước con, 8 cho giãn max 4,6 % như đường cũ (4 → 5,2 %).
pub const KEO_SAU_NHANH: u32 = 8;

/// Mảnh rộng đang chạy theo đường nhanh.
pub struct RongNhanh {
    bo: BoMoPhongRong,
    day: Option<DayDep>,
    dep: Vec<Vec3>,
    /// Thân: đỉnh nghỉ, da, tam giác, bộ đệm thân khung (chỉ `can` được cập nhật), đỉnh cần skin.
    nghi: Vec<Vec3>,
    da: Da,
    tam: Vec<[u32; 3]>,
    than: Vec<Vec3>,
    can: Vec<u32>,
    buoc: BuocNhanh,
    /// Lỗi khởi tạo/lắng/bộ giải; Some ⇒ `buoc` trả đỉnh khung cuối.
    pub loi: Option<String>,
    /// ms khung gần nhất: (skin thân cần + bộ giải XPBD, đẩy lưới hiển thị) — chẩn đoán.
    pub ms: (f64, f64),
    /// `buoc_tre`: ảnh chụp proxy cho luồng đẩy + (vị trí proxy, collider) của khung đang chờ đẩy.
    mp_dep: MoPhongRong,
    cho: Option<(Vec<Vec3>, VatNang)>,
}

impl RongNhanh {
    /// Dựng + lắng ở thân nghỉ (BLOCKING; gọi được ở luồng nền: không trạng thái toàn cục, kết quả `Send`).
    /// `m` = mảnh ĐÃ vừa dáng; `vat` = vật va chạm của thân (`VatNang::moi`), dùng bản sao đặt về dáng nghỉ.
    pub fn moi(m: &Manh, than_nghi: &ThanMac, vat: &VatNang) -> RongNhanh {
        let mut vat = vat.clone();
        vat.cap_nhat(&vec![Mat4::IDENTITY; than_nghi.khung.xuong.len()]);
        let n = than_nghi.dinh.len();
        let mut s = RongNhanh { bo: BoMoPhongRong::tu_mp(MoPhongRong::default(), 0), day: None, dep: m.dinh.clone(), nghi: than_nghi.dinh.to_vec(),
            da: than_nghi.da.clone(), tam: than_nghi.tam.to_vec(), than: than_nghi.dinh.to_vec(), can: Vec::new(), buoc: BuocNhanh::default(), loi: None, ms: (0.0, 0.0),
            mp_dep: MoPhongRong::default(), cho: None };
        let mp = match thu_khoi_tao_voi(m, than_nghi, &ThamSoVai::default(), MAT_DO, MEM_UON_RONG) {
            Ok(x) => x.0,
            Err(e) => {
                s.loi = Some(format!("khởi tạo: {e}"));
                return s;
            }
        };
        let mut mp = mp;
        (mp.ts.buoc_con, mp.ts.keo_sau) = (BUOC_CON_NHANH, KEO_SAU_NHANH);
        let mut bo = BoMoPhongRong::tu_mp(mp, 0);
        let (mut bn, bc) = (BuocNhanh::default(), bo.mp.ts.buoc_con);
        for _ in 0..N_LANG_NGHI {
            if let Err(e) = bn.buoc(&mut bo, than_nghi.dinh, than_nghi.tam, &vat, bc, DT) {
                s.loi = Some(format!("lắng nghỉ: {e:?}"));
                break;
            }
        }
        s.day = DayDep::moi(&bo.mp, than_nghi.dinh, than_nghi.tam).ok().map(|d| d.vo_cung(&bo.mp, &m.tam).voi_canh(&m.dinh, &m.tam));
        if s.day.is_none() {
            s.loi.get_or_insert_with(|| "dựng máy đẩy lưới hiển thị".into());
        }
        s.can = s.buoc.chi_than_ghim(&bo.mp, than_nghi.tam, n);
        let bo = BoMoPhongRong::tu_mp(bo.mp, 0);
        s.mp_dep.proxy = bo.mp.proxy.clone();
        let dep = bo.dinh_dep();
        if dep.len() == m.dinh.len() {
            s.dep = dep;
        }
        s.bo = bo;
        s
    }

    /// MỘT khung: `mt` = ma trận da khung này; `vat` ĐÃ `cap_nhat(mt)` (một lần mỗi khung cho mọi mảnh rộng);
    /// `dt` nên = `DT`. Trả đỉnh áo (thứ tự `Manh::dinh`), hợp lệ tới lần gọi sau.
    pub fn buoc(&mut self, mt: &[Mat4], vat: &VatNang, dt: f32) -> &[Vec3] {
        if self.loi.is_some() {
            return &self.dep;
        }
        self.giai(mt, vat, dt);
        let t1 = std::time::Instant::now();
        if let Some(d) = &mut self.day {
            self.dep = d.dinh_voi(&self.bo.mp, &[], &[], vat).0;
        }
        self.ms.1 = t1.elapsed().as_secs_f64() * 1e3;
        &self.dep
    }

    /// Như `buoc` nhưng SONG SONG, TRỄ MỘT KHUNG: bộ giải chạy khung này trong khi luồng thứ hai đẩy lưới hiển thị của
    /// khung trước; trả lưới hiển thị của KHUNG TRƯỚC (lần gọi đầu: lưới nghỉ). Dãy trả về trùng bit dãy `buoc` lùi một
    /// khung. Không trộn với `buoc` trên cùng một mảnh.
    pub fn buoc_tre(&mut self, mt: &[Mat4], vat: &VatNang, dt: f32) -> &[Vec3] {
        if self.loi.is_some() {
            return &self.dep;
        }
        let viec = self.cho.take().map(|(x, v)| (self.day.take(), std::mem::take(&mut self.mp_dep), x, v));
        let ra = std::thread::scope(|s| {
            let h = viec.map(|(mut day, mut mp, x, v)| {
                s.spawn(move || {
                    let t = std::time::Instant::now();
                    mp.vai.x = x;
                    let d = match &mut day {
                        Some(d) => d.dinh_voi(&mp, &[], &[], &v).0,
                        None => ap_proxy(&mp.proxy, &mp.vai.x),
                    };
                    (day, mp, d, t.elapsed().as_secs_f64() * 1e3)
                })
            });
            self.giai(mt, vat, dt);
            h.map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
        });
        if let Some((day, mp, d, ms)) = ra {
            (self.day, self.mp_dep, self.dep, self.ms.1) = (day, mp, d, ms);
        }
        self.cho = Some((self.bo.mp.vai.x.clone(), vat.clone()));
        &self.dep
    }

    /// Skin phần thân ghim cần + bộ giải XPBD một khung; ghi `ms.0`.
    fn giai(&mut self, mt: &[Mat4], vat: &VatNang, dt: f32) {
        let t0 = std::time::Instant::now();
        for &i in &self.can {
            let (i, (xs, ws)) = (i as usize, self.da.hang(i as usize));
            let x = self.nghi[i];
            self.than[i] = if xs.is_empty() { x } else { xs.iter().zip(ws).fold(Vec3::ZERO, |s, (&b, &w)| s + w * mt[b as usize].transform_point3(x)) };
        }
        let bc = self.bo.mp.ts.buoc_con;
        if let Err(e) = self.buoc.buoc(&mut self.bo, &self.than, &self.tam, vat, bc, dt) {
            self.loi = Some(format!("bộ giải: {e:?}"));
        }
        self.ms.0 = t0.elapsed().as_secs_f64() * 1e3;
    }

    /// Đỉnh áo của khung gần nhất.
    pub fn dinh(&self) -> &[Vec3] {
        &self.dep
    }

    /// Proxy XPBD (chẩn đoán/đo).
    pub fn bo(&self) -> &BoMoPhongRong {
        &self.bo
    }

    /// Chẩn đoán cộng dồn của giới hạn giãn: (ms, số lượt, số phép chiếu).
    pub fn do_gioi_han(&self) -> (f64, u64, u64) {
        self.buoc.do_gh
    }

    /// Số đỉnh thân skin mỗi khung (chẩn đoán).
    pub fn so_dinh_than_can(&self) -> usize {
        self.can.len()
    }
}
