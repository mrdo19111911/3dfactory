//! BÁM DA MẢNH ÔM MỘT KHUNG — đường sản phẩm (VAI-3.5/3.6). Một khung =
//! 1. `BamMat::khung`: LBS mượt + bám mặt thân → đẩy áo → loang độ dời + đẩy lại (kết quả thô r_k, không trạng thái);
//! 2. (tuỳ chọn `ThamSoGioiHan::khoi_dong_am`, mặc định TẮT — xem lý do ở đó) khởi động ấm: p = r_k + c_{k−1}, c = phần sửa của giới hạn ở khung trước (vải đã trượt trên da thì giữ chỗ trượt —
//!    khung đầu c = 0); đỉnh có c ≠ 0 được đẩy lại (`day_tap`);
//! 3. giới hạn giãn theo da (`om_gioi_han`): trần mỗi cạnh tính MỘT lần mỗi khung; vòng [`lap` lượt Gauss–Seidel rút
//!    trên mọi cạnh → đẩy CHỈ đỉnh vừa dời]; dừng khi không còn cạnh vượt (chỉ xét cạnh kề đỉnh vừa dời — nơi
//!    duy nhất cạnh mới vượt được)
//!    hoặc hết `vong`; bước cuối luôn là đẩy (xuyên do bước đẩy quyết);
//! 4. lưu c_k = p − r_k.
//! Không cấp phát trong vòng (bộ nhớ ở `NhoBamOm`). Tuần tự trong mảnh, thứ tự cố định → lặp lại bit.

use crate::bam_mat::{BamMat, NhoBam, ThamSoBamMat};
use crate::bam_poisson::{BamPoisson, NhoPoisson};
use crate::chon_om::{chon_p, diem_vuot, kep_truot, ThamSoChon};
use crate::day_tap::day_tap;
use crate::giai_lap::ThamSoLap;
use crate::gian_vuot::ThanNghi;
use crate::kieu::{DayAoNhanh, ThanMac, Vec3};
use crate::om_gioi_han::{GioiHanOm, ThamSoGioiHan};
use crate::than_khung::ThanKhung;
use xuong_kieu::kieu::Mat4;

/// Ánh xạ bám da của một mảnh ôm (dựng một lần ở dáng nghỉ).
#[derive(Clone, Debug, Default)]
pub struct BamOm {
    pub bam: BamMat,
    /// Bám Poisson theo cạnh (`ThamSoBamMat::poisson`), chạy giữa bám và đẩy.
    pub poisson: Option<BamPoisson>,
    /// Chọn B/P theo mảnh × khung (`ThamSoBamMat::chon`); `bat` thì `poisson` luôn có.
    pub chon: ThamSoChon,
    pub gh: GioiHanOm,
    /// Cạnh kề mỗi đỉnh (chỉ số cạnh của `gh.canh`), dạng CSR.
    ke_con_tro: Vec<u32>,
    ke_canh: Vec<u32>,
    /// Mọi chỉ số cạnh 0..m (danh sách quét).
    tat_ca: Vec<u32>,
}

/// Bộ nhớ một mảnh qua các khung của MỘT tư thế (tạo mới mỗi tư thế).
#[derive(Clone, Debug, Default)]
pub struct NhoBamOm {
    bam: NhoBam,
    tran: Vec<f32>,
    /// Phần sửa của khung trước (p − r), có hay chưa.
    sua: Vec<Vec3>,
    co_sua: bool,
    tho: Vec<Vec3>,
    doi: Vec<bool>,
    ds_dinh: Vec<u32>,
    ds_canh: Vec<u32>,
    danh: Vec<bool>,
    /// Poisson: vị trí bám thô, bộ nhớ (y = x − bám khởi động ấm).
    bam_p: Vec<Vec3>,
    poisson: NhoPoisson,
    /// Chọn P: lựa chọn của khung trước (trễ), bản B lưu lại, bản P.
    chon_p: bool,
    b_ra: Vec<Vec3>,
    p_ra: Vec<Vec3>,
}

/// Số đo một khung.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoBamOm {
    pub khong_huu_han: u32,
    /// Cạnh vượt trần trước / sau giới hạn, số vòng đã chạy, số lần đẩy đỉnh.
    pub vuot_truoc: u32,
    pub vuot_sau: u32,
    pub vong: u32,
    pub dinh_day: u64,
    /// Chọn theo mảnh: khung này chọn P, điểm vượt nội bộ của B và của P (v_p = 0 khi không chạy P).
    pub chon_p: bool,
    pub v_b: f32,
    pub v_p: f32,
}

