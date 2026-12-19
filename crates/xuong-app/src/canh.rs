//! Kết quả các tầng → cảnh cho bộ vẽ (`xuong_ve::kieu::Canh`): tải/ghi lưới qua `BoVe`, chọn vật liệu, đèn, hộp bao.
//! Mục GD-7.1 (phần dựng cảnh; ghép tầng thật ở `ghep/*`).
//!
//! Quy ước:
//! - Chỉ tầng trong `TANG_HIEN` có lưới lên cảnh (đầu vào của tầng `Ve` theo `tang::truoc(Ve)`): GanDa → da,
//!   Toc → tóc, Vai → vải. Đoạn xương lấy từ tầng Dong (tư thế), không có thì Xuong.
//! - `cap_nhat` CHỈ đụng tới tầng có kết quả với thế hệ MỚI hơn thế hệ đã dựng; không có tầng nào đổi → không
//!   gọi `BoVe` lần nào. Lưới cùng số đỉnh + cùng tam giác + cùng UV → `ghi_dinh` đúng đoạn đỉnh đổi
//!   [đầu, cuối]; khác → `bo` lưới cũ, `tai_luoi` lưới mới.
//! - Da và móng dưới đồ may sẵn không vẽ (`AnDa`): mặt nạ đổi cùng lúc với áo ĐANG HIỆN, kể cả khi áo còn chờ ảnh.
//! - Một `DuLieuCanh` gắn với MỘT `BoVe` (id lưới là của bộ vẽ đó).
use crate::ghep::mat_mi::{BoPhan, BO_PHAN};
use crate::ghep::mau_ao::{tach_tang, AnhVai};
use crate::ghep::phan_glb_ve::CanhTep;
use crate::kieu::{Doan, GocNhin, KetQuaTang, NgoaiHinh, TangId};
use crate::canh_luoi::{doi_tam, dua_len, AnDa, LuoiDaTai};
use crate::ngoai_hinh::{hien_dan, mau_theo_muc};
use std::collections::BTreeMap;
use std::sync::Arc;
use xuong_toc::toc_the_kieu::AnhToc;
use xuong_ve::kieu::{BoVe, Canh, IdAnh, IdLuoi, LenhCam, Mat4, Nen, VatLieu, VatVe, Vec3, VlToc, VlVai};
use xuong_ve::nen::NEN_APP;

/// Tầng có lưới lên cảnh (thứ tự vẽ).
pub const TANG_HIEN: [TangId; 3] = [TangId::GanDa, TangId::Toc, TangId::Vai];

/// Dữ liệu cảnh do app giữ (Canh chỉ mượn nó trong một khung).
#[derive(Clone, Debug, PartialEq)]
pub struct DuLieuCanh {
    pub vat: Vec<VatVe>,
    /// Chế độ ánh sáng (`LenhXem::AnhSang`): đèn + độ mạnh môi trường; mặc định Đều.
    pub anh_sang: crate::anh_sang::AnhSangCanh,
    pub nen: Nen,
    pub san: bool,
    pub doan: Vec<Doan>,
    /// Tên xương của từng đoạn trong `doan` (cùng thứ tự; có thể ngắn hơn `doan`).
    pub ten_doan: Vec<String>,
    /// Đoạn gizmo xoay (GD-7.2) — app ghi mỗi khung rồi gọi `dung_doan_ve`; rỗng = không có gizmo.
    pub doan_gizmo: Vec<Doan>,
    /// Hiện đoạn xương (`LenhXem::HienXuong`).
    pub hien_xuong: bool,
    pub gizmo: Option<Mat4>,
    pub khung_day: bool,
    /// Chế độ xem Lệch pháp tuyến (`lech_phap_tuyen_canh.rs`): bật thì `canh()` đưa vật của nó thay vật thường.
    pub lpt: crate::lech_phap_tuyen_canh::LptCanh,
    pub chia: crate::chia_nho_canh::ChiaCanh, // phép Tách đã áp: bật (và `xt`, `lpt` tắt) thì `canh()` đưa vật của nó
    pub xt: crate::tach_xem_canh::TachXemCanh, // xem trước Tách: `bat()` thì `canh()` đưa vật của nó, trước cả `lpt`
    /// Lệnh máy quay của khung này (app đặt một lần rồi xoá).
    pub lenh_cam: Option<LenhCam>,
    pub hop: (Vec3, Vec3),
    /// Cỡ người của dự án (`Canh::co_nguoi`).
    pub co_nguoi: f32,
    /// Màu các phần đang dùng (đổi bằng `dat_ngoai_hinh`).
    ngoai_hinh: NgoaiHinh,
    /// Vật liệu từng lưới đã tải của tầng Vai (đồ lót trước, rồi các mảnh áo).
    vl_vai: Vec<VlVai>,
    /// Ảnh vải đã tải lên bộ vẽ.
    anh_vai: AnhVai,
    /// Kết quả tầng Vai đang chờ ảnh vải lên đủ (khung sau làm tiếp; có kết quả Vai mới hơn thì bỏ).
    cho_vai: Option<KetQuaTang>,
    /// Các phần của thân mở từ GLB + ảnh của tệp.
    tep: CanhTep,
    /// Da và móng nằm dưới áo đang hiện.
    an_da: AnDa,
    /// Ảnh sợi của tóc đang hiện (đã tải lên bộ vẽ).
    anh_toc: Option<(IdAnh, Arc<AnhToc>)>,
    /// Lưới đã tải theo tầng + thế hệ đã dựng của tầng đó.
    luoi: BTreeMap<TangId, (u64, Vec<LuoiDaTai>)>,
    /// Đoạn xương + tên theo tầng (Dong, Xuong).
    doan_tang: BTreeMap<TangId, (Vec<Doan>, Vec<String>)>,
    /// Đoạn đưa bộ vẽ khi có gizmo: xương (nếu hiện) + gizmo. Dựng lại bằng `dung_doan_ve` (không cấp phát khi đủ chỗ).
    doan_ve: Vec<Doan>,
}

