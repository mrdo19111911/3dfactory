//! Một khung XPBD của mảnh rộng cho ĐƯỜNG NHANH: cùng các bước của `BoMoPhongRong::buoc_theo` (đích ghim bám da → thả
//! ghim lệch → ghim theo khớp cứng vỏ → `buoc_con` bước con, đích ghim nội suy, collider cố định trong khung) nhưng
//! GIỚI HẠN GIÃN chạy bằng `GioiHanNhanh` (trùng bit bản gốc, bỏ phép thử rỗng) SAU mỗi bước con thay cho trong vòng
//! của bộ giải: bộ giải chạy với `gioi_han_gian = 0`, rồi giới hạn trên gói kéo cùng thứ tự với bộ giải (`goi_nhanh::goi_keo`,
//! từ ghim ra, đỉnh ghim cứng w = 0) và cộng phần dời vào vận tốc (v += Δx/dt_con — như bản gốc, nơi vận
//! tốc lấy từ vị trí SAU giới hạn). Khác bản gốc chỉ ở chỗ kẹp tốc độ áp trước phần dời giới hạn. Thả ghim áp trễ
//! `KHUNG_CHO_DUNG` khung (bộ giải mới dựng nền, không vọt khung) và đo "chìm" theo khe nghỉ tới chính collider. Tất định.

use crate::ghim_khung::{ghim_theo_khung, nhom_vo, tha_ghim_lech, NhomVo, LECH_THA};
use crate::ghim_than::cap_nhat_ghim_vao;
use crate::gioi_han_nhanh::GioiHanNhanh;
use crate::kieu::{ThamSoVai, TruongKc, Vec3};
use crate::kieu_rong::BoMoPhongRong;
use xuong_kieu::lbs::phap_tuyen;
use xuong_pbd::buoc::{BoGiai, LoiBuoc};
use crate::goi_nhanh::{dung_nen, goi_keo, KHUNG_CHO_DUNG};
use xuong_pbd::nhan::GoiKeo;
use xuong_pbd::kieu::Ghim;

/// Dung sai kích hoạt của giới hạn giãn (tỉ lệ độ dài, xem `GioiHanNhanh::chay_dung_sai`). ĐO 2026-12-16 (váy/công sở,
/// 120 khung): 0 → giới hạn 4,8/1,9 ms mỗi khung (luôn đủ 64 cặp lượt), 1e-4 → 1,6/0,5, 1e-3 → 0,9/0,3, 5e-3 → 0,5/0,1;
/// giãn hiển thị max/p99 váy 4,6/4,0 → 4,6/4,1 (1e-3) → 4,6/4,4 (5e-3) → chọn 1e-3. ĐO 2026-12-17 (vạt áo khoác công sở,
/// đi bộ): 1e-3 → 1,8 ms mỗi khung, 5e-3 kèm `LUOT_GIOI_HAN` 12 → 0,6; đồ lót lòi, biên độ và giãn như cũ → chọn 5e-3.
pub const DUNG_SAI_GIOI_HAN: f32 = 0.005;
/// Số cặp lượt tối đa của giới hạn giãn mỗi bước con (phần còn dư sang bước con sau giải tiếp).
pub const LUOT_GIOI_HAN: u32 = 12;