impl BamOm {
    /// Bám đỉnh `ao` (tam giác `ao_tam`, dáng nghỉ đã vừa) vào thân nghỉ `than`; `tn` = cùng thân dạng `ThanNghi`.
    pub fn moi(ao: &[Vec3], ao_tam: &[[u32; 3]], than: &ThanMac, tn: &ThanNghi, ts: &ThamSoBamMat, tg: ThamSoGioiHan) -> BamOm {
        let bam = BamMat::moi(ao, ao_tam, than, ts);
        let gh = GioiHanOm::moi(ao, ao_tam, tn, tg);
        let mut dem = vec![0u32; ao.len() + 1];
        for [a, b] in &gh.canh {
            (dem[*a as usize + 1] += 1, dem[*b as usize + 1] += 1);
        }
        for i in 0..ao.len() {
            dem[i + 1] += dem[i];
        }
        let mut ke = vec![0u32; gh.canh.len() * 2];
        let mut o = dem.clone();
        for (k, [a, b]) in gh.canh.iter().enumerate() {
            for v in [*a as usize, *b as usize] {
                (ke[o[v] as usize] = k as u32, o[v] += 1);
            }
        }
        let tat_ca = (0..gh.canh.len() as u32).collect();
        let poisson = (ts.poisson || ts.chon.bat).then(|| BamPoisson::moi(ao, tn, &bam.lap, ThamSoLap::default()));
        BamOm { bam, poisson, chon: ts.chon, gh, ke_con_tro: dem, ke_canh: ke, tat_ca }
    }

    /// Một khung (luật ở đầu tệp): `ao` = đỉnh nghỉ, `mt` = ma trận da, thân tư thế `than_dinh`/`than_tam`, `day` = đẩy
    /// áo của mảnh (dựng ở nghỉ), `tk` = thân khung đã `chuan_bi(than_dinh, than_tam, KHOANG_HO)`. Kết quả vào `ra`.
    #[allow(clippy::too_many_arguments)]
    pub fn khung(&self, ao: &[Vec3], mt: &[Mat4], than_dinh: &[Vec3], than_tam: &[[u32; 3]], day: &mut DayAoNhanh, tk: &ThanKhung,
        nho: &mut NhoBamOm, ra: &mut Vec<Vec3>) -> SoBamOm {
        let mut s = SoBamOm::default();
        let mut day_f = |d: &mut [Vec3]| {
            day.day_voi(d, tk, than_dinh, than_tam);
        };
        s.khong_huu_han = match &self.poisson {
            Some(p) if self.chon.bat => self.khung_chon(p, ao, mt, than_dinh, than_tam, &mut day_f, nho, ra, &mut s),
            None => self.bam.khung(ao, mt, than_dinh, than_tam, &mut nho.bam, ra, day_f),
            Some(p) => {
                let h = self.bam.dung(ao, mt, than_dinh, than_tam, nho.bam.pt_mut(), &mut nho.bam_p);
                ra.resize(nho.bam_p.len(), Vec3::ZERO);
                p.khung(than_dinh, than_tam, &nho.bam_p, &self.bam.pha, ra, &mut nho.poisson);
                self.bam.day_loang(ra, &mut nho.bam, &mut day_f);
                h
            }
        };
        if !self.gh.bat() {
            return s;
        }
        let n = ra.len();
        (nho.tho.clear(), nho.tho.extend_from_slice(ra));
        (nho.doi.clear(), nho.doi.resize(n, false), nho.danh.clear(), nho.danh.resize(self.gh.canh.len(), false));
        nho.ds_dinh.clear();
        if nho.co_sua && self.gh.ts.khoi_dong_am {
            for i in 0..n {
                if nho.sua[i] != Vec3::ZERO {
                    ra[i] += nho.sua[i];
                    nho.ds_dinh.push(i as u32);
                }
            }
            s.dinh_day += day_tap(day, ra, &nho.ds_dinh, tk, than_dinh, than_tam) as u64;
        }
        self.gh.tran(than_tam, than_dinh, &mut nho.tran);
        // Danh sách hoạt động ban đầu: mọi cạnh vượt.
        nho.ds_canh.clear();
        for (k, [a, b]) in self.gh.canh.iter().enumerate() {
            if ra[*a as usize].distance(ra[*b as usize]) > nho.tran[k] * 1.0001 {
                nho.ds_canh.push(k as u32);
            }
        }
        s.vuot_truoc = nho.ds_canh.len() as u32;
        while !nho.ds_canh.is_empty() && s.vong < self.gh.ts.vong {
            s.vong += 1;
            for _ in 0..self.gh.ts.lap {
                // Quét MỌI cạnh (Gauss–Seidel lan xa trong một lượt; rẻ so với đẩy). Chỉ quét danh sách hoạt động thì
                // găng bo_cong_so squat không hội tụ trong `vong` (đo 2026-12-13: vượt max 13 %).
                if self.gh.rut(&self.tat_ca, ra, &nho.tran, &mut nho.doi) == 0 {
                    break;
                }
            }
            nho.ds_dinh.clear();
            nho.ds_dinh.extend((0..n as u32).filter(|&i| nho.doi[i as usize]));
            s.dinh_day += nho.ds_dinh.len() as u64;
            day_tap(day, ra, &nho.ds_dinh, tk, than_dinh, than_tam);
            self.hoat_dong(ra, nho);
        }
        if self.gh.ts.truot_max > 0.0 {
            let tm = self.gh.ts.truot_max;
            nho.ds_dinh.clear();
            for i in 0..n {
                let d = ra[i] - nho.tho[i];
                let l = d.length();
                if l > tm {
                    ra[i] = nho.tho[i] + d * (tm / l);
                    nho.ds_dinh.push(i as u32);
                }
            }
            s.dinh_day += day_tap(day, ra, &nho.ds_dinh, tk, than_dinh, than_tam) as u64;
        }
        s.vuot_sau = self.gh.dem(ra, &nho.tran);
        (nho.sua.clear(), nho.sua.extend(ra.iter().zip(&nho.tho).map(|(p, r)| *p - *r)), nho.co_sua = true);
        s
    }