impl Default for DuLieuCanh {
    fn default() -> Self {
        DuLieuCanh {
            vat: Vec::new(),
            anh_sang: Default::default(),
            nen: NEN_APP, // nền/sàn/bóng tiếp xúc mới, chọn đường vẽ mới TƯỜNG MINH (không dựa Nen::default() = TroiCu)
            san: true,
            doan: Vec::new(),
            ten_doan: Vec::new(),
            doan_gizmo: Vec::new(),
            hien_xuong: true,
            gizmo: None,
            khung_day: false,
            lpt: Default::default(),
            chia: Default::default(),
            xt: Default::default(),
            lenh_cam: None,
            hop: (Vec3::ZERO, Vec3::ZERO),
            co_nguoi: 1.0,
            ngoai_hinh: NgoaiHinh::default(),
            vl_vai: Vec::new(),
            anh_vai: AnhVai::default(),
            cho_vai: None,
            tep: CanhTep::default(),
            an_da: AnDa::default(),
            anh_toc: None,
            luoi: BTreeMap::new(),
            doan_tang: BTreeMap::new(),
            doan_ve: Vec::new(),
        }
    }
}

/// Vật liệu tóc: màu gốc của kiểu (`anh`) hoặc màu đã chọn, theo mức đậm nhạt; mức 0 = màu phẳng của bản 1612.
pub fn vl_toc(anh: Option<(IdAnh, &AnhToc)>, n: &NgoaiHinh) -> VlToc {
    let cu = VlToc::default();
    let chuan = n.mau_toc.unwrap_or(anh.map_or(cu.mau, |(_, a)| a.mau_goc));
    let soi = hien_dan(n.muc.toc);
    // sợi thật nhám hơn mặt nhựa của bản 1612: vệt bóng rộng và dịu
    VlToc { mau: mau_theo_muc(cu.mau, chuan, n.muc.toc), anh_alpha: anh.map(|a| a.0), soi, nham: cu.nham + 0.15 * soi, hai_luot: anh.is_some_and(|(_, a)| a.lam_sac), ..cu }
}

/// Vật liệu cho lưới thứ `i` của tầng `t`; None = ẩn.
pub fn vat_lieu_cua(t: TangId, i: usize, n: &NgoaiHinh, toc: Option<(IdAnh, &AnhToc)>) -> Option<VatLieu> {
    match t {
        TangId::Toc => Some(VatLieu::Toc(vl_toc(toc, n))),
        TangId::Vai => Some(VatLieu::Vai(VlVai::default())),
        _ => crate::ngoai_hinh::vat_lieu(BO_PHAN.get(i).copied().unwrap_or(BoPhan::Da), n),
    }
}

fn vat_ve(luoi: IdLuoi, t: TangId, i: usize, n: &NgoaiHinh, toc: &Option<(IdAnh, Arc<AnhToc>)>, ma_chon: u32) -> VatVe {
    let vl = vat_lieu_cua(t, i, n, toc.as_ref().map(|(id, a)| (*id, &**a)));
    VatVe { luoi, hien: vl.is_some(), vat_lieu: vl.unwrap_or(VatLieu::Don([0.0; 3])), ma_chon }
}

