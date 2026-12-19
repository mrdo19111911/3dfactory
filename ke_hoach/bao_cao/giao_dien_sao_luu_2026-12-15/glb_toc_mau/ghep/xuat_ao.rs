//! Áo trong tệp xuất mang đúng màu + ảnh vải như trên màn hình (`mau_ao::tach_tang`): mỗi mảnh một nhóm với màu và ảnh
//! GỐC của tệp áo (byte ảnh nguyên + mime gốc, không nén lại; ảnh dùng cho nhiều mảnh chỉ gửi một lần). Đồ lót = vải trơn đúng màu.
//! Màu đi theo nhân vật trong `ghi_chu` như `xuat_gop::kem_toc`, nên mọi đường xuất (nút, chạy nền, CLI) dùng chung.
use crate::kieu::KetQuaTang;
use xuong_kieu::kieu::{Anh, MoTaVatLieu, NhanVat, NhomLuoi};

const MAU: &str = "mau_ao";

/// Màu một nhóm áo: tên vật liệu, màu, ảnh màu, ảnh pháp tuyến (số thứ tự ảnh gửi kèm).
type Mau = (String, [f32; 3], Option<u32>, Option<u32>);

fn khoa_anh(i: usize) -> String {
    format!("anh_ao_{i}")
}

fn khoa_mime(i: usize) -> String {
    format!("mime_ao_{i}")
}

/// Tách các nhóm áo của `nv` (vừa `gop_xuat`: áo đứng cuối, mỗi lưới có da của tầng Vai `k` một nhóm) theo mảnh và gửi
/// màu + ảnh theo `nv`. Món có màu nhưng không khớp lưới → giữ màu áo chung + một lời lưu ý.
pub fn kem_ao(nv: &mut NhanVat, k: &KetQuaTang) -> Vec<String> {
    let d = &k.du_lieu;
    let Some(da) = d.da_luoi.as_deref() else { return Vec::new() };
    let co: Vec<usize> = (0..k.luoi.len()).filter(|&i| da.get(i).is_some_and(Option::is_some)).collect();
    let ao = nv.nhom.split_off(nv.nhom.len().saturating_sub(co.len()));
    let mut so = ao.first().map_or(0, |g| g.vat_lieu);
    let (mut mau, mut anh, mut lech) = (Vec::<Option<Mau>>::new(), Vec::<(&Vec<u8>, &String)>::new(), 0);
    for (i, g) in co.into_iter().zip(ao) {
        let l = &k.luoi[i];
        let m = d.mau_ao.get(i).and_then(Option::as_deref);
        let bo = d.ao_bo.as_ref().and_then(|b| b.0.get(i)?.as_deref());
        let khop = m.zip(bo).filter(|(m, _)| m.phan.last().is_some_and(|p| p.dinh.end == l.vi_tri.len() && p.tam.end == l.tam.len()));
        let Some((m, bo)) = khop else {
            lech += usize::from(m.is_some());
            mau.push(d.do_lot.filter(|_| i == 0).map(|c| ("vai".into(), c, None, None)));
            nv.nhom.push(NhomLuoi { vat_lieu: so, ..g });
            so += 1;
            continue;
        };
        // Số thứ tự ảnh gốc `i` trong `anh` (thêm nếu chưa có).
        let mut gui = |i: Option<u32>| {
            let Anh::Ma { byte, mime } = bo.anh.get(i? as usize)? else { return None };
            let j = anh.iter().position(|a| std::ptr::eq(a.0, byte)).unwrap_or(anh.len());
            if j == anh.len() {
                anh.push((byte, mime));
            }
            Some(j as u32)
        };
        for (p, manh) in m.phan.iter().zip(&bo.manh) {
            let v = manh.vat_lieu.and_then(|v| bo.vat_lieu.get(v as usize));
            // chỉ gửi ảnh app đang dùng (ảnh pháp tuyến giả đã bị `MauAo` bỏ)
            let (am, ap) = (p.anh_mau.and(v).and_then(|v| v.anh_mau), p.anh_phap.and(v).and_then(|v| v.anh_phap));
            mau.push(Some((v.map_or("vai", |v| &v.ten).into(), p.mau_goc, gui(am), gui(ap))));
            let dau = g.tam.start;
            nv.nhom.push(NhomLuoi { tam: dau + p.tam.start as u32..dau + p.tam.end as u32, vat_lieu: so, loai: g.loai });
            so += 1;
        }
    }
    nv.ghi_chu.insert(MAU.into(), serde_json::json!(mau).to_string());
    // `ghi_chu` là chuỗi: mỗi byte PNG một ký tự; mỗi ảnh một luồng vì một bộ có tới ~40 MB ảnh
    let chu = song_song(&anh, |a| a.0.iter().map(|&b| char::from(b)).collect::<String>());
    nv.ghi_chu.extend(chu.into_iter().enumerate().map(|(i, c)| (khoa_anh(i), c)));
    nv.ghi_chu.extend(anh.iter().enumerate().map(|(i, a)| (khoa_mime(i), a.1.clone())));
    if lech == 0 { Vec::new() } else { vec![format!("{lech} món áo không khớp màu vải nên trong tệp chỉ có màu trơn")] }
}

