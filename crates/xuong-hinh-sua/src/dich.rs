//! Chọn hình ĐÍCH ở mỗi tư thế mẫu (17 tư thế chuẩn của cổng) — luật chung, chấm bằng chính thước cổng:
//! bắt đầu X = LBS + phụ; với mỗi ô (vùng khớp) TRƯỢT cổng, thử các ứng viên trên mặt nạ mềm của vùng:
//! nguồn {X, CoR + phụ, DQS + phụ} × {thô, làm mượt, giữ cạnh} × {không thổi, thổi đều, bù lõm} (`ung_vien`).
//! CỔNG "KHÔNG LÀM XẤU" (`cham::te_hon`): ứng viên bị bác nếu BẤT KỲ chỉ số nào của BẤT KỲ ô nào trong tư thế tệ hơn
//! lưới tắt (LBS + phụ) quá 5 % (có sàn) — kể cả chỉ số không có ngưỡng P ở ô đó. Trong các ứng viên qua cổng, nhận
//! ứng viên làm TĂNG điểm cả tư thế (số ô đạt, rồi tổng mức vượt ngưỡng nhỏ hơn).
//! Tư thế ĐỐI XỨNG: ô + ô gương sửa cùng lúc bằng cùng một cách, độ dời đối xứng hoá (`guong`).
//! KIỂM CHÉO NGOÀI MẪU (`kiem_giua`): dựng hình, áp ở 1/3 và 2/3 khoảng giữa mỗi tư thế và tiền nhiệm của nó
//! (`giua`); điểm nào có ô tệ hơn tắt thì thành MẪU MỚI "giữ nguyên" (đích = tắt, nên tại đó bật = tắt),
//! lặp ≤ `so_vong_giua` vòng (vòng sau kiểm tiếp các khoảng mới sinh), giữ ≤ 8 hình/khớp.

use crate::cham::{co_o_te, Bien};
use crate::giua::{cap_lien_ke, tu_the_giua};
use crate::guong::bang_guong;
use crate::kieu::{MauSua, Vec3};
use crate::phong::Ke;
use crate::thu::{chuan, mot_tu_the, BoiCanh};
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, gan_tu_the};
use xuong_do_da::kieu::CapCong;
use xuong_do_da::tu_the_chuan::{bo_17, TuTheChuan};
use xuong_kieu::kieu::{GanDa, NhanVat};
use xuong_phu::kieu::XuongPhu;

/// Tham số chọn đích.
#[derive(Clone, Debug, PartialEq)]
pub struct CauHinhDich {
    /// Dốc mặt nạ ngoài đoạn vùng (bội dài xương).
    pub mo: f64,
    pub lan_muot: usize,
    pub lam: f32,
    /// |α| thổi đều tối đa (m, nhân cỡ người).
    pub tran_phong: f32,
    pub cap: CapCong,
    /// Số lượt quét các ô còn trượt (lượt sau thử lại trên đích đã sửa).
    pub so_luot: usize,
    /// Sửa cặp ô gương cùng lúc + đối xứng hoá độ dời ở tư thế đối xứng.
    pub doi_xung: bool,
    /// Thêm ứng viên "giữ cạnh" (thư giãn về độ dài cạnh lúc nghỉ) trên nguồn X.
    pub giu_canh: bool,
    /// Biên "không làm xấu" (so lưới tắt) cho cả chọn đích lẫn kiểm chéo.
    pub bien: Bien,
    /// Số vòng kiểm chéo ở tư thế xen giữa (0 = không kiểm).
    pub so_vong_giua: usize,
    /// CỜ nguồn đích "vc" (giải va chạm da–da, `va_cham`): `None` (mặc định) = TẮT, kết quả trùng từng bit với khi
    /// chưa có nguồn này; `Some(ch)` = thêm nguồn "vc" (× mượt × thổi) cho mọi ô, vẫn qua cổng không-làm-xấu.
    pub va_cham: Option<crate::va_cham::CauHinhVaCham>,
    /// CỜ nguồn đích "nep" (uốn góc giữ bán kính quanh trục gập, `nep`): `None` (mặc định) = TẮT, trùng từng bit với
    /// khi chưa có nguồn này; `Some(ch)` = thêm một nguồn mỗi mức `ch.cac_muc` (× mượt × thổi), chép trên mặt nạ uốn
    /// của khớp từng ô (không phải mặt nạ họ xương), vẫn qua cổng không-làm-xấu, đối xứng hoá, kiểm chéo.
    pub nep: Option<crate::nep::CauHinhNep>,
}

impl Default for CauHinhDich {
    fn default() -> Self {
        CauHinhDich {
            mo: 0.3,
            lan_muot: 8,
            lam: 0.5,
            tran_phong: 0.02,
            cap: CapCong::P,
            so_luot: 2,
            doi_xung: true,
            giu_canh: true,
            bien: Bien::default(),
            so_vong_giua: 3,
            va_cham: None,
            nep: None,
        }
    }
}

/// Lựa chọn ở một ô.
#[derive(Clone, Debug, PartialEq)]
pub struct ChonVung {
    pub tu_the: String,
    pub vung: String,
    pub cach: String,
    pub truot_truoc: Vec<String>,
}