impl DuLieuCanh {
    /// Cập nhật cảnh từ kết quả tầng (tải lưới mới / ghi đoạn đỉnh đổi qua `bv`). Trả true nếu cảnh đổi.
    /// Kết quả không có `tang`, tầng không hiện, hoặc thế hệ không mới hơn bản đã dựng → bỏ qua.
    pub fn cap_nhat(&mut self, kq: &[&KetQuaTang], bv: &mut dyn BoVe) -> bool {
        let mut doi = false;
        let cho = self.cho_vai.take().filter(|_| !kq.iter().any(|k| k.tang == Some(TangId::Vai)));
        let (mut vai_cho, mut che_doi) = (false, false);
        // áo trước thân: thân đưa lên khung này phải theo mặt nạ của áo lên cùng khung
        let mut ds: Vec<&KetQuaTang> = kq.iter().copied().chain(cho.as_ref()).collect();
        ds.sort_by_key(|k| k.tang != Some(TangId::Vai));
        for k in ds {
            let Some(t) = k.tang else { continue };
            if matches!(t, TangId::Dong | TangId::Xuong) {
                let cu = self.doan_tang.get(&t);
                if cu.is_none_or(|(d, n)| *d != k.doan || *n != k.ten_doan) {
                    self.doan_tang.insert(t, (k.doan.clone(), k.ten_doan.clone()));
                    doi = true;
                }
            }
            if !TANG_HIEN.contains(&t) {
                continue;
            }
            if self.luoi.get(&t).is_some_and(|(g, _)| *g >= k.the_he) {
                continue;
            }
            let vai = if t == TangId::Vai { tach_tang(k, &mut self.anh_vai, bv) } else { None };
            if t == TangId::Vai && vai.is_none() {
                vai_cho = true;
                continue;
            }
            let cu = self.luoi.remove(&t).map(|(_, v)| v).unwrap_or_default();
            let moi = if let Some((luoi, vl)) = vai {
                self.vl_vai = vl;
                che_doi = self.an_da.dat_che(k.du_lieu.che_da.as_ref());
                dua_len(cu, &luoi, &[], bv)
            } else if t == TangId::GanDa {
                self.an_da.dat_phan(k.du_lieu.phan_mat.as_ref());
                self.an_da.dat_tep(k.du_lieu.phan_tep.as_ref());
                self.tep.dat(k.du_lieu.phan_tep.as_ref());
                dua_len(cu, &k.luoi, &self.an_da.tam, bv)
            } else {
                dua_len(cu, &k.luoi, &[], bv)
            };
            self.luoi.insert(t, (k.the_he, moi));
            if t == TangId::Toc {
                self.dat_anh_toc(k.du_lieu.toc_anh.as_ref(), bv);
            }
            doi = true;
        }
        if let (true, Some((_, than))) = (che_doi, self.luoi.get_mut(&TangId::GanDa)) {
            doi_tam(than, &self.an_da.tam, bv); // mặc, cởi: thân không tính lại (vừa đưa lên thì đã đúng, không làm gì)
        }
        self.cho_vai = vai_cho.then(|| cho.or_else(|| kq.iter().find(|k| k.tang == Some(TangId::Vai)).map(|k| (*k).clone()))).flatten();
        doi |= self.tep.tai(bv);
        if doi {
            self.dung_lai();
        }
        let chia = || TANG_HIEN.iter().flat_map(|&t| self.luoi.get(&t).into_iter().flat_map(move |(_, ds)| ds.iter().enumerate().map(move |(i, l)| (crate::chia_nho_canh::duoc_chia(t, i), l)))).zip(&self.vat).map(|((c, l), v)| (c, l, v));
        self.chia.cap_nhat(chia(), bv); // trước `lpt`: Lệch pháp tuyến tô lưới đã chia
        self.xt.cap_nhat(chia(), self.chia.hoan(), bv);
        let nguon = TANG_HIEN.iter().flat_map(|t| self.luoi.get(t).into_iter().flat_map(|(_, ds)| ds.iter())).zip(&self.vat);
        self.lpt.cap_nhat(self.chia.thay(nguon), bv);
        doi
    }

    /// Còn ảnh vải hoặc ảnh của tệp GLB chưa lên đủ bộ vẽ.
    pub fn cho_anh(&self) -> bool {
        self.cho_vai.is_some() || self.tep.cho
    }

    /// Đổi ảnh sợi của tóc; cùng ảnh (cùng Arc) → không tải lại.
    fn dat_anh_toc(&mut self, moi: Option<&Arc<AnhToc>>, bv: &mut dyn BoVe) {
        if self.anh_toc.as_ref().map(|(_, a)| Arc::as_ptr(a)) == moi.map(Arc::as_ptr) {
            return;
        }
        if let Some((id, _)) = self.anh_toc.take() {
            bv.bo_anh(id);
        }
        self.anh_toc = moi.map(|a| (bv.tai_anh(&crate::lam_sac::anh_len_gpu(a)), a.clone()));
    }