/// Bộ đệm của bước nhanh (giữ qua các khung).
#[derive(Debug, Default)]
pub struct BuocNhanh {
    /// Gói kéo của giới hạn giãn + tập ghim cứng nó được dựng cho.
    keo: Vec<GoiKeo>,
    khoa: Vec<u32>,
    gh: GioiHanNhanh,
    w_hd: Vec<f32>,
    x0: Vec<Vec3>,
    /// Pháp tuyến chỉ trên phần thân ghim cần (rỗng = cả thân): tam giác chạm đỉnh ghim (tăng dần), đỉnh của các tam
    /// giác ghim, đỉnh của `tam_can`.
    tam_can: Vec<u32>,
    v_ghim: Vec<u32>,
    v_can: Vec<u32>,
    /// Chẩn đoán cộng dồn: (ms giới hạn giãn, số lượt, số phép chiếu).
    pub do_gh: (f64, u64, u64),
    /// ms từng pha của khung gần nhất: [chuẩn bị ghim (pháp tuyến, đích, thả, khớp), gói kéo, bộ giải, giới hạn giãn];
    /// `tha_ghim` = khung này có thả ghim (đổi tập ghim cứng → bộ giải dựng lại gói).
    pub ms_pha: [f32; 4],
    pub tha_ghim: bool,
    /// Thả ghim áp ngay (lúc lắng nghỉ) thay vì chờ bộ giải dựng nền.
    pub dong_bo: bool,
    /// Hết `KHUNG_CHO_DUNG` khung mà luồng dựng chưa xong thì KHÔNG đứng đợi (app: khung/`dat_lai` không khựng ~100 ms), đợi tiếp khung sau.
    /// Tắt (mặc định) = đợi, tất định theo số khung (test so bit).
    pub khong_chan: bool,
    /// Ngưỡng "chìm" của phép thả ghim theo CÙNG collider (khoảng cách tới collider của đỉnh ghim lúc nghỉ), thứ tự
    /// `mp.ghim`; rỗng → `ghim.bam.cao` (đường cũ). Viên nang lồi ra ngoài da ≤ 1 cm nên dùng `cao` (đo tới da thật)
    /// làm mọi ghim sát da bị coi là chìm và bị thả ngay lúc lắng nghỉ (đo 2026-12-16: váy 376 → 261 ghim, vải tụt 47 cm).
    pub cao_vat: Vec<f32>,
    /// GIỚI HẠN LỆCH (luật chung chống vải lật/sập, kiểu "max distance"; `RongNhanh` chỉ bật lúc lắng nghỉ):
    /// `dich_da[i]` = tâm của đỉnh proxy i, `r_da[i]` = bán kính cho phép (∞ = tắt); sau mỗi bước con đỉnh tự do xa
    /// hơn bị kéo về mặt cầu, vận tốc cộng phần dời như giới hạn giãn. Rỗng → tắt.
    pub dich_da: Vec<Vec3>,
    pub r_da: Vec<f32>,
    /// Nhóm ghim theo vỏ của tập ghim hiện tại (thả ghim → dựng lại).
    vo: Option<NhomVo>,
    /// Đang chờ bộ giải mới: (số khung còn lại, cờ thả, luồng dựng).
    cho: Option<(u32, Vec<bool>, std::thread::JoinHandle<BoGiai>)>,
}

/// Giữ phần tử không có cờ `tha` (giữ thứ tự).
fn loc<T>(v: &mut Vec<T>, tha: &[bool]) {
    let mut k = 0;
    v.retain(|_| (!tha[k], k += 1).0);
}

impl BuocNhanh {
    /// Giới hạn phần thân cần đúng ở khung sau về các tam giác ghim của `mp` (ghim chỉ bị thả, không thêm → tập
    /// này đủ suốt đời). Trả đỉnh thân phải skin mỗi khung (tăng dần). Pháp tuyến đỉnh ghim trùng bit `phap_tuyen` cả
    /// thân (cùng tập tam giác kề, cùng thứ tự cộng).
    pub fn chi_than_ghim(&mut self, mp: &crate::kieu::MoPhongRong, tam: &[[u32; 3]], n: usize) -> Vec<u32> {
        let mut v1 = vec![false; n];
        mp.ghim.bam.tam_than.iter().for_each(|&t| tam[t as usize].iter().for_each(|&k| v1[k as usize] = true));
        let mut can = vec![false; n];
        self.tam_can = (0..tam.len() as u32).filter(|&t| tam[t as usize].iter().any(|&k| v1[k as usize])).collect();
        self.tam_can.iter().for_each(|&t| tam[t as usize].iter().for_each(|&k| can[k as usize] = true));
        self.v_ghim = (0..n as u32).filter(|&i| v1[i as usize]).collect();
        self.v_can = (0..n as u32).filter(|&i| can[i as usize]).collect();
        self.v_can.clone()
    }

    /// Pháp tuyến đỉnh thân vào `pt` (cả thân, hoặc chỉ đỉnh ghim nếu đã `chi_than_ghim`).
    fn phap_tuyen(&self, than: &[Vec3], tam: &[[u32; 3]], pt: &mut Vec<Vec3>) {
        if self.tam_can.is_empty() {
            return phap_tuyen(than, tam, pt);
        }
        pt.resize(than.len(), Vec3::Y);
        self.v_can.iter().for_each(|&v| pt[v as usize] = Vec3::ZERO);
        for &t in &self.tam_can {
            let [a, b, c] = tam[t as usize].map(|i| i as usize);
            let n = (than[b] - than[a]).cross(than[c] - than[a]);
            (pt[a] += n, pt[b] += n, pt[c] += n);
        }
        self.v_ghim.iter().for_each(|&v| pt[v as usize] = pt[v as usize].normalize_or(Vec3::Y));
    }

