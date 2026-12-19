//! Hàm GHÉP dựng tóc: gọi lần lượt các module (chỉ nối, không thuật toán riêng). Chủ: TOC-3.8.

use crate::chan_toc::chan_va_do_sau;
use crate::cum_soi::{chia_cum, tom_cum};
use crate::da_toc::da_toc;
use crate::dung_chuoi::{bo_cum_suy_bien, dung_chuoi};
use crate::kieu::{CauHinhToc, KetQuaToc, LuoiToc, TenVrm, ThanToc, TruongKc};
use crate::va_cham_toc::{chon_va_cham, diem_nghi, gan_lo_xo, gioi_han_r_cham, ma_tran_nghi, nhuong_goc, HO_GOC};
use crate::ban_kinh_luoi::{ban_kinh_khop, doan_khop, mau_doan};
use xuong_va_cham::kieu::KcLuoi;

/// Phân vị khoảng cách đỉnh → đốt dùng làm bán kính chạm.
pub const PHAN_VI_R: f32 = 0.95;

/// Đỉnh TRÙNG VỊ TRÍ (cùng bit) gộp làm một: tệp tóc tách đỉnh ở đường may uv/pháp tuyến nên một thẻ thành nhiều
/// mảnh rời theo chỉ số; dựng xương trên mảnh rời thì mỗi mảnh nghe chuỗi riêng và thẻ bị xé khi tóc chuyển động.
/// Trả (lưới đã gộp, bỏ tam giác suy biến; chỉ số gộp của từng đỉnh gốc).
pub fn gop_trung(t: &LuoiToc) -> (LuoiToc, Vec<u32>) {
    let mut dau = std::collections::HashMap::with_capacity(t.dinh.len());
    let mut kq = LuoiToc::default();
    let ve: Vec<u32> = t.dinh.iter().map(|p| {
        *dau.entry(p.to_array().map(f32::to_bits)).or_insert_with(|| {
            kq.dinh.push(*p);
            kq.dinh.len() as u32 - 1
        })
    }).collect();
    for (f, &v) in t.tam.iter().zip(t.vat_lieu.iter().chain(std::iter::repeat(&0))) { // vat_lieu có thể rỗng
        let g = f.map(|i| ve[i as usize]);
        if g[0] != g[1] && g[1] != g[2] && g[2] != g[0] {
            kq.tam.push(g);
            kq.vat_lieu.push(v);
        }
    }
    (kq, ve)
}

/// Lưới tóc (đã căn vào đầu thân, xem `nguon_toc`) + thân đích → xương tóc, da, chuỗi lò xo, collider.
/// Chân tóc đo bằng kc có dấu tới lưới thân (`KcLuoi`), chỉ trong vùng đầu (`chan_dau::kc_chan`). Xương gốc
/// = Head của thân (không có → xương 0). Collider + r_cham: tư thế nghỉ không va chạm (`va_cham_toc`).
/// Tính trên lưới đã `gop_trung`; da trả về theo đỉnh GỐC (đỉnh trùng vị trí nhận cùng hàng da).
pub fn dung_toc(t: &LuoiToc, than: &ThanToc, ch: &CauHinhToc) -> KetQuaToc {
    let (g, ve) = gop_trung(t);
    let mut kq = dung_toc_gop(&g, than, ch);
    let mut da = crate::kieu::Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for &v in &ve {
        let (x, w) = kq.da.hang(v as usize);
        da.xuong.extend_from_slice(x);
        da.trong_so.extend_from_slice(w);
        da.con_tro.push(da.xuong.len() as u32);
    }
    kq.da = da;
    kq
}

/// Phần dựng trên lưới không có đỉnh trùng vị trí (xem `dung_toc`).
fn dung_toc_gop(t: &LuoiToc, than: &ThanToc, ch: &CauHinhToc) -> KetQuaToc {
    let kc_than = KcLuoi::moi(than.dinh, than.tam);
    let kc_tho: Vec<f32> = t.dinh.iter().map(|&p| kc_than.kc(p).0).collect();
    // Chân tóc chỉ ở vùng đầu (ngọn tóc nằm trên vai không phải chân).
    let kc_da = crate::chan_dau::kc_chan(&t.dinh, &kc_tho, than, ch.nguong_chan);
    let (chan, sau) = chan_va_do_sau(t, &kc_da, ch.nguong_chan);
    let nhan = chia_cum(t, &sau, ch.so_cum, ch.seed);
    let mut cum = tom_cum(&nhan, &sau, &chan);
    bo_cum_suy_bien(&t.dinh, &sau, &mut cum);
    let goc = than.khung.vrm_xuong(TenVrm::Head).unwrap_or(0);
    let (xuong_moi, chuoi_xuong) = dung_chuoi(&t.dinh, &sau, &cum, ch.so_dot, goc, than.khung.so_xuong());
    let da = da_toc(t, &sau, &nhan, &cum, &chuoi_xuong, goc);
    // TOC-3.6: tư thế nghỉ không va chạm — collider nhường mọi điểm khớp tóc (không nuốt gốc chuỗi), rồi
    // r_cham từng khớp ≤ khoảng hở lúc nghỉ (theo mẫu dọc đoạn).
    let mut va_cham = chon_va_cham(than);
    let (mt, n0) = (ma_tran_nghi(than), than.khung.so_xuong());
    let diem = diem_nghi(&xuong_moi, &chuoi_xuong, n0);
    let tat_ca: Vec<_> = diem
        .iter()
        .flat_map(|d| (0..d.1.len()).flat_map(move |k| { let (a, b) = doan_khop(d, k); mau_doan(a, b) }))
        .collect();
    nhuong_goc(&mut va_cham, &mt, &tat_ca, HO_GOC);
    let nhom: Vec<u32> = (0..va_cham.nhom.len() as u32).collect();
    let mut chuoi = gan_lo_xo(&chuoi_xuong, &ch.lo_xo, &nhom);
    // r_cham ≥ bề dày lọn tóc quanh đốt (phân vị 95 %), rồi mới cắt theo khoảng hở lúc nghỉ.
    let r = ban_kinh_khop(&t.dinh, &da, &diem, &chuoi_xuong, PHAN_VI_R);
    for (c, rc) in chuoi.iter_mut().zip(&r) {
        c.khop.iter_mut().zip(rc).for_each(|(k, &x)| k.r_cham = k.r_cham.max(x));
    }
    gioi_han_r_cham(&mut chuoi, &diem, &va_cham, &mt, HO_GOC);
    KetQuaToc { xuong_moi, da, chuoi, va_cham }
}