    /// Dựng lại danh sách vật, hộp bao, đoạn từ lưới đã tải (chỉ chạy khi có tầng đổi).
    fn dung_lai(&mut self) {
        self.vat.clear();
        let (mut nho, mut lon) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for t in TANG_HIEN {
            let Some((_, ds)) = self.luoi.get(&t) else { continue };
            for (i, l) in ds.iter().enumerate() {
                self.vat.push(vat_ve(l.id, t, i, &self.ngoai_hinh, &self.anh_toc, self.vat.len() as u32 + 1));
                for p in &l.luoi.vi_tri {
                    nho = nho.min(*p);
                    lon = lon.max(*p);
                }
            }
        }
        self.hop = if nho.x <= lon.x { (nho, lon) } else { (Vec3::ZERO, Vec3::ZERO) };
        self.ap_vai();
        let doan = [TangId::Dong, TangId::Xuong].iter().filter_map(|t| self.doan_tang.get(t)).find(|d| !d.0.is_empty());
        (self.doan, self.ten_doan) = doan.cloned().unwrap_or_default();
    }

    /// Đặt màu + ảnh cho các phần của tệp GLB và các lưới tầng Vai (vật liệu, không đụng lưới).
    fn ap_vai(&mut self) {
        self.tep.ap(&mut self.vat, &self.ngoai_hinh);
        let truoc: usize = TANG_HIEN.iter().take_while(|t| **t != TangId::Vai).map(|t| self.luoi.get(t).map_or(0, |(_, d)| d.len())).sum();
        for (v, vl) in self.vat.iter_mut().skip(truoc).zip(&self.vl_vai) {
            v.vat_lieu = VatLieu::Vai(vl.clone());
        }
    }

    /// Đổi màu các phần: chỉ dựng lại vật liệu, không đụng lưới.
    pub fn dat_ngoai_hinh(&mut self, n: &NgoaiHinh) {
        if self.ngoai_hinh == *n {
            return;
        }
        self.ngoai_hinh = *n;
        let luoi = TANG_HIEN.iter().flat_map(|t| self.luoi.get(t).into_iter().flat_map(|(_, ds)| ds.iter().enumerate().map(|(i, l)| (*t, i, l.id))));
        for (v, (t, i, id)) in self.vat.iter_mut().zip(luoi) {
            *v = vat_ve(id, t, i, n, &self.anh_toc, v.ma_chon);
        }
        self.ap_vai();
    }

    /// Dựng đoạn đưa bộ vẽ = xương (nếu `hien_xuong`) + `doan_gizmo`. Gọi sau khi ghi `doan_gizmo` (mỗi khung).
    pub fn dung_doan_ve(&mut self) {
        self.doan_ve.clear();
        if self.hien_xuong {
            self.doan_ve.extend_from_slice(&self.doan);
        }
        self.doan_ve.extend_from_slice(&self.doan_gizmo);
    }

    /// Thế hệ đã dựng của tầng `t` (None = chưa có lưới).
    pub fn the_he_tang(&self, t: TangId) -> Option<u64> {
        self.luoi.get(&t).map(|(g, _)| *g)
    }

    /// Cảnh mượn dữ liệu này cho một khung.
    pub fn canh(&self) -> Canh<'_> {
        Canh {
            vat: if self.xt.bat() { &self.xt.vat } else if self.lpt.bat { &self.lpt.vat } else if self.chia.bat { &self.chia.vat } else { &self.vat },
            den: &self.anh_sang.den,
            moi_truong: self.anh_sang.moi_truong,
            nen: self.nen.clone(),
            san: self.san,
            doan: match (self.doan_gizmo.is_empty(), self.hien_xuong) {
                (false, _) => &self.doan_ve,
                (true, true) => &self.doan,
                (true, false) => &[],
            },
            gizmo: self.gizmo,
            khung_day: self.khung_day,
            lenh_cam: self.lenh_cam,
            hop: self.hop,
            co_nguoi: self.co_nguoi,
        }
    }
}

/// Góc nhìn của bảng → lệnh máy quay của bộ vẽ.
pub fn lenh_cam(g: GocNhin) -> LenhCam {
    match g {
        GocNhin::Truoc => LenhCam::Truoc,
        GocNhin::Ben => LenhCam::Ben,
        GocNhin::Sau => LenhCam::Sau,
        GocNhin::VuaKhung => LenhCam::VuaKhung,
        GocNhin::CanMat => LenhCam::CanMat,
        GocNhin::CanDau => LenhCam::CanDau,
    }
}