    /// Luồng chọn (C2): chạy B; v_B ≤ ngưỡng thì giữ B (không đổi bit, không tốn Poisson); không thì chạy P (+ kẹp trượt
    /// + đẩy/loang) và chọn theo `chon_p` có trễ. Trả số đỉnh không hữu hạn của bước bám.
    #[allow(clippy::too_many_arguments)]
    fn khung_chon(&self, p: &BamPoisson, ao: &[Vec3], mt: &[Mat4], than_dinh: &[Vec3], than_tam: &[[u32; 3]],
        day_f: &mut impl FnMut(&mut [Vec3]), nho: &mut NhoBamOm, ra: &mut Vec<Vec3>, s: &mut SoBamOm) -> u32 {
        let h = self.bam.dung(ao, mt, than_dinh, than_tam, nho.bam.pt_mut(), &mut nho.bam_p);
        (ra.clear(), ra.extend_from_slice(&nho.bam_p));
        self.bam.day_loang(ra, &mut nho.bam, day_f);
        self.gh.tran(than_tam, than_dinh, &mut nho.tran);
        let bien = self.gh.ts.bien;
        s.v_b = diem_vuot(&self.gh.canh, &nho.tran, bien, ra);
        if s.v_b <= self.chon.nguong_xet {
            nho.chon_p = false;
            return h;
        }
        (nho.b_ra.clear(), nho.b_ra.extend_from_slice(ra));
        nho.p_ra.resize(ra.len(), Vec3::ZERO);
        p.khung(than_dinh, than_tam, &nho.bam_p, &self.bam.pha, &mut nho.p_ra, &mut nho.poisson);
        kep_truot(&mut nho.p_ra, &nho.b_ra, &self.bam.pha, self.chon.pha_giu, self.chon.truot_pha);
        self.bam.day_loang(&mut nho.p_ra, &mut nho.bam, day_f);
        s.v_p = diem_vuot(&self.gh.canh, &nho.tran, bien, &nho.p_ra);
        nho.chon_p = chon_p(s.v_b, s.v_p, nho.chon_p, &self.chon);
        if nho.chon_p {
            ra.copy_from_slice(&nho.p_ra);
        }
        s.chon_p = nho.chon_p;
        h
    }

    /// Danh sách hoạt động mới: cạnh kề đỉnh vừa dời mà còn vượt trần (thứ tự chỉ số cạnh tăng); xoá cờ dời.
    fn hoat_dong(&self, ra: &[Vec3], nho: &mut NhoBamOm) {
        nho.ds_canh.clear();
        for &i in &nho.ds_dinh {
            let i = i as usize;
            nho.doi[i] = false;
            for &k in &self.ke_canh[self.ke_con_tro[i] as usize..self.ke_con_tro[i + 1] as usize] {
                let [a, b] = self.gh.canh[k as usize];
                if !nho.danh[k as usize] && ra[a as usize].distance(ra[b as usize]) > nho.tran[k as usize] * 1.0001 {
                    nho.danh[k as usize] = true;
                    nho.ds_canh.push(k);
                }
            }
        }
        nho.ds_canh.sort_unstable();
        for &k in &nho.ds_canh {
            nho.danh[k as usize] = false;
        }
    }
}
