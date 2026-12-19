//! Khởi tạo mảnh rộng cho ĐƯỜNG NHANH: y hệt `vai_rong::thu_khoi_tao_voi` (proxy hàn/giản lược → gộp cạnh ngắn → ghim
//! lùi → vỏ đi theo → XPBD, khối lượng đều, tham số mảnh rộng) nhưng NGÂN SÁCH ĐỈNH PROXY là tham số (đường cũ cố
//! định `TOI_DA_PROXY` = 5000). Chi phí mỗi khung của bộ giải tỉ lệ số đỉnh/cạnh proxy, lưới hiển thị vẫn đủ chi tiết
//! (bám proxy qua `bam_dep`). Luật chung theo ngân sách, không theo tên bộ/mảnh. Tất định.

use crate::ghim_lui::chon_ghim_lui;
use crate::kieu::{Manh, MoPhongRong, ThamSoVai, ThanMac};
use crate::kieu_rong::{MEM_UON_RONG, NGUONG_GHIM};
use crate::mac_khung::MAT_DO;
use crate::proxy_gop::gop_canh_ngan;
use crate::proxy_han::dung_proxy_han;
use crate::vai_rong::{khoi_luong_deu, GIOI_HAN_RONG, KEO_SAU_RONG, VONG_RONG};
use crate::vo_theo::{tach_vo_theo, VoTheo};
use xuong_va_cham::kc_luoi::KcLuoi;

/// Như `thu_khoi_tao_voi(m, than, &ThamSoVai::default(), MAT_DO, MEM_UON_RONG)` với proxy ≤ `ngan_sach` đỉnh.
pub fn khoi_tao_nhanh(m: &Manh, than: &ThanMac, ngan_sach: usize) -> Result<MoPhongRong, String> {
    let proxy = dung_proxy_han(m, ngan_sach);
    let proxy = gop_canh_ngan(proxy, &m.dinh);
    let mp = Manh { ten: m.ten.clone(), dinh: proxy.dinh.clone(), tam: proxy.tam.clone(), ..Default::default() };
    let kc = KcLuoi::moi(than.dinh, than.tam);
    let (ghim, _pa) = chon_ghim_lui(&mp, than, &kc, NGUONG_GHIM)?;
    let VoTheo { proxy, ghim, neo, .. } = tach_vo_theo(proxy, ghim, than, &kc);
    let (mut vai, mut keo, mut uon) = xuong_pbd::dung::dung(&proxy.dinh, &proxy.tam, MAT_DO);
    if !neo.is_empty() {
        let mut la_neo = vec![false; proxy.dinh.len()];
        neo.iter().for_each(|&i| la_neo[i as usize] = true);
        keo.retain(|k| !la_neo[k.a as usize] && !la_neo[k.b as usize]);
        uon.retain(|u| !u.p.iter().any(|&i| la_neo[i as usize]));
    }
    uon.iter_mut().for_each(|u| u.mem = MEM_UON_RONG);
    khoi_luong_deu(&mut vai.w);
    let ts = ThamSoVai::default();
    let ts = ThamSoVai { keo_sau: ts.keo_sau.max(KEO_SAU_RONG), vong: ts.vong.max(VONG_RONG), gioi_han_gian: GIOI_HAN_RONG, phia_cu: true, ..ts };
    Ok(MoPhongRong { proxy, vai, keo, uon, ghim, mem_ghim: 0.0, ts })
}
