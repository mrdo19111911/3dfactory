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
use crate::day_dep::{DayDep, KHUNG_DINH};
use crate::kieu::{Da, Manh, MoPhongRong, ThamSoVai, ThanMac, TruongKc, Vec3};
use crate::kieu_rong::{BoMoPhongRong, MEM_UON_RONG};
use crate::lang_yen::LangYen;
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

/// Giới hạn lệch LÚC LẮNG NGHỈ (quanh vị trí dựng): bán kính = max(`R_MIN_DA`, `HE_SO_R_DA` × khoảng cách trắc địa tới ghim gần nhất) (m). ĐO
/// 2026-12-16: không có thì cổ áo đứng của `vay_xanh_mu` (cao hơn hàng ghim 7 cm) lật sập 47 cm ngay lúc lắng nghỉ với 4
/// bước con (12 bước con: 9,8 cm; đường cũ 5,6 cm) — gốc "váy lệch LBS 84,5 cm" trong app. Hệ số 0,5 / 0,3 / 0,2 →
/// lắng nghỉ dời max 13,4 / 12,1 / 7,8 cm → chọn 0,2 (gấu váy cách ghim 60 cm vẫn đung đưa được 12 cm).
pub const R_MIN_DA: f32 = 0.05;
pub const HE_SO_R_DA: f32 = 0.2;

/// `dat_lai`: số bước quét ma trận từ tư thế cũ sang mới, và số bước giữ ở tư thế mới (xoá vận tốc mỗi bước).
pub const QUET_DAT_LAI: usize = 12;
pub const GIU_DAT_LAI: usize = 6;

/// `buoc`: số bước tối đa của một khung dài (như tóc): app dưới 15 khung/s thì vải chậm hơn thật, không nặng thêm nữa.
pub const BUOC_BU_TOI_DA: usize = 4;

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
    /// Mỗi đỉnh lưới hiển thị: khoảng cách (m) đi trên mặt vải tới ghim gần nhất ở dáng nghỉ (∞ = vỏ không ghim).
    pub xa_ghim: Vec<f32>,
    /// ms khung gần nhất: (skin thân cần + bộ giải XPBD, đẩy lưới hiển thị) — chẩn đoán.
    pub ms: (f64, f64),
    /// `buoc_tre`: ảnh chụp proxy cho luồng đẩy + (vị trí proxy, collider) của khung đang chờ đẩy.
    mp_dep: MoPhongRong,
    cho: Option<(Vec<Vec3>, VatNang)>,
    /// Ma trận da của bước gần nhất (mốc quét của `dat_lai`).
    mt_cu: Vec<Mat4>,
    /// Đứng yên ở `mt_cu` bao lâu, vải đã nghỉ chưa.
    yen: LangYen,
    /// ms từng pha của bước đẩy lưới hiển thị gần nhất (`DayDep::dinh_nhanh`).
    pub pha_day: crate::day_dep::nhanh::PhaDay,
}

