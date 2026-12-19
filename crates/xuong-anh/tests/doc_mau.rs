//! Đọc tệp mẫu dựng bằng byte cố định: BMP trên-xuống, PPM có chú thích / maxval < 255,
//! PNG nén mạnh hợp lệ không bị chặn nhầm bởi kiểm tỉ lệ nén.

use xuong_anh::bmp::{doc_bmp, doc_ppm, ghi_bmp};
use xuong_anh::gia::nhieu;
use xuong_anh::png::{doc_png, ghi_png};
use xuong_kieu::vat_lieu::AnhRgba8;

#[test]
fn bmp_tren_xuong_doc_dung_thu_tu_dong() {
    let a = nhieu(5, 3, 7);
    let duoi_len = ghi_bmp(&a, 24).expect("ghi BMP");
    // dựng bản trên-xuống: cao âm, đảo thứ tự các dòng dữ liệu
    let lech = u32::from_le_bytes([duoi_len[10], duoi_len[11], duoi_len[12], duoi_len[13]]) as usize;
    let dong = (5 * 3usize).div_ceil(4) * 4;
    let mut tren_xuong = duoi_len[..lech].to_vec();
    tren_xuong[22..26].copy_from_slice(&(-3i32).to_le_bytes());
    for y in (0..3).rev() {
        tren_xuong.extend_from_slice(&duoi_len[lech + y * dong..lech + (y + 1) * dong]);
    }
    let b = doc_bmp(&tren_xuong).expect("đọc BMP trên-xuống");
    assert_eq!((b.rong, b.cao), (5, 3));
    let mong: Vec<u8> = a.dl.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2], 255]).collect();
    assert_eq!(b.dl, mong);
    assert_eq!(doc_bmp(&duoi_len).expect("đọc BMP dưới-lên").dl, mong);
}

#[test]
fn ppm_co_chu_thich_va_maxval_nho() {
    // chú thích ở mọi chỗ trong đầu; maxval 15 giãn về 0..255 (v·255/15 làm tròn)
    let b = b"P6 # tao tay\n2 # rong\n1\n#maxval\n15\n\x00\x07\x0f\x0f\x08\x01";
    let a = doc_ppm(b).expect("đọc PPM có chú thích");
    assert_eq!((a.rong, a.cao), (2, 1));
    assert_eq!(a.dl, vec![0, 119, 255, 255, 255, 136, 17, 255]);
    // maxval 1: ảnh hai mức
    let c = doc_ppm(b"P6\n1 1\n1\n\x00\x01\x00").expect("maxval 1");
    assert_eq!(c.dl, vec![0, 255, 0, 255]);
}

#[test]
fn png_nen_manh_hop_le_khong_bi_chan_nham() {
    // ảnh một màu 2048² nén rất mạnh: kiểm tỉ lệ 1032:1 không được từ chối nhầm
    let a = AnhRgba8 { rong: 2048, cao: 2048, dl: [10u8, 20, 30, 255].repeat(2048 * 2048), srgb: true };
    let byte = ghi_png(&a).expect("ghi PNG");
    println!("PNG 2048² một màu: {} byte, tỉ lệ {:.0}:1", byte.len(), (2048 * 2049 * 4) as f64 / byte.len() as f64);
    assert_eq!(doc_png(&byte).expect("đọc PNG nén mạnh"), a);
}