/// Đặt màu + ảnh `kem_ao` đã gửi vào vật liệu các nhóm áo (đứng cuối `nv.nhom`); ảnh nối vào cuối `anh`.
pub(super) fn vat_lieu(nv: &NhanVat, vl: &mut [MoTaVatLieu], anh: &mut Vec<Anh>) {
    let Some(mau) = nv.ghi_chu.get(MAU).and_then(|s| serde_json::from_str::<Vec<Option<Mau>>>(s).ok()) else { return };
    let dau = anh.len() as u32;
    for (g, m) in nv.nhom.iter().rev().zip(mau.into_iter().rev()) {
        let Some((ten, [r, g_, b], am, ap)) = m else { continue };
        let v = &mut vl[g.vat_lieu as usize];
        (v.ten, v.mau_goc) = (ten, [r, g_, b, 1.0]);
        (v.anh_mau, v.anh_phap) = (am.map(|i| i + dau), ap.map(|i| i + dau));
    }
    let chu: Vec<(usize, &String)> = (0..).map_while(|i| Some((i, nv.ghi_chu.get(&khoa_anh(i))?))).collect();
    anh.extend(song_song(&chu, |(i, c)| Anh::Ma {
        byte: c.chars().map(|c| c as u8).collect(),
        mime: nv.ghi_chu.get(&khoa_mime(*i)).cloned().unwrap_or_else(|| "image/png".into()),
    }));
}

/// `f` trên từng phần tử, mỗi phần tử một luồng, giữ thứ tự.
fn song_song<T: Sync, R: Send>(ds: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let f = &f;
    std::thread::scope(|s| {
        let tho: Vec<_> = ds.iter().map(|x| s.spawn(move || f(x))).collect();
        tho.into_iter().map(|t| t.join().expect("đổi ảnh vải")).collect()
    })
}

#[cfg(test)]
mod thu {
    use super::*;

    /// Ảnh gửi kèm giữ mime gốc (jpeg vẫn là jpeg); thiếu mime (nhân vật cũ) → png như trước.
    #[test]
    fn mime_goc_di_nguyen() {
        let mut nv = NhanVat { nhom: vec![NhomLuoi::default()], ..Default::default() };
        nv.ghi_chu.insert(MAU.into(), r#"[["vai",[0.1,0.2,0.3],0,1]]"#.into());
        nv.ghi_chu.insert(khoa_anh(0), "\u{ff}\u{d8}\u{ff}".into());
        nv.ghi_chu.insert(khoa_anh(1), "\u{89}PNG".into());
        nv.ghi_chu.insert(khoa_mime(0), "image/jpeg".into());
        let (mut vl, mut anh) = (vec![MoTaVatLieu::default()], Vec::new());
        vat_lieu(&nv, &mut vl, &mut anh);
        let mime = |a: &Anh| match a { Anh::Ma { mime, .. } => mime.clone(), _ => String::new() };
        assert_eq!(anh.iter().map(mime).collect::<Vec<_>>(), ["image/jpeg", "image/png"]);
        assert_eq!((vl[0].anh_mau, vl[0].anh_phap), (Some(0), Some(1)));
    }
}