    /// Kéo đỉnh tự do về trong cầu bán kính `r_da` quanh `dich_da`; trả có dời đỉnh nào không.
    fn gioi_han_da(&self, x: &mut [Vec3], w: &[f32]) -> bool {
        if self.dich_da.len() != x.len() || self.r_da.len() != x.len() {
            return false;
        }
        let mut doi = false;
        for i in 0..x.len() {
            let (d, r) = (x[i] - self.dich_da[i], self.r_da[i]);
            let l2 = d.length_squared();
            if w[i] > 0.0 && l2 > r * r && l2.is_finite() {
                x[i] = self.dich_da[i] + d * (r / l2.sqrt());
                doi = true;
            }
        }
        doi
    }

    /// Áp cờ thả ghim `tha` (theo thứ tự `mp.ghim`) lên ghim thân, đích khung và `cao_vat`.
    fn ap_tha(&mut self, bo: &mut BoMoPhongRong, tha: &[bool]) {
        self.vo = None;
        let g = &mut bo.mp.ghim;
        (loc(&mut g.dinh, tha), loc(&mut g.bam.tam_than, tha), loc(&mut g.bam.bary, tha), loc(&mut g.bam.cao, tha));
        loc(&mut bo.ghim, tha);
        if self.cao_vat.len() == tha.len() {
            loc(&mut self.cao_vat, tha);
        }
    }

    /// Thả ghim lệch (`tha_ghim_lech`): QUYẾT ở khung này; `dong_bo` → áp ngay (bộ giải tự dựng lại gói), không thì dựng
    /// bộ giải cho tập ghim mới ở luồng nền và ÁP sau đúng `KHUNG_CHO_DUNG` khung (trong lúc chờ không quyết thêm).
    fn tha(&mut self, bo: &mut BoMoPhongRong, vc: &dyn TruongKc, ts1: ThamSoVai, dtc: f32) {
        self.tha_ghim = false;
        if let Some(c) = self.cho.as_mut() {
            c.0 = c.0.saturating_sub(1);
            if c.0 == 0 && (!self.khong_chan || c.2.is_finished()) {
                let (_, tha, tay) = self.cho.take().expect("chờ");
                let moi = tay.join().unwrap_or_else(|e| std::panic::resume_unwind(e));
                self.ap_tha(bo, &tha);
                let cu = std::mem::replace(&mut bo.giai, moi);
                std::thread::spawn(move || drop(cu)); // dừng nhóm luồng cũ không chặn khung
                self.tha_ghim = true;
            }
            return;
        }
        let mp = &bo.mp;
        let cao = if self.cao_vat.len() == mp.ghim.dinh.len() { &self.cao_vat } else { &mp.ghim.bam.cao };
        let vo = self.vo.get_or_insert_with(|| nhom_vo(&mp.proxy.dinh, &mp.proxy.tam, &bo.ghim));
        let tha = tha_ghim_lech(&mp.proxy.dinh, vo, &bo.ghim, LECH_THA, vc, cao, mp.ts.day);
        if !tha.iter().any(|&t| t) {
            return;
        }
        if self.dong_bo {
            self.ap_tha(bo, &tha);
            self.tha_ghim = true;
        } else {
            let g: Vec<Ghim> = bo.ghim.iter().zip(&tha).filter(|x| !*x.1).map(|x| *x.0).collect();
            let tay = dung_nen(mp.vai.clone(), mp.keo.clone(), mp.uon.clone(), g, ts1, dtc);
            self.cho = Some((KHUNG_CHO_DUNG, tha, tay));
        }
    }

