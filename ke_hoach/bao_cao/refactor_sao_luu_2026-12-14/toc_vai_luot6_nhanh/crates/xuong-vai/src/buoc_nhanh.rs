//! Một khung XPBD của mảnh rộng cho ĐƯỜNG NHANH: cùng các bước của `BoMoPhongRong::buoc_theo` (đích ghim bám da → thả
//! ghim lệch → ghim theo khớp cứng vỏ → `buoc_con` bước con, đích ghim nội suy, collider cố định trong khung) nhưng
//! GIỚI HẠN GIÃN chạy bằng `GioiHanNhanh` (trùng bit bản gốc, bỏ phép thử rỗng) SAU mỗi bước con thay cho trong vòng
//! của bộ giải: bộ giải chạy với `gioi_han_gian = 0`, rồi giới hạn trên đúng gói kéo của bộ giải (`xuong_pbd::goi::Goi`,
//! cùng thứ tự từ ghim ra, đỉnh ghim cứng w = 0) và cộng phần dời vào vận tốc (v += Δx/dt_con — như bản gốc, nơi vận
//! tốc lấy từ vị trí SAU giới hạn). Khác bản gốc chỉ ở chỗ kẹp tốc độ áp trước phần dời giới hạn. Tất định.

use crate::ghim_khung::{ghim_theo_khung, tha_ghim_lech, LECH_THA};
use crate::ghim_than::cap_nhat_ghim_vao;
use crate::gioi_han_nhanh::GioiHanNhanh;
use crate::kieu::{ThamSoVai, TruongKc, Vec3};
use crate::kieu_rong::BoMoPhongRong;
use xuong_kieu::lbs::phap_tuyen;
use xuong_pbd::buoc::LoiBuoc;
use xuong_pbd::goi::Goi;
use xuong_pbd::kieu::Ghim;

/// Dung sai kích hoạt của giới hạn giãn (tỉ lệ độ dài, xem `GioiHanNhanh::chay_dung_sai`). ĐO 2026-12-16 (váy/công sở,
/// 120 khung): 0 → giới hạn 4,8/1,9 ms mỗi khung (luôn đủ 64 cặp lượt), 1e-4 → 1,6/0,5, 1e-3 → 0,9/0,3, 5e-3 → 0,5/0,1;
/// giãn hiển thị max/p99 váy 4,6/4,0 → 4,6/4,1 (1e-3) → 4,6/4,4 (5e-3) → chọn 1e-3.
pub const DUNG_SAI_GIOI_HAN: f32 = 0.001;

/// Bộ đệm của bước nhanh (giữ qua các khung).
#[derive(Clone, Debug, Default)]
pub struct BuocNhanh {
    goi: Goi,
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

    /// Tiến `bo` một khung `dt` với `buoc_con` bước con. `than`/`tam` = thân khung (chỉ các đỉnh tam giác ghim và vòng
    /// kề cần đúng), `vc` = collider khung (cố định trong khung).
    pub fn buoc(&mut self, bo: &mut BoMoPhongRong, than: &[Vec3], tam: &[[u32; 3]], vc: &dyn TruongKc, buoc_con: u32, dt: f32) -> Result<(), LoiBuoc> {
        let mp = &mut bo.mp;
        self.phap_tuyen(than, tam, &mut bo.pt_than);
        bo.ghim.resize(mp.ghim.dinh.len(), Ghim::default());
        bo.ghim_hong += cap_nhat_ghim_vao(&mp.ghim, than, tam, &bo.pt_than, mp.mem_ghim, &mut bo.ghim) as u64;
        let tha = tha_ghim_lech(&mp.proxy.dinh, &mp.proxy.tam, &bo.ghim, LECH_THA, vc, &mp.ghim.bam.cao, mp.ts.day);
        if tha.iter().any(|&t| t) {
            let g = &mut mp.ghim;
            (loc(&mut g.dinh, &tha), loc(&mut g.bam.tam_than, &tha), loc(&mut g.bam.bary, &tha), loc(&mut g.bam.cao, &tha));
            loc(&mut bo.ghim, &tha);
        }
        ghim_theo_khung(&mp.proxy.dinh, &mp.proxy.tam, &mut bo.ghim);
        bo.dich_dau.clear();
        bo.dich_dau.extend(mp.ghim.dinh.iter().map(|&i| mp.vai.x[i as usize]));
        bo.ghim_con.clone_from(&bo.ghim);
        let n = buoc_con.max(1);
        let dtc = dt / n as f32;
        let ts1 = ThamSoVai { buoc_con: 1, gioi_han_gian: 0.0, ..mp.ts };
        // Gói kéo như bộ giải dựng (w hiệu dụng: ghim cứng = 0); chỉ dựng lại khi khoá/w đổi (`Goi::cap_nhat`).
        self.w_hd.clone_from(&mp.vai.w);
        bo.ghim_con.iter().filter(|r| r.mem == 0.0).for_each(|r| if let Some(w) = self.w_hd.get_mut(r.dinh as usize) { *w = 0.0 });
        self.goi.cap_nhat(&self.w_hd, &mp.keo, &mp.uon, &bo.ghim_con, dtc, dtc * mp.ts.chu_ky_uon as f32);
        self.gh.dung(mp.vai.x.len(), &self.goi.keo); // O(n + E) mỗi khung, rẻ so với một lượt giới hạn
        for s in 0..n {
            let a = (s + 1) as f32 / n as f32;
            for ((g, &d0), g1) in bo.ghim_con.iter_mut().zip(&bo.dich_dau).zip(&bo.ghim) {
                g.dich = if s + 1 == n { g1.dich } else { d0 + (g1.dich - d0) * a };
            }
            let d = bo.giai.buoc(&mut mp.vai, &mp.keo, &mp.uon, &bo.ghim_con, vc, &ts1, dtc)?;
            let c = &mut bo.dem;
            (c.keo, c.uon, c.ghim, c.va_cham) = (c.keo + d.keo, c.uon + d.uon, c.ghim + d.ghim, c.va_cham + d.va_cham);
            (c.kep_uon, c.kep_van_toc) = (c.kep_uon + d.kep_uon, c.kep_van_toc + d.kep_van_toc);
            self.x0.clone_from(&mp.vai.x);
            let t = std::time::Instant::now();
            let luot = self.gh.chay_dung_sai(&mut mp.vai.x, &self.goi.keo, mp.ts.gioi_han_gian, DUNG_SAI_GIOI_HAN);
            self.do_gh = (self.do_gh.0 + t.elapsed().as_secs_f64() * 1e3, self.do_gh.1 + luot as u64, self.gh.so_chieu);
            if luot > 0 {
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