impl RongNhanh {
    /// Dựng + lắng ở thân nghỉ (BLOCKING; gọi được ở luồng nền: không trạng thái toàn cục, kết quả `Send`).
    /// `m` = mảnh ĐÃ vừa dáng; `vat` = vật va chạm của thân (`VatNang::moi`), dùng bản sao đặt về dáng nghỉ.
    pub fn moi(m: &Manh, than_nghi: &ThanMac, vat: &VatNang) -> RongNhanh {
        let mut vat = vat.clone();
        vat.cap_nhat(&vec![Mat4::IDENTITY; than_nghi.khung.xuong.len()]);
        let n = than_nghi.dinh.len();
        let mut s = RongNhanh { bo: BoMoPhongRong::tu_mp(MoPhongRong::default(), 0), day: None, dep: m.dinh.clone(), nghi: than_nghi.dinh.to_vec(),
            da: than_nghi.da.clone(), tam: than_nghi.tam.to_vec(), than: than_nghi.dinh.to_vec(), can: Vec::new(), buoc: BuocNhanh::default(), loi: None, xa_ghim: vec![f32::INFINITY; m.dinh.len()], ms: (0.0, 0.0),
            mp_dep: MoPhongRong::default(), cho: None, mt_cu: Vec::new(), yen: LangYen::default(), pha_day: [0.0; 4] };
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
        let mut bn = BuocNhanh::default();
        bn.dong_bo = true;
        // Giới hạn lệch lúc lắng: tâm = đỉnh proxy LÚC DỰNG (dáng nghỉ); bán kính theo khoảng cách trắc địa tới ghim.
        let g: Vec<xuong_pbd::kieu::Ghim> = bo.mp.ghim.dinh.iter().map(|&d| xuong_pbd::kieu::Ghim { dinh: d, dich: Vec3::ZERO, mem: 0.0 }).collect();
        let (geo, _) = xuong_pbd::trac_dia_mat::trac_dia_mat(bo.mp.proxy.dinh.len(), &bo.mp.keo, &bo.mp.uon, &g);
        bn.r_da = geo.iter().map(|&d| if d.is_finite() { (R_MIN_DA as f64).max(HE_SO_R_DA as f64 * d) as f32 } else { f32::INFINITY }).collect();
        bn.dich_da = bo.mp.proxy.dinh.clone();
        let p = &bo.mp.proxy;
        for (i, xa) in s.xa_ghim.iter_mut().enumerate() {
            *xa = match p.bam_dep.tam_than.get(i) {
                Some(&t) => p.tam[t as usize].iter().map(|&k| geo[k as usize]).fold(f64::INFINITY, f64::min),
                None => geo[i],
            } as f32;
        }
        bn.cao_vat = bo.mp.ghim.dinh.iter().map(|&d| vat.kc(bo.mp.proxy.dinh[d as usize]).0).collect();
        let bc = bo.mp.ts.buoc_con;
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
        // Giữ bộ giải + bộ đệm đã lắng (gói đã dựng → khung đầu không dựng lại ~160 ms).
        // Giới hạn lệch CHỈ lúc lắng. ĐO 2026-12-16 (6 tư thế, giãn max váy/công sở): tắt lúc chạy 61/1566 %; bật lúc chạy
        // với tâm = LBS theo da: hệ số 0,2 → 1105/2203 %, 0,5 → 392/2441 %, 0,3 chỉ vùng < 30 cm trắc địa → 812/1810 %
        // (LBS không phải thế cân bằng của vải khi squat) → tắt.
        bn.dong_bo = false;
        bn.r_da.clear();
        bn.dich_da.clear();
        s.buoc = bn;
        s.can = s.buoc.chi_than_ghim(&bo.mp, than_nghi.tam, n);
        s.mp_dep.proxy = bo.mp.proxy.clone();
        let dep = bo.dinh_dep();
        if dep.len() == m.dinh.len() {
            s.dep = dep;
        }
        s.bo = bo;
        s
    }