/// Kết quả: mẫu cho `sinh`, đích từng tư thế (17 chuẩn trước, rồi mẫu xen giữa), lựa chọn, số ô đạt trước/sau
/// (trên ĐÍCH, chỉ 17 chuẩn); kiểm chéo: số điểm đã kiểm, mẫu xen giữa đã thêm, số điểm còn xấu ở vòng cuối.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaDich {
    pub mau: Vec<MauSua>,
    pub dich: Vec<Vec<Vec3>>,
    pub chon: Vec<ChonVung>,
    pub so_o: usize,
    pub dat_truoc: usize,
    pub dat_sau: usize,
    pub giua_kiem: usize,
    pub giua_them: Vec<String>,
    pub giua_xau: Vec<String>,
}

/// Phân số góc kiểm giữa tiền nhiệm và tư thế (2 góc xen giữa mỗi khoảng).
const PHAN_GIUA: [f32; 2] = [1.0 / 3.0, 2.0 / 3.0];

fn lbs_moi(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

/// Kiểm chéo ngoài mẫu (xem đầu tệp). `ds` = các tư thế đã là mẫu (cùng thứ tự `kq.mau`).
fn kiem_giua(bc: &BoiCanh, ds: &mut Vec<TuTheChuan>, kq: &mut KetQuaDich) -> Result<(), String> {
    let nv = bc.nv;
    for vong in 0..=bc.ch.so_vong_giua {
        let (bo, _) = crate::sinh::sinh(nv, &kq.mau).map_err(|e| e.to_string())?;
        let gan = crate::GanHinhSua::moi(lbs_moi(nv), bo, nv);
        let mut xau = Vec::new();
        for (a, b) in cap_lien_ke(ds) {
            for f in PHAN_GIUA {
                let m = tu_the_giua(nv, a.map(|i| &ds[i]), &ds[b], f);
                let c = chuan(bc, &m)?;
                let bat = gan_tu_the(nv, &gan, bc.phu, &m)?.0;
                kq.giua_kiem += 1;
                if co_o_te(&c.goc_cs, &c.d.do_het(nv, &bat), &bc.ch.bien) {
                    let ten = format!("{}..{}@{f:.2}#{vong}", a.map_or("nghi", |i| &ds[i].ten), ds[b].ten);
                    xau.push((ten, c.d.m.clone(), c.goc.clone(), m));
                    break;
                }
            }
        }
        if xau.is_empty() || vong == bc.ch.so_vong_giua {
            kq.giua_xau = xau.into_iter().map(|x| x.0).collect();
            return Ok(());
        }
        // Mẫu xen giữa "giữ nguyên" (đích = tắt): tại đó bật = tắt đúng; không tìm thêm cách sửa ở đó để không sinh
        // hình mới (hình mới lại cần kiểm chéo — dây chuyền không dừng).
        for (ten, ma_tran_da, goc, m) in xau {
            kq.mau.push(MauSua { ten: ten.clone(), ma_tran_da, sua: Vec::new() });
            if crate::sinh::sinh(nv, &kq.mau).is_err() {
                kq.mau.pop();
                continue;
            }
            ds.push(m);
            kq.dich.push(goc);
            kq.giua_them.push(ten);
        }
    }
    Ok(())
}

/// Chọn đích trên `nv` (ĐÃ có xương phụ nếu `phu` không rỗng, đúng nhân vật sẽ gắn) ở 17 tư thế chuẩn, rồi kiểm
/// chéo ở tư thế xen giữa.
pub fn dung_dich(nv: &NhanVat, phu: &[Box<dyn XuongPhu>], ch: &CauHinhDich) -> Result<KetQuaDich, String> {
    let mut bo = bo_17(nv).map_err(|e| e.to_string())?;
    let luong = std::thread::available_parallelism().map_or(1, |x| x.get());
    let mut cor = xuong_da::kieu::GanCor { so_luong: luong, ..Default::default() };
    cor.chuan_bi(nv);
    let mut nguon: Vec<(&'static str, Box<dyn GanDa>)> = vec![("lbs", xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs)), ("cor", Box::new(cor))];
    nguon.push(("dqs", xuong_da::kieu::tao(xuong_da::kieu::CachGan::Dqs)));
    nguon.iter_mut().filter(|(t, _)| *t != "cor").for_each(|(_, g)| g.chuan_bi(nv));
    let doi = if ch.doi_xung { bang_guong(nv) } else { Vec::new() };
    let bc = BoiCanh { nv, phu, nguon, ke: Ke::moi(nv), s: ti_le_co(&nv.dinh), ch, doi };
    let mut kq = KetQuaDich::default();
    let gio = std::env::var_os("XUONG_HS_GIO").is_some();
    let t0 = std::time::Instant::now();
    for t in &bo {
        let r = mot_tu_the(&bc, t)?;
        if gio {
            eprintln!("GIO {} {:.1}s", t.ten, t0.elapsed().as_secs_f64());
        }
        kq.so_o += t.vung.len();
        kq.dat_truoc += r.dat0;
        kq.dat_sau += r.dat1;
        kq.mau.push(r.mau);
        kq.dich.push(r.dich);
        kq.chon.extend(r.chon);
    }
    kiem_giua(&bc, &mut bo, &mut kq)?;
    if gio {
        eprintln!("GIO kiem_giua xong {:.1}s", t0.elapsed().as_secs_f64());
    }
    Ok(kq)
}