    /// Tiến `bo` một khung `dt` với `buoc_con` bước con. `than`/`tam` = thân khung (chỉ các đỉnh tam giác ghim và vòng
    /// kề cần đúng), `vc` = collider khung (cố định trong khung).
    pub fn buoc(&mut self, bo: &mut BoMoPhongRong, than: &[Vec3], tam: &[[u32; 3]], vc: &dyn TruongKc, buoc_con: u32, dt: f32) -> Result<(), LoiBuoc> {
        let t0 = std::time::Instant::now();
        self.ms_pha = [0.0; 4];
        let n = buoc_con.max(1);
        let dtc = dt / n as f32;
        let ts1 = ThamSoVai { buoc_con: 1, gioi_han_gian: 0.0, ..bo.mp.ts };
        self.phap_tuyen(than, tam, &mut bo.pt_than);
        bo.ghim.resize(bo.mp.ghim.dinh.len(), Ghim::default());
        bo.ghim_hong += cap_nhat_ghim_vao(&bo.mp.ghim, than, tam, &bo.pt_than, bo.mp.mem_ghim, &mut bo.ghim) as u64;
        self.tha(bo, vc, ts1, dtc);
        let mp = &mut bo.mp;
        let vo = self.vo.get_or_insert_with(|| nhom_vo(&mp.proxy.dinh, &mp.proxy.tam, &bo.ghim));
        ghim_theo_khung(&mp.proxy.dinh, vo, &mut bo.ghim);
        bo.dich_dau.clear();
        bo.dich_dau.extend(mp.ghim.dinh.iter().map(|&i| mp.vai.x[i as usize]));
        bo.ghim_con.clone_from(&bo.ghim);
        let t1 = std::time::Instant::now();
        self.ms_pha[0] = (t1 - t0).as_secs_f32() * 1e3;
        // Gói kéo cho giới hạn giãn: chỉ dựng lại khi tập ghim cứng đổi (`goi_keo`, không neo tầm xa).
        let khoa: Vec<u32> = bo.ghim_con.iter().filter(|r| r.mem == 0.0).map(|r| r.dinh).collect();
        if khoa != self.khoa || self.keo.is_empty() {
            self.w_hd.clone_from(&mp.vai.w);
            khoa.iter().for_each(|&d| if let Some(w) = self.w_hd.get_mut(d as usize) { *w = 0.0 });
            self.keo = goi_keo(&self.w_hd, &mp.keo, &mp.uon, &bo.ghim_con, dtc);
            self.gh.dung(mp.vai.x.len(), &self.keo);
            self.khoa = khoa;
        }
        self.ms_pha[1] = t1.elapsed().as_secs_f32() * 1e3;
        for s in 0..n {
            let a = (s + 1) as f32 / n as f32;
            for ((g, &d0), g1) in bo.ghim_con.iter_mut().zip(&bo.dich_dau).zip(&bo.ghim) {
                g.dich = if s + 1 == n { g1.dich } else { d0 + (g1.dich - d0) * a };
            }
            let tg = std::time::Instant::now();
            // Vật va chạm đứng yên trong khung: bước con sau dùng tiếp kc đã nhớ.
            let giai = if s == 0 { BoGiai::buoc } else { BoGiai::buoc_tiep };
            let d = giai(&mut bo.giai, &mut mp.vai, &mp.keo, &mp.uon, &bo.ghim_con, vc, &ts1, dtc)?;
            self.ms_pha[2] += tg.elapsed().as_secs_f32() * 1e3;
            let c = &mut bo.dem;
            (c.keo, c.uon, c.ghim, c.va_cham) = (c.keo + d.keo, c.uon + d.uon, c.ghim + d.ghim, c.va_cham + d.va_cham);
            (c.kep_uon, c.kep_van_toc) = (c.kep_uon + d.kep_uon, c.kep_van_toc + d.kep_van_toc);
            self.x0.clone_from(&mp.vai.x);
            let t = std::time::Instant::now();
            let luot = self.gh.chay_dung_sai(&mut mp.vai.x, &self.keo, mp.ts.gioi_han_gian, DUNG_SAI_GIOI_HAN, LUOT_GIOI_HAN);
            let keo_da = self.gioi_han_da(&mut mp.vai.x, &mp.vai.w);
            let e = t.elapsed().as_secs_f64() * 1e3;
            self.ms_pha[3] += e as f32;
            self.do_gh = (self.do_gh.0 + e, self.do_gh.1 + luot as u64, self.gh.so_chieu);
            if luot > 0 || keo_da {
                let k = 1.0 / dtc;
                for ((v, x), x0) in mp.vai.v.iter_mut().zip(&mp.vai.x).zip(&self.x0) {
                    if x != x0 {
                        *v += (*x - *x0) * k;
                    }
                }
            }
        }
        Ok(())
    }
}
