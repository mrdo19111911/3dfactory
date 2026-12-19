//! Phần app của việc ghép miền (GD-7.1, 7.3–7.6): dựng app từ `NguonGhep`, đánh dấu bẩn theo thanh có/không đổi
//! xương (`MayHinhNguoi::thanh_doi_xuong`), cây xương lấy từ kết quả tầng Xuong, nút xuất glb/vrm.
use crate::ghep;
use crate::kieu::{KetQuaTang, Lenh, LoiApp, NgoaiHinh, TangId};
use crate::kieu_ghep::NguonGhep;
use crate::ung_dung::UngDungXuong;
use std::path::{Path, PathBuf};
use xuong_bang::kieu::{Quat, XuongXem};
use std::sync::Arc;
use xuong_kieu::kieu::{ChuyenDong, LoaiBe, NhanVat};
use xuong_xuat::kieu::KetQuaXuat;

impl UngDungXuong {
    /// App với các tầng thật trên nguồn `n` + danh mục bảng lấy từ nguồn.
    pub fn moi_ghep(mut n: NguonGhep, tep: Option<PathBuf>) -> Self {
        let xem = ghep::danh_muc(&n);
        crate::nhat_ky_nguon::nguon(&crate::nhat_ky_nguon::lay_ly_do("dựng app"), "", &n, &xem);
        let khong_doi = ghep::than::thanh_khong_doi_xuong(n.may_nguoi.as_ref());
        let du_an = std::mem::take(&mut n.du_an);
        let goi = (n.toc.goi(), n.vai.goi());
        let kenh_tep = n.toc.tep();
        let mut u = Self::moi_voi_may(ghep::tat_ca_voi(n), tep);
        u.xem = crate::kieu::XemBoCuc { goc_nhin: std::mem::take(&mut u.xem.goc_nhin), ..xem }; // đèn theo kho gói
        // kho gói của app lúc này chỉ có gói nhúng, trùng bản kho tóc/đồ tự dựng: nối, chưa cần chép
        (u.goi.toc.ds, u.goi.bo_do.ds) = goi;
        u.goi.toc.kenh_tep = kenh_tep; // danh mục tóc tệp: rỗng ở cả hai phía tới khi app thật `dat_tep`
        u.thanh_khong_doi_xuong = khong_doi;
        if du_an != Default::default() {
            u.du_an = du_an;
            crate::nhat_ky_app::ly_do(|| "dự án kèm nguồn (đồ mặc sẵn)".into());
            u.do_thi.danh_dau_tang(TangId::Vai);
            u.gui_tho();
        }
        u
    }

    /// Nối kho gói tóc/đồ của app với kho tóc/đồ của nguồn mới `n` (trước khi đọc danh mục của `n`): danh sách của kho
    /// gói được chép sang kho của nguồn, kể cả gói đĩa đã nạp (đổi nguồn giữa chừng); danh mục tóc tệp cũng vậy (`chep`).
    pub(crate) fn noi_goi(&mut self, n: &NguonGhep) {
        (self.goi.toc.ds, self.goi.bo_do.ds) = (n.toc.goi(), n.vai.goi());
        self.goi.toc.kenh_tep = n.toc.tep();
        crate::goi::toc::chep(self);
        crate::goi::bo_do::ap(self);
    }

    /// App theo tệp nguồn NGUON (`--nguon`); lỗi nạp → app nguồn giả + lỗi trên bảng lỗi (không sập).
    pub fn moi_tu_nguon(nguon: &Path, tep: Option<PathBuf>) -> Self {
        let t0 = std::time::Instant::now();
        let kq = ghep::nguon_tu_tep(nguon);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        match kq {
            Ok(n) => {
                crate::nhat_ky_nguon::dat_ly_do(|| format!("khởi động, nạp {} ({ms:.0} ms)", nguon.display()));
                Self::moi_ghep(n, tep)
            }
            Err(e) => {
                crate::nhat_ky_nguon::dat_ly_do(|| format!("khởi động, nạp {} LỖI ({e}) → nguồn giả", nguon.display()));
                let mut u = Self::moi_ghep(NguonGhep::gia(), tep);
                u.nhat_ky.ghi(&LoiApp::Tep { duong: nguon.display().to_string(), noi_dung: e });
                u
            }
        }
    }