    /// MỘT khung: `mt` = ma trận da khung này; `vat` ĐÃ `cap_nhat(mt)` (một lần mỗi khung cho mọi mảnh rộng);
    /// `dt` = giờ đã trôi từ khung trước (s): khung dài chia thành các bước gần `DT`, thân đi dần qua từng bước (không thì
    /// vải chạy chậm hơn thân mấy lần và bị thân văng đi); lưới hiển thị vẫn chỉ đẩy một lần. Trả đỉnh áo (thứ tự
    /// `Manh::dinh`), hợp lệ tới lần gọi sau.
    pub fn buoc(&mut self, mt: &[Mat4], vat: &VatNang, dt: f32) -> &[Vec3] {
        if self.loi.is_some() || self.da_lang(mt) {
            return &self.dep;
        }
        let dt = dt.min(BUOC_BU_TOI_DA as f32 * DT);
        let n = (dt / DT).round().max(1.0);
        self.quet(mt, vat, n as usize, 0, dt / n);
        let t1 = std::time::Instant::now();
        if let Some(d) = &mut self.day {
            (self.dep, self.pha_day) = d.dinh_nhanh(&self.bo.mp, vat, Some(crate::vat_nang::BIEN_LUOI), self.bo.giai.nhom());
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
                        Some(d) => d.dinh_nhanh(&mp, &v, Some(crate::vat_nang::BIEN_LUOI), &mut Default::default()).0,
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

    /// ĐẶT LẠI ngay về tư thế `mt` (đổi clip, tua, về dáng nghỉ…) trong MỘT lời gọi: quét bên trong `QUET_DAT_LAI` bước
    /// từ ma trận của bước trước (dáng nghỉ nếu chưa bước) sang `mt` (nội suy tuyến tính ma trận như app) rồi giữ
    /// `GIU_DAT_LAI` bước ở `mt`, XOÁ VẬN TỐC sau mỗi bước — vải được thân quét liên tục nên không kẹt sai phía chân/thân
    /// (đo 2026-12-16, giả: đặt thẳng proxy theo da ở 40 % squat làm gấu kẹt trong cẳng chân, rung 4–6 cm/khung mãi không
    /// lắng). Rồi đặt lại vết khung trước của máy đẩy và đẩy lưới hiển thị một lần với `vat` (ĐÃ `cap_nhat(mt)`); `dinh()`
    /// trả kết quả ngay, vận tốc 0. Chi phí ≈ (`QUET_DAT_LAI` + `GIU_DAT_LAI`) × thời gian bộ giải một khung. Đã lắng ở đúng `mt` thì giữ nguyên.
    pub fn dat_lai(&mut self, mt: &[Mat4], vat: &VatNang) {
        if self.loi.is_some() || self.da_lang(mt) {
            return;
        }
        self.quet(mt, vat, QUET_DAT_LAI, GIU_DAT_LAI, DT);
        if self.loi.is_some() {
            return;
        }
        self.cho = None;
        if let Some(d) = self.day.take() {
            let mut d = d.khung_dinh(&self.bo.mp, KHUNG_DINH);
            (self.dep, self.pha_day) = d.dinh_nhanh(&self.bo.mp, vat, Some(crate::vat_nang::BIEN_LUOI), self.bo.giai.nhom());
            self.day = Some(d);
        }
    }

    /// `n` bước bộ giải (mỗi bước `dt`), thân đi thẳng từ ma trận bước trước (dáng nghỉ nếu chưa bước) tới `mt`; `giu` > 0:
    /// đứng yên thêm `giu` bước và xoá vận tốc sau MỌI bước. `vat` ĐÃ `cap_nhat(mt)`. Dừng ở bước lỗi.
    fn quet(&mut self, mt: &[Mat4], vat: &VatNang, n: usize, giu: usize, dt: f32) {
        let dau = if self.mt_cu.len() == mt.len() { self.mt_cu.clone() } else { vec![Mat4::IDENTITY; mt.len()] };
        let mut giua = None;
        for s in 1..=n + giu {
            if s < n {
                let w = s as f32 / n as f32;
                let m: Vec<Mat4> = dau.iter().zip(mt).map(|(a, b)| *a * (1.0 - w) + *b * w).collect();
                let v = giua.get_or_insert_with(|| vat.clone());
                v.cap_nhat(&m);
                self.giai(&m, v, dt);
            } else {
                self.giai(mt, vat, dt);
            }
            if self.loi.is_some() {
                return;
            }
            if giu > 0 {
                self.bo.mp.vai.v.fill(Vec3::ZERO);
            }
        }
    }

    /// Vải đã nghỉ và thân vẫn ở đúng tư thế `mt`: bước thêm không đổi gì.
    pub fn da_lang(&self, mt: &[Mat4]) -> bool {
        self.yen.nghi && mt == &self.mt_cu[..]
    }

    /// Skin phần thân ghim cần + bộ giải XPBD một bước (đã lắng thì thôi); ghi `ms.0`.
    fn giai(&mut self, mt: &[Mat4], vat: &VatNang, dt: f32) {
        if self.da_lang(mt) {
            return;
        }
        let t0 = std::time::Instant::now();
        self.bo.mp.ts.tat_dan = ThamSoVai::default().tat_dan + self.yen.truoc(mt == &self.mt_cu[..], dt);
        for &i in &self.can {
            let (i, (xs, ws)) = (i as usize, self.da.hang(i as usize));
            let x = self.nghi[i];
            self.than[i] = if xs.is_empty() { x } else { xs.iter().zip(ws).fold(Vec3::ZERO, |s, (&b, &w)| s + w * mt[b as usize].transform_point3(x)) };
        }
        self.mt_cu.clear();
        self.mt_cu.extend_from_slice(mt);
        let bc = self.bo.mp.ts.buoc_con;
        if let Err(e) = self.buoc.buoc(&mut self.bo, &self.than, &self.tam, vat, bc, dt) {
            self.loi = Some(format!("bộ giải: {e:?}"));
        }
        self.yen.sau(&mut self.bo.mp.vai.v);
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

    /// ms từng pha của khung gần nhất: [skin + bộ giải (tổng), chuẩn bị ghim, gói kéo, bộ giải, giới hạn giãn, đẩy lưới
    /// hiển thị] và cờ "khung này thả ghim".
    pub fn pha(&self) -> ([f32; 6], bool) {
        let b = self.buoc.ms_pha;
        ([self.ms.0 as f32, b[0], b[1], b[2], b[3], self.ms.1 as f32], self.buoc.tha_ghim)
    }

    /// Số đo lần đẩy lưới hiển thị gần nhất (vòng trượt, số truy vấn kc, có rơi về `gioi_han` dự phòng) — chẩn đoán.
    pub fn so_truot(&self) -> Option<crate::day_truot::SoTruot> {
        self.day.as_ref().map(|d| d.so_truot())
    }

    /// Bộ giải mới (thả ghim) dựng chưa xong thì không đứng đợi (`BuocNhanh::khong_chan`): dùng trong app.
    pub fn khong_cho_dung(&mut self) {
        self.buoc.khong_chan = true;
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