    /// Có thanh thân nào (trong `ten`) làm khung xương bẩn không.
    pub(crate) fn than_doi_xuong<'a>(&self, mut ten: impl Iterator<Item = &'a str>) -> bool {
        ten.any(|k| !self.thanh_khong_doi_xuong.contains(k))
    }

    /// Đánh dấu bẩn cho một lệnh đã đổi dự án: thanh thân không đổi xương → chỉ Than (+ tầng không đi qua Xuong).
    pub(crate) fn danh_dau_lenh(&mut self, l: &Lenh) {
        match l {
            Lenh::DatThanh { tang: TangId::Than, ten, .. } if !self.than_doi_xuong(std::iter::once(ten.as_str())) => {
                self.do_thi.danh_dau_thanh_than(false)
            }
            _ => self.do_thi.danh_dau(l),
        }
    }

    /// Cây xương của bảng theo khung của tầng Xuong (chỉ ghi khi danh sách tên/cha đổi); số đỉnh / tam giác / xương /
    /// nút gạt của bảng Thông tin ghi MỖI lần (nhân vật không xương hay đổi lưới mà giữ khung vẫn đúng số, T-5.2).
    pub(crate) fn cap_nhat_cay_xuong(&mut self, kq: &KetQuaTang) {
        let Some(nv) = &kq.du_lieu.nhan_vat else { return };
        let x = &nv.khung.xuong;
        let tt = &mut self.xem.thong_tin;
        (tt.so_dinh, tt.so_tam, tt.so_xuong, tt.so_nut_gat) = (nv.dinh.len(), nv.tam.len(), x.len(), nv.hinh.len());
        let cu = &self.xem.cay_xuong.xuong;
        if cu.len() == x.len() && cu.iter().zip(x).all(|(a, b)| a.ten == b.ten && a.cha == b.cha) {
            return;
        }
        self.xem.cay_xuong.xuong = x.iter().map(|b| XuongXem { ten: b.ten.clone(), cha: b.cha, xoay_tay: Quat::IDENTITY }).collect();
        self.xem.cay_xuong.chon = None;
    }

    /// Nhân vật mới nhất đã tính (ưu tiên của tầng Dong — cùng khung với tư thế; không có thì của Xuong).
    pub fn nhan_vat_hien_tai(&self) -> Option<&NhanVat> {
        [TangId::Dong, TangId::Xuong].iter().find_map(|t| self.kho.get(t).and_then(|k| k.du_lieu.nhan_vat.as_deref()))
    }

    /// Tầng đầu tiên (theo thứ tự tính) trong {Than, Xuong, Dong} — thượng nguồn của nhân vật + chuyển động xuất — đang lỗi.
    pub(crate) fn tang_xuat_loi(&self) -> Option<TangId> {
        [TangId::Than, TangId::Xuong, TangId::Dong].into_iter().find(|t| self.bi_loi.contains(t))
    }

    /// Nút xuất: ghi nhân vật hiện tại + clip đang chọn ra `duong` (.glb / .vrm). Lỗi → bảng lỗi + Err.
    pub fn xuat_tep(&mut self, duong: &Path) -> Result<KetQuaXuat, LoiApp> {
        self.xuat_tep_voi(duong, &ghep::xuat::CachXuat::default())
    }

    /// Dữ liệu để xuất (nhân vật + clip đang chọn) hoặc lý do chưa xuất được. Có tóc/áo → nhân vật đã gộp (`du_lieu_xuat_kem`).
    pub(crate) fn du_lieu_xuat(&self) -> Result<(Arc<NhanVat>, Option<Arc<ChuyenDong>>), String> {
        self.du_lieu_xuat_kem().map(|(nv, cd, _)| (nv, cd))
    }

    /// `du_lieu_xuat_goc` đã phóng theo cỡ người của dự án: chỗ DUY NHẤT phóng, mọi đường xuất đều qua đây.
    pub(crate) fn du_lieu_xuat_kem(&self) -> Result<(Arc<NhanVat>, Option<Arc<ChuyenDong>>, Vec<String>), String> {
        let (nv, cd, luu_y) = self.du_lieu_xuat_goc()?;
        if self.du_an.co_nguoi == 1.0 {
            return Ok((nv, cd, luu_y));
        }
        let (mut nv, mut cd) = (Arc::unwrap_or_clone(nv), cd.map(Arc::unwrap_or_clone));
        ghep::xuat::phong_deu(&mut nv, cd.as_mut_slice(), self.du_an.co_nguoi);
        Ok((Arc::new(nv), cd.map(Arc::new), luu_y))
    }

    /// Như `du_lieu_xuat` + lời lưu ý dễ hiểu (lưới tóc/áo nào không vào được tệp). "Đang tính" chỉ xét các tầng của dữ
    /// liệu xuất (Mat bẩn định kỳ do chớp mắt không chặn xuất). Gộp hỏng → xuất thân như cũ + lưu ý.
    /// Chưa phóng theo cỡ người.
    fn du_lieu_xuat_goc(&self) -> Result<(Arc<NhanVat>, Option<Arc<ChuyenDong>>, Vec<String>), String> {
        const TANG: [TangId; 5] = [TangId::Than, TangId::Xuong, TangId::Dong, TangId::Toc, TangId::Vai];
        // đang phát clip: tầng Dong bẩn mỗi khung (giờ mới), không phải "đang tính" (cùng luật với `xem_de_dung`)
        let phat = |t: TangId| self.dang_phat && t == TangId::Dong;
        let dang_tinh = self.do_thi.ban().into_iter().any(|t| TANG.contains(&t) && !self.bi_loi.contains(&t) && !phat(t));
        let nv = [TangId::Dong, TangId::Xuong].iter().find_map(|t| self.kho.get(t).and_then(|k| k.du_lieu.nhan_vat.clone()));
        let nv = match nv {
            // tầng thượng nguồn của dữ liệu xuất (Than → Xuong → Dong) đang lỗi: nhân vật trong kho là bản CŨ
            Some(_) if self.tang_xuat_loi().is_some() => {
                let t = self.tang_xuat_loi().unwrap_or(TangId::Xuong);
                return Err(format!("tầng {t:?} đang lỗi (xem bảng lỗi), không xuất nhân vật cũ"));
            }
            Some(_) if dang_tinh => return Err("đang tính, thử lại sau khi tính xong".to_string()),
            None => return Err("chưa có nhân vật (tầng Xuong chưa tính xong)".to_string()),
            Some(nv) => nv,
        };
        let cd = self.kho.get(&TangId::Dong).and_then(|k| k.du_lieu.chuyen_dong.clone());
        let (mut phu, mut luu_y) = (Vec::new(), Vec::new());
        let nv = match self.kho.get(&TangId::GanDa).and_then(|k| k.du_lieu.phan_mat.as_deref()) {
            Some(p) => ghep::xuat_mat::chia(&nv, p, &self.ngoai_hinh_xuat()).map(Arc::new).unwrap_or_else(|e| {
                luu_y.push(format!("không đưa được màu mắt, môi, lông mi vào tệp ({e})"));
                nv
            }),
            None => nv,
        };
        for (t, loai, ten) in [(TangId::Toc, LoaiBe::Toc, "tóc"), (TangId::Vai, LoaiBe::Vai, "áo")] {
            let Some(k) = self.kho.get(&t).filter(|k| !k.luoi.is_empty()) else { continue };
            if self.bi_loi.contains(&t) {
                luu_y.push(format!("{ten} đang lỗi nên không có trong tệp"));
                continue;
            }
            let da = k.du_lieu.da_luoi.as_deref();
            let mut n = 0;
            for (i, l) in k.luoi.iter().enumerate() {
                match da.and_then(|d| d.get(i)).and_then(Option::as_ref) {
                    Some(d) => phu.push((loai, l, d)),
                    None => n += 1,
                }
            }
            if n > 0 {
                luu_y.push(format!("{n} lưới {ten} chưa gắn được vào xương nên không có trong tệp"));
            }
        }
        if phu.is_empty() {
            return Ok((nv, cd, luu_y));
        }
        match ghep::xuat_gop::gop_xuat(&nv, &phu) {
            Ok((mut gop, _)) => {
                let toc = self.kho.get(&TangId::Toc).and_then(|k| k.du_lieu.toc_anh.as_deref());
                if let (Some(a), true) = (toc, phu[0].0 == LoaiBe::Toc) {
                    let ghi_cong = self.du_an.toc.as_deref().and_then(ghep::toc_that::ghi_cong);
                    if let Err(e) = ghep::xuat_gop::kem_toc(&mut gop, a, &self.ngoai_hinh_xuat(), ghi_cong) {
                        luu_y.push(format!("không đưa được ảnh sợi tóc vào tệp ({e})"));
                    }
                }
                if let Some(k) = self.kho.get(&TangId::Vai).filter(|_| phu.iter().any(|p| p.0 == LoaiBe::Vai)) {
                    luu_y.extend(ghep::xuat_ao::kem_ao(&mut gop, k));
                    if let Some(c) = &k.du_lieu.che_da {
                        ghep::xuat_mat::an_da(&mut gop, &c.da_an);
                        // đế giày chạm y = 0 ở mọi dáng: đo trên phần còn vẽ
                        let san = gop.tam.iter().flatten().map(|&i| gop.dinh[i as usize].y).fold(f32::MAX, f32::min);
                        ghep::xuat::nang(&mut gop, -san);
                    }
                }
                Ok((Arc::new(gop), cd, luu_y))
            }
            Err(e) => {
                luu_y.push(format!("không gộp được tóc/áo vào tệp ({e}) — chỉ xuất người"));
                Ok((nv, cd, luu_y))
            }
        }
    }

    /// Màu để ghi tệp: như dự án, màu tóc chưa chọn → màu gốc của kiểu tóc đang đội.
    fn ngoai_hinh_xuat(&self) -> NgoaiHinh {
        let toc = self.kho.get(&TangId::Toc).and_then(|k| k.du_lieu.toc_anh.as_ref()).map(|a| a.mau_goc);
        let n = self.du_an.ngoai_hinh;
        NgoaiHinh { mau_toc: n.mau_toc.or(toc), ..n }
    }

    /// Như `xuat_tep` nhưng theo `cach` (dạng xuất tên, có cho ghi đè không, K). `xuong xuat` (GD-9.1) dùng hàm này.
    pub fn xuat_tep_voi(&mut self, duong: &Path, cach: &ghep::xuat::CachXuat) -> Result<KetQuaXuat, LoiApp> {
        let kq = self.du_lieu_xuat().and_then(|(nv, cd)| {
            let cd: &[ChuyenDong] = cd.as_deref().map_or(&[], std::slice::from_ref);
            ghep::xuat::xuat_tep_voi(duong, &nv, cd, cach)
        });
        kq.map_err(|e| {
            let loi = LoiApp::Tep { duong: duong.display().to_string(), noi_dung: e };
            self.nhat_ky.ghi(&loi);
            loi
        })
    }
}
